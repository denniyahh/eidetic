//! Breaks one collector at a time on a complete synthetic host. The collectors come from the real
//! registry, and all of them run in every scan.

use super::support::{Denied, FakeHost};
use super::{output, scan_args};
use crate::records::live::CollectorScope;
use crate::scan::registry;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::symlink;
use std::time::Duration;

/// What can go wrong with a source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fault {
    /// The tool or the directory is not there.
    Missing,
    /// The user may not read the directory.
    Denied,
    /// Something in the source does not have the expected form.
    Malformed,
    /// The source is larger than the collector reads.
    Oversized,
    /// The tool never ends.
    Hung,
}

const FAULTS: [Fault; 5] = [
    Fault::Missing,
    Fault::Denied,
    Fault::Malformed,
    Fault::Oversized,
    Fault::Hung,
];

/// Writes a fake tool with this script body.
type WriteTool = fn(&FakeHost, &str);

/// Changes what a collector reads from disk.
type ChangeFiles = fn(&FakeHost);

enum Break {
    Tool(WriteTool, &'static str),
    Files(ChangeFiles),
    Remove(&'static str),
    /// Takes away all access to a directory.
    Deny(&'static str),
}

/// One fault, the collector and scope pairs it affects, and what their coverage then says.
struct Case {
    pairs: &'static [&'static str],
    fault: Fault,
    how: Break,
    status: &'static str,
    reason: &'static str,
}

/// The faults that the source of a pair cannot have, and why.
const NOT_APPLICABLE: [(&str, &[Fault], &str); 10] = [
    ("rpm-ostree/system", &[Fault::Denied], NO_DIRECTORY),
    ("python/system", &[Fault::Denied], NO_DIRECTORY),
    ("node/system", &[Fault::Denied], NO_DIRECTORY),
    ("homebrew/system", &[Fault::Hung], NO_TOOL),
    ("mise/user", &[Fault::Hung], NO_TOOL),
    ("projects/project", &[Fault::Hung], NO_TOOL),
    ("config/user", &[Fault::Hung], NO_TOOL),
    ("directories/user", &[Fault::Hung], NO_TOOL),
    ("config/user", ONLY_KINDS, FIXED_LIST),
    ("directories/user", ONLY_KINDS, FIXED_LIST),
];
const NO_DIRECTORY: &str = "the tool answers without a directory";
const NO_TOOL: &str = "no tool runs";
const ONLY_KINDS: &[Fault] = &[Fault::Missing, Fault::Malformed, Fault::Oversized];
const FIXED_LIST: &str = "a fixed list of paths is examined, and an absent path is an observation";

fn pair(at: CollectorScope) -> String {
    format!("{}/{}", at.collector.name(), at.scope.name())
}

/// A script that prints text, which holds no single quote.
fn print(text: &str) -> String {
    format!("printf '%s\\n' '{text}'")
}

/// A script that prints one byte more than a tool may.
const TOO_MUCH: &str = "printf '%4194305s' ''";

/// A script that outlives every limit.
const HANG: &str = "exec /bin/sleep 60";

const EDITOR_ROW: &str = "org.example.Editor\t1.2.0\tstable\tx86_64\texample-remote";

const PREFIX: &str = "system/home/linuxbrew/.linuxbrew";
const RECEIPT: &str =
    "system/home/linuxbrew/.linuxbrew/Cellar/example-tool/1.0/INSTALL_RECEIPT.json";
const RUSTC: &str = "home/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc";

/// A fake flatpak with one script for each scope.
fn flatpak(host: &FakeHost, system: &str, user: &str) {
    let script = format!("case \"$*\" in\n*--system*) {system} ;;\n*) {user} ;;\nesac");
    host.script("bin/flatpak", &script);
}

/// A host with at least one item for every collector and nothing to complain about.
fn healthy() -> FakeHost {
    let mut host = FakeHost::new();
    let deployments = json!({"deployments": [{
        "booted": true,
        "requested-packages": ["example-tool"],
        "requested-local-packages": [],
        "requested-base-removals": [],
    }]});
    host.script("bin/rpm-ostree", &print(&deployments.to_string()));
    host.script("bin/rpm", &print("example-tool\t0:2.0.1-3\tx86_64"));

    // These two are outside the home, so that a denied home directory affects neither.
    host.set("FLATPAK_USER_DIR", host.path("flatpak"));
    host.set("MISE_DATA_DIR", host.path("mise"));
    for installation in ["system/var/lib/flatpak", "flatpak"] {
        let installation = host.path(installation);
        let branch = installation.join("app/org.example.Editor/x86_64/stable");
        fs::create_dir_all(branch.join("example-commit")).unwrap();
        symlink("example-commit", branch.join("active")).unwrap();
        fs::create_dir(installation.join("repo")).unwrap();
    }
    flatpak(&host, &print(EDITOR_ROW), &print(EDITOR_ROW));

    let receipt = json!({"installed_on_request": true, "source": {"tap": "example/core"}});
    host.file(RECEIPT, &receipt.to_string());
    host.script(RUSTC, &print("rustc 1.90.0 (0000000 2026-01-01)"));
    fs::create_dir_all(host.path("mise/installs/go/1.25.1")).unwrap();
    host.script("bin/python3", &print("Python 3.14.1"));
    host.script("bin/node", &print("v24.2.0"));

    let units = json!([
        {"unit_file": "example-sync.timer", "state": "enabled", "preset": null},
    ]);
    host.script("bin/systemctl", &print(&units.to_string()));
    for path in [
        "home/.config/systemd/user/example-sync.timer",
        "home/.config/git/config",
        "home/.local/bin/example-tool",
        "work/Cargo.toml",
    ] {
        host.file(path, "");
    }
    host
}

fn remove(host: &FakeHost, below_root: &str) {
    let path = host.path(below_root);
    if path.is_dir() {
        fs::remove_dir_all(path).unwrap();
    } else {
        fs::remove_file(path).unwrap();
    }
}

/// Puts more entries into a directory than a collector reads.
fn fill(host: &FakeHost, below_root: &str) {
    let directory = host.path(below_root);
    for index in 0..=20_000 {
        fs::write(directory.join(index.to_string()), "").unwrap();
    }
}

/// Every fault that a source can have.
fn cases() -> Vec<Case> {
    let partial = |reason| ("partial", reason);
    let access_denied = ("failed", "access-denied");
    let mut cases = Vec::new();
    let mut add = |pairs, fault, how, (status, reason)| {
        cases.push(Case {
            pairs,
            fault,
            how,
            status,
            reason,
        });
    };

    // A tool whose answer is the whole list fails. The other two only lose a version.
    let tools: [(&[&str], WriteTool, &str); 7] = [
        (
            &["rpm-ostree/system"],
            |host, body| host.script("bin/rpm-ostree", body),
            "failed",
        ),
        (
            &["flatpak/system"],
            |host, body| flatpak(host, body, &print(EDITOR_ROW)),
            "failed",
        ),
        (
            &["flatpak/user"],
            |host, body| flatpak(host, &print(EDITOR_ROW), body),
            "failed",
        ),
        (
            &["user-services/user"],
            |host, body| host.script("bin/systemctl", body),
            "failed",
        ),
        (
            &["rustup/user"],
            |host, body| host.script(RUSTC, body),
            "partial",
        ),
        (
            &["python/system"],
            |host, body| host.script("bin/python3", body),
            "partial",
        ),
        (
            &["node/system"],
            |host, body| host.script("bin/node", body),
            "partial",
        ),
    ];
    for (pairs, write, status) in tools {
        for (fault, body, reason) in [
            (Fault::Malformed, "echo example", "malformed-output"),
            (Fault::Oversized, TOO_MUCH, "output-limit"),
            (Fault::Hung, HANG, "timed-out"),
        ] {
            add(pairs, fault, Break::Tool(write, body), (status, reason));
        }
    }

    let removed: [(&[&str], &str); 8] = [
        (&["rpm-ostree/system"], "bin/rpm-ostree"),
        // Both scopes use the same tool.
        (&["flatpak/system", "flatpak/user"], "bin/flatpak"),
        (&["homebrew/system"], PREFIX),
        (&["rustup/user"], "home/.rustup/toolchains"),
        (&["mise/user"], "mise/installs"),
        (&["python/system"], "bin/python3"),
        (&["node/system"], "bin/node"),
        (&["user-services/user"], "bin/systemctl"),
    ];
    for (pairs, path) in removed {
        let unsupported = ("unsupported", "provider-missing");
        add(pairs, Fault::Missing, Break::Remove(path), unsupported);
    }
    // A chosen root that is gone was not read, and no other provider stands in for it.
    add(
        &["projects/project"],
        Fault::Missing,
        Break::Remove("work"),
        ("failed", "items-unreadable"),
    );

    let denied: [(&[&str], &str, (&str, &str)); 9] = [
        (&["flatpak/system"], "system/var/lib/flatpak", access_denied),
        (&["flatpak/user"], "flatpak", access_denied),
        (&["homebrew/system"], PREFIX, access_denied),
        (&["rustup/user"], "home/.rustup/toolchains", access_denied),
        (&["mise/user"], "mise/installs", access_denied),
        (&["projects/project"], "work", access_denied),
        (
            &["user-services/user"],
            "home/.config/systemd/user",
            partial("items-unreadable"),
        ),
        (
            &["config/user"],
            "home/.config/git",
            partial("items-unreadable"),
        ),
        (
            &["directories/user"],
            "home/.local",
            partial("items-unreadable"),
        ),
    ];
    for (pairs, path, expected) in denied {
        add(pairs, Fault::Denied, Break::Deny(path), expected);
    }

    let files: [(&[&str], Fault, ChangeFiles, &str); 6] = [
        (
            &["homebrew/system"],
            Fault::Malformed,
            |host| host.file(RECEIPT, "{"),
            "items-unreadable",
        ),
        (
            &["homebrew/system"],
            Fault::Oversized,
            |host| host.file(RECEIPT, &" ".repeat(1024 * 1024 + 1)),
            "items-unreadable",
        ),
        (
            &["mise/user"],
            Fault::Malformed,
            |host| host.file("mise/installs/not a tool/1.0/file", ""),
            "identifier-withheld",
        ),
        (
            &["mise/user"],
            Fault::Oversized,
            |host| fill(host, "mise/installs"),
            "limit-reached",
        ),
        (
            &["projects/project"],
            Fault::Malformed,
            |host| host.file("work/not\na path/Cargo.toml", ""),
            "identifier-withheld",
        ),
        (
            &["projects/project"],
            Fault::Oversized,
            |host| fill(host, "work"),
            "limit-reached",
        ),
    ];
    for (pairs, fault, change, reason) in files {
        add(pairs, fault, Break::Files(change), partial(reason));
    }
    cases
}

/// Scans with the real registry. The named pairs get a short limit.
fn scan(host: &FakeHost, hurried: &[&str]) -> Value {
    let mut specs = registry();
    for spec in &mut specs {
        if hurried.contains(&&*pair(spec.at)) {
            spec.limit = Duration::from_millis(500);
        }
    }
    let json = output(&scan_args(&["--format", "json"]), host.env(), &specs);
    serde_json::from_str(&json).expect("JSON report")
}

fn row_pair(row: &Value) -> String {
    let field = |name: &str| row[name].as_str().expect("a name");
    format!("{}/{}", field("collector"), field("scope"))
}

/// The rows of one list that belong to the pairs, and all other rows.
fn split<'a>(report: &'a Value, list: &str, pairs: &[&str]) -> (Vec<&'a Value>, Vec<&'a Value>) {
    let rows = report[list].as_array().expect("a list of rows");
    rows.iter()
        .partition(|row| pairs.contains(&&*row_pair(row)))
}

/// A healthy report in which a lost item or status would be visible for every pair.
fn healthy_report() -> Value {
    let report = scan(&healthy(), &[]);
    for spec in registry() {
        let pair = pair(spec.at);
        let (coverage, _) = split(&report, "coverage", &[&pair]);
        let (items, _) = split(&report, "items", &[&pair]);
        assert_eq!(coverage.len(), 1, "{pair}");
        assert_eq!(coverage[0]["status"], "complete", "{}", coverage[0]);
        assert!(!items.is_empty(), "{pair} has an item");
    }
    report
}

#[test]
fn isolation_fault_changes_one_collector() {
    let expected = healthy_report();
    let mut mismatches = Vec::new();
    for case in cases() {
        let host = healthy();
        let _denied = match case.how {
            Break::Tool(write, body) => {
                write(&host, body);
                None
            }
            Break::Files(change) => {
                change(&host);
                None
            }
            Break::Remove(path) => {
                remove(&host, path);
                None
            }
            Break::Deny(path) => {
                let Some(denied) = Denied::new(&host.path(path)) else {
                    continue;
                };
                Some(denied)
            }
        };
        let hurried = if case.fault == Fault::Hung {
            case.pairs
        } else {
            &[]
        };
        let report = scan(&host, hurried);
        let name = format!("{:?} {:?}", case.pairs, case.fault);

        let (coverage, _) = split(&report, "coverage", case.pairs);
        assert_eq!(coverage.len(), case.pairs.len(), "{name}");
        for row in coverage {
            if row["status"] != case.status
                || row["reasons"] != json!([case.reason])
                || (case.status != "partial" && row["items"] != 0)
            {
                mismatches.push(format!("{name}: {row}"));
            }
        }
        for list in ["coverage", "items"] {
            let (_, others) = split(&report, list, case.pairs);
            let (_, before) = split(&expected, list, case.pairs);
            if others != before {
                let changed = before.iter().filter(|row| !others.contains(row));
                let pairs: BTreeSet<_> = changed.map(|row| row_pair(row)).collect();
                mismatches.push(format!("{name}: other {list} changed: {pairs:?}"));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "a fault changes only its own rows\n{}",
        mismatches.join("\n")
    );
}

#[test]
fn isolation_recovery_restores_the_digest() {
    let expected = healthy_report();
    for case in cases() {
        let Break::Deny(path) = case.how else {
            continue;
        };
        let host = healthy();
        let Some(denied) = Denied::new(&host.path(path)) else {
            return;
        };
        let broken = scan(&host, &[]);
        assert_ne!(broken["digest"], expected["digest"], "{path} is denied");
        drop(denied);
        let repaired = scan(&host, &[]);
        assert_eq!(repaired["digest"], expected["digest"], "{path} is repaired");
        assert_eq!(repaired["coverage"], expected["coverage"], "{path}");
    }
}

/// Every registered pair has exactly one entry for each kind of fault.
#[test]
fn isolation_matrix_is_complete() {
    let mut entries = Vec::new();
    for case in cases() {
        entries.extend(
            case.pairs
                .iter()
                .map(|pair| ((*pair).to_owned(), case.fault)),
        );
    }
    for (pair, faults, why) in NOT_APPLICABLE {
        assert!(!why.is_empty(), "{pair} says why");
        entries.extend(faults.iter().map(|fault| (pair.to_owned(), *fault)));
    }
    let known: Vec<_> = registry().iter().map(|spec| pair(spec.at)).collect();
    let mut wrong = Vec::new();
    for pair in &known {
        for fault in FAULTS {
            let count = entries
                .iter()
                .filter(|(at, kind)| at == pair && *kind == fault)
                .count();
            if count != 1 {
                wrong.push(format!("{pair} has {count} entries for {fault:?}"));
            }
        }
    }
    let unknown = entries.iter().filter(|(at, _)| !known.contains(at));
    wrong.extend(unknown.map(|(at, _)| format!("{at} is not registered")));
    assert!(
        wrong.is_empty(),
        "the table is complete\n{}",
        wrong.join("\n")
    );
}
