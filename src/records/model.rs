use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Contract {
    pub(super) representation_version: u16,
    pub(super) normalization_version: u16,
}

pub(super) const CURRENT_CONTRACT: Contract = Contract {
    representation_version: 1,
    normalization_version: 1,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Component {
    Editor,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Target {
    Laptop,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Scope {
    System,
    User,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Provider {
    Brew,
    Flatpak,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Slot {
    Primary,
    Secondary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Revision {
    R1,
    R2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Step {
    Configure,
    Install,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub(super) struct InstallationKey {
    pub(super) component: Component,
    pub(super) target: Target,
    pub(super) scope: Scope,
    pub(super) provider: Provider,
    pub(super) slot: Slot,
}

#[derive(Clone)]
pub(super) struct RawInstallation {
    pub(super) identity: IdentityEvidence,
    pub(super) revision: RevisionEvidence,
    pub(super) steps: Vec<Step>,
    pub(super) sensitive_setting: Option<String>,
}

#[derive(Clone, Copy)]
pub(super) enum IdentityEvidence {
    Approved(InstallationKey),
    Unresolved(CoverageKey),
}

#[derive(Clone, Copy)]
pub(super) enum RevisionEvidence {
    Observed(Revision),
    KnownAbsent,
    Unknown,
}

#[derive(Clone)]
pub(super) struct RawCapture {
    pub(super) contract: Contract,
    pub(super) installations: Vec<RawInstallation>,
    pub(super) artifacts: Vec<ArtifactCandidate>,
    pub(super) captured_at: u64,
    pub(super) usage: Option<u64>,
    pub(super) diagnostics: Vec<DiagnosticCode>,
    pub(super) coverage: BTreeMap<CoverageKey, CoverageStatus>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
pub(super) struct CoverageKey {
    pub(super) target: Target,
    pub(super) scope: Scope,
    pub(super) provider: Provider,
}

impl From<InstallationKey> for CoverageKey {
    fn from(key: InstallationKey) -> Self {
        Self {
            target: key.target,
            scope: key.scope,
            provider: key.provider,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum CoverageStatus {
    Complete,
    Excluded,
    Failed,
    Partial,
    Unsupported,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DiagnosticCode {
    CollectorNotice,
    UnknownRevision(InstallationKey),
    UnresolvedIdentity(CoverageKey),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum SafeReference {
    CredentialSetting(InstallationKey),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ObservationEnvelope {
    pub(super) captured_at: u64,
    pub(super) usage: Option<u64>,
    pub(super) diagnostics: Vec<DiagnosticCode>,
    pub(super) coverage: BTreeMap<CoverageKey, CoverageStatus>,
    pub(super) references: Vec<SafeReference>,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct CanonicalCapture {
    pub(super) bytes: Vec<u8>,
    pub(super) digest: [u8; 32],
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub(super) struct ChangeSummary {
    pub(super) added: usize,
    pub(super) modified: usize,
    pub(super) removed: usize,
    pub(super) uncertain: usize,
}

pub(super) struct CaptureComparison {
    pub(super) before: CanonicalCapture,
    pub(super) after: CanonicalCapture,
    pub(super) before_evidence: ObservationEnvelope,
    pub(super) after_evidence: ObservationEnvelope,
    pub(super) changes: ChangeSummary,
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum RecordError {
    DuplicateInstallation,
    IncompatibleContract {
        before: Contract,
        after: Contract,
        before_axes: ContractAxes,
        after_axes: ContractAxes,
    },
    EncodeFailed,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) struct ContractAxes {
    pub(super) representation: bool,
    pub(super) normalization: bool,
}

impl Contract {
    fn incompatible_axes(self) -> ContractAxes {
        ContractAxes {
            representation: self.representation_version != CURRENT_CONTRACT.representation_version,
            normalization: self.normalization_version != CURRENT_CONTRACT.normalization_version,
        }
    }
}

#[derive(Eq, PartialEq, Serialize)]
struct CheckedRecord {
    key: InstallationKey,
    revision: Option<Revision>,
    steps: Vec<Step>,
}

struct ProjectedCapture {
    contract: Contract,
    records: Vec<CheckedRecord>,
    envelope: ObservationEnvelope,
}

#[derive(Serialize)]
struct CanonicalPayload<'a> {
    representation_version: u16,
    normalization_version: u16,
    records: &'a [CheckedRecord],
}

fn project_capture(input: &RawCapture) -> ProjectedCapture {
    let records = input
        .installations
        .iter()
        .filter_map(|installation| {
            let IdentityEvidence::Approved(key) = installation.identity else {
                return None;
            };
            Some(CheckedRecord {
                key,
                revision: match installation.revision {
                    RevisionEvidence::Observed(revision) => Some(revision),
                    RevisionEvidence::KnownAbsent | RevisionEvidence::Unknown => None,
                },
                steps: installation.steps.clone(),
            })
        })
        .collect();
    let references = input
        .installations
        .iter()
        .filter_map(|installation| match installation.identity {
            IdentityEvidence::Approved(key) if installation.sensitive_setting.is_some() => {
                Some(SafeReference::CredentialSetting(key))
            }
            _ => None,
        })
        .collect();
    ProjectedCapture {
        contract: input.contract,
        records,
        envelope: ObservationEnvelope {
            captured_at: input.captured_at,
            usage: input.usage,
            diagnostics: input.diagnostics.clone(),
            coverage: input.coverage.clone(),
            references,
        },
    }
}

fn canonicalize(input: &ProjectedCapture) -> Result<CanonicalCapture, RecordError> {
    let payload = CanonicalPayload {
        representation_version: input.contract.representation_version,
        normalization_version: input.contract.normalization_version,
        records: &input.records,
    };
    let bytes = serde_json::to_vec(&payload).map_err(|_| RecordError::EncodeFailed)?;
    Ok(CanonicalCapture {
        digest: Sha256::digest(&bytes).into(),
        bytes,
    })
}

fn summarize_changes(before: &ProjectedCapture, after: &ProjectedCapture) -> ChangeSummary {
    let before: BTreeMap<_, _> = before.records.iter().map(|row| (row.key, row)).collect();
    let after: BTreeMap<_, _> = after.records.iter().map(|row| (row.key, row)).collect();
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let mut changes = ChangeSummary::default();
    for key in keys {
        match (before.get(key), after.get(key)) {
            (Some(old), Some(new)) if old != new => changes.modified += 1,
            (None, Some(_)) => changes.added += 1,
            (Some(_), None) => changes.removed += 1,
            _ => {}
        }
    }
    changes
}

pub(super) fn compare_captures(
    before: &RawCapture,
    after: &RawCapture,
) -> Result<CaptureComparison, RecordError> {
    let before_axes = before.contract.incompatible_axes();
    let after_axes = after.contract.incompatible_axes();
    if before_axes != ContractAxes::default() || after_axes != ContractAxes::default() {
        return Err(RecordError::IncompatibleContract {
            before: before.contract,
            after: after.contract,
            before_axes,
            after_axes,
        });
    }
    let before = project_capture(before);
    let after = project_capture(after);
    Ok(CaptureComparison {
        before: canonicalize(&before)?,
        after: canonicalize(&after)?,
        changes: summarize_changes(&before, &after),
        before_evidence: before.envelope,
        after_evidence: after.envelope,
    })
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ArtifactId {
    EditorConfig,
}

impl ArtifactId {
    fn screening_path(self) -> &'static Path {
        match self {
            Self::EditorConfig => Path::new("fixtures/editor.conf"),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ArtifactKind {
    FixtureText,
}

#[derive(Clone)]
pub(super) struct ArtifactCandidate {
    pub(super) id: ArtifactId,
    pub(super) kind: ArtifactKind,
    pub(super) bytes: Vec<u8>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum RetentionPolicy {
    FixtureText,
}

#[derive(Default)]
pub(super) struct RetentionRequest {
    pub(super) selected: BTreeSet<ArtifactId>,
    pub(super) policy: Option<RetentionPolicy>,
}

pub(super) struct RetainedArtifact {
    pub(super) id: ArtifactId,
    pub(super) bytes: Vec<u8>,
    pub(super) digest: [u8; 32],
}

pub(super) fn retain_artifacts(
    candidates: &[ArtifactCandidate],
    request: &RetentionRequest,
    screen: &impl Fn(&[u8], &Path) -> bool,
) -> Vec<RetainedArtifact> {
    candidates
        .iter()
        .filter(|candidate| {
            request.selected.contains(&candidate.id)
                && request.policy == Some(RetentionPolicy::FixtureText)
                && candidate.kind == ArtifactKind::FixtureText
                && screen(&candidate.bytes, candidate.id.screening_path())
        })
        .map(|candidate| RetainedArtifact {
            id: candidate.id,
            digest: Sha256::digest(&candidate.bytes).into(),
            bytes: candidate.bytes.clone(),
        })
        .collect()
}
