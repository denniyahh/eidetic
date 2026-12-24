//! Runs the selected collectors.

use super::{Collected, CollectorScope, CollectorSpec, CoverageReason, ScanEnv};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

/// The time one collector has left.
pub(super) struct Budget;

impl Budget {
    pub(super) fn start(_limit: Duration) -> Self {
        Self
    }

    #[allow(dead_code)] // Plan 08-05 calls this first. Plan 08-08 removes the allowance.
    pub(super) fn allow(&self, cap: Duration) -> Result<Duration, CoverageReason> {
        Ok(cap)
    }
}

#[allow(dead_code)] // Only tests call this until it runs collectors.
pub(super) fn execute(
    specs: &[CollectorSpec],
    _env: &Arc<ScanEnv>,
    _grace: Duration,
) -> BTreeMap<CollectorScope, Collected> {
    specs
        .iter()
        .map(|spec| (spec.at, Collected::failed(CoverageReason::CollectorError)))
        .collect()
}
