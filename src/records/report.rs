use super::model::{
    ArtifactId, CaptureComparison, ChangeSummary, Component, CoverageKey, CoverageStatus,
    DiagnosticCode, InstallationKey, ObservationEnvelope, OmissionReason, Provider, RecordError,
    RetentionDecision, RetentionDisposition, RetentionOmission, SafeReference, Scope, Slot, Target,
};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fmt::Write as _;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ExportField {
    Coverage,
    Changes,
    References,
    Diagnostics,
    ArtifactMetadata,
}

#[derive(Default)]
pub(super) struct ExportRequest {
    pub(super) intent: bool,
    pub(super) selected: BTreeSet<ExportField>,
    pub(super) redacted: BTreeSet<ExportField>,
}

#[derive(Debug)]
pub(super) enum ExportDenied {
    MissingIntent,
    EmptySelection,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(super) struct CoverageRow {
    key: CoverageKey,
    pub(super) status: CoverageStatus,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(super) struct ObservationPair<T> {
    pub(super) before: Vec<T>,
    pub(super) after: Vec<T>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(super) struct ExportedChanges {
    #[serde(flatten)]
    pub(super) keyed: ChangeSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    unresolved_observations: Option<UnresolvedObservations>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
struct UnresolvedObservations {
    before: bool,
    after: bool,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(super) struct ExportPreview {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) coverage: Option<ObservationPair<CoverageRow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) changes: Option<ExportedChanges>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) references: Option<ObservationPair<SafeReference>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) diagnostics: Option<ObservationPair<DiagnosticCode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) artifact_metadata: Option<Vec<RetentionDecision>>,
}

pub(super) fn select_export(
    comparison: &CaptureComparison,
    retention: &[RetentionDecision],
    request: &ExportRequest,
) -> Result<ExportPreview, ExportDenied> {
    if !request.intent {
        return Err(ExportDenied::MissingIntent);
    }
    if request.selected.is_empty() {
        return Err(ExportDenied::EmptySelection);
    }
    let allowed = |field| request.selected.contains(&field) && !request.redacted.contains(&field);
    let before = &comparison.before_evidence;
    let after = &comparison.after_evidence;
    Ok(ExportPreview {
        coverage: allowed(ExportField::Coverage).then(|| coverage_rows(before, after)),
        changes: allowed(ExportField::Changes).then(|| {
            let has_unresolved = |envelope: &ObservationEnvelope| {
                envelope
                    .diagnostics
                    .iter()
                    .any(|code| matches!(code, DiagnosticCode::UnresolvedIdentity(_)))
            };
            let observations = UnresolvedObservations {
                before: has_unresolved(before),
                after: has_unresolved(after),
            };
            ExportedChanges {
                keyed: comparison.changes,
                unresolved_observations: (observations.before || observations.after)
                    .then_some(observations),
            }
        }),
        references: allowed(ExportField::References).then(|| ObservationPair {
            before: before.references.clone(),
            after: after.references.clone(),
        }),
        diagnostics: allowed(ExportField::Diagnostics).then(|| ObservationPair {
            before: diagnostic_rows(before),
            after: diagnostic_rows(after),
        }),
        artifact_metadata: allowed(ExportField::ArtifactMetadata).then(|| retention.to_vec()),
    })
}

fn coverage_rows(
    before: &ObservationEnvelope,
    after: &ObservationEnvelope,
) -> ObservationPair<CoverageRow> {
    let keys: BTreeSet<_> = before
        .coverage
        .keys()
        .chain(after.coverage.keys())
        .copied()
        .collect();
    let rows = |envelope: &ObservationEnvelope| {
        keys.iter()
            .map(|&key| CoverageRow {
                key,
                status: envelope
                    .coverage
                    .get(&key)
                    .copied()
                    .unwrap_or(CoverageStatus::Unavailable),
            })
            .collect()
    };
    ObservationPair {
        before: rows(before),
        after: rows(after),
    }
}

fn diagnostic_rows(envelope: &ObservationEnvelope) -> Vec<DiagnosticCode> {
    let mut rows = envelope.diagnostics.clone();
    rows.sort_unstable();
    rows
}

pub(super) fn render_json(preview: &ExportPreview) -> Result<String, RecordError> {
    serde_json::to_string(preview).map_err(|_| RecordError::EncodeFailed)
}

pub(super) fn render_text(preview: &ExportPreview) -> String {
    let mut output = String::new();
    if let Some(coverage) = &preview.coverage {
        for (label, rows) in [("Before", &coverage.before), ("After", &coverage.after)] {
            if rows.is_empty() {
                writeln!(output, "{label}: coverage unavailable")
                    .expect("writing to String is infallible");
            }
            for row in rows {
                let status = match row.status {
                    CoverageStatus::Complete => "complete",
                    CoverageStatus::Excluded => "excluded",
                    CoverageStatus::Failed => "failed",
                    CoverageStatus::Partial => "partial",
                    CoverageStatus::Unsupported => "unsupported",
                    CoverageStatus::Unavailable => "unavailable",
                };
                writeln!(output, "{label}: {} {status}", coverage_label(row.key))
                    .expect("writing to String is infallible");
            }
        }
    }
    if let Some(changes) = &preview.changes {
        let keyed = changes.keyed;
        writeln!(
            output,
            "Added: {}, modified: {}, removed: {}, uncertain: {}",
            keyed.added, keyed.modified, keyed.removed, keyed.uncertain
        )
        .expect("writing to String is infallible");
        if let Some(observations) = &changes.unresolved_observations {
            let present = |observed| if observed { "yes" } else { "no" };
            writeln!(
                output,
                "Unresolved observations: before {}, after {}",
                present(observations.before),
                present(observations.after),
            )
            .expect("writing to String is infallible");
        }
    }
    if let Some(references) = &preview.references {
        render_observations(&mut output, "reference", references, |reference| {
            let SafeReference::CredentialSetting(key) = reference;
            format!("credential setting {}", installation_label(*key))
        });
    }
    if let Some(diagnostics) = &preview.diagnostics {
        render_observations(&mut output, "diagnostic", diagnostics, diagnostic_label);
    }
    if let Some(decisions) = &preview.artifact_metadata {
        for decision in decisions {
            let id = match decision.id {
                ArtifactId::EditorConfig => "editor_config",
                ArtifactId::EditorNotes => "editor_notes",
            };
            match decision.disposition {
                RetentionDisposition::Retained => writeln!(output, "Artifact {id}: retained"),
                RetentionDisposition::Omitted(reason) => {
                    writeln!(output, "Artifact {id}: omitted {}", retention_label(reason))
                }
            }
            .expect("writing to String is infallible");
        }
    }
    output
}

fn render_observations<T>(
    output: &mut String,
    name: &str,
    observations: &ObservationPair<T>,
    label: impl Fn(&T) -> String,
) {
    for (side, rows) in [
        ("Before", &observations.before),
        ("After", &observations.after),
    ] {
        for row in rows {
            writeln!(output, "{side} {name}: {}", label(row))
                .expect("writing to String is infallible");
        }
    }
}

fn coverage_label(key: CoverageKey) -> String {
    let target = match key.target {
        Target::Laptop => "laptop",
    };
    let scope = match key.scope {
        Scope::System => "system",
        Scope::User => "user",
    };
    let provider = match key.provider {
        Provider::Brew => "brew",
        Provider::Flatpak => "flatpak",
    };
    format!("{target} {scope} {provider}")
}

fn installation_label(key: InstallationKey) -> String {
    let component = match key.component {
        Component::Editor => "editor",
    };
    let slot = match key.slot {
        Slot::Primary => "primary",
        Slot::Secondary => "secondary",
    };
    format!("{component} {} {slot}", coverage_label(key.into()))
}

fn diagnostic_label(diagnostic: &DiagnosticCode) -> String {
    match *diagnostic {
        DiagnosticCode::CollectorNotice => "collector notice".into(),
        DiagnosticCode::UnknownRevision(key) => {
            format!("unknown revision {}", installation_label(key))
        }
        DiagnosticCode::UnresolvedIdentity(key) => {
            format!("unresolved identity {}", coverage_label(key))
        }
        DiagnosticCode::Omitted(reason) => {
            let reason = match reason {
                OmissionReason::UnknownField => "unknown_field",
                OmissionReason::UnscreenableValue => "unscreenable_value",
                OmissionReason::UnresolvedIdentity => "unresolved_identity",
                OmissionReason::UntrustedDiagnostic => "untrusted_diagnostic",
            };
            format!("omitted {reason}")
        }
    }
}

fn retention_label(reason: RetentionOmission) -> &'static str {
    match reason {
        RetentionOmission::NotSelected => "not_selected",
        RetentionOmission::MissingPolicy => "missing_policy",
        RetentionOmission::PolicyExcludesContent => "policy_excludes_content",
        RetentionOmission::Ineligible => "ineligible",
        RetentionOmission::Unscreenable => "unscreenable",
        RetentionOmission::ScreeningRejected => "screening_rejected",
    }
}
