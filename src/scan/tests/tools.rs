use crate::records::live::Collector;
use crate::scan::tests::Scan;
use crate::scan::tests::support::{Denied, FakeHost};
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::symlink;
use std::process::Command;
use std::time::Duration;

/// The default prefix below the fake system root.
const PREFIX: &str = "system/home/linuxbrew/.linuxbrew";
const RECEIPT: &str = "INSTALL_RECEIPT.json";

fn requested() -> Value {
    json!({"installed_on_request": true, "source": {"tap": "example/core"}})
}

fn formula(host: &FakeHost, name: &str, version: &str, receipt: &Value) {
    host.file(
        &format!("{PREFIX}/Cellar/{name}/{version}/{RECEIPT}"),
        &receipt.to_string(),
    );
}

fn cask(host: &FakeHost, token: &str, version: &str, receipt: &Value) {
    let rack = format!("{PREFIX}/Caskroom/{token}");
    fs::create_dir_all(host.path(&rack).join(version)).unwrap();
    host.file(&format!("{rack}/.metadata/{RECEIPT}"), &receipt.to_string());
}

fn scan(host: &FakeHost) -> Scan {
    host.scan(Collector::Homebrew)
}

#[cfg(target_os = "linux")]
#[test]
fn scope_homebrew_empty_prefix_proves_its_population() {
    let host = FakeHost::new();
    fs::create_dir_all(host.path(PREFIX)).unwrap();
    let budget = super::Budget::start(Duration::from_secs(5));
    let mut result = (super::SPECS[0].collect)(&host.env(), &budget);
    assert!(
        result.take_evidence().is_some(),
        "a verified empty Homebrew prefix has private comparison evidence"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn scope_equal_empty_manager_roots_have_distinct_proofs() {
    let mut host = FakeHost::new();
    let budget = super::Budget::start(Duration::from_secs(5));
    for (index, variable, child) in [
        (0, "HOMEBREW_PREFIX", ""),
        (1, "RUSTUP_HOME", "toolchains"),
        (2, "MISE_DATA_DIR", "installs"),
    ] {
        let mut proofs = Vec::new();
        for root in ["work/first", "work/second"] {
            let path = host.path(root);
            fs::create_dir_all(path.join(child)).unwrap();
            host.set(variable, path);
            let collect = super::SPECS[index].collect;
            let mut result = collect(&host.env(), &budget);
            proofs.push(result.take_evidence().expect("verified empty manager root"));
            let (status, _, items) = result.into_parts();
            assert_eq!(status, crate::scan::CoverageStatus::Complete);
            assert!(items.is_empty());
        }
        assert_ne!(proofs[0], proofs[1]);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn scope_homebrew_keeps_missing_and_unproven_sources_distinct() {
    let host = FakeHost::new();
    let collect = |budget: &super::Budget| (super::SPECS[0].collect)(&host.env(), budget);
    fs::create_dir_all(host.path(PREFIX)).unwrap();
    let budget = super::Budget::start(Duration::from_secs(5));
    assert!(collect(&budget).take_evidence().is_some());

    let cellar = host.path(&format!("{PREFIX}/Cellar"));
    symlink(host.path("work/missing-volume"), cellar).unwrap();
    let mut result = collect(&budget);
    assert!(result.take_evidence().is_none());
    let (status, reasons, _) = result.into_parts();
    assert_eq!(status, crate::scan::CoverageStatus::Failed);
    assert!(reasons.contains(&super::CoverageReason::ItemsUnreadable));

    let (status, reasons, _) = collect(&super::Budget::start(Duration::ZERO)).into_parts();
    assert_eq!(status, crate::scan::CoverageStatus::Failed);
    assert_eq!(reasons, [super::CoverageReason::TimedOut].into());
}

#[cfg(target_os = "linux")]
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config {
        failure_persistence: None,
        ..proptest::test_runner::Config::default()
    })]

    #[test]
    fn scope_homebrew_proof_tracks_a_population_through_an_alias(marker in "[a-z]{1,12}") {
        let mut host = FakeHost::new();
        let root = host.path("work/population");
        let replacement = host.path("work/replacement");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&replacement).unwrap();
        let alias = host.path(&format!("work/alias-{marker}"));
        symlink(&root, &alias).unwrap();
        host.set("HOMEBREW_PREFIX", root.as_os_str());
        let budget = super::Budget::start(Duration::from_secs(5));
        let proof = |host: &FakeHost| (super::SPECS[0].collect)(&host.env(), &budget)
            .take_evidence()
            .expect("an existing stable prefix has evidence");
        let original = proof(&host);
        host.set("HOMEBREW_PREFIX", alias.as_os_str());
        proptest::prop_assert_eq!(&proof(&host), &original);
        fs::rename(&root, host.path("work/previous")).unwrap();
        fs::rename(&replacement, &root).unwrap();
        proptest::prop_assert_ne!(proof(&host), original);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn scope_homebrew_retries_once_with_only_the_remaining_entry_allowance() {
    use super::{ProviderKind, ProviderWork, homebrew_once, homebrew_scope};
    for (limit, expected) in [(2, 1), (3, 2)] {
        let host = FakeHost::new();
        formula(&host, "original", "1.2", &requested());
        for name in ["first", "second"] {
            host.file(
                &format!("work/replacement/Cellar/{name}/1.2/{RECEIPT}"),
                &requested().to_string(),
            );
        }
        let prefix = host.path(PREFIX);
        let budget = super::Budget::start(Duration::from_secs(5));
        let mut attempts = 0;
        let mut result = ProviderWork::new(&budget, None)
            .with_entry_limit(limit)
            .observe(
                ProviderKind::Homebrew,
                |work| homebrew_scope(work, &prefix),
                |work| {
                    let result = homebrew_once(work, &prefix);
                    attempts += 1;
                    if attempts == 1 {
                        fs::rename(&prefix, host.path("work/previous")).unwrap();
                        fs::rename(host.path("work/replacement"), &prefix).unwrap();
                    }
                    result
                },
            );
        assert_eq!(attempts, 2);
        assert!(result.take_evidence().is_none());
        let (status, reasons, items) = result.into_parts();
        assert_eq!(status, crate::scan::CoverageStatus::Partial);
        assert!(reasons.contains(&super::CoverageReason::UnstableObservation));
        assert_eq!(
            reasons.contains(&super::CoverageReason::LimitReached),
            expected == 1
        );
        assert_eq!(items.len(), expected);
    }
}

fn names(scan: &Scan) -> Vec<&str> {
    scan.rows("items")
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

fn state<'a>(scan: &'a Scan, name: &str) -> &'a Value {
    let item = scan.rows("items").iter().find(|item| item["name"] == name);
    &item.unwrap_or_else(|| panic!("{name} is listed\n{}", scan.text))["state"]
}

fn assert_coverage(scan: &Scan, status: &str, reasons: &[&str]) {
    let row = scan.coverage();
    assert_eq!(row["status"], status, "{}", scan.text);
    assert_eq!(row["reasons"], json!(reasons), "{}", scan.text);
}

#[test]
fn homebrew_reports_formulae_and_casks() {
    let host = FakeHost::new();
    formula(&host, "example-tool@1.2", "1.2.3_1", &requested());
    formula(
        &host,
        "example-lib",
        "4.5",
        &json!({
            "installed_on_request": false,
            "installed_as_dependency": true,
            "source": {"tap": "example/core"},
        }),
    );
    cask(
        &host,
        "example-app",
        "7.0,81",
        &json!({"installed_on_request": true, "source": {"tap": "example/cask"}}),
    );
    let scan = scan(&host);
    assert!(
        names(&scan).contains(&"example-tool@1.2"),
        "the requested formula is listed"
    );
    assert_eq!(
        names(&scan),
        ["example-app", "example-lib", "example-tool@1.2"]
    );
    for (name, class, version, requested, tap) in [
        (
            "example-tool@1.2",
            "development-tools",
            "1.2.3_1",
            "by-user",
            "example/core",
        ),
        (
            "example-lib",
            "development-tools",
            "4.5",
            "dependency",
            "example/core",
        ),
        (
            "example-app",
            "applications",
            "7.0,81",
            "by-user",
            "example/cask",
        ),
    ] {
        let item = scan.rows("items").iter().find(|item| item["name"] == name);
        let item = item.expect("the item is listed");
        assert_eq!(item["class"], class);
        assert_eq!(item["scope"], "system");
        assert_eq!(item["slot"], Value::Null);
        assert_eq!(
            item["state"],
            json!({
                "kind": "package",
                "versions": {"known": [version]},
                "requested": requested,
                "origin": {"known": tap},
            })
        );
    }
    assert_coverage(&scan, "complete", &[]);
}

#[test]
fn homebrew_formula_with_two_versions_is_one_item() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "2.0", &requested());
    formula(
        &host,
        "example-tool",
        "1.0",
        &json!({"installed_on_request": false, "source": {"tap": "example/other"}}),
    );
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-tool"]);
    let state = state(&scan, "example-tool");
    assert_eq!(state["versions"], json!({"known": ["1.0", "2.0"]}));
    assert_eq!(state["requested"], "by-user", "one version was requested");
    assert_eq!(state["origin"], "unknown", "the versions name two taps");
    assert_coverage(&scan, "complete", &[]);
}

#[test]
fn homebrew_skips_linked_formulae() {
    let host = FakeHost::new();
    formula(&host, "example-new", "1.0", &requested());
    let cellar = host.path(PREFIX).join("Cellar");
    symlink(cellar.join("example-new"), cellar.join("example-old")).unwrap();
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-new"], "a link is not a formula");
    assert_coverage(&scan, "complete", &[]);
}

/// Only a link to another entry of the same directory is a second name for something listed.
#[test]
fn homebrew_links_that_lead_elsewhere_are_partial() {
    for (link, versions) in [
        ("Cellar/example-moved", json!({"known": ["1.0"]})),
        ("Caskroom/example-moved", json!({"known": ["1.0"]})),
        ("Cellar/example-tool/2.0", json!("unknown")),
        ("Caskroom/example-tool/2.0", json!("unknown")),
    ] {
        for target in ["work/example-moved", "work/absent", PREFIX] {
            let host = FakeHost::new();
            formula(&host, "example-tool", "1.0", &requested());
            cask(&host, "example-tool", "1.0", &requested());
            host.file("work/example-moved/1.0/example", "");
            symlink(host.path(target), host.path(PREFIX).join(link)).unwrap();
            let scan = scan(&host);
            assert_eq!(
                scan.coverage()["status"],
                "partial",
                "a link that leads elsewhere lowers the coverage: {link} to {target}"
            );
            assert_coverage(&scan, "partial", &["items-unreadable"]);
            assert_eq!(names(&scan), ["example-tool", "example-tool"]);
            let class = if link.starts_with("Cellar") {
                "development-tools"
            } else {
                "applications"
            };
            let changed = scan
                .rows("items")
                .iter()
                .find(|item| item["class"] == class);
            assert_eq!(changed.unwrap()["state"]["versions"], versions, "{link}");
            assert!(!scan.text.contains("example-moved"), "{}", scan.text);
        }
    }
}

/// A formula whose only version is such a link is still installed.
#[test]
fn homebrew_formula_with_only_a_link_is_listed() {
    let host = FakeHost::new();
    fs::create_dir_all(host.path(PREFIX).join("Cellar/example-tool")).unwrap();
    let version = host.path(PREFIX).join("Cellar/example-tool/1.0");
    symlink(host.path("work"), version).unwrap();
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-tool"], "the formula is listed");
    assert_eq!(state(&scan, "example-tool")["versions"], "unknown");
    assert_eq!(state(&scan, "example-tool")["requested"], "unknown");
    assert_coverage(&scan, "partial", &["items-unreadable"]);
}

#[test]
fn homebrew_links_inside_a_rack_are_aliases() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    cask(&host, "example-app", "1.0", &requested());
    let prefix = host.path(PREFIX);
    symlink("1.0", prefix.join("Cellar/example-tool/current")).unwrap();
    symlink("1.0", prefix.join("Caskroom/example-app/latest")).unwrap();
    symlink("example-app", prefix.join("Caskroom/example-old")).unwrap();
    // The prefix itself may be reached through a link.
    fs::rename(prefix.join("Cellar"), host.path("work/Cellar")).unwrap();
    symlink(host.path("work/Cellar"), prefix.join("Cellar")).unwrap();
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-app", "example-tool"]);
    for name in names(&scan) {
        assert_eq!(state(&scan, name)["versions"], json!({"known": ["1.0"]}));
    }
    assert_coverage(&scan, "complete", &[]);
}

/// An empty directory stays behind when a formula is removed by hand. Homebrew does not list
/// it either.
#[test]
fn homebrew_skips_directories_without_a_version() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    let prefix = host.path(PREFIX);
    fs::create_dir_all(prefix.join("Cellar/example-removed")).unwrap();
    fs::create_dir_all(prefix.join("Caskroom/example-removed")).unwrap();
    host.file(&format!("{PREFIX}/Cellar/.example-file"), "");
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-tool"]);
    assert_coverage(&scan, "complete", &[]);
}

#[test]
fn homebrew_bad_receipt_keeps_the_item() {
    let valid = requested().to_string();
    let padded = |bytes: usize| valid.clone() + &" ".repeat(bytes - valid.len());
    for case in [
        "missing",
        "malformed",
        "wrong type",
        "oversized",
        "linked",
        "named pipe",
    ] {
        let host = FakeHost::new();
        formula(&host, "example-tool", "1.0", &requested());
        formula(&host, "example-good", "1.0", &requested());
        let below = format!("{PREFIX}/Cellar/example-tool/1.0/{RECEIPT}");
        let receipt = host.path(&below);
        fs::remove_file(&receipt).unwrap();
        match case {
            "missing" => {}
            "malformed" => host.file(&below, &valid[..valid.len() - 1]),
            "wrong type" => host.file(&below, r#"{"installed_on_request": "yes"}"#),
            // The kept part of this receipt is valid on its own.
            "oversized" => {
                host.file(&below, &padded(1024 * 1024 + 1));
                let good = format!("{PREFIX}/Cellar/example-good/1.0/{RECEIPT}");
                host.file(&good, &padded(1024 * 1024));
            }
            "linked" => {
                host.file("work/receipt", &valid);
                symlink(host.path("work/receipt"), &receipt).unwrap();
            }
            _ => {
                // Opening it for reading waits for a writer that never comes.
                let made = Command::new("mkfifo").arg(&receipt).status().unwrap();
                assert!(made.success(), "a named pipe exists");
            }
        }
        // A blocked read would end as a failed scope at the collector's limit.
        let scan = scan(&host);
        let bad = state(&scan, "example-tool");
        assert_eq!(bad["requested"], "unknown", "{case}");
        assert_eq!(bad["origin"], "unknown", "{case}");
        assert_eq!(bad["versions"], json!({"known": ["1.0"]}), "{case}");
        assert_eq!(state(&scan, "example-good")["requested"], "by-user");
        assert_coverage(&scan, "partial", &["items-unreadable"]);
    }
}

/// Casks from older Homebrew releases have no receipt, and some have only metadata.
#[test]
fn homebrew_incomplete_cask_keeps_the_item() {
    let host = FakeHost::new();
    fs::create_dir_all(host.path(PREFIX).join("Caskroom/example-old/3.0")).unwrap();
    let scan_old = scan(&host);
    let old = state(&scan_old, "example-old");
    assert_eq!(old["versions"], json!({"known": ["3.0"]}));
    assert_eq!(old["requested"], "unknown");
    assert_coverage(&scan_old, "partial", &["items-unreadable"]);

    let host = FakeHost::new();
    cask(&host, "example-app", "1.0", &requested());
    fs::remove_dir(host.path(PREFIX).join("Caskroom/example-app/1.0")).unwrap();
    let scan = scan(&host);
    assert_eq!(state(&scan, "example-app")["versions"], "unknown");
    assert_eq!(state(&scan, "example-app")["requested"], "by-user");
    assert_coverage(&scan, "partial", &["version-unavailable"]);
}

/// Only a receipt that says so makes an item requested by the user.
#[test]
fn homebrew_silent_receipt_claims_no_request() {
    let host = FakeHost::new();
    let dependency = json!({"installed_on_request": false, "installed_as_dependency": true});
    let cases = [
        ("a", vec![json!({})], "unknown"),
        ("b", vec![json!({"installed_on_request": null})], "unknown"),
        (
            "c",
            vec![json!({"installed_as_dependency": false})],
            "unknown",
        ),
        (
            "d",
            vec![json!({"installed_as_dependency": true})],
            "dependency",
        ),
        ("e", vec![dependency.clone()], "dependency"),
        (
            "f",
            vec![json!({"installed_on_request": false})],
            "not-requested",
        ),
        (
            "g",
            vec![json!({"installed_on_request": false, "installed_as_dependency": false})],
            "not-requested",
        ),
        (
            "h",
            vec![json!({"installed_on_request": true, "installed_as_dependency": true})],
            "by-user",
        ),
        ("i", vec![dependency.clone(), json!({})], "unknown"),
        ("j", vec![json!({}), requested()], "by-user"),
        (
            "k",
            vec![json!({"installed_on_request": false}), dependency],
            "dependency",
        ),
    ];
    for (name, receipts, _) in &cases {
        for (index, receipt) in receipts.iter().enumerate() {
            formula(&host, name, &format!("{index}.0"), receipt);
        }
    }
    cask(&host, "example-app", "1.0", &json!({}));
    let scan = scan(&host);
    for (name, receipts, expected) in &cases {
        assert_eq!(
            state(&scan, name)["requested"],
            *expected,
            "{name}: {receipts:?}"
        );
    }
    let app = state(&scan, "example-app");
    assert_eq!(app["requested"], "unknown");
    assert_eq!(app["origin"], "unknown");
    // Every receipt was read. The unknown facts are visible on the items.
    assert_coverage(&scan, "complete", &[]);
}

#[test]
fn homebrew_denied_directory_is_not_empty() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    formula(&host, "example-closed", "1.0", &requested());
    cask(&host, "example-app", "1.0", &requested());
    let prefix = host.path(PREFIX);

    let Some(rack) = Denied::new(&prefix.join("Cellar/example-closed")) else {
        return;
    };
    let one_denied = scan(&host);
    let closed = state(&one_denied, "example-closed");
    assert_eq!(closed["versions"], "unknown");
    assert_eq!(closed["requested"], "unknown");
    assert_eq!(names(&one_denied).len(), 3);
    assert_coverage(&one_denied, "partial", &["items-unreadable"]);
    drop(rack);

    let cellar = Denied::new(&prefix.join("Cellar"));
    let casks_only = scan(&host);
    assert_eq!(names(&casks_only), ["example-app"]);
    assert_coverage(&casks_only, "partial", &["access-denied"]);

    let caskroom = Denied::new(&prefix.join("Caskroom"));
    let nothing = scan(&host);
    assert_eq!(names(&nothing), [] as [&str; 0]);
    assert_coverage(&nothing, "failed", &["access-denied"]);

    drop((cellar, caskroom));
    let restored = scan(&host);
    assert_eq!(names(&restored).len(), 3, "restored access restores items");
    assert_coverage(&restored, "complete", &[]);
}

#[test]
fn homebrew_missing_prefix_is_unsupported() {
    let mut host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    host.set("HOMEBREW_PREFIX", host.path("work/prefix"));
    let missing = scan(&host);
    assert_eq!(names(&missing), [] as [&str; 0], "the variable wins");
    assert_coverage(&missing, "unsupported", &["provider-missing"]);

    fs::create_dir(host.path("work/prefix")).unwrap();
    let empty = scan(&host);
    assert_eq!(names(&empty), [] as [&str; 0]);
    assert_coverage(&empty, "complete", &[]);

    // The target may be a disk that is not mounted.
    symlink(host.path("work/absent"), host.path("work/prefix/Cellar")).unwrap();
    let dangling = scan(&host);
    assert_coverage(&dangling, "failed", &["items-unreadable"]);

    host.set("HOMEBREW_PREFIX", "relative/prefix");
    assert_eq!(names(&scan(&host)), ["example-tool"]);
}

#[test]
fn homebrew_receipt_fields_are_allowlisted() {
    let host = FakeHost::new();
    let marker = "private-marker";
    let receipt = json!({
        "installed_on_request": true,
        "homebrew_version": marker,
        "changed_files": [marker],
        "runtime_dependencies": [{"full_name": marker}],
        "source": {"tap": "example/core", "path": marker, "spec": marker},
        "built_on": {"os_version": marker},
    });
    formula(&host, "example-tool", "1.0", &receipt);
    cask(&host, "example-app", "1.0", &receipt);
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-app", "example-tool"]);
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(!report.contains(marker), "{report}");
    }
}

#[test]
fn homebrew_never_runs_brew() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    let log = host.path("calls/brew");
    let script = format!("echo ran >> '{}'", log.display());
    host.script("bin/brew", &script);
    host.script(&format!("{PREFIX}/bin/brew"), &script);
    let scan = scan(&host);
    assert_eq!(names(&scan), ["example-tool"]);
    assert_eq!(host.calls("brew"), None, "brew never runs");

    // The fake does record a call.
    let ran = Command::new(host.path("bin/brew")).status().unwrap();
    assert!(ran.success());
    assert_eq!(host.calls("brew").as_deref(), Some("ran\n"));
}

#[test]
fn homebrew_entry_limit_is_partial() {
    let host = FakeHost::new();
    cask(&host, "example-app", "1.0", &requested());
    let cellar = host.path(PREFIX).join("Cellar");
    fs::create_dir(&cellar).unwrap();
    for index in 0..20_000 {
        fs::write(cellar.join(index.to_string()), "").unwrap();
    }
    assert_coverage(&scan(&host), "complete", &[]);
    fs::write(cellar.join("20000"), "").unwrap();
    let over = scan(&host);
    assert_eq!(names(&over), ["example-app"]);
    assert_coverage(&over, "partial", &["limit-reached"]);

    // The same entries inside one formula hide some of its versions.
    fs::rename(&cellar, host.path("work/rack")).unwrap();
    fs::create_dir(&cellar).unwrap();
    fs::rename(host.path("work/rack"), cellar.join("example-tool")).unwrap();
    let rack = scan(&host);
    assert_eq!(state(&rack, "example-tool")["versions"], "unknown");
    assert_eq!(state(&rack, "example-tool")["requested"], "unknown");
    assert_coverage(&rack, "partial", &["limit-reached"]);
}

/// Only Linux file systems accept such a name.
#[cfg(target_os = "linux")]
#[test]
fn homebrew_unreadable_names_are_partial() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let bad = OsStr::from_bytes(b"example-\xff");

    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    let cellar = host.path(PREFIX).join("Cellar");
    // A file with such a name is not a formula.
    fs::write(cellar.join(bad), "").unwrap();
    assert_coverage(&scan(&host), "complete", &[]);

    fs::remove_file(cellar.join(bad)).unwrap();
    fs::create_dir(cellar.join(bad)).unwrap();
    let formula_name = scan(&host);
    assert_eq!(names(&formula_name), ["example-tool"]);
    assert_coverage(&formula_name, "partial", &["items-unreadable"]);

    fs::rename(cellar.join(bad), cellar.join("example-tool").join(bad)).unwrap();
    let version = scan(&host);
    assert_eq!(
        state(&version, "example-tool")["versions"],
        "unknown",
        "a shorter version list would look like a removal"
    );
    assert_coverage(&version, "partial", &["items-unreadable"]);
}

const TOOLCHAINS: &str = "home/.rustup/toolchains";
const INSTALLS: &str = "home/.local/share/mise/installs";
const STABLE: &str = "stable-x86_64-unknown-linux-gnu";
const RUSTC: &str = "echo 'rustc 1.90.0 (0000000 2026-01-01)'";

/// A script that writes its arguments to `calls/NAME` and then runs `body`.
fn recording(host: &FakeHost, name: &str, body: &str) -> String {
    let log = host.path("calls").join(name);
    format!("echo \"$*\" >> '{}'\n{body}", log.display())
}

fn rustc(host: &FakeHost, toolchain: &str, body: &str) {
    host.script(&format!("{TOOLCHAINS}/{toolchain}/bin/rustc"), body);
}

fn mise(host: &FakeHost, tool: &str, version: &str) {
    fs::create_dir_all(host.path(INSTALLS).join(tool).join(version)).unwrap();
}

/// The state of an item whose provider states only versions.
fn only_versions(versions: &Value) -> Value {
    json!({
        "kind": "package",
        "versions": versions,
        "requested": "unknown",
        "origin": "unknown",
    })
}

#[test]
fn runtime_rustup_toolchains() {
    let mut host = FakeHost::new();
    rustc(&host, STABLE, &recording(&host, "rustc", RUSTC));
    rustc(&host, "1.89.0-example", "echo 'rustc 1.89.0'");
    // Rustup keeps no toolchain in a file or a hidden directory.
    host.file(&format!("{TOOLCHAINS}/example-file"), "");
    fs::create_dir(host.path(TOOLCHAINS).join(".example-hidden")).unwrap();
    let scan = host.scan(Collector::Rustup);
    let stable = scan
        .rows("items")
        .iter()
        .find(|item| item["name"] == STABLE);
    assert_eq!(
        stable.map(|item| &item["state"]["versions"]),
        Some(&json!({"known": ["1.90.0"]})),
        "the stable toolchain has its real version"
    );
    assert_eq!(names(&scan), ["1.89.0-example", STABLE]);
    for (item, version) in scan.rows("items").iter().zip(["1.89.0", "1.90.0"]) {
        assert_eq!(item["class"], "language-runtimes");
        assert_eq!(item["scope"], "user");
        assert_eq!(item["slot"], Value::Null);
        assert_eq!(item["state"], only_versions(&json!({"known": [version]})));
    }
    assert_coverage(&scan, "complete", &[]);
    // Once for each report format.
    assert_eq!(
        host.calls("rustc").as_deref(),
        Some("--version\n--version\n")
    );

    fs::rename(host.path("home/.rustup"), host.path("work/rustup")).unwrap();
    host.set("RUSTUP_HOME", host.path("work/rustup"));
    assert_eq!(names(&host.scan(Collector::Rustup)).len(), 2);
    host.set("RUSTUP_HOME", "relative/rustup");
    let relative = host.scan(Collector::Rustup);
    assert_coverage(&relative, "unsupported", &["provider-missing"]);
}

#[test]
fn runtime_linked_toolchain_is_not_run() {
    let host = FakeHost::new();
    let script = recording(&host, "linked", RUSTC);
    host.script("work/private-target/bin/rustc", &script);
    fs::create_dir_all(host.path(TOOLCHAINS)).unwrap();
    let toolchains = host.path(TOOLCHAINS);
    symlink(
        host.path("work/private-target"),
        toolchains.join("example-linked"),
    )
    .unwrap();
    let linked = host.scan(Collector::Rustup);
    assert_eq!(
        state(&linked, "example-linked"),
        &only_versions(&json!("unknown"))
    );
    assert_eq!(names(&linked).len(), 1);
    // The toolchain was seen. Its version is left out on purpose.
    assert_coverage(&linked, "complete", &[]);

    // A real toolchain can hold links too, for example to the proxies of rustup.
    let target = host.path("work/private-target/bin");
    fs::create_dir_all(toolchains.join("example-bin")).unwrap();
    symlink(&target, toolchains.join("example-bin/bin")).unwrap();
    fs::create_dir_all(toolchains.join("example-rustc/bin")).unwrap();
    symlink(
        target.join("rustc"),
        toolchains.join("example-rustc/bin/rustc"),
    )
    .unwrap();
    let inner = host.scan(Collector::Rustup);
    for name in ["example-bin", "example-linked", "example-rustc"] {
        assert_eq!(state(&inner, name)["versions"], "unknown", "{name}");
    }
    assert_coverage(&inner, "partial", &["version-unavailable"]);

    assert_eq!(host.calls("linked"), None, "a linked compiler never runs");
    for scan in [&linked, &inner] {
        for report in [&scan.text, &scan.json.to_string()] {
            assert!(!report.contains("private-target"), "{report}");
        }
    }
}

#[test]
fn runtime_mise_versions() {
    let mut host = FakeHost::new();
    for (tool, version) in [
        ("node", "24.2.0"),
        ("node", "22.9.0"),
        ("npm-example", "1.0"),
        ("python", "3.14.1"),
        ("go", "1.0"),
        ("java", "1.0"),
        ("ruby", "1.0"),
        ("deno", "1.0"),
        ("bun", "1.0"),
        ("node-example", "1.0"),
    ] {
        mise(&host, tool, version);
    }
    let installs = host.path(INSTALLS);
    symlink("./24.2.0", installs.join("node/latest")).unwrap();
    symlink("node", installs.join("example-alias")).unwrap();
    host.file(&format!("{INSTALLS}/node/.example-backend"), "");
    // Nothing is installed here any more.
    fs::create_dir(installs.join("example-removed")).unwrap();
    let scan = host.scan(Collector::Mise);
    assert_eq!(
        state(&scan, "node"),
        &only_versions(&json!({"known": ["22.9.0", "24.2.0"]})),
        "a link is not a version"
    );
    let classes: Vec<_> = scan
        .rows("items")
        .iter()
        .map(|item| {
            assert_eq!(item["scope"], "user");
            assert_eq!(item["slot"], Value::Null);
            (
                item["class"].as_str().unwrap(),
                item["name"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        classes,
        [
            ("language-runtimes", "bun"),
            ("language-runtimes", "deno"),
            ("language-runtimes", "go"),
            ("language-runtimes", "java"),
            ("language-runtimes", "node"),
            ("language-runtimes", "python"),
            ("language-runtimes", "ruby"),
            ("development-tools", "node-example"),
            ("development-tools", "npm-example"),
        ]
    );
    assert_coverage(&scan, "complete", &[]);

    // The variables win in this order, and a relative path is ignored.
    host.file("work/data/mise/installs/example-data/1.0/example", "");
    host.file("work/mise/installs/example-mise/1.0/example", "");
    host.set("XDG_DATA_HOME", host.path("work/data"));
    assert_eq!(names(&host.scan(Collector::Mise)), ["example-data"]);
    host.set("MISE_DATA_DIR", "relative/mise");
    assert_eq!(names(&host.scan(Collector::Mise)), ["example-data"]);
    host.set("MISE_DATA_DIR", host.path("work/mise"));
    assert_eq!(names(&host.scan(Collector::Mise)), ["example-mise"]);
}

/// A version can be linked to a directory that another tool manages.
#[test]
fn runtime_mise_links_that_lead_elsewhere_are_partial() {
    for (link, versions) in [
        ("example-linked", json!({"known": ["24.2.0"]})),
        ("node/system", json!("unknown")),
    ] {
        for target in ["work", "work/absent"] {
            let host = FakeHost::new();
            mise(&host, "node", "24.2.0");
            let installs = host.path(INSTALLS);
            symlink("./24.2.0", installs.join("node/latest")).unwrap();
            assert_coverage(&host.scan(Collector::Mise), "complete", &[]);
            symlink(host.path(target), installs.join(link)).unwrap();
            let scan = host.scan(Collector::Mise);
            assert_eq!(
                scan.coverage()["status"],
                "partial",
                "a link that leads elsewhere lowers the coverage: {link} to {target}"
            );
            assert_coverage(&scan, "partial", &["items-unreadable"]);
            assert_eq!(names(&scan), ["node"]);
            assert_eq!(state(&scan, "node")["versions"], versions, "{link}");
        }
    }
}

/// An alias stays behind when its version is removed. Nothing is installed there.
#[test]
fn runtime_mise_alias_of_a_removed_version_is_ignored() {
    let host = FakeHost::new();
    mise(&host, "node", "24.2.0");
    let installs = host.path(INSTALLS);
    symlink("./22.1.0", installs.join("node/22")).unwrap();
    symlink("22", installs.join("node/lts")).unwrap();
    fs::create_dir_all(installs.join("example-removed")).unwrap();
    symlink("./1.0", installs.join("example-removed/latest")).unwrap();
    let scan = host.scan(Collector::Mise);
    assert_eq!(
        scan.coverage()["status"],
        "complete",
        "an alias without a version hides nothing"
    );
    assert_eq!(names(&scan), ["node"]);
    assert_eq!(
        state(&scan, "node")["versions"],
        json!({"known": ["24.2.0"]})
    );

    // The same kind of link out of the directory can stand for something that is only away.
    symlink("../../absent", installs.join("node/20")).unwrap();
    let scan = host.scan(Collector::Mise);
    assert_coverage(&scan, "partial", &["items-unreadable"]);
}

/// Hidden entries are not listed, so a link to one is no second name for something listed.
#[test]
fn homebrew_link_to_a_hidden_entry_is_partial() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    formula(&host, ".example-hidden", "1.0", &requested());
    let link = host.path(PREFIX).join("Cellar/example-moved");
    symlink(".example-hidden", link).unwrap();
    let scan = scan(&host);
    assert_eq!(
        scan.coverage()["status"],
        "partial",
        "a link to an entry that is not listed lowers the coverage"
    );
    assert_coverage(&scan, "partial", &["items-unreadable"]);
    assert_eq!(names(&scan), ["example-tool"]);
}

/// Only a second name of a listed directory hides nothing.
#[test]
fn homebrew_link_that_is_no_second_name_is_partial() {
    for target in [".", "example-tool/1.0", "example-file", ".example-removed"] {
        let host = FakeHost::new();
        formula(&host, "example-tool", "1.0", &requested());
        host.file(&format!("{PREFIX}/Cellar/example-file"), "");
        let link = host.path(PREFIX).join("Cellar/example-link");
        symlink(target, link).unwrap();
        let scan = scan(&host);
        assert_eq!(names(&scan), ["example-tool"]);
        assert_eq!(scan.coverage()["status"], "partial", "a link to {target}");
        assert_coverage(&scan, "partial", &["items-unreadable"]);
    }
}

/// A receipt that names no tap, or could not be read, may belong to another one.
#[test]
fn homebrew_unread_receipt_leaves_the_origin_unknown() {
    let host = FakeHost::new();
    formula(&host, "example-tool", "1.0", &requested());
    formula(&host, "example-tool", "2.0", &requested());
    assert_eq!(
        state(&scan(&host), "example-tool")["origin"],
        json!({"known": "example/core"})
    );
    let receipt = format!("{PREFIX}/Cellar/example-tool/2.0/{RECEIPT}");
    host.file(&receipt, "{}");
    let silent = scan(&host);
    assert_eq!(state(&silent, "example-tool")["origin"], "unknown");
    assert_coverage(&silent, "complete", &[]);
    host.file(&receipt, "{");
    let scan = scan(&host);
    assert_eq!(state(&scan, "example-tool")["origin"], "unknown");
    assert_coverage(&scan, "partial", &["items-unreadable"]);
}

/// The data of a tool can be on a disk that is not mounted.
#[test]
fn runtime_behind_a_broken_link_is_failed() {
    for (collector, link) in [
        (Collector::Rustup, "home/.rustup"),
        (Collector::Mise, "home/.local/share/mise"),
        (Collector::Mise, "home/.local"),
    ] {
        let host = FakeHost::new();
        let path = host.path(link);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        symlink(host.path("work/disk"), path).unwrap();
        assert_coverage(&host.scan(collector), "failed", &["items-unreadable"]);
        fs::create_dir(host.path("work/disk")).unwrap();
        let scan = host.scan(collector);
        assert_coverage(&scan, "unsupported", &["provider-missing"]);
    }
}

/// Version managers can keep their data outside the home.
#[test]
fn runtime_managers_outside_the_home_are_never_run() {
    for (name, value, below) in [
        ("MISE_DATA_DIR", "work/data", "work/data/shims"),
        ("XDG_DATA_HOME", "work/data", "work/data/mise/shims"),
        (
            "RUSTUP_HOME",
            "work/data",
            "work/data/toolchains/example/bin",
        ),
    ] {
        let mut host = FakeHost::new();
        let script = recording(&host, "shim", "echo v24.2.0");
        host.script(&format!("{below}/node"), &script);
        host.set("PATH", host.path(below));
        assert_eq!(names(&host.scan(Collector::Node)), ["node"], "control");
        fs::remove_file(host.path("calls/shim")).unwrap();
        host.set(name, host.path(value));
        let scan = host.scan(Collector::Node);
        assert_eq!(host.calls("shim"), None, "nothing below {name} runs");
        assert_coverage(&scan, "unsupported", &["provider-missing"]);
    }
}

#[test]
fn runtime_mise_unreadable_tool_is_partial() {
    let host = FakeHost::new();
    mise(&host, "node", "24.2.0");
    mise(&host, "python", "3.14.1");
    let Some(_denied) = Denied::new(&host.path(INSTALLS).join("node")) else {
        return;
    };
    let scan = host.scan(Collector::Mise);
    assert_eq!(state(&scan, "node")["versions"], "unknown");
    assert_eq!(
        state(&scan, "python")["versions"],
        json!({"known": ["3.14.1"]})
    );
    assert_coverage(&scan, "partial", &["items-unreadable"]);
}

/// Only Linux file systems accept such a name.
#[cfg(target_os = "linux")]
#[test]
fn runtime_unreadable_names_are_partial() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let bad = OsStr::from_bytes(b"example-\xff");

    let host = FakeHost::new();
    rustc(&host, STABLE, RUSTC);
    mise(&host, "node", "24.2.0");
    fs::create_dir(host.path(INSTALLS).join("node").join(bad)).unwrap();
    let tool = host.scan(Collector::Mise);
    assert_eq!(state(&tool, "node")["versions"], "unknown");
    assert_coverage(&tool, "partial", &["items-unreadable"]);

    let toolchain = host.path(TOOLCHAINS).join(bad);
    symlink(host.path("work"), &toolchain).unwrap();
    let linked = host.scan(Collector::Rustup);
    assert_eq!(names(&linked), [STABLE]);
    assert_coverage(&linked, "partial", &["items-unreadable"]);
    fs::remove_file(&toolchain).unwrap();
    fs::create_dir(&toolchain).unwrap();
    let real = host.scan(Collector::Rustup);
    assert_eq!(names(&real), [STABLE]);
    assert_coverage(&real, "partial", &["items-unreadable"]);
}

#[test]
fn runtime_python_and_node_versions() {
    let host = FakeHost::new();
    host.script(
        "bin/python3",
        &recording(&host, "python", "echo 'Python 3.14.1'"),
    );
    host.script("bin/node", &recording(&host, "node", "echo v24.2.0"));
    for (collector, name, version) in [
        (Collector::Python, "python", "3.14.1"),
        (Collector::Node, "node", "24.2.0"),
    ] {
        let scan = host.scan(collector);
        assert_eq!(names(&scan), [name]);
        let item = &scan.rows("items")[0];
        assert_eq!(item["class"], "language-runtimes");
        assert_eq!(item["scope"], "system");
        assert_eq!(item["slot"], Value::Null);
        assert_eq!(item["state"], only_versions(&json!({"known": [version]})));
        assert_coverage(&scan, "complete", &[]);
        assert_eq!(host.calls(name).as_deref(), Some("--version\n--version\n"));
    }
}

#[test]
fn runtime_unparsed_version_keeps_the_item() {
    for (collector, path, name, prefix) in [
        (Collector::Node, "bin/node".to_owned(), "node", "v"),
        (Collector::Python, "bin/python3".into(), "python", "Python "),
        (
            Collector::Rustup,
            format!("{TOOLCHAINS}/{STABLE}/bin/rustc"),
            STABLE,
            "rustc ",
        ),
    ] {
        for text in [
            "private marker".to_owned(),
            String::new(),
            prefix.to_owned(),
            "1.0.0".to_owned(),
            format!("{prefix}next"),
            format!(" {prefix}1.0.0"),
            format!("{prefix}1.0.0\nprivate marker"),
            format!("private marker\n{prefix}1.0.0"),
            format!("{prefix}1.0.0\\377"),
        ] {
            let host = FakeHost::new();
            host.script(&path, &format!("printf '{}\\n'", text.replace('\n', "\\n")));
            let scan = host.scan(collector);
            assert_eq!(names(&scan), [name], "{text:?}");
            assert_eq!(state(&scan, name)["versions"], "unknown", "{text:?}");
            assert_coverage(&scan, "partial", &["malformed-output"]);
            for report in [&scan.text, &scan.json.to_string()] {
                assert!(!report.contains("private marker"), "{report}");
            }
        }
        // The control: the same script with a valid line.
        let host = FakeHost::new();
        host.script(&path, &format!("echo '{prefix}1.0.0'"));
        let scan = host.scan(collector);
        assert_eq!(state(&scan, name)["versions"], json!({"known": ["1.0.0"]}));
        assert_coverage(&scan, "complete", &[]);
    }
}

#[test]
fn runtime_failed_call_keeps_the_item() {
    for (body, reason) in [
        ("echo v24.2.0; exit 1", "provider-error"),
        ("echo v24.2.0; printf '%4194304s' ''", "output-limit"),
        ("echo v24.2.0; exec /bin/sleep 30", "timed-out"),
    ] {
        let host = FakeHost::new();
        host.script("bin/node", body);
        let scan = host.scan_within(Collector::Node, Duration::from_secs(1));
        assert_eq!(names(&scan), ["node"]);
        assert_eq!(state(&scan, "node")["versions"], "unknown");
        assert_coverage(&scan, "partial", &[reason]);
    }
}

/// The hung toolchain comes first and has the real limits, so that it also shows how much time
/// is left for the others.
#[test]
fn runtime_failed_toolchain_keeps_the_others() {
    let host = FakeHost::new();
    rustc(&host, "a-hung", &format!("{RUSTC}; exec /bin/sleep 30"));
    fs::create_dir_all(host.path(TOOLCHAINS).join("b-empty")).unwrap();
    rustc(&host, STABLE, RUSTC);
    let scan = host.scan(Collector::Rustup);
    assert_eq!(names(&scan), ["a-hung", "b-empty", STABLE]);
    assert_eq!(state(&scan, "a-hung")["versions"], "unknown");
    assert_eq!(state(&scan, "b-empty")["versions"], "unknown");
    assert_eq!(
        state(&scan, STABLE)["versions"],
        json!({"known": ["1.90.0"]}),
        "the healthy toolchain keeps its version"
    );
    assert_coverage(&scan, "partial", &["timed-out", "version-unavailable"]);
}

#[test]
fn runtime_managers_are_never_run() {
    let mut host = FakeHost::new();
    rustc(&host, STABLE, RUSTC);
    mise(&host, "node", "24.2.0");
    let managers = ["mise", "rustup", "cargo", "rustc"];
    for name in managers {
        let script = recording(&host, name, "echo 'rustc 0.0.1'");
        host.script(&format!("bin/{name}"), &script);
        host.script(&format!("home/.cargo/bin/{name}"), &script);
    }
    let shims = "home/.local/share/mise/shims";
    for (name, version) in [("node", "v0.0.1"), ("python3", "Python 0.0.1")] {
        let script = recording(&host, "shim", &format!("echo '{version}'"));
        host.script(&format!("{shims}/{name}"), &script);
        host.script(&format!("{INSTALLS}/node/24.2.0/bin/{name}"), &script);
    }
    let path = [
        host.path(shims),
        host.path(INSTALLS).join("node/24.2.0/bin"),
        host.path("home/.cargo/bin"),
        host.path("bin"),
    ];
    host.set("PATH", std::env::join_paths(path).unwrap());

    let rustup = host.scan(Collector::Rustup);
    let mise = host.scan(Collector::Mise);
    let python = host.scan(Collector::Python);
    let node = host.scan(Collector::Node);
    for name in managers.into_iter().chain(["shim"]) {
        assert_eq!(host.calls(name), None, "{name} never runs");
    }
    assert_eq!(
        state(&rustup, STABLE)["versions"],
        json!({"known": ["1.90.0"]})
    );
    assert_eq!(names(&mise), ["node"]);
    for shimmed in [&python, &node] {
        assert_eq!(names(shimmed), [] as [&str; 0]);
        assert_coverage(shimmed, "unsupported", &["provider-missing"]);
    }

    // The fakes do record a call.
    for (path, name) in [("bin/mise", "mise"), (&format!("{shims}/node"), "shim")] {
        let ran = Command::new(host.path(path)).status().unwrap();
        assert!(ran.success());
        assert!(host.calls(name).is_some());
    }
}

#[test]
fn runtime_missing_and_denied() {
    let host = FakeHost::new();
    for collector in [
        Collector::Rustup,
        Collector::Mise,
        Collector::Python,
        Collector::Node,
    ] {
        let scan = host.scan(collector);
        assert_eq!(names(&scan), [] as [&str; 0]);
        assert_coverage(&scan, "unsupported", &["provider-missing"]);
    }

    rustc(&host, STABLE, RUSTC);
    mise(&host, "node", "24.2.0");
    for (collector, directory) in [(Collector::Rustup, TOOLCHAINS), (Collector::Mise, INSTALLS)] {
        let readable = host.scan(collector);
        assert_eq!(names(&readable).len(), 1);
        let directory = host.path(directory);
        for denied in [&*directory, directory.parent().unwrap()] {
            let Some(denied) = Denied::new(denied) else {
                return;
            };
            let scan = host.scan(collector);
            assert_eq!(names(&scan), [] as [&str; 0]);
            assert_coverage(&scan, "failed", &["access-denied"]);
            drop(denied);
            let restored = host.scan(collector);
            assert_eq!(restored.json["digest"], readable.json["digest"]);
        }
    }

    // The home may be on a disk that is not mounted.
    fs::rename(host.path("home"), host.path("work/home")).unwrap();
    for collector in [Collector::Rustup, Collector::Mise] {
        assert_coverage(&host.scan(collector), "failed", &["home-unknown"]);
    }
}
