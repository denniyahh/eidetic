use super::input::{
    Declaration, LocalEntry, LocalOperation, RevisionRef, parse_declaration, validate_token,
};
use super::resolve::{Catalog, EntryState, ResolveReport, resolve_revision};
use clap::ValueEnum;
use serde::Serialize;
use std::fmt::{self, Write as _};

const UNSAFE_INPUT: &str = "profiles.unsafe-input";

#[derive(Clone, Copy, Debug, Serialize, ValueEnum)]
#[serde(rename_all = "snake_case")]
pub(crate) enum EditOperation {
    Copy,
    Revert,
    Omit,
    Promote,
}

pub(super) struct EditRequest<'a> {
    pub operation: EditOperation,
    pub from: Option<&'a str>,
    pub key: &'a str,
    pub profile: &'a str,
    pub revision: &'a str,
    pub new_revision: &'a str,
}

pub(super) struct ProposedEdit {
    pub preview: EditPreview,
    pub bytes: Vec<u8>,
}

#[derive(Serialize)]
pub(super) struct EditPreview {
    schema_revision: u16,
    operation: EditOperation,
    key: String,
    source: Option<Selection>,
    destination: RevisionRef,
    successor: RevisionRef,
    parent: Option<RevisionRef>,
    before: Setting,
    after: Setting,
    assignments: Vec<Assignment>,
}

#[derive(Serialize)]
struct Selection {
    revision: RevisionRef,
    origin: RevisionRef,
    value: String,
}

#[derive(Serialize)]
struct Assignment {
    target_id: String,
    assignment: RevisionRef,
}

#[derive(Serialize)]
struct Setting {
    local: Option<LocalEntry>,
    effective: Effective,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Effective {
    Absent,
    Set { value: String, origin: RevisionRef },
    Omitted { origin: RevisionRef },
}

pub(super) fn prepare(
    mut declaration: Declaration,
    request: &EditRequest<'_>,
    safe: &impl Fn(&str) -> bool,
) -> Result<ProposedEdit, &'static str> {
    validate_token(request.key)?;
    let destination = RevisionRef {
        profile_id: request.profile.into(),
        revision_id: request.revision.into(),
    };
    let successor = RevisionRef {
        profile_id: request.profile.into(),
        revision_id: request.new_revision.into(),
    };
    for reference in [&destination, &successor] {
        reference.validate()?;
    }
    let safe_ref = |reference: &RevisionRef| safe_revision(reference, safe);
    if !safe(request.key) || ![&destination, &successor].into_iter().all(safe_ref) {
        return Err(UNSAFE_INPUT);
    }
    screen_declaration(&declaration, safe)?;
    let catalog = Catalog::new(declaration.clone())?;
    if catalog.revisions.contains_key(&successor) {
        return Err("profiles.revision-exists");
    }
    let before = setting(&catalog, &destination, request.key)?;
    let (operation, source) = match request.operation {
        EditOperation::Copy | EditOperation::Promote => {
            let selector = request.from.ok_or("profiles.edit.source-required")?;
            let revision = source_reference(selector)?;
            revision.validate()?;
            if !safe_ref(&revision) {
                return Err(UNSAFE_INPUT);
            }
            if matches!(request.operation, EditOperation::Promote) {
                require_ancestor(&catalog, &revision, &destination)?;
            }
            let source = select(&catalog, revision, request.key)?;
            (
                Some(LocalOperation::Set(source.value.clone())),
                Some(source),
            )
        }
        EditOperation::Revert | EditOperation::Omit => {
            if request.from.is_some() {
                return Err("profiles.edit.unexpected-source");
            }
            let operation = match request.operation {
                EditOperation::Omit => Some(LocalOperation::Omit),
                _ => None,
            };
            (operation, None)
        }
    };
    let mut candidate = catalog.revisions[&destination].clone();
    candidate.revision_id.clone_from(&successor.revision_id);
    let parent = candidate.parent.clone();
    let index = candidate
        .entries
        .iter()
        .position(|local| local.key == request.key);
    match (index, operation) {
        (Some(index), Some(operation)) => candidate.entries[index].operation = operation,
        (None, Some(operation)) => candidate.entries.push(LocalEntry {
            key: request.key.into(),
            operation,
        }),
        (Some(index), None) => {
            candidate.entries.remove(index);
        }
        (None, None) => return Err("profiles.edit.no-local-entry"),
    }
    let assignments = declaration
        .targets
        .iter()
        .map(|target| Assignment {
            target_id: target.target_id.clone(),
            assignment: target.assignment.clone(),
        })
        .collect();
    declaration.profiles.push(candidate);
    let bytes = serde_json::to_vec(&declaration).map_err(|_| "profiles.output-error")?;
    let checked = Catalog::new(parse_declaration(&bytes)?)?;
    let after = setting(&checked, &successor, request.key)?;
    Ok(ProposedEdit {
        bytes,
        preview: EditPreview {
            schema_revision: 1,
            operation: request.operation,
            key: request.key.into(),
            source,
            destination,
            successor,
            parent,
            before,
            after,
            assignments,
        },
    })
}

fn source_reference(selector: &str) -> Result<RevisionRef, &'static str> {
    let (profile, revision) = selector
        .strip_prefix("revision:")
        .and_then(|pin| pin.split_once('/'))
        .ok_or("profiles.edit.invalid-source")?;
    Ok(RevisionRef {
        profile_id: profile.into(),
        revision_id: revision.into(),
    })
}

fn require_ancestor(
    catalog: &Catalog,
    source: &RevisionRef,
    destination: &RevisionRef,
) -> Result<(), &'static str> {
    let path = catalog.ancestry(source)?;
    if !path[1..].contains(&destination) {
        return Err("profiles.edit.not-ancestor");
    }
    Ok(())
}

fn safe_revision(reference: &RevisionRef, safe: &impl Fn(&str) -> bool) -> bool {
    safe(&reference.profile_id) && safe(&reference.revision_id)
}

fn screen_declaration(
    declaration: &Declaration,
    safe: &impl Fn(&str) -> bool,
) -> Result<(), &'static str> {
    let safe_ref = |reference: &RevisionRef| safe_revision(reference, safe);
    let profiles_safe = declaration.profiles.iter().all(|profile| {
        safe(&profile.profile_id)
            && safe(&profile.revision_id)
            && profile.parent.as_ref().is_none_or(safe_ref)
            && profile.entries.iter().all(|entry| {
                safe(&entry.key)
                    && match &entry.operation {
                        LocalOperation::Set(value) => safe(value),
                        LocalOperation::Omit => true,
                    }
            })
    });
    let targets_safe = declaration.targets.iter().all(|target| {
        safe(&target.target_id)
            && target.label.as_deref().is_none_or(safe)
            && safe_ref(&target.assignment)
            && target
                .history
                .iter()
                .all(|record| safe(&record.record_id) && safe_ref(&record.revision))
    });
    if !profiles_safe || !targets_safe {
        return Err(UNSAFE_INPUT);
    }
    Ok(())
}

/// Select one effective declared set from the fully screened catalog.
fn select(catalog: &Catalog, revision: RevisionRef, key: &str) -> Result<Selection, &'static str> {
    match effective(resolve_revision(catalog, &revision)?, key) {
        Effective::Set { value, origin } => Ok(Selection {
            revision,
            origin,
            value,
        }),
        _ => Err("profiles.edit.unselectable"),
    }
}

fn effective(report: ResolveReport, key: &str) -> Effective {
    let Some(entry) = report.entries.into_iter().find(|entry| entry.key == key) else {
        return Effective::Absent;
    };
    match entry.state {
        EntryState::Set { value } => Effective::Set {
            value,
            origin: entry.origin,
        },
        EntryState::Omitted => Effective::Omitted {
            origin: entry.origin,
        },
    }
}

fn setting(catalog: &Catalog, revision: &RevisionRef, key: &str) -> Result<Setting, &'static str> {
    let effective = effective(resolve_revision(catalog, revision)?, key);
    let local = catalog.revisions[revision]
        .entries
        .iter()
        .find(|entry| entry.key == key)
        .cloned();
    Ok(Setting { local, effective })
}

impl EditPreview {
    pub fn render_text(&self) -> String {
        let mut text = format!(
            "Edit preview v{} ({:?}), {}: {} -> {}\n",
            self.schema_revision, self.operation, self.key, self.destination, self.successor,
        );
        if let Some(parent) = &self.parent {
            let _ = writeln!(text, "Parent: {parent}");
        }
        if let Some(source) = &self.source {
            let _ = writeln!(
                text,
                "Source: {} = {} (origin {})",
                source.revision, source.value, source.origin
            );
        }
        let _ = writeln!(text, "Before: {}", self.before);
        let _ = writeln!(text, "After: {}", self.after);
        text.push_str("Unchanged assignments:\n");
        for target in &self.assignments {
            let _ = writeln!(text, "  {}: {}", target.target_id, target.assignment);
        }
        text
    }
}

impl fmt::Display for Setting {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str("local ")?;
        match self.local.as_ref().map(|entry| &entry.operation) {
            Some(LocalOperation::Set(value)) => write!(output, "set {value}")?,
            Some(LocalOperation::Omit) => output.write_str("omit")?,
            None => output.write_str("absent")?,
        }
        output.write_str(" | effective ")?;
        match &self.effective {
            Effective::Absent => output.write_str("absent"),
            Effective::Set { value, origin } => write!(output, "set {value} (origin {origin})"),
            Effective::Omitted { origin } => write!(output, "omitted (origin {origin})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn copy_request() -> EditRequest<'static> {
        EditRequest {
            operation: EditOperation::Copy,
            from: Some("revision:source/r1"),
            key: "compiler",
            profile: "dest",
            revision: "r1",
            new_revision: "r2",
        }
    }

    #[test]
    fn edit_candidate_copy_replaces_in_place_and_preserves_vectors() {
        let input = json!({
            "profiles": [
                {"profile_id":"source","revision_id":"r1","entries":[
                    {"key":"compiler","op":"set","value":"clang"}
                ]},
                {"profile_id":"dest","revision_id":"r1","parent":{"profile_id":"source","revision_id":"r1"},
                 "entries":[{"key":"z","op":"set","value":"z1"},{"key":"compiler","op":"omit"},{"key":"a","op":"omit"}]}
            ],
            "targets": [
                {"target_id":"z","kind":"vm","assignment":{"profile_id":"dest","revision_id":"r1"},
                 "history":[
                    {"record_id":"z","revision":{"profile_id":"source","revision_id":"r1"}},
                    {"record_id":"a","revision":{"profile_id":"dest","revision_id":"r1"}}
                 ]},
                {"target_id":"a","kind":"other","label":"named","assignment":{"profile_id":"source","revision_id":"r1"},"history":[]}
            ]
        });
        let declaration = parse_declaration(&serde_json::to_vec(&input).unwrap()).unwrap();
        let proposal = prepare(declaration, &copy_request(), &|_| true)
            .ok()
            .unwrap();
        let output: Value = serde_json::from_slice(&proposal.bytes).unwrap();
        let profiles = output["profiles"].as_array().unwrap();
        assert_eq!(profiles.len(), 3);
        assert_eq!(&profiles[..2], input["profiles"].as_array().unwrap());
        assert_eq!(output["targets"], input["targets"]);
        let mut expected = input["profiles"][1].clone();
        expected["revision_id"] = json!("r2");
        expected["entries"][1] = input["profiles"][0]["entries"][0].clone();
        assert_eq!(profiles[2], expected);
    }

    #[test]
    fn edit_candidate_rejects_output_over_input_limit() {
        let entries: Vec<_> = (0..9_600)
            .map(|index| json!({"key": format!("setting-{index}"),"op":"set","value":"v".repeat(64)}))
            .chain(std::iter::once(json!({"key":"compiler","op":"set","value":"clang"})))
            .collect();
        let input = json!({
            "profiles":[
                {"profile_id":"source","revision_id":"r1","entries":[]},
                {"profile_id":"dest","revision_id":"r1","entries":entries}
            ],
            "targets":[]
        });
        let mut input = input;
        input["profiles"][0]["entries"] = json!([{"key":"compiler","op":"set","value":"clang"}]);
        let mut request = copy_request();
        request.profile = "source";
        let bytes = serde_json::to_vec(&input).unwrap();
        let declaration = parse_declaration(&bytes).unwrap();
        assert!(prepare(declaration, &request, &|_| true).is_ok());
        let declaration = parse_declaration(&bytes).unwrap();
        assert_eq!(
            prepare(declaration, &copy_request(), &|_| true).err(),
            Some("profiles.input-too-large")
        );
    }

    #[test]
    fn edit_candidate_parser_accepts_exact_byte_limit() {
        let limit = 1024 * 1024;
        let mut bytes = br#"{"profiles":[]}"#.to_vec();
        bytes.resize(limit, b' ');
        assert!(parse_declaration(&bytes).is_ok());
        bytes.push(b' ');
        assert_eq!(
            parse_declaration(&bytes).err(),
            Some("profiles.input-too-large")
        );
    }
}
