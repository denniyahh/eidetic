//! Persisted-history invariants exercised through the production CLI.

#![cfg(target_os = "linux")]

use proptest::prelude::*;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn eidetic(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_eidetic"))
        .env_clear()
        .env("HOME", root.join("home"))
        .env("XDG_STATE_HOME", root.join("state"))
        .current_dir(root)
        .stdin(Stdio::null())
        .args(args)
        .output()
        .unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn phase09_prop_profile_pins_survive_reassignment(
        target in "[a-z]{1,6}",
        profile in "[a-z]{1,6}",
        first in 1u32..10_000,
        second in 10_000u32..20_000,
    ) {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path();
        fs::create_dir(root.join("home")).unwrap();
        let path = root.join("declaration.json");
        let input = path.to_str().unwrap();
        let first = format!("r{first}");
        let second = format!("r{second}");
        let declare = |revision: &str| {
            fs::write(&path, json!({
                "profiles": [
                    {"profile_id": profile, "revision_id": first, "entries": []},
                    {"profile_id": profile, "revision_id": second, "entries": []},
                ],
                "targets": [{
                    "target_id": target,
                    "kind": "workstation",
                    "assignment": {"profile_id": profile, "revision_id": revision},
                }],
            }).to_string()).unwrap();
        };
        let save = || {
            eidetic(root, &[
                "scan", "--include", "directories", "--save", "--format", "json",
                "--profile-input", input, "--target", &target,
            ])
        };
        declare(&first);
        prop_assert!(save().status.success());
        declare(&second);
        prop_assert!(save().status.success());
        let list = || eidetic(root, &["history", "list", "--format", "json"]);
        let original = list();
        prop_assert!(original.status.success());
        let rows: Value = serde_json::from_slice(&original.stdout).unwrap();
        let rows = rows["captures"].as_array().unwrap();
        prop_assert_eq!(rows.len(), 2);
        prop_assert_eq!(&rows[0]["digest"], &rows[1]["digest"]);
        prop_assert_ne!(&rows[0]["id"], &rows[1]["id"]);
        for (row, revision) in rows.iter().zip([first.as_str(), second.as_str()]) {
            prop_assert_eq!(&row["target"], &json!({
                "kind": "declared", "target_id": target, "profile_id": profile,
                "revision_id": revision,
            }));
        }
        declare("private-marker-dangling");
        let invalid = save();
        prop_assert!(!invalid.status.success());
        prop_assert!(invalid.stdout.is_empty());
        prop_assert_eq!(invalid.stderr.as_slice(), b"history.invalid-profile-pin\n");
        prop_assert_eq!(list().stdout, original.stdout);
    }
}
