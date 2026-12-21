mod input;
mod resolve;

use crate::cli::{ProfilesAction, ProfilesFormat};
use input::RevisionRef;
use resolve::{Catalog, EntryState, ResolveReport, resolve_revision};
use std::fmt::Write as _;
use std::io::{self, Write as _};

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
    let catalog = Catalog::new(input::read_declaration(&input)?)?;
    let report = resolve_revision(&catalog, &revision)?;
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
