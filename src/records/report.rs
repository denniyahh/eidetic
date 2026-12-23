use super::model::{CaptureComparison, ChangeSummary, CoverageKey, CoverageStatus};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum ExportField {
    Coverage,
    Changes,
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
    MissingSelection,
}

#[derive(Serialize)]
pub(super) struct CoverageRow {
    key: CoverageKey,
    status: CoverageStatus,
}

#[derive(Serialize)]
pub(super) struct CoveragePreview {
    before: Vec<CoverageRow>,
    after: Vec<CoverageRow>,
}

#[derive(Serialize)]
pub(super) struct ExportPreview {
    pub(super) coverage: Option<CoveragePreview>,
    pub(super) changes: Option<ChangeSummary>,
}

pub(super) fn select_export(
    _comparison: &CaptureComparison,
    _request: &ExportRequest,
) -> Result<ExportPreview, ExportDenied> {
    Err(ExportDenied::MissingIntent)
}

pub(super) fn render_json(preview: &ExportPreview) -> Result<String, super::model::RecordError> {
    serde_json::to_string(preview).map_err(|_| super::model::RecordError::EncodeFailed)
}

pub(super) fn render_text(_preview: &ExportPreview) -> String {
    String::new()
}
