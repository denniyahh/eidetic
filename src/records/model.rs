use serde::Serialize;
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
    User,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Provider {
    Brew,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Slot {
    Primary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Revision {
    R1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Step {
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
    pub(super) key: InstallationKey,
    pub(super) revision: Revision,
    pub(super) steps: Vec<Step>,
    pub(super) sensitive_setting: Option<String>,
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

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum CoverageStatus {
    Complete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum DiagnosticCode {
    CollectorNotice,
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
    EncodeFailed,
}

pub(super) fn compare_captures(
    before: &RawCapture,
    after: &RawCapture,
) -> Result<CaptureComparison, RecordError> {
    fn empty_capture() -> CanonicalCapture {
        CanonicalCapture {
            bytes: Vec::new(),
            digest: [0; 32],
        }
    }
    fn envelope(input: &RawCapture) -> ObservationEnvelope {
        ObservationEnvelope {
            captured_at: input.captured_at,
            usage: input.usage,
            diagnostics: input.diagnostics.clone(),
            coverage: input.coverage.clone(),
            references: Vec::new(),
        }
    }
    Ok(CaptureComparison {
        before: empty_capture(),
        after: empty_capture(),
        before_evidence: envelope(before),
        after_evidence: envelope(after),
        changes: ChangeSummary::default(),
    })
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ArtifactId {
    EditorConfig,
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
    _candidates: &[ArtifactCandidate],
    _request: &RetentionRequest,
    _screen: &impl Fn(&[u8], &Path) -> bool,
) -> Vec<RetainedArtifact> {
    Vec::new()
}
