mod fixtures;
mod model;
mod report;

use self::model::{
    CaptureComparison, RawCapture, RecordError, RetainedArtifact, RetentionDecision,
    RetentionRequest, compare_captures, retain_artifacts,
};
use self::report::{ExportDenied, ExportPreview, ExportRequest, select_export};
use crate::sanitizer::Sanitizer;

struct FixtureRun {
    comparison: CaptureComparison,
    retention: Vec<RetentionDecision>,
    export: Result<ExportPreview, ExportDenied>,
}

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
