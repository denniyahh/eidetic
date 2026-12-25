#[cfg(test)]
mod fixtures;
pub(crate) mod live;
#[cfg(test)]
#[path = "tests/live.rs"]
mod live_tests;
// Capture comparison and artifact retention have no production caller until snapshots are
// saved in Phase 09. Test builds use every item, so they keep the lint.
#[cfg_attr(not(test), allow(dead_code))]
mod model;
#[cfg(test)]
mod report;

use self::live::{
    CollectorScope, LiveCapture, RawItem, ScanProjection, live_capture, project_live,
};
pub(crate) use self::model::CoverageStatus;
#[cfg(test)]
use self::model::{
    CaptureComparison, RawCapture, RecordError, RetainedArtifact, RetentionDecision,
    RetentionRequest, compare_captures, retain_artifacts,
};
#[cfg(test)]
use self::report::{ExportDenied, ExportPreview, ExportRequest, select_export};
use crate::sanitizer::Sanitizer;
use std::collections::BTreeMap;
use std::path::Path;

/// Projects collector output through the shared privacy boundary. The error is a fixed code
/// without input text.
pub(crate) fn project_scan(
    items: Vec<RawItem>,
    coverage: BTreeMap<CollectorScope, CoverageStatus>,
    captured_at: u64,
) -> Result<ScanProjection, &'static str> {
    let capture = screened_capture(items, coverage, captured_at);
    project_live(&capture).map_err(|_| "scan.projection-failed")
}

/// Checks identifiers with the sanitizer as the screen.
fn screened_capture(
    items: Vec<RawItem>,
    coverage: BTreeMap<CollectorScope, CoverageStatus>,
    captured_at: u64,
) -> LiveCapture {
    let sanitizer = Sanitizer::new();
    live_capture(items, coverage, captured_at, &|bytes| {
        sanitizer
            .scan_bytes(bytes, Path::new("scan/identifier"))
            .is_none()
    })
}

#[cfg(test)]
struct FixtureRun {
    comparison: CaptureComparison,
    retention: Vec<RetentionDecision>,
    export: Result<ExportPreview, ExportDenied>,
}

#[cfg(test)]
fn inspect_fixture(
    before: &RawCapture,
    after: &RawCapture,
    retention: &RetentionRequest,
    export: &ExportRequest,
    sink: &mut Vec<RetainedArtifact>,
) -> Result<FixtureRun, RecordError> {
    let comparison = compare_captures(before, after)?;
    let sanitizer = Sanitizer::new();
    let retained = retain_artifacts(&after.artifacts, retention, &|bytes, path| {
        sanitizer.scan_bytes(bytes, path).is_none()
    })?;
    sink.extend(retained.artifacts);
    let export = select_export(&comparison, &retained.decisions, export);
    Ok(FixtureRun {
        comparison,
        retention: retained.decisions,
        export,
    })
}
