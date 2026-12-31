use serde::Serialize;
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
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

/// The vocabulary of one record family. Fixture and live captures share the projection,
/// comparison and encoding below and differ only in these types.
pub(super) trait Schema: Clone + std::fmt::Debug + Ord {
    const CONTRACT: Contract;
    type Key: Clone + std::fmt::Debug + Ord + Serialize;
    type Coverage: Clone + std::fmt::Debug + Ord + Serialize + From<Self::Key>;
    type Revision: Clone + std::fmt::Debug + Eq + Serialize;
    type Step: Clone + std::fmt::Debug + Eq + Serialize;
}

/// The closed version 1 vocabulary.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Fixture {}

impl Schema for Fixture {
    const CONTRACT: Contract = CURRENT_CONTRACT;
    type Key = InstallationKey;
    type Coverage = CoverageKey;
    type Revision = Revision;
    type Step = Step;
}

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
pub(super) struct RawInstallation<S: Schema = Fixture> {
    pub(super) identity: IdentityEvidence<S>,
    pub(super) revision: RevisionEvidence<S>,
    pub(super) steps: Vec<S::Step>,
    pub(super) settings: Vec<OpaqueSetting>,
}

#[derive(Clone)]
pub(super) enum OpaqueSetting {
    Sensitive { _value: String },
    Unknown { _name: String, _value: String },
    Unscreenable { _value: Vec<u8> },
}

#[derive(Clone)]
pub(super) enum IdentityEvidence<S: Schema = Fixture> {
    Approved(S::Key),
    Unresolved {
        scope: S::Coverage,
        _label: Option<String>,
    },
}

#[derive(Clone, Copy)]
pub(super) enum RevisionEvidence<S: Schema = Fixture> {
    Observed(S::Revision),
    KnownAbsent,
    Unknown,
}

#[derive(Clone)]
pub(super) struct RawCapture<S: Schema = Fixture> {
    pub(super) contract: Contract,
    pub(super) installations: Vec<RawInstallation<S>>,
    pub(super) artifacts: Vec<ArtifactCandidate>,
    pub(super) captured_at: u64,
    pub(super) usage: Option<u64>,
    pub(super) diagnostics: Vec<DiagnosticCode<S>>,
    pub(super) raw_diagnostic: Option<String>,
    pub(super) coverage: BTreeMap<S::Coverage, CoverageStatus>,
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

#[derive(Clone, Copy, Debug, serde::Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CoverageStatus {
    Complete,
    Excluded,
    Failed,
    Partial,
    Unsupported,
    Unavailable,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case", bound = "")]
pub(super) enum DiagnosticCode<S: Schema = Fixture> {
    CollectorNotice,
    UnknownRevision(S::Key),
    UnresolvedIdentity(S::Coverage),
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
#[serde(rename_all = "snake_case", bound = "")]
pub(super) enum SafeReference<S: Schema = Fixture> {
    CredentialSetting(S::Key),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ObservationEnvelope<S: Schema = Fixture> {
    pub(super) captured_at: u64,
    pub(super) usage: Option<u64>,
    pub(super) diagnostics: Vec<DiagnosticCode<S>>,
    pub(super) coverage: BTreeMap<S::Coverage, CoverageStatus>,
    pub(super) references: Vec<SafeReference<S>>,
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

pub(super) struct CaptureComparison<S: Schema = Fixture> {
    pub(super) before: CanonicalCapture,
    pub(super) after: CanonicalCapture,
    pub(super) before_evidence: ObservationEnvelope<S>,
    pub(super) after_evidence: ObservationEnvelope<S>,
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
    pub(super) fn incompatible_axes(self, supported: Self) -> ContractAxes {
        ContractAxes {
            representation: self.representation_version != supported.representation_version,
            normalization: self.normalization_version != supported.normalization_version,
        }
    }
}

/// A record that passed the projection. Only `project_capture` builds one.
#[derive(Eq, PartialEq, Serialize)]
#[serde(bound = "")]
pub(super) struct CheckedRecord<S: Schema = Fixture> {
    key: S::Key,
    revision: Option<S::Revision>,
    steps: Vec<S::Step>,
}

impl<S: Schema> CheckedRecord<S> {
    pub(super) fn key(&self) -> &S::Key {
        &self.key
    }

    pub(super) fn revision(&self) -> Option<&S::Revision> {
        self.revision.as_ref()
    }
}

struct ProjectedCapture<S: Schema = Fixture> {
    contract: Contract,
    records: Vec<CheckedRecord<S>>,
    envelope: ObservationEnvelope<S>,
    unknown_revisions: BTreeSet<S::Key>,
}

impl<S: Schema> ProjectedCapture<S> {
    fn confirms_absence(&self, key: &S::Key) -> bool {
        confirms_absence(
            self.envelope.coverage.get(&key.clone().into()).copied(),
            self.unknown_revisions.contains(key),
        )
    }
}

pub(crate) fn confirms_absence(status: Option<CoverageStatus>, unresolved: bool) -> bool {
    status == Some(CoverageStatus::Complete) && !unresolved
}

pub(crate) struct RecordPair<'a, K, V> {
    pub(crate) key: &'a K,
    pub(crate) before: Option<V>,
    pub(crate) after: Option<V>,
}

/// Pairs records from two unique, key-ordered streams in key order.
pub(crate) fn align_records<'a, K: Ord + 'a, V>(
    before: impl Iterator<Item = (&'a K, V)>,
    after: impl Iterator<Item = (&'a K, V)>,
) -> impl Iterator<Item = RecordPair<'a, K, V>> {
    let mut before = before.peekable();
    let mut after = after.peekable();
    std::iter::from_fn(move || {
        let order = match (before.peek(), after.peek()) {
            (Some((a, _)), Some((b, _))) => a.cmp(b),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => return None,
        };
        Some(match order {
            Ordering::Less => {
                let (key, value) = before.next().expect("before was peeked");
                RecordPair {
                    key,
                    before: Some(value),
                    after: None,
                }
            }
            Ordering::Equal => {
                let (key, old) = before.next().expect("before was peeked");
                let (_, new) = after.next().expect("after was peeked");
                RecordPair {
                    key,
                    before: Some(old),
                    after: Some(new),
                }
            }
            Ordering::Greater => {
                let (key, value) = after.next().expect("after was peeked");
                RecordPair {
                    key,
                    before: None,
                    after: Some(value),
                }
            }
        })
    })
}

#[derive(Serialize)]
#[serde(bound = "")]
struct CanonicalPayload<'a, S: Schema = Fixture> {
    representation_version: u16,
    normalization_version: u16,
    records: Vec<&'a CheckedRecord<S>>,
}

fn project_capture<S: Schema>(input: &RawCapture<S>) -> Result<ProjectedCapture<S>, RecordError> {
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
                    .entry(key.clone().into())
                    .or_insert(CoverageStatus::Unavailable);
                Some(key)
            }
            IdentityEvidence::Unresolved { scope, .. } => {
                let status = coverage
                    .entry(scope.clone())
                    .or_insert(CoverageStatus::Unavailable);
                if *status == CoverageStatus::Complete {
                    *status = CoverageStatus::Partial;
                }
                diagnostics.push(DiagnosticCode::UnresolvedIdentity(scope.clone()));
                None
            }
        };
        for setting in &installation.settings {
            let omission = match (key, setting) {
                (Some(key), OpaqueSetting::Sensitive { .. }) => {
                    references.push(SafeReference::CredentialSetting(key.clone()));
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
        if !approved_keys.insert(key.clone()) {
            return Err(RecordError::DuplicateInstallation);
        }
        let revision = match &installation.revision {
            RevisionEvidence::Observed(revision) => Some(revision.clone()),
            RevisionEvidence::KnownAbsent => None,
            RevisionEvidence::Unknown => {
                unknown_revisions.insert(key.clone());
                diagnostics.push(DiagnosticCode::UnknownRevision(key.clone()));
                continue;
            }
        };
        records.push(CheckedRecord {
            key: key.clone(),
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

fn canonicalize<S: Schema>(input: &ProjectedCapture<S>) -> Result<CanonicalCapture, RecordError> {
    let mut records: Vec<_> = input.records.iter().collect();
    records.sort_unstable_by(|left, right| left.key.cmp(&right.key));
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

fn summarize_changes<S: Schema>(
    before: &ProjectedCapture<S>,
    after: &ProjectedCapture<S>,
) -> ChangeSummary {
    fn ordered<S: Schema>(
        capture: &ProjectedCapture<S>,
    ) -> BTreeMap<&S::Key, Option<&CheckedRecord<S>>> {
        capture
            .records
            .iter()
            .map(|row| (&row.key, Some(row)))
            .chain(capture.unknown_revisions.iter().map(|key| (key, None)))
            .collect()
    }
    let mut changes = ChangeSummary::default();
    for RecordPair {
        key,
        before: old,
        after: new,
    } in align_records(ordered(before).into_iter(), ordered(after).into_iter())
    {
        match (old.flatten(), new.flatten()) {
            (Some(old), Some(new)) => changes.modified += usize::from(old != new),
            (None, Some(_)) if before.confirms_absence(key) => changes.added += 1,
            (Some(_), None) if after.confirms_absence(key) => changes.removed += 1,
            _ => changes.uncertain += 1,
        }
    }
    changes
}

/// One accepted capture: its canonical form, its evidence and its records sorted by key.
pub(super) struct ObservedCapture<S: Schema = Fixture> {
    pub(super) canonical: CanonicalCapture,
    pub(super) envelope: ObservationEnvelope<S>,
    pub(super) records: Vec<CheckedRecord<S>>,
}

/// Projects and canonicalizes a single capture. A contract mismatch reports the
/// capture's contract on both sides, because there is no second capture.
pub(super) fn observe_capture<S: Schema>(
    input: &RawCapture<S>,
) -> Result<ObservedCapture<S>, RecordError> {
    let axes = input.contract.incompatible_axes(S::CONTRACT);
    if axes != ContractAxes::default() {
        return Err(RecordError::IncompatibleContract {
            before: input.contract,
            after: input.contract,
            before_axes: axes,
            after_axes: axes,
        });
    }
    let mut projected = project_capture(input)?;
    let canonical = canonicalize(&projected)?;
    projected
        .records
        .sort_unstable_by(|left, right| left.key.cmp(&right.key));
    Ok(ObservedCapture {
        canonical,
        envelope: projected.envelope,
        records: projected.records,
    })
}

pub(super) fn compare_captures<S: Schema>(
    before: &RawCapture<S>,
    after: &RawCapture<S>,
) -> Result<CaptureComparison<S>, RecordError> {
    let before_axes = before.contract.incompatible_axes(S::CONTRACT);
    let after_axes = after.contract.incompatible_axes(S::CONTRACT);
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
