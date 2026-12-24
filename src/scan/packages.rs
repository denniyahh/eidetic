//! System packages that the user asked rpm-ostree to layer or remove.

use super::{Budget, Collected, Collector, CollectorScope, CollectorSpec, LiveScope, ScanEnv};
use std::time::Duration;

const RPM_OSTREE_AT: CollectorScope = CollectorScope {
    collector: Collector::RpmOstree,
    scope: LiveScope::System,
};

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: RPM_OSTREE_AT,
    limit: Duration::from_secs(20),
    collect: rpm_ostree,
}];

fn rpm_ostree(_env: &ScanEnv, _budget: &Budget) -> Collected {
    Collected::complete(Vec::new())
}

#[cfg(all(test, unix))]
#[path = "tests/packages.rs"]
mod tests;
