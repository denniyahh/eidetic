use super::SPECS;
use crate::records::CoverageStatus;
use crate::records::live::Collector;
use crate::scan::coverage::{Collected, CoverageReason};
use crate::scan::engine::Budget;
use crate::scan::tests::support::{Denied, FakeHost};
use crate::scan::tests::{Scan, registered, scan_args};
use crate::scan::{CollectorSpec, ScanEnv, run_with};
use serde_json::json;
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

const MARKER: &str = "private-marker";

/// Writes manifests that hold the marker.
fn manifests(host: &FakeHost, paths: &[&str]) {
    for path in paths {
        host.file(path, MARKER);
    }
}

fn scan_env(env: impl Fn() -> ScanEnv) -> Scan {
    Scan::of(&registered(Collector::Projects), env)
}

fn env_with_roots(host: &FakeHost, roots: &[&str]) -> ScanEnv {
    let mut env = host.env();
    env.roots = Ok(roots.iter().map(|root| host.path(root)).collect());
    env
}

/// Scans with these paths below the fake host as roots.
fn scan(host: &FakeHost, roots: &[&str]) -> Scan {
    scan_env(|| env_with_roots(host, roots))
}

/// Scans with another limit on the number of entries.
fn scan_limited(host: &FakeHost, roots: &[&str], collect: CollectorSpec) -> Scan {
    Scan::of(&[collect], || env_with_roots(host, roots))
}

fn names(scan: &Scan) -> Vec<&str> {
    scan.rows("items")
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

/// Checks the only coverage row, and that no report shows the marker or a path of the host.
fn assert_coverage(host: &FakeHost, scan: &Scan, status: &str, reasons: &[&str]) {
    let row = scan.coverage();
    assert_eq!(row["status"], status, "{}", scan.text);
    assert_eq!(row["reasons"], json!(reasons), "{}", scan.text);
    assert_eq!(row["scope"], "project");
    let host_path = host.path("");
    let host_path = host_path.to_str().unwrap().trim_end_matches('/');
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(!report.contains(MARKER), "{report}");
        assert!(!report.contains(host_path), "{report}");
    }
}

#[test]
fn projects_lists_manifests_under_the_working_directory() {
    let host = FakeHost::new();
    manifests(
        &host,
        &[
            "home/example-project/Cargo.toml",
            "home/private-marker/Cargo.toml",
        ],
    );
    let one = scan(&host, &["home/example-project"]);
    assert!(
        names(&one).contains(&"~/example-project/Cargo.toml"),
        "the manifest is listed under the home token"
    );
    assert_eq!(one.rows("items").len(), 1);
    let item = &one.rows("items")[0];
    assert_eq!(item["scope"], "project");
    assert_eq!(item["class"], "projects");
    assert_eq!(
        item["state"],
        json!({"kind": "manifest", "manifest": "Cargo.toml"})
    );
    assert_coverage(&host, &one, "complete", &[]);
    one.assert_incomplete(false);
}

#[test]
fn projects_match_exact_names_without_opening_files() {
    let expected = [
        ".tool-versions",
        "CMakeLists.txt",
        "Cargo.toml",
        "Containerfile",
        "Dockerfile",
        "Gemfile",
        "build.gradle",
        "build.gradle.kts",
        "compose.yaml",
        "docker-compose.yml",
        "flake.nix",
        "go.mod",
        "mise.toml",
        "package.json",
        "pom.xml",
        "pyproject.toml",
        "rust-toolchain.toml",
    ];
    let host = FakeHost::new();
    for name in expected {
        let path = format!("work/{name}");
        host.file(&path, MARKER);
        // A collector that opened the file would fail here, unless it runs as root.
        fs::set_permissions(host.path(&path), fs::Permissions::from_mode(0o000)).unwrap();
    }
    manifests(
        &host,
        &["work/cargo.toml", "work/Cargo.toml.bak", "work/Cargo.lock"],
    );
    fs::create_dir_all(host.path("work/example/Cargo.toml")).unwrap();
    let scan = host.scan(Collector::Projects);
    let labels = expected.map(|name| format!("<root-1>/{name}"));
    assert_eq!(names(&scan), labels);
    for (item, name) in scan.rows("items").iter().zip(expected) {
        assert_eq!(item["state"]["manifest"], name);
    }
    assert_coverage(&host, &scan, "complete", &[]);
}

#[test]
fn projects_home_is_not_walked() {
    let host = FakeHost::new();
    manifests(
        &host,
        &[
            "home/Cargo.toml",
            "home/example-project/Cargo.toml",
            "work/go.mod",
        ],
    );
    symlink(host.path("home"), host.path("linked-home")).unwrap();
    symlink(host.path(""), host.path("linked-host")).unwrap();
    for root in ["home", "", "linked-home", "linked-host", "linked-host/home"] {
        let scan = scan(&host, &[root]);
        assert_eq!(names(&scan), [] as [&str; 0], "{root:?} is not walked");
        assert_coverage(&host, &scan, "partial", &["root-too-broad"]);
        assert!(
            scan.text
                .contains("root-too-broad (choose a project folder with --root)"),
            "{}",
            scan.text
        );
    }

    // The other roots are still scanned, and a refused root does not take a number.
    let others = ["", "home", "home/example-project", "work"];
    let mixed = scan(&host, &others);
    assert_eq!(
        names(&mixed),
        ["<root-2>/go.mod", "~/example-project/Cargo.toml"]
    );
    assert_coverage(&host, &mixed, "partial", &["root-too-broad"]);
}

/// Fedora reaches the home through a link in a parent directory.
#[test]
fn projects_home_behind_a_link_is_the_same_home() {
    let host = FakeHost::new();
    manifests(&host, &["home/example-project/Cargo.toml"]);
    symlink(host.path(""), host.path("linked-host")).unwrap();
    for (home, root) in [
        ("linked-host/home", "home/example-project"),
        ("home", "linked-host/home/example-project"),
        ("linked-host/home", "linked-host/home/example-project"),
    ] {
        let env = |root| {
            let mut env = env_with_roots(&host, &[root]);
            env.home = Some(host.path(home));
            env
        };
        let project = scan_env(|| env(root));
        assert_eq!(names(&project), ["~/example-project/Cargo.toml"], "{home}");
        assert_coverage(&host, &project, "complete", &[]);
        let broad = scan_env(|| env("home"));
        assert_eq!(names(&broad), [] as [&str; 0], "{home}");
        assert_coverage(&host, &broad, "partial", &["root-too-broad"]);
    }
}

#[test]
fn projects_links_are_not_followed() {
    let host = FakeHost::new();
    manifests(
        &host,
        &[
            "work/go.mod",
            "system/outside/Cargo.toml",
            "system/package.json",
        ],
    );
    symlink(host.path("system/outside"), host.path("work/linked")).unwrap();
    symlink(
        host.path("system/package.json"),
        host.path("work/package.json"),
    )
    .unwrap();
    let scan = scan(&host, &["work"]);
    assert_eq!(names(&scan), ["<root-1>/go.mod"], "a link adds no item");
    assert_coverage(&host, &scan, "complete", &[]);
}

#[test]
fn projects_skips_dependency_directories() {
    let host = FakeHost::new();
    for directory in [".git", "node_modules", "target", "vendor", ".venv"] {
        manifests(
            &host,
            &[
                &format!("work/{directory}/package.json"),
                &format!("work/example/{directory}/nested/package.json"),
            ],
        );
    }
    manifests(&host, &["work/example/package.json", "work/targets/go.mod"]);
    let found = scan(&host, &["work"]);
    assert_eq!(
        names(&found),
        ["<root-1>/example/package.json", "<root-1>/targets/go.mod"]
    );
    assert_coverage(&host, &found, "complete", &[]);

    // A root that the user chose is searched whatever its name is.
    let chosen = scan(&host, &["work/vendor"]);
    assert_eq!(names(&chosen), ["<root-1>/package.json"]);
}

#[test]
fn projects_depth_and_entry_limits() {
    let host = FakeHost::new();
    manifests(&host, &["work/a/b/c/Cargo.toml", "work/a/b/c/d/go.mod"]);
    let deep = scan(&host, &["work"]);
    assert_eq!(names(&deep), ["<root-1>/a/b/c/Cargo.toml"]);
    assert_coverage(&host, &deep, "complete", &[]);

    // Two entries below each root.
    let host = FakeHost::new();
    manifests(
        &host,
        &[
            "system/Cargo.toml",
            "system/go.mod",
            "work/Cargo.toml",
            "work/go.mod",
        ],
    );
    let roots = ["system", "work"];
    let four = CollectorSpec {
        collect: |env, budget| super::projects(env, budget, 4),
        ..SPECS[0]
    };
    let exact = scan_limited(&host, &roots, four);
    assert_eq!(names(&exact).len(), 4);
    assert_coverage(&host, &exact, "complete", &[]);
    let three = CollectorSpec {
        collect: |env, budget| super::projects(env, budget, 3),
        ..SPECS[0]
    };
    let limited = scan_limited(&host, &roots, three);
    let retained = names(&limited);
    assert_eq!(retained.len(), 3);
    assert!(retained.iter().all(|item| names(&exact).contains(item)));
    assert_coverage(&host, &limited, "partial", &["limit-reached"]);
}

/// The collector ends itself before the engine abandons it, so it can keep what it found.
#[test]
fn projects_used_up_time_is_partial() {
    let host = FakeHost::new();
    manifests(&host, &["work/Cargo.toml"]);
    let result = super::projects(&host.env(), &Budget::start(Duration::ZERO), 100);
    let (status, reasons, items) = result.into_parts();
    assert_eq!(status, CoverageStatus::Partial);
    assert_eq!(reasons, BTreeSet::from([CoverageReason::TimedOut]));
    assert!(items.is_empty());
}

#[test]
fn projects_outside_home_use_root_labels() {
    let host = FakeHost::new();
    manifests(&host, &["system/a/Cargo.toml", "system/b/go.mod"]);
    let forward = scan(&host, &["system/a", "system/b"]);
    assert_eq!(names(&forward), ["<root-1>/Cargo.toml", "<root-2>/go.mod"]);
    assert_coverage(&host, &forward, "complete", &[]);
    let reversed = scan(&host, &["system/b", "system/a"]);
    assert_eq!(forward.text, reversed.text);
    assert_eq!(forward.json, reversed.json);
}

#[test]
fn projects_overlapping_roots_have_no_duplicates() {
    let host = FakeHost::new();
    manifests(
        &host,
        &[
            "system/a/Cargo.toml",
            "system/a/b/c/d/e/go.mod",
            "work/go.mod",
        ],
    );
    symlink(host.path("system/a"), host.path("linked")).unwrap();
    let roots = ["system/a", "system/a", "system/a/b/c/d", "linked", "work"];
    let scan = scan(&host, &roots);
    // The inner root reaches deeper, and it does not change the number of the next root.
    assert_eq!(
        names(&scan),
        [
            "<root-1>/Cargo.toml",
            "<root-1>/b/c/d/e/go.mod",
            "<root-2>/go.mod"
        ]
    );
    assert_coverage(&host, &scan, "complete", &[]);
}

#[test]
fn projects_invalid_root_is_an_error() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let specs = [CollectorSpec {
        collect: |_, _| {
            CALLS.fetch_add(1, Ordering::SeqCst);
            Collected::complete(Vec::new())
        },
        ..SPECS[0]
    }];
    let host = FakeHost::new();
    host.file("work/private-marker-file", "");
    let run = |root: &str| {
        let [good, root] = ["work", root].map(|path| host.path(path));
        let flags = [
            "--root",
            good.to_str().unwrap(),
            "--root",
            root.to_str().unwrap(),
        ];
        let args = scan_args(&flags);
        let mut bytes = Vec::new();
        let result = host
            .env()
            .with_roots(&args.root)
            .and_then(|env| run_with(&args, env, &specs, &mut bytes));
        (result, bytes.is_empty())
    };
    for bad in ["work/private-marker", "work/private-marker-file"] {
        assert_eq!(run(bad), (Err("scan.invalid-root"), true), "{bad}");
        assert_eq!(CALLS.load(Ordering::SeqCst), 0, "no collector runs");
    }
    assert_eq!(run("home"), (Ok(()), false));
    assert_eq!(CALLS.load(Ordering::SeqCst), 1);
}

/// The flag replaces the working directory. Without it the working directory stays.
#[test]
fn projects_root_flag_replaces_the_working_directory() {
    let host = FakeHost::new();
    symlink(host.path("system"), host.path("linked")).unwrap();
    let with_roots = |roots: &[PathBuf]| host.env().with_roots(roots).ok().unwrap().roots;
    assert_eq!(with_roots(&[]), Ok(vec![host.path("work")]));
    let canonical = fs::canonicalize(host.path("system")).unwrap();
    assert_eq!(with_roots(&[host.path("linked")]), Ok(vec![canonical]));
}

/// A root can be on a mount that does not answer. That must cost only the projects, so the
/// collector gets the path as it was given and ends at its own limit.
#[test]
fn projects_stalled_root_does_not_hold_up_the_scan() {
    let host = FakeHost::new();
    symlink(host.path("system"), host.path("linked")).unwrap();
    // It answers long after the limit, and then with an error.
    let stalled = |_: &[PathBuf]| {
        thread::sleep(Duration::from_secs(10));
        Err("scan.invalid-root")
    };
    let given = [host.path("linked"), PathBuf::from("src")];
    let env = host
        .env()
        .with_roots_by(&given, Duration::from_millis(10), stalled);
    let below_cwd = std::env::current_dir().unwrap().join("src");
    assert_eq!(
        env.map(|env| env.roots),
        Ok(Ok(vec![host.path("linked"), below_cwd])),
        "a root that does not answer keeps its absolute path"
    );
}

#[test]
fn projects_unreadable_directory_is_partial() {
    let host = FakeHost::new();
    manifests(
        &host,
        &["work/private-marker/Cargo.toml", "work/example/go.mod"],
    );
    let Some(denied) = Denied::new(&host.path("work/private-marker")) else {
        return;
    };
    let found = scan(&host, &["work"]);
    assert_eq!(names(&found), ["<root-1>/example/go.mod"]);
    assert_coverage(&host, &found, "partial", &["items-unreadable"]);
    drop(denied);
}

/// A scope of which nothing could be read is failed and not empty.
#[test]
fn projects_unreadable_roots_are_failed() {
    let host = FakeHost::new();
    manifests(&host, &["work/Cargo.toml", "system/go.mod"]);
    let unknown_directory = scan_env(|| {
        let mut env = host.env();
        env.roots = Err(CoverageReason::AccessDenied);
        env
    });
    assert_coverage(&host, &unknown_directory, "failed", &["access-denied"]);
    // Without a home it is unknown whether a root is the home.
    let unknown_home = scan_env(|| {
        let mut env = host.env();
        env.home = None;
        env
    });
    assert_coverage(&host, &unknown_home, "failed", &["home-unknown"]);
    // A home that does not exist cannot be compared with a root above it.
    fs::create_dir(host.path("users")).unwrap();
    symlink(host.path("users"), host.path("linked-users")).unwrap();
    manifests(&host, &["users/private-marker/Cargo.toml"]);
    for home in [
        "linked-users/absent",
        "work/Cargo.toml/absent",
        "work/Cargo.toml",
    ] {
        let missing_home = scan_env(|| {
            let mut env = env_with_roots(&host, &["users"]);
            env.home = Some(host.path(home));
            env
        });
        assert_eq!(names(&missing_home), [] as [&str; 0], "{home}");
        assert_coverage(&host, &missing_home, "failed", &["home-unknown"]);
    }
    let removed = scan(&host, &["private-marker"]);
    assert_coverage(&host, &removed, "failed", &["items-unreadable"]);

    let Some(denied) = Denied::new(&host.path("work")) else {
        return;
    };
    let nothing = scan(&host, &["work"]);
    assert_coverage(&host, &nothing, "failed", &["access-denied"]);
    let other = scan(&host, &["work", "system"]);
    assert_eq!(names(&other), ["<root-1>/go.mod"]);
    assert_coverage(&host, &other, "partial", &["access-denied"]);
    drop(denied);
}

#[test]
fn projects_unsafe_names_are_withheld() {
    let host = FakeHost::new();
    manifests(
        &host,
        &["work/example/go.mod", "work/private-marker\n/go.mod"],
    );
    let not_utf8 = host
        .path("work")
        .join(OsStr::from_bytes(b"private-marker\xff"));
    fs::create_dir(&not_utf8).unwrap();
    fs::write(not_utf8.join("go.mod"), "").unwrap();
    let scan = scan(&host, &["work"]);
    assert_eq!(names(&scan), ["<root-1>/example/go.mod"]);
    assert_eq!(scan.coverage()["withheld"], 2);
    assert_coverage(&host, &scan, "partial", &["identifier-withheld"]);
}

#[cfg(target_os = "linux")]
#[test]
fn scope_evidence_tracks_empty_nested_roots_and_hides_paths() {
    let host = FakeHost::new();
    fs::create_dir_all(host.path("work/private-marker/nested")).unwrap();
    fs::create_dir(host.path("system/another")).unwrap();
    let observed = |roots: &[&str]| {
        let env = env_with_roots(&host, roots);
        let mut result = super::projects(&env, &Budget::start(Duration::from_secs(5)), 100);
        let evidence = result.take_evidence().expect("complete root evidence");
        let (status, _, items) = result.into_parts();
        assert_eq!(status, CoverageStatus::Complete);
        assert!(items.is_empty());
        evidence
    };
    let root = observed(&["work/private-marker"]);
    let nested = observed(&["work/private-marker", "work/private-marker/nested"]);
    assert_eq!(
        nested,
        observed(&["work/private-marker/nested", "work/private-marker"])
    );
    assert_ne!(root, nested);
    assert_ne!(root, observed(&["system/another"]));
    let serialized = serde_json::to_string(&nested).unwrap();
    assert!(!serialized.contains("private-marker"));
    assert!(!serialized.contains(host.path("").to_str().unwrap()));
}

#[cfg(target_os = "linux")]
#[test]
fn scope_evidence_root_change_retries_once_and_shares_the_visit_limit() {
    for (max_entries, expected_items) in [(2, 1), (1, 0)] {
        let host = FakeHost::new();
        manifests(&host, &["work/Cargo.toml"]);
        let env = env_with_roots(&host, &["work"]);
        let mut attempts = 0;
        let mut result = super::projects_with(
            &env,
            &Budget::start(Duration::from_secs(5)),
            max_entries,
            || {
                attempts += 1;
                if attempts == 1 {
                    fs::rename(host.path("work"), host.path("previous")).unwrap();
                    manifests(&host, &["work/go.mod"]);
                }
            },
        );
        assert_eq!(attempts, 2);
        assert!(result.take_evidence().is_none());
        let (status, why, items) = result.into_parts();
        assert_eq!(status, CoverageStatus::Partial);
        assert!(why.contains(&CoverageReason::UnstableObservation));
        assert_eq!(items.len(), expected_items);
        if expected_items == 1 {
            let projected = crate::records::project_scan(
                items,
                std::collections::BTreeMap::from([(super::PROJECTS_AT, status)]),
                1,
            )
            .unwrap();
            assert_eq!(projected.items[0].key.name.as_str(), "<root-1>/go.mod");
        }

        let mut refreshed = super::projects(&env, &Budget::start(Duration::from_secs(5)), 1);
        assert!(refreshed.take_evidence().is_some());
        assert_eq!(refreshed.into_parts().0, CoverageStatus::Complete);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn scope_evidence_walk_detects_a_substituted_root() {
    let host = FakeHost::new();
    manifests(&host, &["work/go.mod", "system/Cargo.toml"]);
    let root = fs::canonicalize(host.path("work")).unwrap();
    let budget = Budget::start(Duration::from_secs(5));
    let roots = BTreeSet::from([root.clone()]);
    let normal = super::find_manifests(&roots, &budget, &mut 2, &mut BTreeSet::new());
    assert!(!normal.1);
    assert_eq!(normal.0.len(), 1);

    fs::rename(&root, host.path("retired")).unwrap();
    symlink(host.path("system"), &root).unwrap();
    let replaced = super::find_manifests(&roots, &budget, &mut 2, &mut BTreeSet::new());
    assert!(
        replaced.1,
        "a link is a witnessed change to the verified root"
    );
    assert!(replaced.0.is_empty());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config {
        failure_persistence: None,
        ..proptest::test_runner::Config::default()
    })]

    #[test]
    fn scope_evidence_retry_uses_the_remaining_work(allowance in 0usize..32) {
        use crate::scan::{ScopeWork, Stability, collect_scope};
        use proptest::{prop_assert, prop_assert_eq};

        let deadline = Budget::start(Duration::from_secs(5));
        let mut work = ScopeWork::new(&deadline, allowance);
        let mut attempts = 0;
        let result = collect_scope(&mut work, |work| {
            attempts += 1;
            let collected = match work.take() {
                Ok(()) => Collected::complete(Vec::new()),
                Err(reason) => Collected::failed(reason),
            };
            (collected, Stability::Changed)
        });
        let (status, reasons, _) = result.into_parts();
        prop_assert_eq!(attempts, if allowance >= 2 { 2 } else { 1 });
        prop_assert_eq!(status, CoverageStatus::Partial);
        prop_assert!(reasons.contains(&CoverageReason::UnstableObservation));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn projects_deep_root_evidence_preserves_the_walk_allowance() {
    for (depth, shared) in [(1, false), (12, false), (12, true)] {
        let host = FakeHost::new();
        let ancestors = "nested/".repeat(depth - 1);
        let roots: Vec<_> = (0..64)
            .map(|index| {
                let root = if shared {
                    format!("home/{ancestors}project-{index}")
                } else {
                    format!("home/project-{index}/{ancestors}root")
                };
                host.file(&format!("{root}/Cargo.toml"), "");
                root
            })
            .collect();
        let root_refs: Vec<_> = roots.iter().map(String::as_str).collect();
        let env = env_with_roots(&host, &root_refs);
        let mut result = super::projects(&env, &Budget::start(Duration::from_secs(10)), 64);
        assert!(
            result.take_evidence().is_some(),
            "depth {depth}, shared {shared}"
        );
        let (status, reasons, items) = result.into_parts();
        assert_eq!(status, CoverageStatus::Complete);
        assert!(reasons.is_empty());
        assert_eq!(items.len(), 64);

        let overflow = super::projects(&env, &Budget::start(Duration::from_secs(10)), 63);
        let (status, reasons, items) = overflow.into_parts();
        assert_eq!(status, CoverageStatus::Partial);
        assert!(reasons.contains(&CoverageReason::LimitReached));
        assert_eq!(items.len(), 63);
    }
}
