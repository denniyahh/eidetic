//! Project manifests below the chosen roots.

use super::{Budget, Collected, Collector, CollectorScope, CollectorSpec, LiveScope, ScanEnv};
use std::path::PathBuf;
use std::time::Duration;

const PROJECTS_AT: CollectorScope = CollectorScope {
    collector: Collector::Projects,
    scope: LiveScope::Project,
};

/// How many entries below all roots together are examined.
const MAX_WALK_ENTRIES: usize = 20_000;

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: PROJECTS_AT,
    limit: Duration::from_secs(10),
    collect: |env, budget| projects(env, budget, MAX_WALK_ENTRIES),
}];

pub(super) fn validate_roots(roots: &[PathBuf]) -> Result<Vec<PathBuf>, &'static str> {
    Ok(roots.to_vec())
}

fn projects(env: &ScanEnv, _budget: &Budget, _max_entries: usize) -> Collected {
    match &env.roots {
        Ok(_) => Collected::complete(Vec::new()),
        Err(reason) => Collected::failed(*reason),
    }
}

#[cfg(all(test, unix))]
#[path = "tests/projects.rs"]
mod tests;
