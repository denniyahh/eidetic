//! Generated declarations exercise the same resolver and report as the installed command.

use proptest::prelude::*;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

struct Fixture {
    directory: tempfile::TempDir,
    input: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        for name in ["home", "no-providers"] {
            fs::create_dir(directory.path().join(name)).unwrap();
        }
        let input = directory.path().join("intent.json");
        Self { directory, input }
    }

    fn write(&self, declaration: &Value) {
        fs::write(&self.input, serde_json::to_vec(declaration).unwrap()).unwrap();
    }

    fn compare(&self, left: &str, right: &str) -> Result<Value, String> {
        let output = self.run(&[
            "diff",
            left,
            right,
            "--input",
            "intent.json",
            "--format",
            "json",
        ]);
        if !output.status.success() {
            assert_eq!(output.status.code(), Some(2));
            assert!(output.stdout.is_empty());
            return Err(String::from_utf8(output.stderr).unwrap().trim_end().into());
        }
        assert!(output.stderr.is_empty());
        Ok(serde_json::from_slice(&output.stdout).unwrap())
    }

    fn run(&self, args: &[&str]) -> Output {
        let root = self.directory.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_eidetic"));
        command
            .env_clear()
            .env("HOME", root.join("home"))
            .env("PATH", root.join("no-providers"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .current_dir(root)
            .stdin(Stdio::null())
            .args(args);
        if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
            command.env("LLVM_PROFILE_FILE", profile);
        }
        command.output().unwrap()
    }
}

fn pin(profile: &str, revision: &str) -> Value {
    json!({"profile_id":profile,"revision_id":revision})
}

fn revision(profile: &str, id: &str, parent: Value, entries: &[Value]) -> Value {
    json!({"profile_id":profile,"revision_id":id,"parent":parent,"entries":entries})
}

#[test]
fn diff_declared_binary_assignment_witness() {
    let fixture = Fixture::new();
    let base = pin("team", "r1");
    fixture.write(&json!({
        "profiles":[revision("team","r1",Value::Null,&[])],
        "targets":[{"target_id":"vm","kind":"vm","assignment":base}]
    }));
    let output = fixture.run(&[
        "diff",
        "target:vm@team/r1",
        "target:vm",
        "--input",
        "intent.json",
        "--format",
        "json",
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["before"], report["after"]);
    assert_eq!(report["before"]["revision"], base);
    assert_eq!(report["rows"], json!([]));
    assert!(!fixture.directory.path().join("state").exists());
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn diff_declared_order_and_reversal(
        generated in prop::collection::btree_map(0u8..48, (any::<u16>(), any::<bool>(), any::<u16>()), 1..20),
        extra_parent in any::<bool>(),
    ) {
        let fixture = Fixture::new();
        let base = pin("team", "r1");
        let child = pin("vm", "r2");
        let mut original = vec![
            json!({"key":"same-override","op":"set","value":"stable"}),
            json!({"key":"same-omission","op":"omit"}),
            json!({"key":"override-omission","op":"omit"}),
        ];
        let mut overrides = vec![
            original[0].clone(),
            original[2].clone(),
            json!({"key":"omit-only","op":"omit"}),
        ];
        let mut shuffle = std::collections::BTreeMap::new();
        let mut provenance_changes = 2;
        for (&id, &(value, override_here, rank)) in &generated {
            let key = format!("setting-{id:02}");
            let setting = json!({"key":key,"op":"set","value":format!("v{value}")});
            original.push(setting.clone());
            if override_here {
                overrides.push(setting);
                provenance_changes += 1;
            }
            shuffle.insert(key, rank);
        }
        let parent = if extra_parent { pin("team", "r2") } else { base.clone() };
        let mut profiles = vec![
            revision("team", "r1", Value::Null, &original),
            revision("team", "r2", base.clone(), &[]),
            revision("vm", "r2", parent.clone(), &overrides),
        ];
        let targets = vec![
            json!({"target_id":"before","kind":"vm","assignment":base,
                   "history":[{"record_id":"last","revision":child}]}),
            json!({"target_id":"after","kind":"vm","assignment":child,
                   "history":[{"record_id":"last","revision":base}]}),
        ];
        fixture.write(&json!({"profiles":profiles,"targets":targets}));
        let left = "target:before@team/r1";
        let right = "target:after@vm/r2";
        let report = fixture.compare(left, right).unwrap();
        let reversed = fixture.compare(right, left).unwrap();
        prop_assert_eq!(&report["before"]["revision"], &base);
        prop_assert_eq!(&report["after"]["revision"], &child);
        prop_assert_eq!(&report["before"], &reversed["after"]);
        prop_assert_eq!(&report["after"], &reversed["before"]);
        prop_assert_eq!(&report["counts"], &reversed["counts"]);
        prop_assert_eq!(&report["counts"]["value_changed"], &1);
        prop_assert_eq!(&report["counts"]["provenance_changed"], &provenance_changes);
        prop_assert_eq!(&report["counts"]["equal"], &(generated.len() + 3 - provenance_changes));
        let rows = report["rows"].as_array().unwrap();
        prop_assert_eq!(rows.len(), generated.len() + 4);
        prop_assert!(rows.windows(2).all(|pair| pair[0]["key"].as_str() < pair[1]["key"].as_str()));
        prop_assert_eq!(&rows[0]["key"], "omit-only");
        prop_assert_eq!(&rows[0]["before"]["state"], "absent");
        prop_assert_eq!(&rows[0]["after"]["state"], "omitted");
        for (key, verdict) in [
            ("same-omission", "equal"),
            ("override-omission", "provenance-changed"),
        ] {
            let row = rows.iter().find(|row| row["key"] == key).unwrap();
            prop_assert_eq!(&row["before"]["state"], "omitted");
            prop_assert_eq!(&row["after"]["state"], "omitted");
            prop_assert_eq!(&row["verdict"], verdict);
        }
        for (forward, backward) in rows.iter().zip(reversed["rows"].as_array().unwrap()) {
            prop_assert_eq!(&forward["key"], &backward["key"]);
            prop_assert_eq!(&forward["before"], &backward["after"]);
            prop_assert_eq!(&forward["after"], &backward["before"]);
            prop_assert_eq!(&forward["verdict"], &backward["verdict"]);
        }

        let rank = |entry: &Value| shuffle.get(entry["key"].as_str().unwrap()).copied().unwrap_or(0);
        original.sort_by_key(rank);
        overrides.sort_by_key(rank);
        profiles[0] = revision("team", "r1", Value::Null, &original);
        profiles[2] = revision("vm", "r2", parent, &overrides);
        profiles.reverse();
        fixture.write(&json!({"profiles":profiles,"targets":[&targets[1], &targets[0]]}));
        prop_assert_eq!(fixture.compare(left, right).unwrap(), report);
        prop_assert_eq!(fixture.compare(right, left).unwrap(), reversed);
        prop_assert_eq!(fixture.compare("target:before@vm/r2", right).unwrap_err(), "diff.pin-mismatch");
    }

    #[test]
    fn diff_declared_invalid_ancestry(length in 2usize..20, cycle in any::<bool>()) {
        let fixture = Fixture::new();
        let mut chain = Vec::new();
        for id in 0..length {
            let parent = if id == 0 { Value::Null } else { pin("team", &format!("r{}", id - 1)) };
            chain.push(revision("team", &format!("r{id}"), parent, &[]));
        }
        let last = format!("r{}", length - 1);
        let last_selector = format!("revision:team/{last}");
        fixture.write(&json!({"profiles":chain}));
        prop_assert!(fixture.compare("revision:team/r0", &last_selector).is_ok());
        chain[0]["parent"] = if cycle { pin("team", &last) } else { pin("team", "missing") };
        fixture.write(&json!({"profiles":chain}));
        let expected = if cycle { "profiles.cycle" } else { "profiles.unknown-revision" };
        prop_assert_eq!(fixture.compare("revision:team/r0", &last_selector).unwrap_err(), expected);
    }

    #[test]
    fn diff_declared_withheld_value_verdict(both_withheld in any::<bool>()) {
        let blocked = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        let other = if both_withheld { blocked.as_str() } else { "safe-value" };
        let fixture = Fixture::new();
        fixture.write(&json!({"profiles":[
            revision("team", "r1", Value::Null, &[json!({"key":"setting","op":"set","value":blocked})]),
            revision("team", "r2", Value::Null, &[json!({"key":"setting","op":"set","value":other})]),
        ]}));
        for (before, after) in [("revision:team/r1", "revision:team/r2"), ("revision:team/r2", "revision:team/r1")] {
            let report = fixture.compare(before, after).unwrap();
            prop_assert_eq!(&report["counts"]["unknown"], &1);
            prop_assert_eq!(&report["rows"][0]["verdict"], "unknown");
            prop_assert_eq!(&report["gaps"], &json!(["value-withheld"]));
            prop_assert!(!report.to_string().contains(&blocked));
        }
    }
}
