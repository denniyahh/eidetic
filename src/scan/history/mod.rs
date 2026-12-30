//! Local, opt-in observation history. No collector output crosses this boundary
//! until projection has screened it.
mod report;
mod store;
#[cfg(test)]
mod tests;

use super::report::{Report, Summary};
use super::{
    CollectorScope, CoverageReason, CoverageStatus, LiveState, ScanArgs, ScanEnv, ScanFormat,
    ScanProjection, acquire, registry,
};
use crate::records::live::LiveKey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::Write;

const VERSION: u16 = 1;
const INVALID: &str = "history.invalid";
const LIMIT: &str = "history.limit";
const INCOMPATIBLE: &str = "history.incompatible";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum Target {
    LocalUnassigned {},
    Declared {
        target_id: String,
        profile_id: String,
        revision_id: String,
    },
}

impl Target {
    fn validate(&self) -> Result<(), &'static str> {
        if let Self::Declared {
            target_id,
            profile_id,
            revision_id,
        } = self
        {
            crate::profiles::check_history_pin_tokens(target_id, profile_id, revision_id)
                .map_err(|_| INVALID)?;
        }
        Ok(())
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LocalUnassigned {} => f.write_str("local-unassigned"),
            Self::Declared {
                target_id,
                profile_id,
                revision_id,
            } => write!(f, "{target_id}:{profile_id}/{revision_id}"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    id: String,
    sequence: u64,
    target: Target,
    captured_at: u64,
    representation_version: u16,
    normalization_version: u16,
    digest: String,
    summary: Summary,
}

fn valid_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

impl Capture {
    fn validate(&self) -> Result<(), &'static str> {
        if self.representation_version != 2 || self.normalization_version != 2 {
            return Err(INCOMPATIBLE);
        }
        let s = &self.summary;
        let scopes = [s.complete, s.partial, s.unsupported, s.excluded, s.failed]
            .into_iter()
            .try_fold(0usize, usize::checked_add);
        if !valid_id(&self.id)
            || self.digest.len() != 64
            || !self
                .digest
                .bytes()
                .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
            || !matches!(scopes, Some(1..=128))
            || s.items > 1_000_000
            || s.withheld > 1_000_000
        {
            return Err(INVALID);
        }
        self.target.validate()
    }
}

#[derive(Serialize)]
struct Snapshot<'a> {
    version: u16,
    capture: &'a Capture,
    coverage: Vec<Coverage<'a>>,
    items: Vec<Item<'a>>,
}

#[derive(Serialize)]
struct Coverage<'a> {
    at: CollectorScope,
    status: CoverageStatus,
    reasons: &'a BTreeSet<CoverageReason>,
    withheld_identities: usize,
    withheld_values: usize,
    duplicate_identities: usize,
}

#[derive(Serialize)]
struct Item<'a> {
    key: &'a LiveKey,
    state: &'a LiveState,
}

impl<'a> Snapshot<'a> {
    fn new(capture: &'a Capture, scan: &'a ScanProjection, report: &'a Report<'_>) -> Self {
        // Report rows follow projection order and include post-screening reason codes.
        let coverage = scan
            .coverage
            .iter()
            .zip(&report.coverage)
            .map(|((&at, outcome), row)| Coverage {
                at,
                status: outcome.status,
                reasons: &row.reasons,
                withheld_identities: outcome.withheld_identities,
                withheld_values: outcome.withheld_values,
                duplicate_identities: outcome.duplicate_identities,
            })
            .collect();
        let items = scan
            .items
            .iter()
            .map(|item| Item {
                key: &item.key,
                state: &item.state,
            })
            .collect();
        Self {
            version: VERSION,
            capture,
            coverage,
            items,
        }
    }
}

#[derive(Serialize)]
struct Saved<'a> {
    id: &'a str,
    reference: String,
    sequence: u64,
}

#[derive(Serialize)]
struct Response<'a> {
    schema_revision: u16,
    saved: Saved<'a>,
    report: Report<'a>,
}

pub(super) fn list(format: ScanFormat, writer: &mut dyn Write) -> Result<(), &'static str> {
    let catalog = store::load()?;
    let rendered = report::Listing::new(&catalog).render(format)?;
    writer
        .write_all(rendered.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| "history.output-error")
}

pub(super) fn save(args: &ScanArgs, writer: &mut dyn Write) -> Result<(), String> {
    let target = match args.profile_input.as_deref().zip(args.target.as_deref()) {
        Some((input, target)) => {
            let crate::profiles::HistoryPin {
                target_id,
                profile_id,
                revision_id,
            } = crate::profiles::history_pin(input, target)
                .map_err(|_| "history.invalid-profile-pin")?;
            Target::Declared {
                target_id,
                profile_id,
                revision_id,
            }
        }
        None => Target::LocalUnassigned {},
    };
    // Serialize collection as well as publication. The sequence records
    // observation order even if the wall clock moves backwards.
    let store = store::Writer::open()?;
    let env = ScanEnv::from_host().with_roots(&args.root)?;
    let scan = acquire(args, env, &registry())?;
    let report = Report::new(&scan.projection, &scan.reasons);
    let capture = store.publish(&scan.projection, &report, target)?;
    let saved = Saved {
        id: &capture.id,
        reference: format!("id:{}", capture.id),
        sequence: capture.sequence,
    };
    let output = match args.format {
        ScanFormat::Text => format!(
            "Saved {} (sequence {})\n{}",
            saved.reference,
            saved.sequence,
            report.text()
        ),
        ScanFormat::Json => {
            serde_json::to_string(&Response {
                schema_revision: VERSION,
                saved,
                report,
            })
            .map_err(|_| "scan.output-error")?
                + "\n"
        }
    };
    writer
        .write_all(output.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| format!("history.saved-output-error id:{}", capture.id))
}
