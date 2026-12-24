//! Runs each selected collector on its own thread, so that a slow or broken one costs only its
//! own coverage.
//!
//! The threads are not scoped. A scope joins its threads, so one stalled filesystem read would
//! hold up the whole scan. A collector that misses its deadline is abandoned instead, and its
//! thread ends with the process.
//!
//! A panic is contained, but the default panic hook still prints its message to stderr. A
//! collector must therefore not call `unwrap`, `expect` or unchecked slicing on collected
//! data.

use super::{Collected, CollectorScope, CollectorSpec, CoverageReason, ScanEnv};
use std::collections::BTreeMap;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

/// How long a scan waits for a collector after its limit. The process runner needs up to one
/// second after its own timeout to kill and reap a child. If the engine gave up first, the scan
/// would exit and leave that child running.
pub(super) const SETTLE_GRACE: Duration = Duration::from_secs(3);

/// The time one collector has left. All its child processes share it.
pub(super) struct Budget {
    deadline: Instant,
}

impl Budget {
    pub(super) fn start(limit: Duration) -> Self {
        Self {
            deadline: Instant::now() + limit,
        }
    }

    /// The time limit for the next step: `cap`, or the time left when that is less.
    #[allow(dead_code)] // Plan 08-05 calls this first. Plan 08-08 removes the allowance.
    pub(super) fn allow(&self, cap: Duration) -> Result<Duration, CoverageReason> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            Err(CoverageReason::TimedOut)
        } else {
            Ok(cap.min(left))
        }
    }
}

/// Runs every spec at the same time and returns one result for each. It returns once each
/// collector has reported or has passed its limit plus `grace`.
pub(super) fn execute(
    specs: &[CollectorSpec],
    env: &Arc<ScanEnv>,
    grace: Duration,
) -> BTreeMap<CollectorScope, Collected> {
    // This sender stays open, so the only receive error below is a timeout.
    let (sender, receiver) = mpsc::channel();
    let mut results = BTreeMap::new();
    let mut deadlines = BTreeMap::new();
    for &CollectorSpec { at, limit, collect } in specs {
        let budget = Budget::start(limit);
        let deadline = budget.deadline + grace;
        let env = Arc::clone(env);
        let sender = sender.clone();
        let started = thread::Builder::new().spawn(move || {
            let collected = panic::catch_unwind(AssertUnwindSafe(|| collect(&env, &budget)))
                .unwrap_or_else(|_| Collected::failed(CoverageReason::CollectorError));
            // Nobody listens after the scan has given up on this collector.
            let _ = sender.send((at, collected));
        });
        if started.is_ok() {
            deadlines.insert(at, deadline);
        } else {
            results.insert(at, Collected::failed(CoverageReason::CollectorError));
        }
    }
    while let Some(&next) = deadlines.values().min() {
        let wait = next.saturating_duration_since(Instant::now());
        if let Ok((at, collected)) = receiver.recv_timeout(wait) {
            // A result that comes after its deadline is ignored.
            if deadlines.remove(&at).is_some() {
                results.insert(at, collected);
            }
        } else {
            let now = Instant::now();
            deadlines.retain(|&at, deadline| {
                let waiting = *deadline > now;
                if !waiting {
                    results.insert(at, Collected::failed(CoverageReason::TimedOut));
                }
                waiting
            });
        }
    }
    results
}
