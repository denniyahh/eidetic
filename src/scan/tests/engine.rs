use super::{FLATPAK_SYSTEM, FLATPAK_USER, LIMIT, Scan, fake_item, output, scan_args};
use crate::records::live::{Collector, CollectorScope, LiveScope, ScanProjection};
use crate::records::{CoverageStatus, project_scan};
use crate::scan::coverage::{Collected, CoverageReason};
use crate::scan::engine::{Budget, execute};
use crate::scan::{CollectorSpec, ScanEnv, run_with};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

/// The collector that goes wrong.
const BROKEN: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::Project,
};

const GRACE: Duration = Duration::from_millis(100);

/// No fake collector reads the host.
fn env() -> ScanEnv {
    ScanEnv::for_tests(Path::new("unused"))
}

fn healthy() -> [CollectorSpec; 2] {
    [
        CollectorSpec {
            at: FLATPAK_SYSTEM,
            limit: LIMIT,
            collect: |_, _| Collected::complete(vec![fake_item(FLATPAK_SYSTEM, "org.example.One")]),
        },
        CollectorSpec {
            at: FLATPAK_USER,
            limit: LIMIT,
            collect: |_, _| {
                Collected::partial(
                    vec![fake_item(FLATPAK_USER, "org.example.Two")],
                    [CoverageReason::ItemsUnreadable],
                )
            },
        },
    ]
}

fn hang(_: &ScanEnv, _: &Budget) -> Collected {
    loop {
        thread::park();
    }
}

/// Ends when the budget is used up, so its result always comes after the limit.
fn use_up_budget(_: &ScanEnv, budget: &Budget) -> Collected {
    while let Ok(left) = budget.allow(Duration::MAX) {
        thread::park_timeout(left);
    }
    Collected::failed(CoverageReason::ProviderError)
}

/// What the engine returned, in a form that can be compared.
struct Ran {
    reasons: BTreeMap<CollectorScope, BTreeSet<CoverageReason>>,
    projection: ScanProjection,
}

fn run(specs: &[CollectorSpec], grace: Duration) -> Ran {
    let mut items = Vec::new();
    let mut coverage = BTreeMap::new();
    let mut reasons = BTreeMap::new();
    for (at, collected) in execute(specs, &Arc::new(env()), grace) {
        let (status, why, found) = collected.into_parts();
        coverage.insert(at, status);
        reasons.insert(at, why);
        items.extend(found);
    }
    Ran {
        reasons,
        projection: project_scan(items, coverage, 0).expect("a projection"),
    }
}

/// Runs `broken` between two healthy collectors. It must fail with `reason` while the
/// others report what they report without it.
fn assert_isolated(broken: CollectorSpec, reason: CoverageReason, message: &str) {
    let [first, last] = healthy();
    let mut mixed = run(&[first, broken, last], GRACE);
    let why = mixed.reasons.remove(&broken.at);
    assert_eq!(why, Some(BTreeSet::from([reason])), "{message}");
    let outcome = mixed.projection.coverage.remove(&broken.at);
    assert_eq!(
        outcome.map(|outcome| outcome.status),
        Some(CoverageStatus::Failed)
    );

    let alone = run(&[first, last], GRACE);
    assert_eq!(mixed.reasons, alone.reasons);
    assert_eq!(mixed.projection.coverage, alone.projection.coverage);
    assert_eq!(mixed.projection.items, alone.projection.items);
    assert_eq!(alone.projection.items.len(), 2);
}

#[test]
fn engine_hung_collector_keeps_other_results() {
    let limit = Duration::from_millis(200);
    let start = Instant::now();
    assert_isolated(
        CollectorSpec {
            at: BROKEN,
            limit,
            collect: hang,
        },
        CoverageReason::TimedOut,
        "the hung collector is reported as timed out",
    );
    let elapsed = start.elapsed();
    let bound = limit + GRACE + Duration::from_secs(2);
    assert!(elapsed >= limit + GRACE, "gave up after {elapsed:?}");
    assert!(elapsed < bound, "the scan took {elapsed:?}");
}

#[test]
fn engine_panic_is_contained() {
    assert_isolated(
        CollectorSpec {
            at: BROKEN,
            limit: LIMIT,
            collect: |_, _| panic!("a fake collector panics"),
        },
        CoverageReason::CollectorError,
        "the panic is reported as a collector error",
    );
}

/// A collector whose last child process ran into the limit still needs a moment to clean up.
/// Its own reason is more precise than the engine's.
#[test]
fn engine_waits_for_the_grace_period() {
    let late = CollectorSpec {
        at: BROKEN,
        limit: Duration::from_millis(50),
        collect: use_up_budget,
    };
    let ran = run(&[late], LIMIT);
    assert_eq!(
        ran.reasons[&BROKEN],
        BTreeSet::from([CoverageReason::ProviderError]),
        "a result within the grace period is kept"
    );
}

/// Giving up on one collector must not end the wait for a slower one with more time.
#[test]
fn engine_timeout_leaves_slower_collectors_running() {
    let hung = CollectorSpec {
        at: BROKEN,
        limit: Duration::ZERO,
        collect: hang,
    };
    let slow = CollectorSpec {
        at: FLATPAK_USER,
        limit: Duration::from_millis(1200),
        collect: use_up_budget,
    };
    // The engine gives up on the first after one second. The second reports after that.
    let ran = run(&[hung, slow], Duration::from_secs(1));
    assert_eq!(
        ran.reasons,
        BTreeMap::from([
            (BROKEN, BTreeSet::from([CoverageReason::TimedOut])),
            (
                FLATPAK_USER,
                BTreeSet::from([CoverageReason::ProviderError])
            ),
        ])
    );
}

#[test]
fn engine_spec_order_does_not_change_the_report() {
    let [first, last] = healthy();
    let failed = CollectorSpec {
        at: BROKEN,
        limit: LIMIT,
        collect: |_, _| Collected::failed(CoverageReason::AccessDenied),
    };
    let args = scan_args(&["--format", "json"]);
    let json = output(&args, env(), &[first, failed, last]);
    assert!(json.contains("org.example.One"), "{json}");
    assert_eq!(json, output(&args, env(), &[last, failed, first]));
}

#[test]
fn engine_failed_scan_is_success() {
    let specs = [
        CollectorSpec {
            at: FLATPAK_SYSTEM,
            limit: LIMIT,
            collect: |_, _| Collected::failed(CoverageReason::AccessDenied),
        },
        CollectorSpec {
            at: FLATPAK_USER,
            limit: LIMIT,
            collect: |_, _| Collected::failed(CoverageReason::RootTooBroad),
        },
    ];
    // `Scan::of` fails unless `run_with` returns `Ok`.
    let scan = Scan::of(&specs, env);
    scan.assert_incomplete(true);
    assert_eq!(scan.json["summary"]["failed"], specs.len());
    let lines: Vec<_> = scan.text.lines().skip(2).take(3).collect();
    assert_eq!(
        lines[..2],
        [
            "  flatpak system failed: access-denied",
            "  flatpak user failed: root-too-broad (choose a project folder with --root)",
        ],
        "each failed scope is named below the incomplete line"
    );
    assert!(lines[2].starts_with("Digest: "), "{}", scan.text);

    // A complete scan has no such lines.
    let [complete, _] = healthy();
    let scan = Scan::of(&[complete], env);
    scan.assert_incomplete(false);
    let third = scan.text.lines().nth(2).expect("a third text line");
    assert!(third.starts_with("Digest: "), "{}", scan.text);
}

/// A writer that fails when it is written to, or only when it is flushed.
struct FailingWriter {
    accepts_bytes: bool,
}

impl Write for FailingWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.accepts_bytes {
            Ok(bytes.len())
        } else {
            Err(io::Error::other("private detail"))
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("private detail"))
    }
}

#[test]
fn engine_write_error_is_a_fixed_code() {
    for accepts_bytes in [false, true] {
        let mut writer = FailingWriter { accepts_bytes };
        let result = run_with(&scan_args(&[]), env(), &healthy(), &mut writer);
        assert_eq!(result, Err("scan.output-error"));
    }
}

#[test]
fn engine_budget_shrinks() {
    let limit = Duration::from_secs(60);
    let budget = Budget::start(limit);
    let short = Duration::from_secs(1);
    assert_eq!(budget.allow(short), Ok(short));
    let left = budget.allow(Duration::MAX).expect("time is left");
    assert!(
        left <= limit && left > short,
        "only the time left is allowed, not {left:?}"
    );
    let later = budget.allow(Duration::MAX).expect("time is left");
    assert!(later <= left, "{later:?} is more than {left:?}");

    let spent = Budget::start(Duration::ZERO);
    assert_eq!(spent.allow(short), Err(CoverageReason::TimedOut));
}
