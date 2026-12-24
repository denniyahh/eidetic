use crate::records::live::Collector;
use crate::scan::tests::Scan;
use crate::scan::tests::support::{Denied, FakeHost};
use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::symlink;
use std::process::Command;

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
