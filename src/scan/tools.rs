//! Developer tools and applications from Homebrew.

use super::{Budget, Collected, Collector, CollectorScope, CollectorSpec, LiveScope, ScanEnv};
use std::time::Duration;

/// The Linux prefix is shared by all users.
const HOMEBREW_AT: CollectorScope = CollectorScope {
    collector: Collector::Homebrew,
    scope: LiveScope::System,
};

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: HOMEBREW_AT,
    limit: Duration::from_secs(10),
    collect: homebrew,
}];

fn homebrew(_env: &ScanEnv, _budget: &Budget) -> Collected {
    Collected::complete(Vec::new())
}

#[cfg(all(test, unix))]
#[path = "tests/tools.rs"]
mod tests;
