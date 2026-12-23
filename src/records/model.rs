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

// The discriminants on the key enums below fix their order for canonical v1.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Component {
    Editor = 0,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Target {
    Laptop = 0,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Scope {
    System = 0,
    User = 1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Provider {
    Brew = 0,
    Flatpak = 1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Slot {
    Primary = 0,
    Secondary = 1,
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
    pub(super) settings: Vec<OpaqueSetting>,
}

#[derive(Clone)]
pub(super) enum OpaqueSetting {
    Sensitive { _value: String },
    Unknown { _name: String, _value: String },
    Unscreenable { _value: Vec<u8> },
}

#[derive(Clone)]
pub(super) enum IdentityEvidence {
    Approved(InstallationKey),
    Unresolved {
        scope: CoverageKey,
        _label: Option<String>,
    },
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
    pub(super) raw_diagnostic: Option<String>,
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
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DiagnosticCode {
    CollectorNotice,
    UnknownRevision(InstallationKey),
    UnresolvedIdentity(CoverageKey),
    Omitted(OmissionReason),
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum OmissionReason {
    UnknownField,
    UnscreenableValue,
    UnresolvedIdentity,
    UntrustedDiagnostic,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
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
    DuplicateArtifact,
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
    unknown_revisions: BTreeSet<InstallationKey>,
}

impl ProjectedCapture {
    fn confirms_absence(&self, key: InstallationKey) -> bool {
        self.envelope.coverage.get(&key.into()) == Some(&CoverageStatus::Complete)
            && !self.unknown_revisions.contains(&key)
    }
}

#[derive(Serialize)]
struct CanonicalPayload<'a> {
    representation_version: u16,
    normalization_version: u16,
    records: Vec<&'a CheckedRecord>,
}

fn project_capture(input: &RawCapture) -> Result<ProjectedCapture, RecordError> {
    let mut records = Vec::with_capacity(input.installations.len());
    let mut approved_keys = BTreeSet::new();
    let mut unknown_revisions = BTreeSet::new();
    let mut references = Vec::new();
    let mut diagnostics = input.diagnostics.clone();
    let mut coverage = input.coverage.clone();

    for installation in &input.installations {
        let key = match &installation.identity {
            IdentityEvidence::Approved(key) => {
                coverage
                    .entry((*key).into())
                    .or_insert(CoverageStatus::Unavailable);
                Some(*key)
            }
            IdentityEvidence::Unresolved { scope, .. } => {
                let status = coverage
                    .entry(*scope)
                    .or_insert(CoverageStatus::Unavailable);
                if *status == CoverageStatus::Complete {
                    *status = CoverageStatus::Partial;
                }
                diagnostics.push(DiagnosticCode::UnresolvedIdentity(*scope));
                None
            }
        };
        for setting in &installation.settings {
            let omission = match (key, setting) {
                (Some(key), OpaqueSetting::Sensitive { .. }) => {
                    references.push(SafeReference::CredentialSetting(key));
                    continue;
                }
                (None, OpaqueSetting::Sensitive { .. }) => OmissionReason::UnresolvedIdentity,
                (_, OpaqueSetting::Unknown { .. }) => OmissionReason::UnknownField,
                (_, OpaqueSetting::Unscreenable { .. }) => OmissionReason::UnscreenableValue,
            };
            diagnostics.push(DiagnosticCode::Omitted(omission));
        }
        let Some(key) = key else {
            continue;
        };
        if !approved_keys.insert(key) {
            return Err(RecordError::DuplicateInstallation);
        }
        let revision = match installation.revision {
            RevisionEvidence::Observed(revision) => Some(revision),
            RevisionEvidence::KnownAbsent => None,
            RevisionEvidence::Unknown => {
                unknown_revisions.insert(key);
                diagnostics.push(DiagnosticCode::UnknownRevision(key));
                continue;
            }
        };
        records.push(CheckedRecord {
            key,
            revision,
            steps: installation.steps.clone(),
        });
    }
    if input.raw_diagnostic.is_some() {
        diagnostics.push(DiagnosticCode::Omitted(OmissionReason::UntrustedDiagnostic));
    }
    references.sort_unstable();
    references.dedup();

    Ok(ProjectedCapture {
        contract: input.contract,
        records,
        envelope: ObservationEnvelope {
            captured_at: input.captured_at,
            usage: input.usage,
            diagnostics,
            coverage,
            references,
        },
        unknown_revisions,
    })
}

fn canonicalize(input: &ProjectedCapture) -> Result<CanonicalCapture, RecordError> {
    let mut records: Vec<_> = input.records.iter().collect();
    records.sort_unstable_by_key(|record| record.key);
    let payload = CanonicalPayload {
        representation_version: input.contract.representation_version,
        normalization_version: input.contract.normalization_version,
        records,
    };
    let bytes = serde_json::to_vec(&payload).map_err(|_| RecordError::EncodeFailed)?;
    Ok(CanonicalCapture {
        digest: Sha256::digest(&bytes).into(),
        bytes,
    })
}

fn summarize_changes(before: &ProjectedCapture, after: &ProjectedCapture) -> ChangeSummary {
    let old_records: BTreeMap<_, _> = before.records.iter().map(|row| (row.key, row)).collect();
    let new_records: BTreeMap<_, _> = after.records.iter().map(|row| (row.key, row)).collect();
    let keys: BTreeSet<_> = old_records
        .keys()
        .chain(new_records.keys())
        .chain(&before.unknown_revisions)
        .chain(&after.unknown_revisions)
        .copied()
        .collect();
    let mut changes = ChangeSummary::default();
    for key in keys {
        match (old_records.get(&key), new_records.get(&key)) {
            (Some(old), Some(new)) => changes.modified += usize::from(old != new),
            (None, Some(_)) if before.confirms_absence(key) => changes.added += 1,
            (Some(_), None) if after.confirms_absence(key) => changes.removed += 1,
            _ => changes.uncertain += 1,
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
    let before = project_capture(before)?;
    let after = project_capture(after)?;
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
    EditorNotes,
}

impl ArtifactId {
    fn screening_path(self) -> &'static Path {
        match self {
            Self::EditorConfig => Path::new("fixtures/editor.conf"),
            Self::EditorNotes => Path::new("fixtures/editor-notes.conf"),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ArtifactKind {
    FixtureText,
    Opaque,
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
    MetadataOnly,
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

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(super) struct RetentionDecision {
    pub(super) id: ArtifactId,
    pub(super) disposition: RetentionDisposition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RetentionDisposition {
    Retained,
    Omitted(RetentionOmission),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum RetentionOmission {
    NotSelected,
    MissingPolicy,
    PolicyExcludesContent,
    Ineligible,
    Unscreenable,
    ScreeningRejected,
}

pub(super) struct RetentionOutcome {
    pub(super) artifacts: Vec<RetainedArtifact>,
    pub(super) decisions: Vec<RetentionDecision>,
}

pub(super) fn retain_artifacts(
    candidates: &[ArtifactCandidate],
    request: &RetentionRequest,
    screen: &impl Fn(&[u8], &Path) -> bool,
) -> Result<RetentionOutcome, RecordError> {
    let mut approved_ids = BTreeSet::new();
    if candidates
        .iter()
        .any(|candidate| !approved_ids.insert(candidate.id))
    {
        return Err(RecordError::DuplicateArtifact);
    }

    let mut artifacts = Vec::new();
    let mut decisions = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        let disposition = if let Some(reason) = retention_omission(candidate, request, screen) {
            RetentionDisposition::Omitted(reason)
        } else {
            artifacts.push(RetainedArtifact {
                id: candidate.id,
                digest: Sha256::digest(&candidate.bytes).into(),
                bytes: candidate.bytes.clone(),
            });
            RetentionDisposition::Retained
        };
        decisions.push(RetentionDecision {
            id: candidate.id,
            disposition,
        });
    }
    decisions.sort_unstable_by_key(|decision| decision.id);
    Ok(RetentionOutcome {
        artifacts,
        decisions,
    })
}

const MAX_FIXTURE_TEXT_BYTES: usize = 4096;

fn retention_omission(
    candidate: &ArtifactCandidate,
    request: &RetentionRequest,
    screen: &impl Fn(&[u8], &Path) -> bool,
) -> Option<RetentionOmission> {
    if !request.selected.contains(&candidate.id) {
        return Some(RetentionOmission::NotSelected);
    }
    match request.policy {
        None => return Some(RetentionOmission::MissingPolicy),
        Some(RetentionPolicy::MetadataOnly) => {
            return Some(RetentionOmission::PolicyExcludesContent);
        }
        Some(RetentionPolicy::FixtureText) => {}
    }
    if candidate.kind != ArtifactKind::FixtureText {
        return Some(RetentionOmission::Ineligible);
    }
    if candidate.bytes.len() > MAX_FIXTURE_TEXT_BYTES
        || candidate.bytes.contains(&0)
        || std::str::from_utf8(&candidate.bytes).is_err()
    {
        return Some(RetentionOmission::Unscreenable);
    }
    (!screen(&candidate.bytes, candidate.id.screening_path()))
        .then_some(RetentionOmission::ScreeningRejected)
}
