mod input;

use crate::cli::{ProfilesAction, ProfilesFormat};
use input::{LocalOperation, RevisionRef};
use serde::Serialize;
use std::fmt::Write as _;
use std::io::{self, Write as _};

#[derive(Serialize)]
struct EffectiveEntry {
    key: String,
    state: EntryState,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    origin: RevisionRef,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum EntryState {
    Set,
    Omitted,
}

#[derive(Serialize)]
struct ResolveReport {
    revision: RevisionRef,
    entries: Vec<EffectiveEntry>,
}

pub(crate) fn run(action: ProfilesAction) -> Result<(), &'static str> {
    let ProfilesAction::Resolve {
        input,
        profile,
        revision,
        format,
    } = action;
    let revision = RevisionRef {
        profile_id: profile,
        revision_id: revision,
    };
    revision.validate()?;
    let declaration = input::read_declaration(&input)?;
    let selected = declaration
        .profiles
        .into_iter()
        .find(|profile| profile.reference() == revision)
        .ok_or("profiles.unknown-revision")?;
    let mut entries: Vec<_> = selected
        .entries
        .into_iter()
        .map(|entry| {
            let (state, value) = match entry.operation {
                LocalOperation::Set(value) => (EntryState::Set, Some(value)),
                LocalOperation::Omit => (EntryState::Omitted, None),
            };
            EffectiveEntry {
                key: entry.key,
                state,
                value,
                origin: revision.clone(),
            }
        })
        .collect();
    entries.sort_by(|left, right| left.key.cmp(&right.key));
    let report = ResolveReport { revision, entries };
    let rendered = match format {
        ProfilesFormat::Text => render_text(&report),
        ProfilesFormat::Json => {
            let mut rendered =
                serde_json::to_string(&report).map_err(|_| "profiles.output-error")?;
            rendered.push('\n');
            rendered
        }
    };
    io::stdout()
        .lock()
        .write_all(rendered.as_bytes())
        .map_err(|_| "profiles.output-error")
}

fn render_text(report: &ResolveReport) -> String {
    let mut text = format!("Profile {}\n", report.revision);
    for entry in &report.entries {
        let display_value = entry.value.as_deref().unwrap_or("(omitted)");
        let _ = writeln!(
            text,
            "{} = {} (origin {})",
            entry.key, display_value, entry.origin
        );
    }
    text
}
