use super::model::{
    CaptureComparison, ChangeSummary, CoverageKey, CoverageStatus, DiagnosticCode,
    ObservationEnvelope, Provider, RecordError, RetentionDecision, SafeReference, Scope, Target,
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
pub(super) struct ExportPreview {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) coverage: Option<ObservationPair<CoverageRow>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) changes: Option<ChangeSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) references: Option<ObservationPair<SafeReference>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) diagnostics: Option<ObservationPair<DiagnosticCode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) artifact_metadata: Option<Vec<RetentionDecision>>,
}

pub(super) fn select_export(
    comparison: &CaptureComparison,
    _retention: &[RetentionDecision],
    request: &ExportRequest,
) -> Result<ExportPreview, ExportDenied> {
    if !request.intent {
        return Err(ExportDenied::MissingIntent);
    }
    if request.selected.is_empty() {
        return Err(ExportDenied::EmptySelection);
    }
    let allowed = |field| request.selected.contains(&field) && !request.redacted.contains(&field);
    Ok(ExportPreview {
        coverage: allowed(ExportField::Coverage).then(|| ObservationPair {
            before: coverage_rows(&comparison.before_evidence),
            after: coverage_rows(&comparison.after_evidence),
        }),
        changes: allowed(ExportField::Changes).then_some(comparison.changes),
        references: None,
        diagnostics: None,
        artifact_metadata: None,
    })
}

fn coverage_rows(envelope: &ObservationEnvelope) -> Vec<CoverageRow> {
    envelope
        .coverage
        .iter()
        .map(|(&key, &status)| CoverageRow { key, status })
        .collect()
}

pub(super) fn render_json(preview: &ExportPreview) -> Result<String, RecordError> {
    serde_json::to_string(preview).map_err(|_| RecordError::EncodeFailed)
}

pub(super) fn render_text(preview: &ExportPreview) -> String {
    let mut output = String::new();
    if let Some(coverage) = &preview.coverage {
        for (label, rows) in [("Before", &coverage.before), ("After", &coverage.after)] {
            for row in rows {
                let target = match row.key.target {
                    Target::Laptop => "laptop",
                };
                let scope = match row.key.scope {
                    Scope::System => "system",
                    Scope::User => "user",
                };
                let provider = match row.key.provider {
                    Provider::Brew => "brew",
                    Provider::Flatpak => "flatpak",
                };
                let status = match row.status {
                    CoverageStatus::Complete => "complete",
                    CoverageStatus::Excluded => "excluded",
                    CoverageStatus::Failed => "failed",
                    CoverageStatus::Partial => "partial",
                    CoverageStatus::Unsupported => "unsupported",
                    CoverageStatus::Unavailable => "unavailable",
                };
                writeln!(output, "{label}: {target} {scope} {provider} {status}")
                    .expect("writing to String is infallible");
            }
        }
    }
    if let Some(changes) = preview.changes {
        writeln!(
            output,
            "Added: {}, modified: {}, removed: {}, uncertain: {}",
            changes.added, changes.modified, changes.removed, changes.uncertain
        )
        .expect("writing to String is infallible");
    }
    output
}
