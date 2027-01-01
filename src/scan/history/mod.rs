//! Local, opt-in observation history. No collector output crosses this boundary
//! until projection has screened it.
mod codec;
pub(crate) mod compare;
mod report;
mod store;
#[cfg(test)]
mod tests;

pub(crate) use compare::RetainedReport;

use super::coverage::scope::ScopeEvidence;
use super::report::{Report, Summary};
use super::{
    Collector, CollectorScope, CoverageStatus, LiveScope, ScanArgs, ScanEnv, ScanFormat,
    ScanProjection, acquire, registry,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;

const VERSION: u16 = 1;
const INVALID: &str = "history.invalid";
const LIMIT: &str = "history.limit";
const INCOMPATIBLE: &str = "history.incompatible";

fn decode_document<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<T, &'static str> {
    #[derive(Deserialize)]
    struct Header {
        version: u16,
    }

    // The common path parses once. A future schema may contain fields that
    // the current format rejects before it can check the version.
    serde_json::from_slice(bytes).map_err(|_| match serde_json::from_slice::<Header>(bytes) {
        Ok(header) if header.version != VERSION => INCOMPATIBLE,
        _ => INVALID,
    })
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Target {
    LocalUnassigned {},
    Declared {
        target_id: String,
        profile_id: String,
        revision_id: String,
    },
}

impl Target {
    fn stable_id(&self) -> Option<&str> {
        match self {
            Self::LocalUnassigned {} => None,
            Self::Declared { target_id, .. } => Some(target_id),
        }
    }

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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    complete_scopes: Vec<ProvenScope>,
}

type ScopeProofs = BTreeMap<CollectorScope, ScopeEvidence>;

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ProvenScope {
    at: CollectorScope,
    evidence: ScopeEvidence,
}

fn valid_scope_proof(at: CollectorScope, evidence: &ScopeEvidence) -> bool {
    use super::coverage::scope::ProviderKind;

    evidence.valid()
        && match (at.collector, at.scope) {
            (Collector::Config | Collector::Directories, LiveScope::User) => evidence.is_home(),
            (Collector::Projects, LiveScope::Project) => {
                evidence.project_labels_are_valid(super::projects::valid_root_label)
            }
            (Collector::Homebrew, LiveScope::System) => {
                evidence.is_provider(ProviderKind::Homebrew)
            }
            (Collector::Rustup, LiveScope::User) => evidence.is_provider(ProviderKind::Rustup),
            (Collector::Mise, LiveScope::User) => evidence.is_provider(ProviderKind::Mise),
            (Collector::Flatpak, LiveScope::User | LiveScope::System) => {
                evidence.is_provider(ProviderKind::Flatpak)
            }
            (Collector::RpmOstree, LiveScope::System) => {
                evidence.is_provider(ProviderKind::RpmOstree)
            }
            (Collector::Python, LiveScope::System) => evidence.is_provider(ProviderKind::Python),
            (Collector::Node, LiveScope::System) => evidence.is_provider(ProviderKind::Node),
            (Collector::UserServices, LiveScope::User) => {
                evidence.is_provider(ProviderKind::UserServices)
            }
            _ => false,
        }
}

fn complete_scopes(scan: &ScanProjection, evidence: &ScopeProofs) -> Vec<ProvenScope> {
    evidence
        .iter()
        .filter(|(at, _)| {
            scan.coverage
                .get(at)
                .is_some_and(|row| row.status == CoverageStatus::Complete)
        })
        .map(|(&at, proof)| ProvenScope {
            at,
            evidence: proof.clone(),
        })
        .collect()
}

fn valid_id(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

fn snapshot_id(reference: &str) -> Result<&str, &'static str> {
    reference
        .strip_prefix("id:")
        .filter(|id| valid_id(id))
        .ok_or("history.invalid-selector")
}

fn valid_baseline(name: &str) -> bool {
    name.len() <= 64
        && name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
        && crate::sanitizer::Sanitizer::new()
            .scan_bytes(name.as_bytes(), std::path::Path::new("history/baseline"))
            .is_none()
}

enum Selector<'a> {
    Id(&'a str),
    Baseline(&'a str),
}

impl<'a> Selector<'a> {
    fn parse(reference: &'a str) -> Result<Self, &'static str> {
        match reference.split_once(':') {
            Some(("id", id)) if valid_id(id) => Ok(Self::Id(id)),
            Some(("baseline", name)) if valid_baseline(name) => Ok(Self::Baseline(name)),
            _ => Err("history.invalid-selector"),
        }
    }

    fn resolve(self, catalog: &'a store::Catalog) -> Result<&'a str, &'static str> {
        match self {
            Self::Id(id) => Ok(id),
            Self::Baseline(name) => {
                let position = catalog
                    .baselines
                    .binary_search_by(|entry| entry.name.as_str().cmp(name))
                    .map_err(|_| "history.unknown-baseline")?;
                Ok(catalog.baselines[position].id.as_str())
            }
        }
    }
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
            || (s.items > 0 && s.complete == 0 && s.partial == 0)
            || (s.withheld > 0 && s.partial == 0)
            || self.complete_scopes.len() > s.complete
            || self
                .complete_scopes
                .windows(2)
                .any(|pair| pair[0].at >= pair[1].at)
            || self
                .complete_scopes
                .iter()
                .any(|scope| !valid_scope_proof(scope.at, &scope.evidence))
        {
            return Err(INVALID);
        }
        self.target.validate()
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
    let reader = store::Reader::open()?;
    let rendered = report::Listing::new(&reader.catalog)?.render(format)?;
    writer
        .write_all(rendered.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| "history.output-error")
}

pub(super) fn compare(
    before: &str,
    after: &str,
    format: ScanFormat,
    output: &mut dyn Write,
) -> Result<(), &'static str> {
    let (before, after, _) = read_pair(before, Some(after))?;
    let rendered = compare::between(&before, after.as_ref().unwrap_or(&before))?.render(format)?;
    output
        .write_all(rendered.as_bytes())
        .and_then(|()| output.flush())
        .map_err(|_| "history.output-error")
}

/// Opaque membership proof for identifiers from one checked catalog generation.
pub(crate) struct CaptureIds(std::collections::BTreeSet<String>);

impl CaptureIds {
    pub(crate) fn load() -> Result<Self, &'static str> {
        Ok(Self::from_reader(store::Reader::open()?))
    }

    fn from_reader(reader: store::Reader) -> Self {
        Self(
            reader
                .catalog
                .captures
                .into_iter()
                .map(|capture| capture.id)
                .collect(),
        )
    }

    pub(crate) fn contains(&self, id: &str) -> bool {
        self.0.contains(id)
    }
}

pub(crate) fn read_observations(
    before: &str,
    after: Option<&str>,
) -> Result<(RetainedReport, CaptureIds), &'static str> {
    let (first, second, reader) = read_pair(before, after)?;
    let second = after.map(|_| second.as_ref().unwrap_or(&first));
    Ok((
        compare::retained(&first, second)?,
        CaptureIds::from_reader(reader),
    ))
}

fn read_pair(
    before: &str,
    after: Option<&str>,
) -> Result<
    (
        codec::StoredSnapshot,
        Option<codec::StoredSnapshot>,
        store::Reader,
    ),
    &'static str,
> {
    let before_selector = Selector::parse(before)?;
    let after_selector = after.map(Selector::parse).transpose()?;
    let reader = store::Reader::open()?;
    let before_id = before_selector.resolve(&reader.catalog)?;
    let after_id = after_selector
        .map(|selector| selector.resolve(&reader.catalog))
        .transpose()?;
    let before = reader.read_capture(before_id)?;
    let after = after_id
        .filter(|id| *id != before_id)
        .map(|id| reader.read_capture(id))
        .transpose()?;
    Ok((before, after, reader))
}

pub(super) fn name_baseline(
    name: &str,
    reference: &str,
    output: &mut dyn Write,
) -> Result<(), String> {
    if !valid_baseline(name) {
        return Err("history.invalid-baseline".into());
    }
    let id = snapshot_id(reference)?;
    store::Writer::open_existing()?.name_baseline(name, id)?;
    writeln!(output, "Named baseline:{name} id:{id}")
        .and_then(|()| output.flush())
        .map_err(|_| format!("history.saved-output-error id:{id}"))
}

pub(super) fn save(args: &ScanArgs, writer: &mut dyn Write) -> Result<(), String> {
    let baseline = args.baseline.as_deref();
    if baseline.is_some_and(|name| !valid_baseline(name)) {
        return Err("history.invalid-baseline".into());
    }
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
    let env = ScanEnv::from_host().with_roots(&args.root)?;
    let store = store::Writer::open()?;
    if let Some(name) = baseline {
        store.check_baseline_available(name)?;
    }
    let scan = acquire(args, env, &registry())?;
    let report = Report::new(&scan.projection, &scan.reasons);
    let capture = store.publish(&scan.projection, &report, &scan.evidence, target, baseline)?;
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
