#[cfg(unix)]
use super::support::Denied;
use super::{Scan, registered};
use crate::records::live::Collector;
use crate::scan::ScanEnv;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use tempfile::TempDir;

/// A root with an empty home.
fn empty_home() -> TempDir {
    let root = tempfile::tempdir().expect("create isolated root");
    fs::create_dir(root.path().join("home")).unwrap();
    root
}

/// The reported presence of each label.
fn presence(scan: &Scan) -> BTreeMap<&str, &str> {
    let items = scan.rows("items");
    let found: BTreeMap<_, _> = items
        .iter()
        .map(|item| {
            (
                item["name"].as_str().unwrap(),
                item["state"]["presence"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(found.len(), items.len(), "each label is listed once");
    found
}

fn assert_failed(scan: &Scan, reason: &str) {
    let row = scan.coverage();
    assert_eq!(row["status"], "failed", "{}", scan.text);
    assert_eq!(row["reasons"], json!([reason]));
    assert_eq!(row["items"], 0);
    assert_eq!(scan.rows("items"), [] as [Value; 0]);
    scan.assert_incomplete(true);
}

#[cfg(unix)]
#[test]
fn presence_denied_entry_is_partial() {
    let root = empty_home();
    let config = root.path().join("home/.config");
    fs::create_dir_all(config.join("systemd/user")).unwrap();
    fs::write(root.path().join("home/.gitconfig"), "").unwrap();
    let Some(_denied) = Denied::new(&config) else {
        return;
    };

    for (collector, denied, readable, items) in [
        (
            Collector::Directories,
            "~/.config/systemd/user",
            ("~/.config", "directory"),
            8,
        ),
        (
            Collector::Config,
            "~/.config/nvim",
            ("~/.gitconfig", "file"),
            7,
        ),
    ] {
        let scan = Scan::below(root.path(), collector);
        let row = scan.coverage();
        assert_eq!(
            row["status"], "partial",
            "a denied entry makes the scope partial"
        );
        assert_eq!(row["reasons"], json!(["items-unreadable"]));
        assert_eq!(row["items"], items);
        let presence = presence(&scan);
        assert_eq!(presence.len(), items);
        assert!(!presence.contains_key(denied), "{denied} was not observed");
        assert!(!scan.text.contains(denied), "{}", scan.text);
        assert_eq!(presence.get(readable.0), Some(&readable.1));
        scan.assert_incomplete(true);
    }
}

#[test]
fn presence_absent_is_an_observation() {
    let root = empty_home();
    let scan = Scan::below(root.path(), Collector::Directories);
    let empty = presence(&scan);
    assert_eq!(empty.len(), 9);
    assert!(empty.values().all(|kind| *kind == "absent"), "{empty:?}");
    assert_eq!(scan.coverage()["status"], "complete");
    assert_eq!(scan.coverage()["reasons"], json!([]));
    scan.assert_incomplete(false);

    fs::write(root.path().join("home/.config"), "").unwrap();
    let scan = Scan::below(root.path(), Collector::Directories);
    let below_file = presence(&scan);
    assert_eq!(below_file["~/.config"], "file");
    assert_eq!(below_file["~/.config/systemd/user"], "absent");
    assert_eq!(scan.coverage()["status"], "complete");
}

#[test]
fn scope_evidence_presence_honors_the_registry_deadline() {
    use crate::scan::{Budget, CoverageReason, CoverageStatus, registry};
    use std::time::Duration;

    let root = empty_home();
    let env = ScanEnv::for_tests(root.path());
    for collector in [Collector::Config, Collector::Directories] {
        let spec = registry()
            .into_iter()
            .find(|spec| spec.at.collector == collector)
            .unwrap();
        let (status, reasons, items) =
            (spec.collect)(&env, &Budget::start(Duration::ZERO)).into_parts();
        assert_ne!(
            status,
            CoverageStatus::Complete,
            "expired work cannot prove absence"
        );
        assert!(reasons.contains(&CoverageReason::TimedOut));
        assert!(items.is_empty());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn scope_evidence_verified_home_can_report_absence() {
    use crate::scan::{Budget, CoverageStatus, presence};
    use std::time::Duration;

    let root = empty_home();
    let env = ScanEnv::for_tests(root.path());
    let collect = || presence::config(&env, &Budget::start(Duration::from_secs(5)));
    let mut first = collect();
    let proof = first.take_evidence().unwrap();
    let (status, _, items) = first.into_parts();
    assert_eq!(status, CoverageStatus::Complete);
    assert_eq!(items.len(), presence::CONFIG.len());
    assert!(items.iter().all(|item| matches!(
        item.state,
        crate::scan::LiveState::Presence {
            presence: crate::scan::PresenceKind::Absent
        }
    )));
    fs::rename(root.path().join("home"), root.path().join("old-home")).unwrap();
    fs::create_dir(root.path().join("home")).unwrap();
    assert_ne!(Some(proof), collect().take_evidence());
}

#[cfg(unix)]
#[test]
fn presence_unreadable_home_fails() {
    let root = empty_home();
    let Some(_denied) = Denied::new(&root.path().join("home")) else {
        return;
    };
    for collector in [Collector::Directories, Collector::Config] {
        assert_failed(&Scan::below(root.path(), collector), "access-denied");
    }
}

#[test]
fn presence_unknown_home_fails() {
    let root = empty_home();
    for collector in [Collector::Directories, Collector::Config] {
        let scan = Scan::of(&registered(collector), || {
            let mut env = ScanEnv::for_tests(root.path());
            env.home = None;
            env
        });
        assert_failed(&scan, "home-unknown");
    }
}

/// A home that does not exist, such as one that is not mounted, says nothing about its
/// contents.
#[test]
fn presence_missing_home_fails() {
    let root = tempfile::tempdir().expect("create isolated root");
    let scan = Scan::below(root.path(), Collector::Directories);
    assert_failed(&scan, "home-unknown");
}

#[cfg(unix)]
#[test]
fn presence_restored_access_restores_results() {
    let root = empty_home();
    let config = root.path().join("home/.config");
    fs::create_dir_all(config.join("systemd/user")).unwrap();
    let scan = || Scan::below(root.path(), Collector::Directories);

    let first = scan();
    assert_eq!(first.coverage()["status"], "complete");
    let Some(denied) = Denied::new(&config) else {
        return;
    };
    assert_eq!(scan().coverage()["status"], "partial");
    drop(denied);
    let restored = scan();
    assert_eq!(restored.json, first.json);
    assert_eq!(restored.json["digest"], first.json["digest"]);
}

#[test]
fn presence_config_reports_kind_only() {
    const MARKER: &str = "private-marker";
    let root = empty_home();
    let home = root.path().join("home");
    fs::create_dir_all(home.join(".config/nvim")).unwrap();
    fs::write(home.join(".gitconfig"), MARKER).unwrap();
    fs::write(home.join(".bashrc"), MARKER).unwrap();

    let scan = Scan::below(root.path(), Collector::Config);
    let expected = BTreeMap::from([
        ("~/.bashrc", "file"),
        ("~/.bash_profile", "absent"),
        ("~/.zshrc", "absent"),
        ("~/.profile", "absent"),
        ("~/.config/fish/config.fish", "absent"),
        ("~/.gitconfig", "file"),
        ("~/.config/git/config", "absent"),
        ("~/.config/mise/config.toml", "absent"),
        ("~/.cargo/config.toml", "absent"),
        ("~/.config/starship.toml", "absent"),
        ("~/.tmux.conf", "absent"),
        ("~/.config/nvim", "directory"),
        ("~/.config/Code/User/settings.json", "absent"),
    ]);
    assert_eq!(presence(&scan), expected);
    for item in scan.rows("items") {
        assert_eq!(item["class"], "configuration");
        assert_eq!(
            item["state"].as_object().unwrap().len(),
            2,
            "a state has its kind and presence only: {item}"
        );
    }
    assert_eq!(scan.coverage()["status"], "complete");
    let row = scan
        .text
        .lines()
        .find(|line| line.contains("~/.gitconfig"))
        .expect("a text row for ~/.gitconfig");
    assert!(row.ends_with("file"), "{row}");
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(!report.contains(MARKER), "no file content is reported");
    }
}

/// What is behind a link to nothing may be on a disk that is not mounted.
#[cfg(unix)]
#[test]
fn presence_behind_a_broken_link_is_unknown() {
    let root = empty_home();
    let disk = root.path().join("disk");
    std::os::unix::fs::symlink(&disk, root.path().join("home/.config")).unwrap();
    let scan = Scan::below(root.path(), Collector::Directories);
    let found = presence(&scan);
    assert_eq!(found["~/.config"], "symlink");
    assert_eq!(found.get("~/.config/systemd/user"), None);
    assert_eq!(scan.coverage()["status"], "partial");
    assert_eq!(scan.coverage()["reasons"], json!(["items-unreadable"]));

    fs::create_dir(disk).unwrap();
    let scan = Scan::below(root.path(), Collector::Directories);
    assert_eq!(presence(&scan)["~/.config/systemd/user"], "absent");
    assert_eq!(scan.coverage()["status"], "complete");
}
