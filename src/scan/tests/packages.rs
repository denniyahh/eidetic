use super::SPECS;
use crate::records::CoverageStatus;
use crate::records::live::Collector;
use crate::scan::coverage::CoverageReason;
use crate::scan::engine::Budget;
use crate::scan::tests::Scan;
use crate::scan::tests::support::FakeHost;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

const RPM_ROWS: &str = "example-tool\t0:2.0.1-3\tx86_64\nexample-local\t1:1.2.3-1\tx86_64";

fn status(requested: &[&str], local: &[&str], removals: &[&str]) -> String {
    json!({
        "deployments": [
            {"booted": false},
            {
                "booted": true,
                "requested-packages": requested,
                "requested-local-packages": local,
                "requested-base-removals": removals,
                "packages": [{"unapproved": "private marker"}],
            },
        ],
        "transaction": null,
    })
    .to_string()
}

/// A script that prints `text`, which holds no single quote.
fn print(text: &str) -> String {
    format!("printf '%s\\n' '{text}'")
}

/// A script that writes its arguments to `calls/NAME`, one on each line.
fn record(host: &FakeHost, name: &str) -> String {
    let log = host.path("calls").join(name);
    format!("printf '%s\\n' \"$@\" > '{}'", log.display())
}

/// A host with a fake rpm-ostree that prints `status` and a fake rpm that runs `rpm`.
fn host(status: &str, rpm: &str) -> FakeHost {
    let host = FakeHost::new();
    host.script("bin/rpm-ostree", &print(status));
    host.script("bin/rpm", rpm);
    host
}

fn item<'a>(scan: &'a Scan, name: &str) -> &'a Value {
    scan.rows("items")
        .iter()
        .find(|item| item["name"] == name)
        .unwrap_or_else(|| panic!("{name} is listed\n{}", scan.text))
}

fn assert_coverage(scan: &Scan, status: &str, reasons: &[&str]) {
    let row = scan.coverage();
    assert_eq!(row["status"], status, "{}", scan.text);
    assert_eq!(row["reasons"], json!(reasons), "{}", scan.text);
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(!report.contains("private marker"), "{report}");
    }
}

#[test]
fn rpm_ostree_reports_requested_layers() {
    let status = status(
        &["example-tool"],
        &["example-local-1.2.3-1.x86_64"],
        &["example-base"],
    );
    let host = host(&status, "");
    host.script(
        "bin/rpm",
        &format!("{}; {}", record(&host, "rpm"), print(RPM_ROWS)),
    );
    let scan = host.scan(Collector::RpmOstree);

    let names: Vec<_> = scan
        .rows("items")
        .iter()
        .map(|item| &item["name"])
        .collect();
    assert!(
        names.contains(&&json!("example-tool")),
        "the requested layer is listed"
    );
    assert_eq!(names, ["example-base", "example-local", "example-tool"]);
    for item in scan.rows("items") {
        assert_eq!(item["class"], "packages");
        assert_eq!(item["scope"], "system");
    }
    assert_eq!(
        item(&scan, "example-tool")["state"],
        json!({
            "kind": "package",
            "versions": {"known": ["0:2.0.1-3"]},
            "requested": "by-user",
            "origin": {"known": "layered"},
        })
    );
    assert_eq!(item(&scan, "example-tool")["slot"], Value::Null);
    assert_eq!(
        item(&scan, "example-local")["state"],
        json!({
            "kind": "package",
            "versions": {"known": ["1:1.2.3-1"]},
            "requested": "by-user",
            "origin": {"known": "local"},
        })
    );
    let removal = item(&scan, "example-base");
    assert_eq!(removal["slot"], "base-removal");
    assert_eq!(removal["state"]["versions"], "unknown");
    assert_eq!(removal["state"]["requested"], "by-user");
    assert_eq!(removal["state"]["origin"], json!({"known": "base-image"}));
    assert_coverage(&scan, "complete", &[]);

    let calls = host.calls("rpm").expect("rpm ran");
    let args: Vec<_> = calls.lines().collect();
    assert_eq!(
        args,
        [
            "-q",
            "--qf",
            r"%{NAME}\t%{EPOCHNUM}:%{VERSION}-%{RELEASE}\t%{ARCH}\n",
            "--",
            "example-tool",
            "example-local",
        ]
    );
}

#[test]
fn rpm_ostree_local_package_upgrade_keeps_identity() {
    for version in ["1.2.3-1", "1.3.0-1"] {
        let entry = format!("example-local-{version}.x86_64");
        let row = format!("example-local\t0:{version}\tx86_64");
        let scan = host(&status(&[], &[&entry], &[]), &print(&row)).scan(Collector::RpmOstree);
        assert_eq!(scan.rows("items").len(), 1, "{}", scan.text);
        let item = &scan.rows("items")[0];
        assert_eq!(item["name"], "example-local", "the name has no version");
        assert_eq!(
            item["state"]["versions"],
            json!({"known": [format!("0:{version}")]})
        );
    }
}

/// Splitting such an entry anyway would invent a name.
#[test]
fn rpm_ostree_unsplittable_local_package_is_partial() {
    for entry in [
        "example-local-1.2.3-1",
        "example-local-1.2.3",
        "example-local-1.x-1",
        "example--1.x86_64",
        "example-1-.x86_64",
        "example",
    ] {
        let status = status(&["example-tool"], &[entry], &[]);
        let scan = host(&status, &print(RPM_ROWS)).scan(Collector::RpmOstree);
        assert_eq!(item(&scan, entry)["state"]["versions"], "unknown");
        assert_eq!(item(&scan, entry)["state"]["requested"], "by-user");
        assert_eq!(
            item(&scan, "example-tool")["state"]["versions"],
            json!({"known": ["0:2.0.1-3"]})
        );
        assert_coverage(&scan, "partial", &["items-unreadable"]);
    }

    let nameless = status(&["example-tool"], &["-1.2.3-1.x86_64"], &[]);
    let scan = host(&nameless, &print(RPM_ROWS)).scan(Collector::RpmOstree);
    let reasons = ["items-unreadable", "identifier-withheld"];
    assert_coverage(&scan, "partial", &reasons);
}

#[test]
fn rpm_ostree_unknown_name_keeps_item() {
    let rpm = format!(
        "{}; {}; exit 1",
        print("package example-capability is not installed"),
        print(RPM_ROWS)
    );
    let status = status(&["example-capability", "example-tool"], &[], &[]);
    let scan = host(&status, &rpm).scan(Collector::RpmOstree);
    assert_eq!(
        item(&scan, "example-capability")["state"]["versions"],
        "unknown"
    );
    assert_eq!(
        item(&scan, "example-tool")["state"]["versions"],
        json!({"known": ["0:2.0.1-3"]})
    );
    assert_coverage(&scan, "complete", &[]);
}

#[test]
fn rpm_ostree_missing_rpm_is_partial() {
    let host = FakeHost::new();
    let status = status(&["example-tool"], &["example-local-1.2.3-1.x86_64"], &[]);
    host.script("bin/rpm-ostree", &print(&status));
    let scan = host.scan(Collector::RpmOstree);
    for name in ["example-tool", "example-local"] {
        assert_eq!(item(&scan, name)["state"]["versions"], "unknown");
        assert_eq!(item(&scan, name)["state"]["requested"], "by-user");
    }
    assert_coverage(&scan, "partial", &["version-unavailable"]);
}

/// rpm exits 1 for an unknown name and for a broken database. Only the first explains why a
/// version is missing.
#[test]
fn rpm_ostree_unexplained_missing_version_is_partial() {
    for rpm in [
        "echo 'private marker' >&2; exit 1".to_owned(),
        "echo 'private marker'".to_owned(),
        format!("{}; exit 2", print(RPM_ROWS)),
    ] {
        let scan = host(&status(&["example-tool"], &[], &[]), &rpm).scan(Collector::RpmOstree);
        assert_eq!(item(&scan, "example-tool")["state"]["versions"], "unknown");
        assert_coverage(&scan, "partial", &["version-unavailable"]);
    }
}

#[test]
fn rpm_ostree_unsafe_name_never_reaches_rpm() {
    let host = host(&status(&["--example=1", "example-tool"], &[], &[]), "");
    host.script(
        "bin/rpm",
        &format!("{}; {}", record(&host, "rpm"), print(RPM_ROWS)),
    );
    let scan = host.scan(Collector::RpmOstree);
    let calls = host.calls("rpm").expect("rpm ran");
    let names: Vec<_> = calls.lines().skip_while(|arg| *arg != "--").collect();
    assert_eq!(names, ["--", "example-tool"]);
    assert_coverage(&scan, "partial", &["identifier-withheld"]);
}

#[test]
fn rpm_ostree_failures_are_typed() {
    let valid = status(&["example-tool"], &[], &[]);
    let assert_no_items = |scan: &Scan, status: &str, reason: &str| {
        assert_coverage(scan, status, &[reason]);
        assert_eq!(scan.rows("items"), [] as [Value; 0], "{}", scan.text);
    };

    let missing = FakeHost::new();
    missing.script("bin/rpm", &print(RPM_ROWS));
    let scan = missing.scan(Collector::RpmOstree);
    assert_no_items(&scan, "unsupported", "provider-missing");

    let refuses = format!("{}; echo 'private marker' >&2; exit 1", print(&valid));
    let other_system = host("", &print(RPM_ROWS));
    other_system.script("bin/rpm-ostree", &refuses);
    let scan = other_system.scan(Collector::RpmOstree);
    assert_no_items(&scan, "unsupported", "provider-missing");
    other_system.file("system/run/ostree-booted", "");
    let scan = other_system.scan(Collector::RpmOstree);
    assert_no_items(&scan, "failed", "provider-error");

    let deployment = |booted: bool, requested: Value| {
        json!({"deployments": [{
            "booted": booted,
            "requested-packages": requested,
            "requested-local-packages": [],
            "requested-base-removals": [],
        }]})
        .to_string()
    };
    let absent_array =
        json!({"deployments": [{"booted": true, "requested-packages": ["example-tool"]}]});
    for output in [
        valid[..valid.len() - 1].to_owned(),
        String::new(),
        json!({"deployments": []}).to_string(),
        deployment(false, json!(["example-tool"])),
        deployment(true, json!(["example-tool", 7])),
        deployment(true, Value::Null),
        absent_array.to_string(),
    ] {
        let scan = host(&output, &print(RPM_ROWS)).scan(Collector::RpmOstree);
        assert_no_items(&scan, "failed", "malformed-output");
    }

    // The kept part of this output is valid on its own.
    let oversized = host("", &print(RPM_ROWS));
    oversized.script(
        "bin/rpm-ostree",
        &format!("{}; printf '%4194304s' ''; exit 0", print(&valid)),
    );
    let scan = oversized.scan(Collector::RpmOstree);
    assert_no_items(&scan, "failed", "output-limit");

    let hung = host("", &print(RPM_ROWS));
    hung.script(
        "bin/rpm-ostree",
        &format!("{}; exec /bin/sleep 30", print(&valid)),
    );
    let scan = hung.scan_within(Collector::RpmOstree, Duration::from_millis(500));
    assert_no_items(&scan, "failed", "timed-out");
}

/// A background process can hold the pipes open after the tool has exited. What the tool
/// wrote counts only when it exited with success and the output is whole.
#[test]
fn rpm_ostree_held_output_needs_success() {
    // Without a requested package there is no rpm call, which would find no time left.
    let valid = status(&[], &[], &["example-base"]);
    for (output, exit, expected) in [
        (&valid[..], 0, (CoverageStatus::Complete, None, 1)),
        (
            &valid[..],
            3,
            (
                CoverageStatus::Failed,
                Some(CoverageReason::ProviderError),
                0,
            ),
        ),
        (
            &valid[..valid.len() - 1],
            0,
            (
                CoverageStatus::Failed,
                Some(CoverageReason::MalformedOutput),
                0,
            ),
        ),
    ] {
        let host = host("", "");
        host.file("system/run/ostree-booted", "");
        host.script(
            "bin/rpm-ostree",
            &format!("{}; /bin/sleep 30 & exit {exit}", print(output)),
        );
        let budget = Budget::start(Duration::from_secs(2));
        let (status, reasons, items) = (SPECS[0].collect)(&host.env(), &budget).into_parts();
        assert!(
            budget.allow(Duration::MAX).is_err(),
            "the background process held the output until the limit"
        );
        let (expected, reason, count) = expected;
        assert_eq!(status, expected, "exit {exit}");
        assert_eq!(reasons, reason.into_iter().collect::<BTreeSet<_>>());
        assert_eq!(items.len(), count);
    }
}

/// Output at a limit is whole. One more byte is not, on either stream.
#[test]
fn tool_boundary_flags_output_over_its_limit() {
    const STDOUT: usize = 4 * 1024 * 1024;
    const STDERR: usize = 64 * 1024;
    let valid = status(&[], &[], &["example-base"]);
    for (stdout, stderr, expected, reasons) in [
        (STDOUT, STDERR, "complete", &[][..]),
        (STDOUT + 1, 0, "failed", &["output-limit"][..]),
        (0, STDERR + 1, "failed", &["output-limit"][..]),
    ] {
        let host = host("", "");
        let padding = stdout.saturating_sub(valid.len());
        let script = format!(
            "printf '%s' '{valid}'; printf '%{padding}s' ''; printf '%{stderr}s' '' >&2; exit 0"
        );
        host.script("bin/rpm-ostree", &script);
        let scan = host.scan(Collector::RpmOstree);
        assert_coverage(&scan, expected, reasons);
    }
}

/// Distributions link a tool to its versioned name.
#[test]
fn tool_boundary_accepts_a_versioned_name() {
    let host = FakeHost::new();
    host.script("bin/rpm-ostree-2.0", &print(&status(&[], &[], &[])));
    std::os::unix::fs::symlink(host.path("bin/rpm-ostree-2.0"), host.path("bin/rpm-ostree"))
        .unwrap();
    assert_coverage(&host.scan(Collector::RpmOstree), "complete", &[]);
}

#[test]
fn tool_boundary_child_sees_no_host_context() {
    // Cargo sets this for every test process.
    let marker = "CARGO_MANIFEST_DIR";
    assert!(
        std::env::var_os(marker).is_some(),
        "the parent has a marker"
    );
    let mut host = host("", "");
    host.set("XDG_RUNTIME_DIR", host.path("work"));
    host.set("XDG_DATA_HOME", host.path("work"));
    let log = |name: &str| host.path("calls").join(name).display().to_string();
    let script = format!(
        "{}; pwd -P > '{}'; export -p > '{}'; {}",
        record(&host, "arguments"),
        log("directory"),
        log("environment"),
        print(&status(&[], &[], &[])),
    );
    host.script("bin/rpm-ostree", &script);
    let scan = host.scan(Collector::RpmOstree);
    assert_coverage(&scan, "complete", &[]);
    assert_eq!(scan.rows("items"), [] as [Value; 0]);

    assert_eq!(
        host.calls("arguments").as_deref(),
        Some("status\n--json\n--booted\n")
    );
    assert_eq!(host.calls("directory").as_deref(), Some("/\n"));
    let environment = host.calls("environment").expect("the tool ran");
    let names: BTreeSet<_> = environment
        .lines()
        .filter_map(|line| line.strip_prefix("export "))
        .map(|line| line.split('=').next().unwrap_or(line))
        // The shell sets these itself.
        .filter(|name| !["PWD", "OLDPWD", "SHLVL", "_"].contains(name))
        .collect();
    assert!(!names.contains(marker), "{environment}");
    assert_eq!(
        names,
        BTreeSet::from([
            "GH_NO_UPDATE_NOTIFIER",
            "GH_PROMPT_DISABLED",
            "GIT_TERMINAL_PROMPT",
            "HOME",
            "LC_ALL",
            "XDG_RUNTIME_DIR",
        ])
    );
    let home = host.path("home").display().to_string();
    assert!(environment.contains(&home), "{environment}");
    assert!(environment.contains("C.UTF-8"), "{environment}");
}

/// `path` as seen from the working directory of this process.
fn relative(path: &Path) -> PathBuf {
    let here = std::env::current_dir().unwrap();
    here.components()
        .filter(|part| matches!(part, Component::Normal(_)))
        .map(|_| Component::ParentDir)
        .chain(path.components().skip(1))
        .collect()
}

#[test]
fn tool_boundary_skips_shims() {
    let mut host = host("", &print(RPM_ROWS));
    let answer = print(&status(&["example-tool"], &[], &[]));
    let shims = ["home/shims", "prefix/bin", "relative", "manager"];
    for shim in shims {
        let log = host.path("calls").join(shim.replace('/', "-"));
        let script = format!("echo ran > '{}'; {answer}", log.display());
        host.script(&format!("{shim}/rpm-ostree"), &script);
    }
    // The last shim is a link to a program that acts on the name it was called by.
    let link = host.path("manager/rpm-ostree");
    let program = host.path("manager/example-manager");
    std::fs::rename(&link, &program).unwrap();
    std::os::unix::fs::symlink(&program, &link).unwrap();
    // A home that is reached through a link is still the home.
    let linked_home = host.path("linked-home");
    std::os::unix::fs::symlink(host.path("home"), &linked_home).unwrap();
    let below_cwd = relative(&host.path("relative").canonicalize().unwrap());
    assert!(below_cwd.join("rpm-ostree").is_file() && below_cwd.is_relative());
    host.script(
        "bin/rpm-ostree",
        &format!("{}; {answer}", record(&host, "real")),
    );
    let path = [
        host.path("home/shims"),
        linked_home.join("shims"),
        host.path("prefix/bin"),
        below_cwd,
        host.path("manager"),
        host.path("bin"),
    ];
    host.set("PATH", std::env::join_paths(path).unwrap());
    host.set("HOMEBREW_PREFIX", host.path("prefix"));

    let scan = host.scan(Collector::RpmOstree);
    for shim in shims {
        let ran = host.calls(&shim.replace('/', "-"));
        assert_eq!(ran, None, "the shim in {shim} never runs");
    }
    assert!(host.calls("real").is_some(), "the real tool runs");
    assert_coverage(&scan, "complete", &[]);
}
