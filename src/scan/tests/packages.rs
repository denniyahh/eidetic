use super::SPECS;
use crate::records::CoverageStatus;
use crate::records::live::Collector;
use crate::scan::coverage::CoverageReason;
use crate::scan::engine::Budget;
use crate::scan::host::{EntryKind, Reasons, collect_entries};
use crate::scan::tests::support::{Denied, FakeHost};
use crate::scan::tests::{Scan, registered};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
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

/// A replacement in effect: the new and the old package, each with its full string and its name.
fn applied(name: &str) -> Value {
    let package = json!(["private marker", name, 0, "1.0", "1", "x86_64"]);
    json!([package, package])
}

/// The status of a deployment that also has these keys. Older versions do not write them.
fn status_with(requested: &[&str], more: Value) -> String {
    let mut status: Value = serde_json::from_str(&status(requested, &[], &[])).unwrap();
    let Value::Object(more) = more else {
        panic!("the keys of a deployment");
    };
    status["deployments"][1]
        .as_object_mut()
        .unwrap()
        .extend(more);
    status.to_string()
}

#[test]
fn rpm_ostree_reports_overrides() {
    let rows = "example-file\t0:1.0-1\tx86_64\nexample-swap\t0:2.0-1\tx86_64\n\
                example-remote\t0:3.0-1\tx86_64\nexample-extra\t0:4.0-1\tx86_64";
    let status = status_with(
        &[],
        json!({
            "requested-local-fileoverride-packages": ["example-file-1.0-1.x86_64"],
            "requested-base-local-replacements": ["example-swap-2.0-1.x86_64"],
            "requested-base-remote-replacements": [
                ["repo=private marker", ["example-remote", "example-extra"]],
            ],
            "base-remote-replacements": {
                "repo=private marker": [
                    applied("example-remote"),
                    applied("example-remote"),
                    applied("example-extra"),
                ],
            },
            "requested-modules": [],
            "requested-modules-enabled": [],
        }),
    );
    let scan = host(&status, &print(rows)).scan(Collector::RpmOstree);
    let found: Vec<_> = scan
        .rows("items")
        .iter()
        .map(|item| {
            assert_eq!(item["state"]["requested"], "by-user");
            let known = |field: &str| item["state"][field]["known"].clone();
            json!([
                item["name"],
                item["slot"],
                known("origin"),
                known("versions")
            ])
        })
        .collect();
    let remote = "base-remote-replacement";
    assert_eq!(
        json!(found),
        json!([
            ["example-extra", remote, remote, ["0:4.0-1"]],
            [
                "example-file",
                "local-fileoverride",
                "local-fileoverride",
                ["0:1.0-1"]
            ],
            ["example-remote", remote, remote, ["0:3.0-1"]],
            [
                "example-swap",
                "base-local-replacement",
                "base-local-replacement",
                ["0:2.0-1"]
            ],
        ]),
        "every requested override is listed"
    );
    assert_coverage(&scan, "complete", &[]);
}

/// Two requests for one package are two items, and rpm is asked once.
#[test]
fn rpm_ostree_requests_for_one_package_stay_apart() {
    let package = "example-tool-2.0.1-3.x86_64";
    let mut status: Value = serde_json::from_str(&status_with(
        &["example-tool"],
        json!({
            "requested-local-fileoverride-packages": [package],
            "requested-base-local-replacements": [package],
            "requested-base-remote-replacements": [["example-source", ["example-tool"]]],
        }),
    ))
    .unwrap();
    status["deployments"][1]["requested-local-packages"] = json!([package]);
    status["deployments"][1]["requested-base-removals"] = json!(["example-tool"]);
    let host = host(&status.to_string(), "");
    host.script(
        "bin/rpm",
        &format!("{}; {}", record(&host, "rpm"), print(RPM_ROWS)),
    );
    let scan = host.scan(Collector::RpmOstree);
    let slots: Vec<_> = scan
        .rows("items")
        .iter()
        .map(|item| {
            assert_eq!(item["name"], "example-tool");
            item["slot"].as_str()
        })
        .collect();
    assert_eq!(
        slots,
        [
            None,
            Some("base-local-replacement"),
            Some("base-remote-replacement"),
            Some("base-removal"),
            Some("local"),
            Some("local-fileoverride"),
        ],
        "each request has its own identity"
    );
    assert_coverage(&scan, "complete", &[]);
    let calls = host.calls("rpm").expect("rpm ran");
    let names: Vec<_> = calls.lines().skip_while(|arg| *arg != "--").collect();
    assert_eq!(names, ["--", "example-tool"], "rpm is asked once");
}

/// Modules are not reported, and a replacement can be in effect without its request.
#[test]
fn rpm_ostree_unlisted_changes_are_partial() {
    let one = json!({"example-source": [applied("example-remote")]});
    let requests = json!([["example-source", ["example-tool", "example-tool"]]]);
    for more in [
        json!({"requested-modules": ["private marker"]}),
        json!({"requested-modules-enabled": ["private marker"]}),
        json!({"base-remote-replacements": one}),
        json!({"base-remote-replacements": one, "requested-base-remote-replacements": []}),
        // A source without a name says as little as no source.
        json!({
            "base-remote-replacements": one,
            "requested-base-remote-replacements": [["example-source", []]],
        }),
        // A request for another package or from another source does not explain them.
        json!({"base-remote-replacements": one, "requested-base-remote-replacements": requests}),
        json!({
            "base-remote-replacements": {"example-other": [applied("example-tool")]},
            "requested-base-remote-replacements": requests,
        }),
        // An entry of an unknown form has no name to look for.
        json!({
            "base-remote-replacements": {"example-source": [["example-tool"]]},
            "requested-base-remote-replacements": requests,
        }),
    ] {
        let status = status_with(&["example-tool"], more.clone());
        let scan = host(&status, &print(RPM_ROWS)).scan(Collector::RpmOstree);
        assert_eq!(
            scan.coverage()["status"],
            "partial",
            "a change that is not listed lowers the coverage: {more}"
        );
        assert_coverage(&scan, "partial", &["items-unreadable"]);
        assert!(!scan.rows("items").is_empty(), "{}", scan.text);
    }
    let empty = json!({
        "requested-local-fileoverride-packages": [],
        "requested-base-local-replacements": [],
        "requested-base-remote-replacements": [],
        "base-remote-replacements": {},
        "requested-modules": [],
        "requested-modules-enabled": [],
    });
    let scan = host(&status_with(&["example-tool"], empty), &print(RPM_ROWS));
    assert_coverage(&scan.scan(Collector::RpmOstree), "complete", &[]);
}

#[test]
fn rpm_ostree_misshapen_optional_key_is_malformed() {
    for more in [
        json!({"requested-local-fileoverride-packages": null}),
        json!({"requested-local-fileoverride-packages": "private marker"}),
        json!({"requested-base-local-replacements": [["private marker"]]}),
        json!({"requested-base-remote-replacements": ["private marker"]}),
        json!({"requested-base-remote-replacements": [["example-source"]]}),
        json!({"requested-base-remote-replacements": [[7, ["example-remote"]]]}),
        json!({"requested-base-remote-replacements": {"example-source": ["example-remote"]}}),
        json!({"base-remote-replacements": []}),
        json!({"base-remote-replacements": null}),
        json!({"requested-modules": [7]}),
        json!({"requested-modules-enabled": {}}),
    ] {
        let status = status_with(&["example-tool"], more.clone());
        let scan = host(&status, &print(RPM_ROWS)).scan(Collector::RpmOstree);
        assert_eq!(
            scan.coverage()["reasons"],
            json!(["malformed-output"]),
            "an unexpected shape is not an empty list: {more}"
        );
        assert_coverage(&scan, "failed", &["malformed-output"]);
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

/// rpm exits with the number of unknown names, up to 254.
#[test]
fn rpm_ostree_many_unknown_names_keep_the_versions() {
    for (unknown, exit) in [(2, 2), (254, 254), (300, 254)] {
        let unknown: Vec<_> = (0..unknown)
            .map(|n| format!("example-capability{n}"))
            .collect();
        let mut rpm = print(RPM_ROWS);
        for name in &unknown {
            rpm = format!(
                "{rpm}; {}",
                print(&format!("package {name} is not installed"))
            );
        }
        let rpm = format!("{rpm}; exit {exit}");
        let mut requested: Vec<_> = unknown.iter().map(String::as_str).collect();
        requested.push("example-tool");
        let scan = host(&status(&requested, &[], &[]), &rpm).scan(Collector::RpmOstree);
        assert_eq!(
            item(&scan, "example-tool")["state"]["versions"],
            json!({"known": ["0:2.0.1-3"]}),
            "an unknown name costs no other version"
        );
        assert_coverage(&scan, "complete", &[]);
    }
}

/// A request can name the architecture, and rpm answers with the bare name.
#[test]
fn rpm_ostree_name_with_an_architecture_has_a_version() {
    let rows = "example-tool\t0:2.0.1-3\ti686";
    let status = status(&["example-tool.i686"], &[], &[]);
    let scan = host(&status, &print(rows)).scan(Collector::RpmOstree);
    assert_eq!(
        item(&scan, "example-tool.i686")["state"]["versions"],
        json!({"known": ["0:2.0.1-3"]})
    );
    assert_coverage(&scan, "complete", &[]);
}

/// The coverage says why rpm gave no answer.
#[test]
fn rpm_ostree_failed_rpm_names_its_reason() {
    for (rpm, reason) in [
        ("kill -9 $$", "provider-error"),
        ("/usr/bin/head -c 5000000 /dev/zero", "output-limit"),
        (r"printf '\377'", "malformed-output"),
    ] {
        let scan = host(&status(&["example-tool"], &[], &[]), rpm).scan(Collector::RpmOstree);
        assert_eq!(item(&scan, "example-tool")["state"]["versions"], "unknown");
        assert_coverage(&scan, "partial", &[reason, "version-unavailable"]);
    }
}

/// rpm exits 1 for an unknown name and for a broken database. Only the first explains why a
/// version is missing.
#[test]
fn rpm_ostree_unexplained_missing_version_is_partial() {
    let unavailable = "version-unavailable";
    for (rpm, reasons) in [
        ("echo 'private marker'".to_owned(), &[unavailable][..]),
        (
            "echo 'private marker' >&2; exit 1".to_owned(),
            &["provider-error", unavailable],
        ),
        // The number does not match, so rpm failed and may have left out rows.
        (
            format!("{}; exit 2", print(RPM_ROWS)),
            &["provider-error", unavailable],
        ),
    ] {
        let scan = host(&status(&["example-tool"], &[], &[]), &rpm).scan(Collector::RpmOstree);
        assert_eq!(item(&scan, "example-tool")["state"]["versions"], "unknown");
        assert_coverage(&scan, "partial", reasons);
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

/// The system can fail for one entry of a directory it lists.
#[test]
fn tool_boundary_counts_entries_it_cannot_examine() {
    let host = FakeHost::new();
    let directory = fs::metadata(host.path("home")).unwrap().file_type();
    let found = |name: &str| Ok((name.into(), directory));
    let failed = || Err(io::Error::other("private marker"));
    let listed = |entries: Vec<_>, limit| {
        let listing = collect_entries(entries.into_iter(), limit);
        let mut reasons = Reasons::new();
        let (names, whole) = listing.names(EntryKind::Directory, &mut reasons);
        (
            listing.unreadable,
            listing.is_empty(),
            names,
            whole,
            reasons,
        )
    };

    let entries = || vec![found("example-b"), failed(), found("example-a"), failed()];
    let names = ["example-a", "example-b"].map(String::from).to_vec();
    let unreadable = Reasons::from([CoverageReason::ItemsUnreadable]);
    assert_eq!(
        listed(entries(), 4),
        (2, false, names.clone(), false, unreadable.clone())
    );
    // A failed entry counts towards the limit like any other.
    let both = Reasons::from([
        CoverageReason::ItemsUnreadable,
        CoverageReason::LimitReached,
    ]);
    assert_eq!(listed(entries(), 3), (1, false, names.clone(), false, both));

    assert_eq!(
        listed(vec![failed()], 4),
        (1, false, Vec::new(), false, unreadable)
    );
    assert_eq!(
        listed(Vec::new(), 4),
        (0, true, Vec::new(), true, Reasons::new())
    );
    let readable = vec![found("example-a"), found("example-b")];
    assert_eq!(listed(readable, 2), (0, false, names, true, Reasons::new()));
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

/// HOME and HOMEBREW_PREFIX can point away from the directories that PATH names.
#[test]
fn tool_boundary_refuses_every_home() {
    let answer = print(&status(&["example-tool"], &[], &[]));
    for place in [
        "system/home/example/shims",
        "system/var/home/example/shims",
        "system/root/shims",
        "system/home/linuxbrew/.linuxbrew/bin",
    ] {
        for home in [None, Some("work")] {
            let mut host = FakeHost::new();
            let script = format!("{}; {answer}", record(&host, "shim"));
            host.script(&format!("{place}/rpm-ostree"), &script);
            host.set("PATH", host.path(place));
            host.set("HOMEBREW_PREFIX", host.path("prefix"));
            let scan = Scan::of(&registered(Collector::RpmOstree), || {
                let mut env = host.env();
                env.home = home.map(|home| host.path(home));
                env
            });
            assert_eq!(
                host.calls("shim"),
                None,
                "a program in {place} never runs with the home {home:?}"
            );
            assert_coverage(&scan, "unsupported", &["provider-missing"]);
        }
    }

    // Fedora Atomic links `/root` to `/var/roothome`.
    let mut host = FakeHost::new();
    fs::create_dir_all(host.path("system/var/roothome")).unwrap();
    symlink("var/roothome", host.path("system/root")).unwrap();
    let script = format!("{}; {answer}", record(&host, "shim"));
    host.script("system/var/roothome/shims/rpm-ostree", &script);
    host.set("PATH", host.path("system/var/roothome/shims"));
    let scan = host.scan(Collector::RpmOstree);
    assert_eq!(host.calls("shim"), None, "a linked home is refused too");
    assert_coverage(&scan, "unsupported", &["provider-missing"]);
}

const SYSTEM: &str = "system/var/lib/flatpak";
const USER: &str = "home/.local/share/flatpak";
const EDITOR_ROW: &str = "org.example.Editor\t1.2.0\tstable\tx86_64\texample-remote";
const VIEWER_ROW: &str = "org.example.Viewer\t3.0\tstable\tx86_64\texample-remote";

/// Puts an application into the directories of an installation, as Flatpak lays them out.
fn install(host: &FakeHost, installation: &str, id: &str) {
    let app = host.path(installation).join("app").join(id);
    let branch = app.join("x86_64/stable");
    fs::create_dir_all(branch.join("example-commit")).unwrap();
    symlink("example-commit", branch.join("active")).unwrap();
    symlink("x86_64/stable", app.join("current")).unwrap();
    fs::create_dir_all(host.path(installation).join("repo")).unwrap();
}

/// A fake flatpak that logs its arguments. Like the real one, it prints nothing and exits 0
/// when it cannot read the installation.
fn flatpak(host: &FakeHost, system: &str, user: &str) {
    let log = host.path("calls/flatpak");
    let list = |installation: &str, rows: &str| {
        let apps = host.path(installation).join("app");
        let rows = if rows.is_empty() {
            ":".into()
        } else {
            print(rows)
        };
        format!("if [ -r '{}' ]; then {rows}; fi", apps.display())
    };
    host.script(
        "bin/flatpak",
        &format!(
            "printf '%s\\n' \"$*\" >> '{}'\ncase \"$*\" in\n*--system*) {} ;;\n*--user*) {} ;;\nesac",
            log.display(),
            list(SYSTEM, system),
            list(USER, user),
        ),
    );
}

/// The same application in both scopes.
fn flatpak_host() -> FakeHost {
    let host = FakeHost::new();
    install(&host, SYSTEM, "org.example.Editor");
    install(&host, USER, "org.example.Editor");
    flatpak(&host, EDITOR_ROW, EDITOR_ROW);
    host
}

#[cfg(target_os = "linux")]
#[test]
fn scope_flatpak_binds_the_effective_installation_and_configuration() {
    let mut host = flatpak_host();
    let budget = super::Budget::start(Duration::from_secs(5));
    let proof = |host: &FakeHost| {
        super::flatpak(&host.env(), &budget, super::FLATPAK_SYSTEM_AT)
            .take_evidence()
            .expect("a stable unambiguous installation has a private proof")
    };
    let original = proof(&host);
    install(&host, "work/alternate-installation", "org.example.Editor");
    host.set(
        "FLATPAK_SYSTEM_DIR",
        host.path("work/alternate-installation"),
    );
    let relocated = proof(&host);
    assert_ne!(original, relocated);
    fs::create_dir_all(host.path("work/alternate-config")).unwrap();
    host.set("FLATPAK_CONFIG_DIR", host.path("work/alternate-config"));
    assert_ne!(relocated, proof(&host));

    host.file(
        "work/alternate-config/installations.d/another.conf",
        "[Installation \"another\"]\nPath=/not-observed\n",
    );
    let mut ambiguous = super::flatpak(&host.env(), &budget, super::FLATPAK_SYSTEM_AT);
    assert!(ambiguous.take_evidence().is_none());
    let (status, reasons, _) = ambiguous.into_parts();
    assert_eq!(status, CoverageStatus::Partial);
    assert!(reasons.contains(&CoverageReason::ExtraInstallations));
}

#[cfg(target_os = "linux")]
#[test]
fn scope_flatpak_reports_a_replacement_without_repeating_its_command() {
    let host = flatpak_host();
    install(&host, "work/replacement", "org.example.Editor");
    let active = host.path(SYSTEM);
    let replaced = host.path("work/previous");
    let replacement = host.path("work/replacement");
    let calls = host.path("calls/flatpak");
    host.script(
        "bin/flatpak",
        &format!(
            "printf 'called\\n' >> '{}'
             /bin/mv '{}' '{}' && /bin/mv '{}' '{}' || exit 1
             {}",
            calls.display(),
            active.display(),
            replaced.display(),
            replacement.display(),
            active.display(),
            print(EDITOR_ROW),
        ),
    );
    let budget = Budget::start(Duration::from_secs(5));
    let mut result = super::flatpak(&host.env(), &budget, super::FLATPAK_SYSTEM_AT);
    assert!(result.take_evidence().is_none());
    let (status, reasons, items) = result.into_parts();
    assert_eq!(status, CoverageStatus::Partial);
    assert!(reasons.contains(&CoverageReason::UnstableObservation));
    assert!(items.is_empty());
    assert_eq!(host.calls("flatpak").as_deref(), Some("called\n"));
}

#[cfg(target_os = "linux")]
#[test]
fn scope_flatpak_proves_default_absence_but_does_not_guess_an_override() {
    let mut host = FakeHost::new();
    host.script(
        "bin/flatpak",
        &format!("{}; exit 1", record(&host, "flatpak")),
    );
    let budget = Budget::start(Duration::from_secs(5));
    let collect = |host: &FakeHost| super::flatpak(&host.env(), &budget, super::FLATPAK_SYSTEM_AT);
    let mut default = collect(&host);
    assert!(default.take_evidence().is_some());
    assert_eq!(default.into_parts().0, CoverageStatus::Complete);

    host.set(
        "FLATPAK_SYSTEM_DIR",
        host.path("work/unavailable-population"),
    );
    let mut selected = collect(&host);
    assert!(selected.take_evidence().is_none());
    assert_eq!(selected.into_parts().0, CoverageStatus::Complete);
    assert!(host.calls("flatpak").is_none());
}

/// The items of one scope, after a check of its coverage.
fn scope_items<'a>(scan: &'a Scan, scope: &str, status: &str, reasons: &[&str]) -> Vec<&'a Value> {
    let rows = scan.rows("coverage");
    let row = rows.iter().find(|row| row["scope"] == scope);
    let row = row.unwrap_or_else(|| panic!("{scope} has a coverage row\n{}", scan.text));
    assert_eq!(row["status"], status, "{scope}\n{}", scan.text);
    assert_eq!(row["reasons"], json!(reasons), "{scope}\n{}", scan.text);
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(!report.contains("private marker"), "{report}");
    }
    let items = scan.rows("items").iter();
    items.filter(|item| item["scope"] == scope).collect()
}

fn names<'a>(items: &[&'a Value]) -> Vec<&'a str> {
    items
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

/// Every path below `root` with the content of each file.
fn tree(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .map(|entry| {
            let entry = entry.expect("walk the synthetic host");
            let content = entry
                .file_type()
                .is_file()
                .then(|| fs::read(entry.path()).unwrap());
            (entry.path().to_path_buf(), content)
        })
        .collect()
}

#[test]
fn flatpak_denied_installation_is_failed() {
    let host = flatpak_host();
    let readable = host.scan(Collector::Flatpak);
    for (scope, other, installation) in [("system", "user", SYSTEM), ("user", "system", USER)] {
        for below in ["", "app"] {
            let Some(denied) = Denied::new(&host.path(installation).join(below)) else {
                return;
            };
            let _ = fs::remove_file(host.path("calls/flatpak"));
            let scan = host.scan(Collector::Flatpak);
            let coverage = scan.rows("coverage");
            let row = coverage.iter().find(|row| row["scope"] == scope).unwrap();
            assert_ne!(
                row["status"], "complete",
                "a denied installation is not complete"
            );
            let items = scope_items(&scan, scope, "failed", &["access-denied"]);
            assert!(items.is_empty(), "{}", scan.text);
            assert_eq!(scope_items(&scan, other, "complete", &[]).len(), 1);
            let calls = host.calls("flatpak").expect("the other scope ran");
            assert!(!calls.contains(&format!("--{scope}")), "{calls}");

            drop(denied);
            let restored = host.scan(Collector::Flatpak);
            assert_eq!(
                restored.json["digest"], readable.json["digest"],
                "restored access restores the same result"
            );
        }
    }
    assert_eq!(scope_items(&readable, "system", "complete", &[]).len(), 1);
    assert_eq!(scope_items(&readable, "user", "complete", &[]).len(), 1);
}

#[test]
fn flatpak_reports_both_scopes() {
    let host = flatpak_host();
    let scan = host.scan(Collector::Flatpak);
    for scope in ["system", "user"] {
        let items = scope_items(&scan, scope, "complete", &[]);
        assert_eq!(names(&items), ["org.example.Editor"], "{scope}");
        assert_eq!(items[0]["class"], "applications");
        assert_eq!(items[0]["slot"], "x86_64/stable");
        assert_eq!(
            items[0]["state"],
            json!({
                "kind": "package",
                "versions": {"known": ["1.2.0"]},
                "requested": "unknown",
                "origin": {"known": "example-remote"},
            })
        );
    }
    assert_eq!(scan.rows("items").len(), 2, "the scopes are not merged");

    let calls = host.calls("flatpak").expect("flatpak ran");
    let calls: BTreeSet<_> = calls.lines().collect();
    let columns = "--columns=application,version,branch,arch,origin";
    assert_eq!(
        calls,
        BTreeSet::from([
            format!("list --app --system {columns}").as_str(),
            format!("list --app --user {columns}").as_str(),
        ])
    );
}

/// Many applications state no version.
#[test]
fn flatpak_empty_fields_are_unknown() {
    let host = flatpak_host();
    flatpak(&host, "org.example.Editor\t\tstable\tx86_64\t", "");
    let scan = host.scan(Collector::Flatpak);
    let items = scope_items(&scan, "system", "complete", &[]);
    assert_eq!(names(&items), ["org.example.Editor"]);
    assert_eq!(items[0]["state"]["versions"], "unknown");
    assert_eq!(items[0]["state"]["origin"], "unknown");
}

#[test]
fn flatpak_missing_row_is_partial() {
    let host = flatpak_host();
    install(&host, SYSTEM, "org.example.Viewer");
    let mismatch = |host: &FakeHost| {
        let scan = host.scan(Collector::Flatpak);
        let items = scope_items(&scan, "system", "partial", &["count-mismatch"]);
        assert_eq!(names(&items), ["org.example.Editor"], "the row is kept");
        assert_eq!(scope_items(&scan, "user", "complete", &[]).len(), 1);
    };
    mismatch(&host);

    // The number of rows is right here, but one application is still missing.
    flatpak(&host, &format!("{EDITOR_ROW}\n{EDITOR_ROW}"), EDITOR_ROW);
    mismatch(&host);

    flatpak(&host, &format!("{EDITOR_ROW}\n{VIEWER_ROW}"), EDITOR_ROW);
    let whole = host.scan(Collector::Flatpak);
    let items = scope_items(&whole, "system", "complete", &[]);
    assert_eq!(names(&items), ["org.example.Editor", "org.example.Viewer"]);

    // Flatpak does not list a branch that is not deployed.
    let app = host.path(SYSTEM).join("app/org.example.Viewer/x86_64");
    fs::remove_file(app.join("stable/active")).unwrap();
    flatpak(&host, EDITOR_ROW, EDITOR_ROW);
    let inactive = host.scan(Collector::Flatpak);
    let items = scope_items(&inactive, "system", "complete", &[]);
    assert_eq!(names(&items), ["org.example.Editor"]);
}

#[test]
fn flatpak_unreadable_level_is_partial() {
    for below in ["", "x86_64", "x86_64/stable"] {
        let host = flatpak_host();
        install(&host, SYSTEM, "org.example.Viewer");
        flatpak(&host, &format!("{EDITOR_ROW}\n{VIEWER_ROW}"), EDITOR_ROW);
        let viewer = host.path(SYSTEM).join("app/org.example.Viewer");
        let Some(_denied) = Denied::new(&viewer.join(below)) else {
            return;
        };
        let scan = host.scan(Collector::Flatpak);
        let reasons = ["items-unreadable", "count-mismatch"];
        let items = scope_items(&scan, "system", "partial", &reasons);
        assert_eq!(items.len(), 2, "the rows are kept");

        // The tool leaves out what it cannot read, and then the two lists agree.
        flatpak(&host, EDITOR_ROW, EDITOR_ROW);
        let scan = host.scan(Collector::Flatpak);
        let items = scope_items(&scan, "system", "partial", &["items-unreadable"]);
        assert_eq!(names(&items), ["org.example.Editor"]);
    }
}

#[test]
fn flatpak_fresh_user_scope_is_not_run() {
    let host = FakeHost::new();
    // The real command creates a repository in a fresh home.
    let repository = host.path(USER).join("repo");
    let script = format!(
        "echo \"$*\" >> '{}'; case \"$*\" in *--user*) /bin/mkdir -p '{}' ;; esac",
        host.path("calls/flatpak").display(),
        repository.display()
    );
    host.script("bin/flatpak", &script);
    fs::create_dir_all(host.path(SYSTEM).join("repo")).unwrap();
    let before = tree(&host.path("home"));
    let scan = host.scan(Collector::Flatpak);
    for scope in ["system", "user"] {
        assert!(scope_items(&scan, scope, "complete", &[]).is_empty());
    }
    let calls = host.calls("flatpak").expect("the system scope ran");
    assert!(!calls.contains("--user"), "{calls}");
    assert_eq!(tree(&host.path("home")), before, "the home is unchanged");

    fs::create_dir_all(&repository).unwrap();
    host.scan(Collector::Flatpak);
    let calls = host.calls("flatpak").unwrap();
    assert!(calls.contains("--user"), "a repository makes it run");
}

/// Permission overrides can be stored before anything is installed.
#[test]
fn flatpak_user_directory_without_a_repository_is_not_run() {
    let host = flatpak_host();
    fs::remove_dir_all(host.path(USER)).unwrap();
    host.file(&format!("{USER}/overrides/org.example.Editor"), "");
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "user", "complete", &[]).is_empty());
    let calls = host.calls("flatpak").expect("the system scope ran");
    assert!(!calls.contains("--user"), "{calls}");
}

/// Applications without a repository are a broken installation and not an empty one.
#[test]
fn flatpak_applications_without_a_repository_are_partial() {
    let host = flatpak_host();
    fs::remove_dir(host.path(USER).join("repo")).unwrap();
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "user", "partial", &["count-mismatch"]).is_empty());
    let calls = host.calls("flatpak").expect("the system scope ran");
    assert!(!calls.contains("--user"), "{calls}");
}

#[test]
fn flatpak_absent_system_installation_is_not_run() {
    let host = flatpak_host();
    fs::remove_dir_all(host.path(SYSTEM)).unwrap();
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "system", "complete", &[]).is_empty());
    let calls = host.calls("flatpak").expect("the user scope ran");
    assert!(!calls.contains("--system"), "{calls}");

    // The target may be a disk that is not mounted.
    symlink(host.path("work/absent"), host.path(SYSTEM)).unwrap();
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "system", "failed", &["items-unreadable"]).is_empty());
}

/// The system installation could be created too, when the user may write there.
#[test]
fn flatpak_system_directory_without_a_repository_is_not_run() {
    let host = flatpak_host();
    fs::remove_dir_all(host.path(SYSTEM)).unwrap();
    fs::create_dir_all(host.path(SYSTEM)).unwrap();
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "system", "complete", &[]).is_empty());
    let calls = host.calls("flatpak").expect("the user scope ran");
    assert!(!calls.contains("--system"), "{calls}");
}

/// A parent directory can be on a disk that is not mounted. A link that works changes nothing.
#[test]
fn flatpak_behind_a_broken_link_is_not_empty() {
    for (scope, link) in [
        ("user", USER),
        ("user", "home/.local/share"),
        ("system", SYSTEM),
    ] {
        let host = flatpak_host();
        fs::remove_dir_all(host.path(link)).unwrap();
        symlink(host.path("work/disk"), host.path(link)).unwrap();
        let scan = host.scan(Collector::Flatpak);
        assert!(scope_items(&scan, scope, "failed", &["items-unreadable"]).is_empty());

        fs::create_dir(host.path("work/disk")).unwrap();
        let scan = host.scan(Collector::Flatpak);
        assert!(scope_items(&scan, scope, "complete", &[]).is_empty());
    }
}

/// An origin is a name. A path in its place would show a private directory.
#[test]
fn flatpak_path_as_origin_is_withheld() {
    let host = flatpak_host();
    let row = "org.example.Editor\t1.2.0\tstable\tx86_64\t/home/private-user/repo";
    flatpak(&host, row, EDITOR_ROW);
    let scan = host.scan(Collector::Flatpak);
    let items = scope_items(&scan, "system", "partial", &["value-withheld"]);
    assert_eq!(items[0]["state"]["origin"], "withheld");
    assert!(!scan.text.contains("private-user"), "{}", scan.text);
}

#[test]
fn flatpak_extra_installations_are_partial() {
    let mut host = flatpak_host();
    let extra = "system/etc/flatpak/installations.d";
    fs::create_dir_all(host.path(extra)).unwrap();
    let scan = host.scan(Collector::Flatpak);
    scope_items(&scan, "system", "complete", &[]);

    host.file(&format!("{extra}/example.conf"), "private marker");
    let scan = host.scan(Collector::Flatpak);
    let items = scope_items(&scan, "system", "partial", &["extra-installations"]);
    assert_eq!(items.len(), 1);
    assert_eq!(scope_items(&scan, "user", "complete", &[]).len(), 1);

    // They can exist without the default installation.
    fs::rename(host.path(SYSTEM), host.path("work/flatpak")).unwrap();
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "system", "partial", &["extra-installations"]).is_empty());
    fs::rename(host.path("work/flatpak"), host.path(SYSTEM)).unwrap();

    if let Some(_denied) = Denied::new(&host.path(extra)) {
        let scan = host.scan(Collector::Flatpak);
        let items = scope_items(&scan, "system", "partial", &["access-denied"]);
        assert_eq!(items.len(), 1);
    }

    host.set("FLATPAK_CONFIG_DIR", host.path("work/config"));
    let scan = host.scan(Collector::Flatpak);
    scope_items(&scan, "system", "complete", &[]);
    host.file("work/config/installations.d/example.conf", "");
    let scan = host.scan(Collector::Flatpak);
    scope_items(&scan, "system", "partial", &["extra-installations"]);
}

#[test]
fn flatpak_bad_output_is_failed() {
    let assert_both = |scan: &Scan, reason: &str| {
        for scope in ["system", "user"] {
            assert!(scope_items(scan, scope, "failed", &[reason]).is_empty());
        }
    };
    let four_fields = "org.example.Editor\t1.2.0\tstable\tx86_64";
    for bad in [
        four_fields.to_owned(),
        format!("{EDITOR_ROW}\t"),
        format!("{EDITOR_ROW}\n{four_fields}"),
        format!("{EDITOR_ROW}\n"),
        "private marker".to_owned(),
    ] {
        let host = flatpak_host();
        flatpak(&host, &bad, &bad);
        assert_both(&host.scan(Collector::Flatpak), "malformed-output");
    }
    let row = print(EDITOR_ROW);
    for (script, reason) in [
        (
            format!("{row}; printf 'a\\tb\\tc\\td\\t\\377\\n'"),
            "malformed-output",
        ),
        (
            format!("{row}; printf '%4194304s' ''; exit 0"),
            "output-limit",
        ),
        (
            format!("{row}; echo 'private marker' >&2; exit 1"),
            "provider-error",
        ),
    ] {
        let host = flatpak_host();
        host.script("bin/flatpak", &script);
        assert_both(&host.scan(Collector::Flatpak), reason);
    }
    let hung = flatpak_host();
    hung.script("bin/flatpak", &format!("{row}; exec /bin/sleep 30"));
    let scan = hung.scan_within(Collector::Flatpak, Duration::from_millis(500));
    assert_both(&scan, "timed-out");
}

#[test]
fn flatpak_cache_stays_out_of_home() {
    let host = flatpak_host();
    let row = print(EDITOR_ROW);
    let script = format!(
        "echo cached > \"$XDG_CACHE_HOME/example\" && echo \"$XDG_CACHE_HOME\" >> '{}'; {row}",
        host.path("calls/cache").display()
    );
    host.script("bin/flatpak", &script);
    let before = tree(&host.path("home"));
    let scan = host.scan(Collector::Flatpak);
    for scope in ["system", "user"] {
        assert_eq!(scope_items(&scan, scope, "complete", &[]).len(), 1);
    }
    assert_eq!(tree(&host.path("home")), before, "the home is unchanged");
    let caches = host.calls("cache").expect("the cache is writable");
    // Two scopes in two report formats.
    assert_eq!(caches.lines().collect::<BTreeSet<_>>().len(), 4, "{caches}");
    for cache in caches.lines() {
        assert!(Path::new(cache).is_absolute(), "{cache}");
        assert!(!Path::new(cache).exists(), "the cache is gone");
        assert!(!scan.text.contains(cache), "{}", scan.text);
    }
}

#[test]
fn flatpak_missing_tool_is_unsupported() {
    let host = flatpak_host();
    fs::remove_file(host.path("bin/flatpak")).unwrap();
    let scan = host.scan(Collector::Flatpak);
    for scope in ["system", "user"] {
        assert!(scope_items(&scan, scope, "unsupported", &["provider-missing"]).is_empty());
    }
}

/// The scan reads the same installations as the tool, so both get the same variables.
#[test]
fn flatpak_variables_choose_the_installation() {
    let environment = |host: &FakeHost| {
        let log = host.path("calls/environment");
        let _ = fs::remove_file(&log);
        let row = print(EDITOR_ROW);
        host.script(
            "bin/flatpak",
            &format!("export -p >> '{}'; {row}", log.display()),
        );
        let scan = host.scan(Collector::Flatpak);
        let calls = host.calls("environment").expect("flatpak ran");
        let variables: BTreeSet<String> = calls
            .lines()
            .filter_map(|line| line.strip_prefix("export "))
            .filter(|line| line.starts_with("FLATPAK_") || line.starts_with("XDG_DATA"))
            .map(|line| line.replace(['"', '\''], ""))
            .collect();
        (scan, variables)
    };

    let mut host = FakeHost::new();
    install(&host, SYSTEM, "org.example.Editor");
    install(&host, "work/data/flatpak", "org.example.Editor");
    // A relative path would depend on the working directory.
    host.set("FLATPAK_SYSTEM_DIR", "relative/system");
    host.set("XDG_DATA_HOME", host.path("work/data"));
    let (scan, variables) = environment(&host);
    for scope in ["system", "user"] {
        assert_eq!(scope_items(&scan, scope, "complete", &[]).len(), 1);
    }
    let set = |name: &str, below: &str| format!("{name}={}", host.path(below).display());
    assert_eq!(
        variables,
        BTreeSet::from([set("XDG_DATA_HOME", "work/data")])
    );

    install(&host, "work/system", "org.example.Editor");
    install(&host, "work/user", "org.example.Editor");
    fs::remove_dir_all(host.path(SYSTEM)).unwrap();
    fs::remove_dir_all(host.path("work/data/flatpak")).unwrap();
    for (name, below) in [
        ("FLATPAK_SYSTEM_DIR", "work/system"),
        ("FLATPAK_USER_DIR", "work/user"),
        ("FLATPAK_CONFIG_DIR", "work/config"),
    ] {
        host.set(name, host.path(below));
    }
    let (scan, variables) = environment(&host);
    for scope in ["system", "user"] {
        assert_eq!(scope_items(&scan, scope, "complete", &[]).len(), 1);
    }
    let set = |name: &str, below: &str| format!("{name}={}", host.path(below).display());
    assert_eq!(
        variables,
        BTreeSet::from([
            set("FLATPAK_CONFIG_DIR", "work/config"),
            set("FLATPAK_SYSTEM_DIR", "work/system"),
            set("FLATPAK_USER_DIR", "work/user"),
            set("XDG_DATA_HOME", "work/data"),
        ])
    );
}

/// The home may be on a disk that is not mounted.
#[test]
fn flatpak_unknown_home_is_not_empty() {
    let host = flatpak_host();
    fs::rename(host.path("home"), host.path("work/home")).unwrap();
    let scan = host.scan(Collector::Flatpak);
    assert!(scope_items(&scan, "user", "failed", &["home-unknown"]).is_empty());
    assert_eq!(scope_items(&scan, "system", "complete", &[]).len(), 1);
}
