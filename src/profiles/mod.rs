mod input;
mod resolve;

use crate::cli::{ProfilesAction, ProfilesFormat};
use input::RevisionRef;
use resolve::{Catalog, EntryState, ResolveReport, TargetReport, resolve_revision, resolve_target};
use serde::Serialize;
use std::fmt::Write as _;
use std::io::{self, Write as _};

pub(crate) fn run(action: ProfilesAction) -> Result<(), &'static str> {
    let rendered = match action {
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
    };
    io::stdout()
        .lock()
        .write_all(rendered.as_bytes())
        .map_err(|_| "profiles.output-error")
}

fn render_json(report: &impl Serialize) -> Result<String, &'static str> {
    let mut rendered = serde_json::to_string(report).map_err(|_| "profiles.output-error")?;
    rendered.push('\n');
    Ok(rendered)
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
