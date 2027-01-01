mod diff;
mod edit;
mod input;
mod preview;
mod resolve;
#[cfg(test)]
mod save;

use crate::cli::{DiffArgs, ProfilesAction, ProfilesFormat};
use input::RevisionRef;
use preview::{PreviewReport, preview_report};
use resolve::{Catalog, EntryState, ResolveReport, TargetReport, resolve_revision, resolve_target};
use serde::Serialize;
use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::path::Path;

pub(crate) use edit::EditOperation;

pub(crate) fn run_diff(args: DiffArgs) -> Result<(), &'static str> {
    let sanitizer = crate::sanitizer::Sanitizer::new();
    let safe = |token: &str| screen_profile_token(&sanitizer, token, "profiles/diff");
    let report = diff::compare(&args.input, &args.before, &args.after, &safe)?;
    let rendered = match args.format {
        ProfilesFormat::Text => report.render_text(),
        ProfilesFormat::Json => render_json(&report).map_err(|_| "diff.output-error")?,
    };
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(rendered.as_bytes())
        .and_then(|()| stdout.flush())
        .map_err(|_| "diff.output-error")
}

fn screen_profile_token(
    sanitizer: &crate::sanitizer::Sanitizer,
    token: &str,
    context: &str,
) -> bool {
    sanitizer
        .scan_bytes(token.as_bytes(), Path::new(context))
        .is_none()
}

#[cfg(target_os = "linux")]
pub(crate) struct HistoryPin {
    pub(crate) target_id: String,
    pub(crate) profile_id: String,
    pub(crate) revision_id: String,
}

/// The history boundary accepts only safe identifiers from the exact target assignment.
#[cfg(target_os = "linux")]
pub(crate) fn history_pin(
    path: &std::path::Path,
    target_id: &str,
) -> Result<HistoryPin, &'static str> {
    input::validate_token(target_id)?;
    let catalog = Catalog::new(input::read_declaration(path)?)?;
    let target = catalog
        .targets
        .get(target_id)
        .ok_or("profiles.unknown-target")?;
    let pin = &target.assignment;
    check_history_pin_tokens(&target.target_id, &pin.profile_id, &pin.revision_id)?;
    Ok(HistoryPin {
        target_id: target.target_id.clone(),
        profile_id: pin.profile_id.clone(),
        revision_id: pin.revision_id.clone(),
    })
}

/// Recheck the same token rules at the store read boundary.
#[cfg(target_os = "linux")]
pub(crate) fn check_history_pin_tokens(
    target_id: &str,
    profile_id: &str,
    revision_id: &str,
) -> Result<(), &'static str> {
    let sanitizer = crate::sanitizer::Sanitizer::new();
    for token in [target_id, profile_id, revision_id] {
        input::validate_token(token)?;
        if sanitizer
            .scan_bytes(
                token.as_bytes(),
                std::path::Path::new("history/profile-pin"),
            )
            .is_some()
        {
            return Err("profiles.invalid-input");
        }
    }
    Ok(())
}

pub(crate) fn run(action: ProfilesAction) -> Result<(), &'static str> {
    let rendered = match action {
        ProfilesAction::Edit(args) => {
            let sanitizer = crate::sanitizer::Sanitizer::new();
            let safe = |token: &str| screen_profile_token(&sanitizer, token, "profiles/edit");
            if std::iter::once(args.input.as_path())
                .chain(args.mapping.as_deref())
                .any(|path| !safe(&path.to_string_lossy()))
            {
                return Err("profiles.unsafe-input");
            }
            let request = edit::EditRequest {
                operation: args.operation,
                from: args.from.as_deref(),
                mapping: args.mapping.as_deref(),
                key: &args.key,
                profile: &args.profile,
                revision: &args.revision,
                new_revision: &args.new_revision,
            };
            let edit::ProposedEdit {
                preview,
                bytes: _bytes,
            } = prepare_edit(&args.input, &request, &safe)?;
            match args.format {
                ProfilesFormat::Text => preview.render_text(),
                ProfilesFormat::Json => render_json(&preview)?,
            }
        }
        ProfilesAction::Resolve {
            input,
            profile,
            revision,
            format,
        } => {
            let revision = RevisionRef {
                profile_id: profile,
                revision_id: revision,
            };
            revision.validate()?;
            let catalog = Catalog::new(input::read_declaration(&input)?)?;
            let report = resolve_revision(&catalog, &revision)?;
            match format {
                ProfilesFormat::Text => render_text(&report),
                ProfilesFormat::Json => render_json(&report)?,
            }
        }
        ProfilesAction::Target {
            input,
            target,
            format,
        } => {
            input::validate_token(&target)?;
            let catalog = Catalog::new(input::read_declaration(&input)?)?;
            let report = resolve_target(&catalog, &target)?;
            match format {
                ProfilesFormat::Text => render_target_text(&report),
                ProfilesFormat::Json => render_json(&report)?,
            }
        }
        ProfilesAction::Preview {
            input,
            profile,
            base_revision,
            proposed_revision,
            format,
        } => {
            let pinned = RevisionRef {
                profile_id: profile.clone(),
                revision_id: base_revision,
            };
            let proposed = RevisionRef {
                profile_id: profile,
                revision_id: proposed_revision,
            };
            pinned.validate()?;
            proposed.validate()?;
            let catalog = Catalog::new(input::read_declaration(&input)?)?;
            let report = preview_report(&catalog, &pinned, &proposed)?;
            match format {
                ProfilesFormat::Text => render_preview_text(&report),
                ProfilesFormat::Json => render_json(&report)?,
            }
        }
    };
    io::stdout()
        .lock()
        .write_all(rendered.as_bytes())
        .map_err(|_| "profiles.output-error")
}

fn prepare_edit(
    input_path: &Path,
    request: &edit::EditRequest<'_>,
    safe: &impl Fn(&str) -> bool,
) -> Result<edit::ProposedEdit, &'static str> {
    let declaration = input::read_declaration(input_path)?;
    edit::prepare(
        declaration,
        request,
        safe,
        |catalog, destination, remaining| {
            #[cfg(target_os = "linux")]
            {
                diff::evidence::review_edit(catalog, request, destination, safe, remaining)
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = (catalog, destination, remaining);
                if request.mapping.is_some() || request.observation_selector().is_some() {
                    return Err("history.unsupported");
                }
                Ok(edit::Review::default())
            }
        },
    )
}

fn render_json(report: &impl Serialize) -> Result<String, &'static str> {
    let mut rendered = serde_json::to_string(report).map_err(|_| "profiles.output-error")?;
    rendered.push('\n');
    Ok(rendered)
}

fn render_preview_text(report: &PreviewReport<'_>) -> String {
    let mut text = format!(
        "Parent update: {} -> {}\n",
        report.pinned_parent, report.proposed_parent
    );
    for child in &report.children {
        let _ = writeln!(text, "Child {}", child.child);
        for entry in &child.entries {
            let _ = write!(
                text,
                "  {}: {} ({}) | base {} | proposed {} | local {} | candidate ",
                entry.key,
                entry.disposition.label(),
                entry.reason,
                entry.base,
                entry.proposed,
                entry.local
            );
            match &entry.candidate {
                Some(candidate) => {
                    let _ = writeln!(text, "{candidate}");
                }
                None => text.push_str("(unresolved conflict)\n"),
            }
        }
        for target in &child.affected_targets {
            let _ = write!(
                text,
                "  Target {}: assignment {} | path ",
                target.target_id, target.assignment
            );
            for (index, revision) in target.path.iter().enumerate() {
                if index > 0 {
                    text.push_str(" -> ");
                }
                let _ = write!(text, "{revision}");
            }
            let _ = writeln!(
                text,
                " | requires downstream review: {}",
                target.requires_downstream_review
            );
        }
    }
    text
}

fn render_target_text(report: &TargetReport<'_>) -> String {
    let target = &report.target;
    let mut text = format!("Target {} ({})\n", target.target_id, target.kind);
    if let Some(label) = target.label {
        let _ = writeln!(text, "Label: {label}");
    }
    let _ = writeln!(text, "Assignment: {}", report.assignment);
    let _ = writeln!(text, "History:");
    for record in report.history {
        let _ = writeln!(text, "  {}: {}", record.record_id, record.revision);
    }
    text.push_str(&render_text(&report.intent));
    text
}

fn render_text(report: &ResolveReport) -> String {
    let mut text = format!("Profile {}\n", report.revision);
    for entry in &report.entries {
        let display_value = match &entry.state {
            EntryState::Set { value } => value,
            EntryState::Omitted => "(omitted)",
        };
        let _ = writeln!(
            text,
            "{} = {} (origin {})",
            entry.key, display_value, entry.origin
        );
    }
    text
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use edit::{EditOperation, EditRequest};
    use serde_json::json;
    use std::fs;

    const INPUT: &[u8] = br#"{"profiles":[
        {"profile_id":"base","revision_id":"r1","entries":[{"key":"compiler","op":"set","value":"clang"}]},
        {"profile_id":"leaf","revision_id":"r1","entries":[{"key":"keep","op":"omit"}]}
    ]}"#;

    fn request(mapping: Option<&Path>) -> EditRequest<'_> {
        EditRequest {
            operation: EditOperation::Copy,
            from: Some("revision:base/r1"),
            mapping,
            key: "compiler",
            profile: "leaf",
            revision: "r1",
            new_revision: "next",
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn edit_confirm_binds_complete_mapping() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input.json");
        let mapping = directory.path().join("mapping.json");
        let destination = directory.path().canonicalize().unwrap().join("new.json");
        fs::write(&input, INPUT).unwrap();
        let mapped_request = request(Some(&mapping));
        let sanitizer = crate::sanitizer::Sanitizer::new();
        let safe = |value: &str| screen_profile_token(&sanitizer, value, "profiles/edit");
        let reload = || prepare_edit(&input, &mapped_request, &safe);

        let empty = json!({"schema_revision":1});
        fs::write(&mapping, empty.to_string()).unwrap();
        let unmapped = prepare_edit(&input, &request(None), &safe).unwrap();
        assert_ne!(
            reload().unwrap().preview.review_token,
            unmapped.preview.review_token
        );

        let observed = json!({"target":"this-machine","collector":"rustup","scope":"user",
            "class":"language-runtimes","name":"stable","slot":null,"field":"versions"});
        let field = json!({"capture_id":"a".repeat(24),"target":{"kind":"local-unassigned"},
            "revision":{"profile_id":"base","revision_id":"r1"},"key":"unrelated","observed":observed});
        let mapping_value = json!({"schema_revision":1,"fields":[field]});
        fs::write(&mapping, mapping_value.to_string()).unwrap();
        let original = reload().unwrap();
        let token = &original.preview.review_token;
        let mut changed = mapping_value.clone();
        changed["fields"][0]["key"] = json!("other");
        fs::write(&mapping, changed.to_string()).unwrap();
        assert_eq!(reload().unwrap().bytes, original.bytes);
        assert_eq!(
            save::confirm(&destination, token, reload).err(),
            Some("profiles.edit.stale-review")
        );
        assert!(!destination.exists());
        fs::write(&mapping, mapping_value.to_string()).unwrap();
        assert_eq!(
            save::confirm(&destination, token, reload).unwrap().bytes,
            original.bytes
        );

        let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        assert!(safe("stable") && !safe(&marker));
        changed["fields"][0]["observed"]["name"] = json!(marker);
        fs::write(&mapping, changed.to_string()).unwrap();
        assert!(fs::read_to_string(&mapping).unwrap().contains(&marker));
        assert!(reload().is_err());
    }
}
