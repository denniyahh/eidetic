//! Generated declarations exercise the same resolver and report as the installed command.

use proptest::prelude::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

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
        let mut command = self.command();
        command.args(args);
        self.output(command)
    }

    fn command(&self) -> Command {
        let root = self.directory.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_eidetic"));
        command
            .env_clear()
            .env("HOME", root.join("home"))
            .env("PATH", root.join("no-providers"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .env("TMPDIR", root)
            .current_dir(root)
            .stdin(Stdio::null());
        if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
            command.env("LLVM_PROFILE_FILE", profile);
        }
        command
    }

    fn output(&self, mut command: Command) -> Output {
        let stdout = tempfile::NamedTempFile::new_in(self.directory.path()).unwrap();
        let stderr = tempfile::NamedTempFile::new_in(self.directory.path()).unwrap();
        let mut child = command
            .stdout(stdout.reopen().unwrap())
            .stderr(stderr.reopen().unwrap())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(30);
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                child.wait().unwrap();
                panic!("property fixture CLI exceeded its 30 second bound");
            }
            std::thread::park_timeout(Duration::from_millis(5));
        };
        Output {
            status,
            stdout: fs::read(stdout.path()).unwrap(),
            stderr: fs::read(stderr.path()).unwrap(),
        }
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
        // Each case starts the installed command several times. Keep cases
        // bounded for the shared property-tests job.
        cases: ProptestConfig::default().cases.min(24),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn property_diff_declared_order_and_reversal(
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
    fn property_diff_declared_invalid_ancestry(length in 2usize..20, cycle in any::<bool>()) {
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
    fn property_diff_declared_withheld_value_verdict(both_withheld in any::<bool>()) {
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

#[cfg(target_os = "linux")]
mod saved_coverage {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    const APP: &str = "org.example.Editor";

    fn store_fixture() -> Fixture {
        let fixture = Fixture::new();
        let root = fixture.directory.path();
        for path in ["config/installations.d", "flatpak-user"] {
            fs::create_dir_all(root.join(path)).unwrap();
        }
        fixture.write(&json!({
            "profiles": [revision("team", "r1", Value::Null, &[])],
            "targets": [
                {"target_id": "left", "kind": "vm", "assignment": pin("team", "r1")},
                {"target_id": "right", "kind": "vm", "assignment": pin("team", "r1")}
            ]
        }));
        fixture
    }

    fn active(installation: &Path, app: &str, slot: &str) -> PathBuf {
        installation
            .join("app")
            .join(app)
            .join("x86_64")
            .join(slot)
            .join("active")
    }

    fn deploy(installation: &Path, app: &str, slot: &str) {
        let path = active(installation, app, slot);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    fn row(app: &str, slot: &str, version: &str, origin: &str) -> String {
        format!("{app}\t{version}\t{slot}\tx86_64\t{origin}\n")
    }

    fn capture(fixture: &Fixture, installation: &Path, target: &str, rows: &str) -> String {
        capture_target(fixture, installation, Some(target), rows)
    }

    fn capture_target(
        fixture: &Fixture,
        installation: &Path,
        target: Option<&str>,
        rows: &str,
    ) -> String {
        capture_scopes(fixture, installation, target, rows, &["flatpak"])
    }

    fn capture_scopes(
        fixture: &Fixture,
        installation: &Path,
        target: Option<&str>,
        rows: &str,
        collectors: &[&str],
    ) -> String {
        let root = fixture.directory.path();
        fs::create_dir_all(installation.join("repo")).unwrap();
        fs::create_dir_all(installation.join("app")).unwrap();
        fake_version_output(fixture, "flatpak", rows);
        let mut command = fixture.command();
        command
            .env("FLATPAK_SYSTEM_DIR", installation)
            .env("FLATPAK_USER_DIR", root.join("flatpak-user"))
            .env("FLATPAK_CONFIG_DIR", root.join("config"))
            .args([
                "scan",
                "--exclude",
                "flatpak/user",
                "--save",
                "--format",
                "json",
            ]);
        for collector in collectors {
            command.args(["--include", collector]);
        }
        if let Some(target) = target {
            command.args(["--profile-input", "intent.json", "--target", target]);
        }
        let output = fixture.output(command);
        output_json(output)["saved"]["reference"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn output_json(output: Output) -> Value {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn fake_version_output(fixture: &Fixture, program: &str, output: &str) {
        let path = fixture.directory.path().join("no-providers").join(program);
        fs::write(&path, format!("#!/bin/sh\nprintf '%s' '{output}'\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }

    fn runtime_identity(collector: &str, name: &str) -> Value {
        json!({"target":"this-machine", "collector":collector, "scope":"system",
            "class":"language-runtimes", "name":name, "slot":null, "field":"versions"})
    }

    fn capture_providers(fixture: &Fixture, rows: &str, collectors: &[&str]) -> String {
        let installation = fixture.directory.path().join("flatpak-system");
        capture_scopes(fixture, &installation, Some("left"), rows, collectors)
    }

    fn diff(fixture: &Fixture, before: &str, after: &str) -> Value {
        let program = fixture.directory.path().join("no-providers/flatpak");
        if program.exists() {
            fs::remove_file(program).unwrap();
        }
        output_json(fixture.run(&["diff", before, after, "--format", "json"]))
    }

    fn system_scope(report: &Value) -> &Value {
        report["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["collector"] == "flatpak" && row["scope"] == "system")
            .unwrap()
    }

    fn mapping_edge(saved: &str) -> Value {
        json!({
            "capture_id":saved.strip_prefix("id:").unwrap(),
            "target":{"kind":"declared","target_id":"left","profile_id":"team","revision_id":"r1"},
            "revision":pin("team","r1"),
            "key":"setting",
            "observed":{"target":"this-machine","collector":"flatpak","scope":"system",
                "class":"applications","name":APP,"slot":"x86_64/stable","field":"versions"},
        })
    }

    fn declare_mapping_settings(fixture: &Fixture) {
        fixture.write(&json!({
            "profiles":[revision("team", "r1", Value::Null, &[
                json!({"key":"setting","op":"set","value":"1.0"}),
                json!({"key":"competing","op":"set","value":"2.0"}),
            ])],
            "targets":[{"target_id":"left","kind":"vm","assignment":pin("team","r1")}],
        }));
    }

    fn mapped(fixture: &Fixture, saved: &str, input: &str) -> Output {
        fs::write(fixture.directory.path().join("mapping.json"), input).unwrap();
        fixture.run(&[
            "diff",
            saved,
            "desired",
            "--format",
            "json",
            "--input",
            "intent.json",
            "--mapping",
            "mapping.json",
        ])
    }

    fn explanation<'a>(report: &'a Value, identity: &Value) -> &'a Value {
        report["intent"]["observations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| &row["observed"] == identity)
            .unwrap()
    }

    fn compare_mapping(fixture: &Fixture, saved: &str, baseline: &str, extra: &[&str]) -> Output {
        let mut args = vec![
            "diff",
            saved,
            baseline,
            "--input",
            "intent.json",
            "--mapping",
            "mapping.json",
        ];
        args.extend_from_slice(extra);
        fixture.run(&args)
    }

    fn copy_observation(fixture: &Fixture, saved: &str) -> Output {
        fixture.run(&[
            "profiles",
            "edit",
            "--operation",
            "copy",
            "--from",
            saved,
            "--key",
            "setting",
            "--profile",
            "team",
            "--revision",
            "r1",
            "--new-revision",
            "next",
            "--input",
            "intent.json",
            "--mapping",
            "mapping.json",
            "--format",
            "json",
        ])
    }

    fn with_alternative(edge: &Value, alternative: &Value) -> Value {
        json!({"schema_revision":1, "fields":[edge], "alternatives":[{
            "capture_id":edge["capture_id"], "target":edge["target"],
            "revision":edge["revision"], "key":edge["key"],
            "expected":edge["observed"], "alternative":alternative,
        }]})
    }

    #[test]
    fn issue39_reuse_mapping_across_checked_captures() {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        fake_version_output(&fixture, "python3", "Python 3.14.1\n");
        let python = runtime_identity("python", "python");
        let mut fields = vec![];
        for _ in 0..3 {
            let mut field = mapping_edge(&capture_providers(&fixture, "", &["python"]));
            field["observed"] = python.clone();
            fields.push(field);
        }
        let saved = format!("id:{}", fields[0]["capture_id"].as_str().unwrap());
        let omit = || {
            fixture.run(&[
                "profiles",
                "edit",
                "--operation",
                "omit",
                "--key",
                "setting",
                "--profile",
                "team",
                "--revision",
                "r1",
                "--new-revision",
                "next",
                "--input",
                "intent.json",
                "--mapping",
                "mapping.json",
                "--format",
                "json",
            ])
        };
        let mut mapping = json!({"schema_revision":1,"fields":fields});
        let run = |mapping: &Value| output_json(mapped(&fixture, &saved, &mapping.to_string()));
        assert_eq!(explanation(&run(&mapping), &python)["selectable"], true);
        assert_eq!(
            output_json(copy_observation(&fixture, &saved))["source"]["value"],
            "3.14.1"
        );
        output_json(omit());
        mapping["fields"][1]["capture_id"] = json!("aB3dE6gH9jK2mN5pQ8rS1tU4");
        assert_eq!(explanation(&run(&mapping), &python)["selectable"], false);
        assert_eq!(omit().stderr, b"profiles.unsafe-input\n");
    }

    #[test]
    fn issue39_uncollected_provider_is_not_absent() {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        fake_version_output(&fixture, "python3", "Python 3.14.1\n");
        let saved = capture_providers(&fixture, "", &["python"]);
        let flatpak = mapping_edge(&saved);
        let mut direct = flatpak.clone();
        direct["observed"] = runtime_identity("python", "python");
        for (a, b) in [(&direct, &flatpak), (&flatpak, &direct)] {
            let report = output_json(mapped(
                &fixture,
                &saved,
                &with_alternative(a, &b["observed"]).to_string(),
            ));
            let row = explanation(&report, &direct["observed"]);
            assert_eq!(row["verdict"], "unknown");
            assert_eq!(row["selectable"], false);
            assert!(!copy_observation(&fixture, &saved).status.success());
        }
    }

    #[test]
    fn issue39_dependency_limits_preserve_observations() {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        let saved = capture_providers(&fixture, "", &["flatpak"]);
        let entries: Vec<_> = (0..100)
            .map(|n| json!({"key":format!("k{n}"),"op":"set","value":"1"}))
            .collect();
        fixture.write(&json!({"profiles":[revision("team","r1",Value::Null,&entries)]}));
        let ep = |n| json!({"revision":pin("team","r1"),"key":format!("k{n}")});
        let edge = |i, j| json!({"from":ep(i),"to":ep(j)});
        let check = |edges: Vec<Value>| {
            let m = json!({"schema_revision":1,"dependencies":edges});
            let report = output_json(mapped(&fixture, &saved, &m.to_string()));
            assert!(!report["coverage"].as_array().unwrap().is_empty());
            report["intent"]["dependencies"][0]["state"].clone()
        };
        assert_eq!(
            check((0..49).map(|i| edge(i * 2, i * 2 + 1)).collect()),
            "known"
        );
        assert_eq!(
            check((0..50).map(|i| edge(i * 2, i * 2 + 1)).collect()),
            "unknown"
        );
        assert_eq!(check(vec![edge(0, 1), edge(1, 2), edge(2, 0)]), "unknown");
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: ProptestConfig::default().cases.min(6),
            failure_persistence: None,
            ..ProptestConfig::default()
        })]
        #[test]
        fn property_edit_issue39_longer_dependency_cycles(length in 3usize..15, across in any::<bool>()) {
            check_cycle(length, across);
        }
    }

    #[test]
    fn issue39_cycle_returns_through_another_revision() {
        check_cycle(3, true);
    }

    fn check_cycle(length: usize, across: bool) {
        let fixture = store_fixture();
        let entries: Vec<_> = (0..length)
            .map(|n| json!({"key":format!("k{n}"),"op":"set","value":"1"}))
            .collect();
        fixture.write(&json!({
            "profiles":[revision("team","r1",Value::Null,&entries), revision("other","r1",Value::Null,&entries)],
            "targets":[{"target_id":"left","kind":"vm","assignment":pin("team","r1")}]
        }));
        let saved = capture_providers(&fixture, "", &["flatpak"]);
        let endpoint = |i| {
            let profile = if across && i != 0 { "other" } else { "team" };
            json!({"revision":pin(profile,"r1"),"key":format!("k{i}")})
        };
        let link = |i, j| json!({"from":endpoint(i),"to":endpoint(j)});
        let mut edges: Vec<Value> = (1..length).map(|i| link(i - 1, i)).collect();
        let check = |edges: &[Value], expected: &[Value]| {
            let mapping = json!({"schema_revision":1,"dependencies":edges});
            let report = output_json(mapped(&fixture, &saved, &mapping.to_string()));
            let dependencies = &report["intent"]["dependencies"][0];
            let state = if expected.is_empty() {
                "unknown"
            } else {
                "known"
            };
            assert_eq!(dependencies["state"], state);
            let shown = dependencies["edges"].as_array().unwrap();
            assert_eq!(shown.len(), expected.len());
            for edge in expected {
                assert!(shown.contains(edge), "missing {edge} in {shown:?}");
            }
            fixture.run(&[
                "profiles",
                "edit",
                "--operation",
                "omit",
                "--key",
                "k0",
                "--profile",
                "team",
                "--revision",
                "r1",
                "--new-revision",
                "next",
                "--input",
                "intent.json",
                "--mapping",
                "mapping.json",
                "--format",
                "json",
            ])
        };
        // Only k0 belongs to the selected revision on a cross-revision path.
        let incident = if across { &edges[..1] } else { &edges[..] };
        assert!(check(&edges, incident).status.success());
        if across && length == 3 {
            let incoming = [link(2, 1), link(1, 0)];
            assert!(check(&incoming, &incoming[1..]).status.success());
            let both = [link(2, 0), link(0, 1)];
            assert!(check(&both, &both).status.success());
        }
        edges.push(link(length - 1, 0));
        let rejected = check(&edges, &[]);
        assert_eq!(rejected.stderr, b"profiles.edit.invalid-dependencies\n");
        assert!(rejected.stdout.is_empty());
    }

    fn check_alternative_key_conflict(variant: u8) {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        let installation = fixture.directory.path().join("flatpak-system");
        deploy(&installation, APP, "stable");
        fake_version_output(&fixture, "python3", "Python 3.14.1\n");
        let saved = capture_providers(
            &fixture,
            &row(APP, "stable", "2.0", "origin"),
            &["python", "flatpak"],
        );
        let mut field = mapping_edge(&saved);
        let flatpak = field["observed"].clone();
        let python = runtime_identity("python", "python");
        field["observed"] = python.clone();
        let mut map = with_alternative(&field, &flatpak);
        let edge = &mut map["alternatives"][0];
        match variant {
            0 => {
                edge["expected"]["field"] = json!("origin");
                edge["alternative"]["field"] = json!("origin");
            }
            1 => {
                edge["expected"] = flatpak.clone();
                edge["expected"]["name"] = json!("org.example.Other");
            }
            _ => {
                edge["expected"] = flatpak.clone();
                edge["expected"]["slot"] = json!("x86_64/beta");
            }
        }
        let mut unrelated = map.clone();
        unrelated["alternatives"][0]["key"] = json!("competing");
        let mut stale = map.clone();
        stale["alternatives"][0]["revision"] = pin("team", "old");
        for (input, selectable) in [(unrelated, true), (stale, true), (map, false)] {
            let report = output_json(mapped(&fixture, &saved, &input.to_string()));
            let direct = explanation(&report, &python);
            assert_eq!(direct["selectable"], selectable);
            let edit = copy_observation(&fixture, &saved);
            if selectable {
                assert_eq!(output_json(edit)["source"]["value"], "3.14.1");
            } else {
                assert_eq!(direct["reason"], "mapping-ambiguous");
                assert_eq!(edit.stderr, b"profiles.edit.unselectable\n");
                assert!(edit.stdout.is_empty());
            }
        }
    }

    fn check_split_filter(reverse: bool) {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        let save = |prefix: &str, versions: &[&str]| {
            let root = fixture.directory.path().join(prefix);
            fs::create_dir_all(root.join("Caskroom")).unwrap();
            for version in versions {
                let entry = root.join("Cellar/example-tool").join(version);
                fs::create_dir_all(&entry).unwrap();
                fs::write(
                    entry.join("INSTALL_RECEIPT.json"),
                    r#"{"installed_on_request":true,"source":{"tap":"example/tap"}}"#,
                )
                .unwrap();
            }
            let mut cmd = fixture.command();
            cmd.env("HOMEBREW_PREFIX", root).args([
                "scan",
                "--include",
                "homebrew",
                "--save",
                "--profile-input",
                "intent.json",
                "--target",
                "left",
                "--format",
                "json",
            ]);
            output_json(fixture.output(cmd))["saved"]["reference"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let many = save("many", &["1.0", "2.0"]);
        let one = save("one", &["1.0"]);
        let mut field = mapping_edge(&one);
        field["observed"] = json!({"target":"this-machine","collector":"homebrew","scope":"system","class":"development-tools","name":"example-tool","slot":null,"field":"versions"});
        fs::write(
            fixture.directory.path().join("mapping.json"),
            json!({"schema_revision":1,"fields":[field]}).to_string(),
        )
        .unwrap();
        let (before, after, one_side, many_side) = if reverse {
            (&one, &many, "before", "after")
        } else {
            (&many, &one, "after", "before")
        };
        for (reason, side, fact_reason) in [
            ("ambiguous-observation", many_side, "ambiguous-observation"),
            ("matches-declared-value", one_side, "different-population"),
        ] {
            let run = |format| {
                compare_mapping(
                    &fixture,
                    before,
                    after,
                    &["--reason", reason, "--format", format],
                )
            };
            let report = output_json(run("json"));
            assert_eq!(report["rows"].as_array().unwrap().len(), 1);
            assert_eq!(report["reason_counts"], json!({(fact_reason):1}));
            let explanations = report["intent"]["observations"].as_array().unwrap();
            assert_eq!(explanations.len(), 1);
            assert_eq!(explanations[0]["side"], side);
            let text = run("text");
            assert!(text.status.success());
            let text = String::from_utf8(text.stdout).unwrap();
            for (label, key) in [
                ("Reasons: ", "reason_counts"),
                ("Intent reasons: ", "intent_reason_counts"),
            ] {
                let counts: Value = serde_json::from_str(
                    text.lines()
                        .find_map(|line| line.strip_prefix(label))
                        .unwrap(),
                )
                .unwrap();
                assert_eq!(counts, report[key]);
            }
        }
    }

    #[test]
    fn issue40_conflicting_key_and_split_rows() {
        for variant in 0..3 {
            check_alternative_key_conflict(variant);
        }
    }

    #[test]
    fn issue40_same_target_split_filters() {
        for reverse in [false, true] {
            check_split_filter(reverse);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: ProptestConfig::default().cases.min(3),
            failure_persistence: None,
            ..ProptestConfig::default()
        })]
        #[test]
        fn property_edit_issue40_alternative_key(variant in 0u8..3) {
            check_alternative_key_conflict(variant);
        }
        #[test]
        fn property_diff_issue40_population_side(reverse in any::<bool>()) {
            check_split_filter(reverse);
        }
    }

    fn check_competing_providers(version: &str, duplicate_first: bool) {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        let root = fixture.directory.path();
        let installation = root.join("flatpak-system");
        fake_version_output(&fixture, "python3", "Python 3.14.1\n");
        let python = runtime_identity("python", "python");
        let capture = |rows: &str| capture_providers(&fixture, rows, &["python", "flatpak"]);
        let clean = row(APP, "stable", version, "origin");
        let competing = row(APP, "stable", "1.0", "origin");
        let duplicate = if duplicate_first {
            competing + &clean
        } else {
            clean.clone() + &competing
        };
        let missing = capture("");
        deploy(&installation, APP, "stable");
        for (saved, count, competing) in [
            (missing, 0, false),
            (capture(&clean), 0, true),
            (capture(&duplicate), 1, true),
        ] {
            let flatpak = mapping_edge(&saved);
            let mut direct = flatpak.clone();
            direct["observed"] = python.clone();
            let report = output_json(mapped(
                &fixture,
                &saved,
                &with_alternative(&direct, &flatpak["observed"]).to_string(),
            ));
            assert_eq!(
                system_scope(&report)["before"]["duplicate_identities"],
                count
            );
            let expected = explanation(&report, &python);
            if competing {
                assert_eq!(expected["reason"], "mapping-ambiguous");
                assert_eq!(expected["selectable"], false);
                assert_eq!(
                    explanation(&report, &flatpak["observed"])["reason"],
                    "mapping-ambiguous"
                );
                assert_eq!(
                    copy_observation(&fixture, &saved).stderr,
                    b"profiles.edit.unselectable\n"
                );

                let reversed = output_json(mapped(
                    &fixture,
                    &saved,
                    &with_alternative(&flatpak, &python).to_string(),
                ));
                for identity in [&python, &flatpak["observed"]] {
                    assert_eq!(
                        explanation(&reversed, identity)["reason"],
                        "mapping-ambiguous"
                    );
                    assert_eq!(explanation(&reversed, identity)["selectable"], false);
                }
            } else {
                assert_eq!(expected["selectable"], true);
                assert_eq!(
                    output_json(copy_observation(&fixture, &saved))["source"]["value"],
                    "3.14.1"
                );
            }
        }
    }

    #[test]
    fn issue37_cr08_competing_providers_block_copy_even_with_duplicates() {
        check_competing_providers("2.0", false);
    }

    #[test]
    fn issue37_cr08_retained_suffixes_support_explicit_substitution() {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        let installation = fixture.directory.path().join("flatpak-system");
        deploy(&installation, APP, "stable");
        for version in ["2.0", "2.0+vendor", "2.0:vendor"] {
            let saved = capture(
                &fixture,
                &installation,
                "left",
                &row(APP, "stable", version, "origin"),
            );
            let mut direct = mapping_edge(&saved);
            let alternative = direct["observed"].clone();
            direct["observed"]["name"] = json!("org.example.Missing");
            let report = output_json(mapped(
                &fixture,
                &saved,
                &with_alternative(&direct, &alternative).to_string(),
            ));
            for (identity, reason) in [
                (&direct["observed"], "expected-provider-unavailable"),
                (&alternative, "alternative-correspondence"),
            ] {
                assert_eq!(
                    explanation(&report, identity)["reason"],
                    reason,
                    "{version}"
                );
                assert_eq!(explanation(&report, identity)["selectable"], false);
            }
            assert_eq!(
                copy_observation(&fixture, &saved).stderr,
                b"profiles.edit.unselectable\n"
            );
            let control = output_json(mapped(
                &fixture,
                &saved,
                &json!({"schema_revision":1, "fields":[direct]}).to_string(),
            ));
            assert_eq!(
                explanation(&control, &direct["observed"])["reason"],
                "required-observation-absent"
            );
            assert_eq!(
                explanation(&control, &alternative)["reason"],
                "mapping-missing"
            );
        }
    }

    #[test]
    fn issue37_cr08_unavailable_alternative_value_is_ambiguous() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        declare_mapping_settings(&fixture);
        deploy(&installation, APP, "stable");
        let rows = row(APP, "stable", "2.0", "origin");
        let python = runtime_identity("python", "python");
        let missing = capture_providers(&fixture, &rows, &["python", "flatpak"]);
        let direct = mapping_edge(&missing);
        let report = output_json(mapped(
            &fixture,
            &missing,
            &with_alternative(&direct, &python).to_string(),
        ));
        assert_eq!(
            explanation(&report, &direct["observed"])["selectable"],
            false
        );

        fake_version_output(&fixture, "python3", "invalid version output\n");
        let saved = capture_providers(&fixture, &rows, &["python", "flatpak"]);
        let direct = mapping_edge(&saved);
        let map = with_alternative(&direct, &python);
        let report = output_json(mapped(&fixture, &saved, &map.to_string()));
        for identity in [&direct["observed"], &python] {
            let entry = explanation(&report, identity);
            assert_eq!(entry["reason"], "mapping-ambiguous");
            assert_eq!(entry["selectable"], false);
        }
        assert_eq!(
            copy_observation(&fixture, &saved).stderr,
            b"profiles.edit.unselectable\n"
        );
        let report = output_json(mapped(
            &fixture,
            &saved,
            &json!({"schema_revision":1, "fields":[direct]}).to_string(),
        ));
        assert_eq!(
            explanation(&report, &direct["observed"])["selectable"],
            true
        );
    }

    #[test]
    fn issue37_cr08_withheld_alternative_value_is_never_exposed_or_adopted() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        declare_mapping_settings(&fixture);
        deploy(&installation, APP, "stable");
        fake_version_output(&fixture, "python3", "Python 3.14.1\n");
        let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        let saved = capture_providers(
            &fixture,
            &row(APP, "stable", &marker, "origin"),
            &["python", "flatpak"],
        );
        let mut direct = mapping_edge(&saved);
        let alternative = direct["observed"].clone();
        direct["observed"] = runtime_identity("python", "python");
        let report = output_json(mapped(
            &fixture,
            &saved,
            &with_alternative(&direct, &alternative).to_string(),
        ));
        assert_eq!(system_scope(&report)["before"]["withheld_values"], 1);
        assert!(!report.to_string().contains(&marker));
        let text = compare_mapping(&fixture, &saved, "desired", &[]);
        assert!(text.status.success());
        assert!(!String::from_utf8(text.stdout).unwrap().contains(&marker));
        for identity in [&direct["observed"], &alternative] {
            assert_eq!(
                explanation(&report, identity)["reason"],
                "mapping-ambiguous"
            );
            assert_eq!(explanation(&report, identity)["selectable"], false);
        }
        let copy = copy_observation(&fixture, &saved);
        assert!(copy.stdout.is_empty());
        assert_eq!(copy.stderr, b"profiles.edit.unselectable\n");
    }

    #[test]
    fn issue36_duplicate_scope_cannot_certify_scalar() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        declare_mapping_settings(&fixture);
        deploy(&installation, APP, "stable");
        let original = row(APP, "stable", "1.0", "origin");
        let competing = row(APP, "stable", "2.0", "origin");
        let mut review_token = None;
        for (rows, duplicate) in [
            (original.clone(), false),
            (original.clone() + &competing, true),
            (competing + &original, true),
        ] {
            let saved = capture(&fixture, &installation, "left", &rows);
            let edge = mapping_edge(&saved);
            let report = output_json(mapped(
                &fixture,
                &saved,
                &json!({
                    "schema_revision":1, "fields":[edge],
                })
                .to_string(),
            ));
            assert_eq!(
                system_scope(&report)["before"]["duplicate_identities"],
                usize::from(duplicate)
            );
            let result = explanation(&report, &edge["observed"]);
            assert_eq!(result["selectable"], !duplicate);
            let reason = if duplicate {
                "observation-unavailable"
            } else {
                "matches-declared-value"
            };
            assert_eq!(result["reason"], reason);
            let text = compare_mapping(&fixture, &saved, "desired", &[]);
            assert!(text.status.success());
            assert!(String::from_utf8(text.stdout).unwrap().contains(reason));
            let copy = copy_observation(&fixture, &saved);
            if duplicate {
                assert_eq!(copy.status.code(), Some(2));
                assert_eq!(copy.stderr, b"profiles.edit.unselectable\n");
                assert!(copy.stdout.is_empty());
                let token: &str = review_token.as_deref().unwrap();
                let save = fixture.run(&[
                    "profiles",
                    "edit",
                    "--operation",
                    "copy",
                    "--from",
                    &saved,
                    "--key",
                    "setting",
                    "--profile",
                    "team",
                    "--revision",
                    "r1",
                    "--new-revision",
                    "next",
                    "--input",
                    "intent.json",
                    "--mapping",
                    "mapping.json",
                    "--save",
                    "rejected.json",
                    "--confirm",
                    token,
                ]);
                assert_eq!(save.stderr, b"profiles.edit.unselectable\n");
                assert!(!fixture.directory.path().join("rejected.json").exists());
            } else {
                let preview = output_json(copy);
                assert_eq!(preview["source"]["value"], "1.0");
                let token = preview["review_token"].as_str().unwrap();
                review_token = Some(token.to_owned());
                let save = fixture.run(&[
                    "profiles",
                    "edit",
                    "--operation",
                    "copy",
                    "--from",
                    &saved,
                    "--key",
                    "setting",
                    "--profile",
                    "team",
                    "--revision",
                    "r1",
                    "--new-revision",
                    "next",
                    "--input",
                    "intent.json",
                    "--mapping",
                    "mapping.json",
                    "--save",
                    "accepted.json",
                    "--confirm",
                    token,
                    "--format",
                    "json",
                ]);
                assert_eq!(output_json(save)["status"], "published");
            }
        }
    }

    #[test]
    fn issue36_absence_requires_identity_membership() {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        let root = fixture.directory.path();
        fs::write(root.join("home/.customrc"), "").unwrap();
        fs::create_dir(root.join("home/work")).unwrap();
        fs::write(root.join("home/work/Cargo.toml"), "").unwrap();
        fs::create_dir(root.join("home/scanned")).unwrap();
        let scan = fixture.run(&[
            "scan",
            "--include",
            "config",
            "--include",
            "projects",
            "--root",
            "home/scanned",
            "--save",
            "--profile-input",
            "intent.json",
            "--target",
            "left",
            "--format",
            "json",
        ]);
        let scan = output_json(scan);
        let saved = scan["saved"]["reference"].as_str().unwrap();
        let full = output_json(fixture.run(&["diff", saved, "desired", "--format", "json"]));
        for collector in ["config", "projects"] {
            let coverage = full["coverage"]
                .as_array()
                .unwrap()
                .iter()
                .find(|scope| scope["collector"] == collector)
                .unwrap();
            assert_eq!(coverage["before"]["absence_eligible"], true, "{collector}");
        }
        for (collector, scope, class, name, reason) in [
            (
                "config",
                "user",
                "configuration",
                "~/.bashrc",
                "required-observation-absent",
            ),
            (
                "config",
                "user",
                "configuration",
                "~/.customrc",
                "observation-unavailable",
            ),
            (
                "projects",
                "project",
                "projects",
                "~/work/Cargo.toml",
                "observation-unavailable",
            ),
        ] {
            let mut edge = mapping_edge(saved);
            edge["observed"] = json!({"target":"this-machine", "collector":collector,
                "scope":scope, "class":class, "name":name, "slot":null, "field":"presence"});
            let report = output_json(mapped(
                &fixture,
                saved,
                &json!({
                    "schema_revision":1, "fields":[edge],
                })
                .to_string(),
            ));
            assert_eq!(
                explanation(&report, &edge["observed"])["reason"],
                reason,
                "{name}"
            );
        }
    }

    fn check_singleton_probes(unmatched: [&str; 2]) {
        let fixture = store_fixture();
        declare_mapping_settings(&fixture);
        fake_version_output(&fixture, "python3", "Python 3.14.1\n");
        fake_version_output(&fixture, "node", "v22.1.0\n");
        let saved = capture_providers(&fixture, "", &["python", "node", "flatpak"]);
        for (collector, unmatched) in ["python", "node"].into_iter().zip(unmatched) {
            for (name, reason, selectable) in [
                (collector, "contradicts-declared-value", true),
                (unmatched, "observation-unavailable", false),
            ] {
                let mut edge = mapping_edge(&saved);
                edge["observed"] = runtime_identity(collector, name);
                let report = output_json(mapped(
                    &fixture,
                    &saved,
                    &json!({"schema_revision":1, "fields":[edge]}).to_string(),
                ));
                assert!(report["coverage"].as_array().unwrap().iter().any(|scope| {
                    scope["collector"] == collector && scope["before"]["absence_eligible"] == true
                }));
                let result = explanation(&report, &edge["observed"]);
                assert_eq!(result["reason"], reason, "{collector}/{name}");
                assert_eq!(result["selectable"], selectable);
            }
        }
        let edge = mapping_edge(&saved);
        let report = output_json(mapped(
            &fixture,
            &saved,
            &json!({"schema_revision":1, "fields":[edge]}).to_string(),
        ));
        assert_eq!(system_scope(&report)["before"]["absence_eligible"], true);
        assert_eq!(
            explanation(&report, &edge["observed"])["reason"],
            "required-observation-absent"
        );
    }

    #[test]
    fn issue37_cr09_singleton_probes_cannot_prove_other_names_absent() {
        check_singleton_probes(["python3", "nodejs"]);
    }

    #[test]
    fn issue36_repin_preserves_fact_alignment() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        deploy(&installation, APP, "stable");
        let before = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "1.0", "origin"),
        );
        fixture.write(&json!({
            "profiles":[revision("team","r2",Value::Null,&[])],
            "targets":[
                {"target_id":"left","kind":"vm","assignment":pin("team","r2")},
                {"target_id":"right","kind":"vm","assignment":pin("team","r2")},
            ],
        }));
        let equal = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "1.0", "origin"),
        );
        let changed = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "2.0", "origin"),
        );
        let other = capture(
            &fixture,
            &installation,
            "right",
            &row(APP, "stable", "2.0", "origin"),
        );
        fs::remove_file(active(&installation, APP, "stable")).unwrap();
        let gone = capture(&fixture, &installation, "left", "");
        for (saved, verdict, field) in [
            (equal, "equal", "versions"),
            (changed, "changed", "versions"),
            (other, "unaligned", "versions"),
            (gone, "removed", "presence"),
        ] {
            let report = diff(&fixture, &before, &saved);
            assert_eq!(report["before"]["target"]["revision_id"], "r1");
            assert_eq!(report["after"]["target"]["revision_id"], "r2");
            assert!(
                report["rows"].as_array().unwrap().iter().any(|fact| {
                    fact["key"]["name"] == APP
                        && fact["field"] == field
                        && fact["verdict"] == verdict
                }),
                "{verdict}: {}",
                report["rows"]
            );
        }
    }

    #[test]
    fn issue36_drift_is_independent_of_adoption() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        let set = |key| json!({"key":key,"op":"set","value":"1.0"});
        fixture.write(&json!({
            "profiles":[revision("team","r1",Value::Null,&[set("setting"),set("from"),set("to")])],
            "targets":[{"target_id":"left","kind":"vm","assignment":pin("team","r1")}],
        }));
        deploy(&installation, APP, "stable");
        let endpoint = |key| json!({"revision":pin("team","r1"),"key":key});
        let duplicate = json!({"from":endpoint("from"),"to":endpoint("to")});
        for (version, invalid_dependencies, reason, selectable) in [
            ("2.0", false, "contradicts-declared-value", true),
            ("2.0+vendor", false, "contradicts-declared-value", false),
            ("2.0:vendor", false, "contradicts-declared-value", false),
            ("1.0", true, "matches-declared-value", false),
        ] {
            let saved = capture(
                &fixture,
                &installation,
                "left",
                &row(APP, "stable", version, "origin"),
            );
            let edge = mapping_edge(&saved);
            let dependencies = if invalid_dependencies {
                vec![&duplicate, &duplicate]
            } else {
                vec![]
            };
            let report = output_json(mapped(
                &fixture,
                &saved,
                &json!({
                    "schema_revision":1, "fields":[edge], "dependencies":dependencies,
                })
                .to_string(),
            ));
            let result = explanation(&report, &edge["observed"]);
            assert_eq!(result["reason"], reason, "{version}");
            assert_eq!(result["selectable"], selectable, "{version}");
            assert_eq!(
                copy_observation(&fixture, &saved).status.success(),
                selectable
            );
        }
    }

    fn check_remote_dependency(variant: u8, version: &str) {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        let set = |key| json!({"key":key,"op":"set","value":"1.0"});
        fixture.write(&json!({
            "profiles":[
                revision("team","r1",Value::Null,&[set("setting"),set("local")]),
                revision("other","r1",Value::Null,&[set("from"),set("to")]),
            ],
            "targets":[{"target_id":"left","kind":"vm","assignment":pin("team","r1")}],
        }));
        deploy(&installation, APP, "stable");
        let saved = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", version, "origin"),
        );
        let field = mapping_edge(&saved);
        let endpoint = |profile, key| json!({"revision":pin(profile,"r1"),"key":key});
        let edge = |from, to| json!({"from":from,"to":to});
        let local = edge(endpoint("team", "setting"), endpoint("team", "local"));
        let remote = edge(endpoint("other", "from"), endpoint("other", "to"));
        let invalid = match variant {
            0 => remote.clone(),
            1 => edge(endpoint("other", "from"), endpoint("other", "missing")),
            2 => edge(endpoint("other", "to"), endpoint("other", "from")),
            3 => edge(endpoint("other", "to"), endpoint("other", "to")),
            _ => edge(endpoint("other", "to"), endpoint("missing", "to")),
        };
        for selectable in [true, false] {
            let mut dependencies = vec![&local, &remote];
            if !selectable {
                dependencies.push(&invalid);
            }
            let report = output_json(mapped(
                &fixture,
                &saved,
                &json!({"schema_revision":1, "fields":[field], "dependencies":dependencies})
                    .to_string(),
            ));
            let result = explanation(&report, &field["observed"]);
            assert_eq!(result["reason"], "contradicts-declared-value");
            assert_eq!(
                result["selectable"], selectable,
                "dependency variant {variant}"
            );
            let before = &report["intent"]["dependencies"][0];
            assert_eq!(before["side"], "before");
            assert_eq!(before["state"], "known");
            assert_eq!(before["edges"], json!([local]));
            let copy = copy_observation(&fixture, &saved);
            if selectable {
                assert_eq!(output_json(copy)["source"]["value"], version);
            } else {
                assert_eq!(copy.status.code(), Some(2));
                assert!(copy.stdout.is_empty());
                assert_eq!(copy.stderr, b"profiles.edit.invalid-dependencies\n");
            }
        }
    }

    #[test]
    fn issue37_cr10_unrelated_invalid_dependencies_prevent_copy() {
        for variant in 0..5 {
            check_remote_dependency(variant, "2.0");
        }
    }

    #[test]
    fn issue37_cr10_unrelated_dependency_work_limit_preserves_diff() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        declare_mapping_settings(&fixture);
        deploy(&installation, APP, "stable");
        let saved = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "2.0", "origin"),
        );
        let field = mapping_edge(&saved);
        let endpoint = |key| json!({"revision":pin("other","r1"),"key":key});
        let dependencies = json!([{"from":endpoint("k0"),"to":endpoint("k1")}]);
        for entries in [4_900, 5_000] {
            let mut declaration: Value =
                serde_json::from_slice(&fs::read(&fixture.input).unwrap()).unwrap();
            let remote: Vec<_> = (0..entries)
                .map(|index| json!({"key":format!("k{index}"),"op":"set","value":"1.0"}))
                .collect();
            declaration["profiles"].as_array_mut().unwrap().truncate(1);
            declaration["profiles"]
                .as_array_mut()
                .unwrap()
                .push(revision("other", "r1", Value::Null, &remote));
            fixture.write(&declaration);
            let report = output_json(mapped(
                &fixture,
                &saved,
                &json!({"schema_revision":1, "fields":[field], "dependencies":dependencies})
                    .to_string(),
            ));
            let result = explanation(&report, &field["observed"]);
            let within_limit = entries == 4_900;
            assert_eq!(result["reason"], "contradicts-declared-value");
            assert_eq!(result["selectable"], within_limit);
            let copy = copy_observation(&fixture, &saved);
            if within_limit {
                assert_eq!(output_json(copy)["source"]["value"], "2.0");
            } else {
                assert_eq!(copy.status.code(), Some(2));
                assert!(copy.stdout.is_empty());
                assert_eq!(copy.stderr, b"profiles.preview-too-large\n");
            }
        }
    }

    #[test]
    fn issue36_hypothetical_binding_is_not_an_edit_source() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        let set = json!({"key":"setting","op":"set","value":"1.0"});
        fixture.write(&json!({
            "profiles":[revision("team","r1",Value::Null,std::slice::from_ref(&set)),revision("team","r2",Value::Null,&[set])],
            "targets":[{"target_id":"left","kind":"vm","assignment":pin("team","r1")}],
        }));
        deploy(&installation, APP, "stable");
        for (target, mapped_pin, selectable) in [
            (None, "r2", false),
            (Some("left"), "r2", false),
            (Some("left"), "r1", true),
        ] {
            let saved = capture_target(
                &fixture,
                &installation,
                target,
                &row(APP, "stable", "2.0", "origin"),
            );
            let mut edge = mapping_edge(&saved);
            if target.is_none() {
                edge["target"] = json!({"kind":"local-unassigned"});
            }
            edge["revision"] = pin("team", mapped_pin);
            fs::write(
                fixture.directory.path().join("mapping.json"),
                json!({
                    "schema_revision":1,"fields":[edge],
                })
                .to_string(),
            )
            .unwrap();
            let baseline = format!("revision:team/{mapped_pin}");
            let report = output_json(compare_mapping(
                &fixture,
                &saved,
                &baseline,
                &["--format", "json"],
            ));
            let result = report["intent"]["observations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| {
                    entry["side"] == "hypothetical" && entry["observed"] == edge["observed"]
                })
                .unwrap();
            assert_eq!(result["reason"], "contradicts-declared-value");
            assert_eq!(result["selectable"], selectable, "{target:?}/{mapped_pin}");
            let copy = copy_observation(&fixture, &saved);
            if selectable {
                assert_eq!(output_json(copy)["source"]["value"], "2.0");
            } else {
                assert_eq!(copy.stderr, b"profiles.edit.unselectable\n");
            }
        }
    }

    #[test]
    fn issue36_ambiguous_mapping_survives_key_filtering() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        declare_mapping_settings(&fixture);
        deploy(&installation, APP, "stable");
        let saved = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "2.0", "origin"),
        );
        let edge = mapping_edge(&saved);
        for competing_keys in [false, true] {
            let mut conflict = edge.clone();
            if competing_keys {
                conflict["key"] = json!("competing");
            } else {
                conflict["observed"]["field"] = json!("origin");
            }
            let unfiltered = output_json(mapped(
                &fixture,
                &saved,
                &json!({
                    "schema_revision":1,"fields":[edge,conflict],
                })
                .to_string(),
            ));
            assert_eq!(
                explanation(&unfiltered, &edge["observed"])["reason"],
                "mapping-ambiguous"
            );
            for (key, expected) in [
                ("setting", if competing_keys { 1 } else { 2 }),
                ("competing", usize::from(competing_keys)),
                ("unrelated", 0),
            ] {
                let args = ["--setting", key, "--reason", "mapping-ambiguous"];
                let mut json_args = args.to_vec();
                json_args.extend_from_slice(&["--format", "json"]);
                let report = output_json(compare_mapping(&fixture, &saved, "desired", &json_args));
                assert_eq!(report["rows"].as_array().unwrap().len(), expected, "{key}");
                assert_eq!(
                    report["intent"]["observations"].as_array().unwrap().len(),
                    expected
                );
                assert_eq!(report["counts"]["unaligned"], expected);
                for row in report["intent"]["observations"].as_array().unwrap() {
                    assert_eq!(row["reason"], "mapping-ambiguous");
                    assert!(row.get("declaration_key").is_none());
                    assert_eq!(row["selectable"], false);
                }
                let text = compare_mapping(&fixture, &saved, "desired", &args);
                assert!(text.status.success());
                let text = String::from_utf8(text.stdout).unwrap();
                assert_eq!(text.contains("mapping-ambiguous"), expected > 0);
            }
        }
    }

    #[test]
    fn diff_mapping_parser_bounds_and_shape() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        declare_mapping_settings(&fixture);
        deploy(&installation, APP, "stable");
        let saved = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "1.0", "origin"),
        );
        let edge = mapping_edge(&saved);
        let good = json!({"schema_revision":1,"fields":[edge]});
        let report = output_json(mapped(&fixture, &saved, &good.to_string()));
        assert_eq!(explanation(&report, &edge["observed"])["selectable"], true);
        let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        let mut no_slot = edge.clone();
        no_slot["observed"].as_object_mut().unwrap().remove("slot");
        let mut secret = edge.clone();
        secret["observed"]["name"] = json!(marker);
        let mut absolute = edge.clone();
        absolute["observed"] = json!({
            "target":"this-machine","collector":"projects","scope":"project",
            "class":"projects","name":"/private/caller/Cargo.toml","slot":null,"field":"manifest",
        });
        let cases = [
            (
                json!({"schema_revision":2}).to_string(),
                "diff.unsupported-mapping",
            ),
            (
                json!([1, [], [], [], []]).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"fields":[no_slot]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"fields":[secret]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"fields":[absolute]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"alternatives":[{}]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"unmanaged":[{}]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"dependencies":[{}]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"unexpected":[]}).to_string(),
                "diff.invalid-mapping",
            ),
            (
                r#"{"schema_revision":1,"schema_revision":1}"#.into(),
                "diff.invalid-mapping",
            ),
            (
                json!({"schema_revision":1,"dependencies":vec![
                    json!({"from":{"revision":pin("a","r1"),"key":"a"},
                        "to":{"revision":pin("a","r1"),"key":"b"}}); 4097
                ]})
                .to_string(),
                "diff.mapping-too-large",
            ),
            (" ".repeat(1024 * 1024 + 1), "diff.mapping-too-large"),
        ];
        for (input, reason) in cases {
            let output = mapped(&fixture, &saved, &input);
            assert_eq!(output.status.code(), Some(2));
            assert!(output.stdout.is_empty());
            assert_eq!(output.stderr, format!("{reason}\n").as_bytes());
        }
    }

    #[test]
    fn diff_coverage_partial_empty() {
        let fixture = store_fixture();
        let installation = fixture.directory.path().join("flatpak-system");
        deploy(&installation, APP, "stable");
        let before = capture(
            &fixture,
            &installation,
            "left",
            &row(APP, "stable", "1.0", "original"),
        );
        fs::remove_file(active(&installation, APP, "stable")).unwrap();
        deploy(&installation, "org.example.Unlisted", "stable");
        let after = capture(&fixture, &installation, "left", "");
        let report = diff(&fixture, &before, &after);
        let scope = system_scope(&report);
        assert_eq!(scope["gap"], "incomplete-coverage");
        assert_eq!(scope["before"]["absence_eligible"], true);
        assert_eq!(scope["after"]["absence_eligible"], false);
        let row = report["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["field"] == "presence")
            .unwrap();
        assert_eq!(row["verdict"], "unknown");
        assert_eq!(row["reason"], "observation-missing");
        assert_eq!(report["counts"]["removed"], 0);
    }

    fn run_issue37_property<S: Strategy>(strategy: S, check: impl Fn(S::Value)) {
        let mut config = ProptestConfig::default();
        // The proptest! macro reapplies PROPTEST_CASES. Cap these CLI tests
        // after reading the environment so the CI budget also holds at night.
        config.cases = config.cases.min(12);
        config.failure_persistence = None;
        proptest::test_runner::TestRunner::new(config)
            .run(&strategy, |case| {
                check(case);
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn property_diff_alternative_conflicts_cannot_enable_copy() {
        run_issue37_property((2u16..200, any::<bool>()), |(number, duplicate_first)| {
            check_competing_providers(&format!("{number}.0"), duplicate_first);
        });
    }

    #[test]
    fn property_diff_singleton_probes_do_not_enumerate_names() {
        run_issue37_property(
            ("python[0-9]{1,3}", "nodejs[0-9]{1,3}"),
            |(python, node)| {
                check_singleton_probes([&python, &node]);
            },
        );
    }

    #[test]
    fn property_edit_dependency_validity_does_not_depend_on_explained_revision() {
        run_issue37_property((0u8..5, 2u16..200), |(variant, number)| {
            check_remote_dependency(variant, &format!("{number}.0"));
        });
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: ProptestConfig::default().cases.min(12),
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn property_diff_pin_exact_profile_and_supplied_contents(
            original in 100u32..200,
            changed in 200u32..300,
            has_pin in any::<bool>(),
        ) {
            let fixture = store_fixture();
            let installation = fixture.directory.path().join("flatpak-system");
            deploy(&installation, APP, "stable");
            let saved = capture(&fixture, &installation, "left", &row(APP, "stable", "1.0", "origin"));
            let value = |number: u32| json!({"key":"compiler","op":"set","value":number.to_string()});
            let mut profiles = vec![revision("other", "r1", Value::Null, &[value(original)])];
            if has_pin {
                profiles.push(revision("team", "r1", Value::Null, &[value(changed)]));
            }
            fixture.write(&json!({
                "profiles": profiles,
                "targets": [{"target_id":"left","kind":"vm","assignment":pin("other","r1")}],
            }));
            let report = output_json(fixture.run(&[
                "diff", &saved, "desired", "--input", "intent.json", "--format", "json",
            ]));
            prop_assert_eq!(&report["before"]["target"]["profile_id"], "team");
            prop_assert!(!report["rows"].as_array().unwrap().is_empty());
            let intent = &report["intent"]["before"];
            if has_pin {
                prop_assert_eq!(&intent["revision"], &pin("team", "r1"));
                prop_assert_eq!(&intent["entries"]["compiler"]["value"], &json!(changed.to_string()));
                prop_assert_eq!(&intent["source"], "supplied-declaration");
            } else {
                prop_assert_eq!(&intent["source"], "unknown");
                prop_assert!(intent["entries"].get("compiler").is_none());
            }
        }

        #[test]
        fn property_diff_mapping_competing_fields_and_order(
            variant in 0u8..7,
            version in 2u16..200,
        ) {
            let fixture = store_fixture();
            let installation = fixture.directory.path().join("flatpak-system");
            declare_mapping_settings(&fixture);
            deploy(&installation, APP, "stable");
            let version = format!("{version}.0");
            let saved = capture(&fixture, &installation, "left", &row(APP, "stable", &version, "origin"));
            let edge = mapping_edge(&saved);
            let observed = &edge["observed"];
            let mut stale = edge.clone();
            stale["target"]["target_id"] = json!("other");
            let mut wrong = edge.clone();
            wrong["observed"]["slot"] = json!("x86_64/other");
            let mut conflict = edge.clone();
            conflict["key"] = json!("competing");
            let fields = match variant {
                0 => vec![stale, edge.clone()],
                1 => vec![stale, wrong],
                2 => vec![edge.clone(), edge.clone()],
                3 => vec![edge.clone(), conflict],
                4 => vec![edge.clone()],
                5 => vec![edge.clone(), wrong],
                _ => vec![stale],
            };
            let compare = |fields| {
                let mut mapping = json!({"schema_revision":1,"fields":fields});
                if variant == 4 {
                    mapping["unmanaged"] = json!([{
                        "capture_id":edge["capture_id"], "target":edge["target"], "revision":edge["revision"],
                        "observed":observed, "unmanaged":true,
                    }]);
                }
                output_json(mapped(&fixture, &saved, &mapping.to_string()))
            };
            let first = compare(fields.clone());
            let second = compare(fields.into_iter().rev().collect::<Vec<_>>());
            prop_assert_eq!(&first, &second);
            let result = explanation(&first, observed);
            prop_assert_eq!(&result["selectable"], variant == 0);
            prop_assert_eq!(&result["verdict"], if variant == 0 { "drift" } else { "unknown" });
            if matches!(variant, 2..=5) {
                prop_assert_eq!(&result["reason"], "mapping-ambiguous");
                prop_assert!(result.get("declaration_key").is_none());
            }
        }

        #[test]
        fn property_edit_evidence_uses_the_same_unique_scalar_as_diff(
            number in 2u16..200,
            variant in 0u8..11,
        ) {
            let fixture = store_fixture();
            let installation = fixture.directory.path().join("flatpak-system");
            declare_mapping_settings(&fixture);
            deploy(&installation, APP, "stable");
            let version = format!("{number}.0");
            let capture_rows = |version: &str| row(APP, "stable", version, "origin");
            let good = capture(&fixture, &installation, "left", &capture_rows(&version));
            let apply = |selector: &str| fixture.run(&[
                "profiles", "edit", "--operation", "copy", "--from", selector, "--key", "setting",
                "--profile", "team", "--revision", "r1", "--new-revision", "next",
                "--input", "intent.json", "--mapping", "mapping.json", "--format", "json",
            ]);
            let edge = mapping_edge(&good);
            let map = |fields: Vec<Value>| json!({"schema_revision":1, "fields":fields});
            let control = map(vec![edge.clone()]);
            let report = output_json(mapped(&fixture, &good, &control.to_string()));
            prop_assert_eq!(&explanation(&report, &edge["observed"])["selectable"], true);
            prop_assert_eq!(&output_json(apply(&good))["source"]["value"], &version);

            let mut current = good.clone();
            let mut changed = edge.clone();
            let fields = match variant {
                0 => vec![],
                1 => vec![edge.clone(), edge.clone()],
                2 => {
                    changed["key"] = json!("competing");
                    vec![edge.clone(), changed]
                }
                3 => {
                    changed["observed"]["slot"] = json!("x86_64");
                    vec![changed]
                }
                4 => {
                    changed["target"]["target_id"] = json!("right");
                    vec![changed]
                }
                5 => {
                    changed["revision"] = pin("team", "old");
                    vec![changed]
                }
                6 | 7 => {
                    let suffix = if variant == 6 { "+vendor" } else { ":vendor" };
                    current = capture(&fixture, &installation, "left", &capture_rows(&format!("{version}{suffix}")));
                    vec![mapping_edge(&current)]
                }
                8 => {
                    current = capture(&fixture, &installation, "left", &capture_rows(&version));
                    vec![edge.clone()]
                }
                9 => {
                    let conflicting = capture_rows(&version) + &capture_rows("1.0");
                    current = capture(&fixture, &installation, "left", &conflicting);
                    vec![mapping_edge(&current)]
                }
                _ => {
                    fixture.write(&json!({"profiles":[
                        revision("team","r1",Value::Null,&[json!({"key":"setting","op":"omit"})])
                    ]}));
                    vec![edge.clone()]
                }
            };
            let report = output_json(mapped(&fixture, &current, &map(fields).to_string()));
            let entry = explanation(&report, &edge["observed"]);
            prop_assert_eq!(&entry["selectable"], false);
            if matches!(variant, 6 | 7) {
                prop_assert_eq!(&entry["verdict"], "drift");
                prop_assert_eq!(&entry["reason"], "contradicts-declared-value");
            }
            let rejected = apply(&current);
            prop_assert_eq!(rejected.status.code(), Some(2));
            prop_assert!(rejected.stdout.is_empty());
        }

        #[test]
        fn property_edit_evidence_dependency_paths_are_directed_and_require_a_witness(
            number in 2u16..200,
            variant in 0u8..5,
        ) {
            let fixture = store_fixture();
            let value = format!("{number}.0");
            let set = |key| json!({"key":key,"op":"set","value":value});
            let root = pin("team", "r1");
            let child = pin("child", "r1");
            let profiles = json!({"profiles":[
                revision("team", "r1", Value::Null, &[set("root"),set("leaf")]),
                revision("child", "r1", root.clone(), &[set("middle"),set("peer")]),
            ]});
            fixture.write(&profiles);
            let endpoint = |key| json!({"revision":child,"key":key});
            let edge = |from, to| json!({"from":endpoint(from),"to":endpoint(to)});
            let bridge = edge("root", "middle");
            let edges = vec![bridge.clone(), edge("middle", "leaf"), edge("middle", "peer"), edge("peer", "leaf")];
            let run = |edges| {
                fs::write(fixture.directory.path().join("mapping.json"), json!({"schema_revision":1,"dependencies":edges}).to_string()).unwrap();
                fixture.run(&[
                    "profiles", "edit", "--operation", "omit", "--key", "middle", "--profile", "child",
                    "--revision", "r1", "--new-revision", "next", "--input", "intent.json",
                    "--mapping", "mapping.json", "--format", "json",
                ])
            };
            let report = output_json(run(edges.clone()));
            let dependencies = &report["dependencies"];
            let dependency = |key, origin| json!({"revision":child,"key":key,
                "effective":{"state":"set","origin":origin,"value":value}});
            prop_assert_eq!(&dependencies["requirements"], &json!([
                dependency("leaf", root.clone()), dependency("peer", child.clone())
            ]));
            prop_assert_eq!(&dependencies["dependents"], &json!([dependency("root", root.clone())]));
            prop_assert_eq!(&dependencies["dependents_state"], "known");
            match variant {
                0 => {
                    let report = output_json(run(edges[1..].to_vec()));
                    prop_assert_eq!(&report["dependencies"]["dependents"], &json!([]));
                    prop_assert_eq!(&report["dependencies"]["dependents_state"], "unknown");
                    prop_assert_eq!(&report["dependencies"]["requirements"], &dependencies["requirements"]);
                }
                1 => {
                    let report = output_json(run(vec![edges[3].clone()]));
                    prop_assert_eq!(&report["dependencies"]["state"], "unknown");
                }
                _ => {
                    let mut edges = edges;
                    edges.push(match variant {
                        2 => bridge,
                        3 => edge("middle", "root"),
                        _ => edge("middle", "missing"),
                    });
                    let rejected = run(edges);
                    prop_assert_eq!(rejected.status.code(), Some(2));
                    prop_assert!(rejected.stdout.is_empty());
                    prop_assert_eq!(rejected.stderr.as_slice(), b"profiles.edit.invalid-dependencies\n");
                }
            }
        }

        #[test]
        fn property_diff_mapping_screened_dependency_key(suffix in 0u8..10) {
            let fixture = store_fixture();
            let installation = fixture.directory.path().join("flatpak-system");
            declare_mapping_settings(&fixture);
            deploy(&installation, APP, "stable");
            let saved = capture(&fixture, &installation, "left", &row(APP, "stable", "1.0", "origin"));
            let marker = format!("{}{}{}", "ghp_", "Aa0123456789Bb0123456789Cc012345678", suffix);
            let mut input = json!({
                "schema_revision":1,"fields":[mapping_edge(&saved)],
                "dependencies":[{"from":{"revision":pin("team","r1"),"key":"setting"},
                    "to":{"revision":pin("team","r1"),"key":"competing"}}],
            });
            let control = output_json(mapped(&fixture, &saved, &input.to_string()));
            prop_assert_eq!(&control["intent"]["dependencies"][0]["state"], "known");
            input["dependencies"][0]["to"]["key"] = json!(marker);
            let output = mapped(&fixture, &saved, &input.to_string());
            prop_assert_eq!(output.status.code(), Some(2));
            prop_assert!(output.stdout.is_empty());
            prop_assert_eq!(output.stderr.as_slice(), b"diff.invalid-mapping\n");
        }

        #[test]
        fn property_diff_mapping_scope_proof_for_desired_absence(partial in any::<bool>()) {
            let fixture = store_fixture();
            let installation = fixture.directory.path().join("flatpak-system");
            declare_mapping_settings(&fixture);
            if partial {
                deploy(&installation, "org.example.Unlisted", "stable");
            }
            let saved = capture(&fixture, &installation, "left", "");
            let edge = mapping_edge(&saved);
            let report = output_json(mapped(&fixture, &saved, &json!({
                "schema_revision":1,"fields":[edge],
            }).to_string()));
            let result = explanation(&report, &edge["observed"]);
            prop_assert_eq!(&result["selectable"], false);
            prop_assert_eq!(&system_scope(&report)["before"]["absence_eligible"], !partial);
            prop_assert_eq!(&result["verdict"], if partial { "unknown" } else { "drift" });
        }

        #[test]
        fn property_diff_coverage_absent_side(
            different_target in any::<bool>(),
            different_population in any::<bool>(),
            partial in any::<bool>(),
        ) {
            let fixture = store_fixture();
            let root = fixture.directory.path();
            let original = root.join("flatpak-system");
            deploy(&original, APP, "stable");
            let first = capture(&fixture, &original, "left", &row(APP, "stable", "1.0", "original"));
            fs::remove_file(active(&original, APP, "stable")).unwrap();
            let other = if different_population { root.join("moved-private-population") } else { original };
            if partial {
                deploy(&other, "org.example.Unlisted", "stable");
            }
            let target = if different_target { "right" } else { "left" };
            fixture.write(&json!({
                "profiles":[revision("team","r2",Value::Null,&[])],
                "targets":[{"target_id":target,"kind":"vm","assignment":pin("team","r2")}],
            }));
            let second = capture(&fixture, &other, target, "");
            let forward = diff(&fixture, &first, &second);
            let reverse = diff(&fixture, &second, &first);
            let eligible = !partial && !different_target && !different_population;
            let status = if partial { "partial" } else { "complete" };
            prop_assert_eq!(&system_scope(&forward)["after"]["status"], status);
            prop_assert_eq!(&forward["counts"]["removed"], usize::from(eligible));
            prop_assert_eq!(&reverse["counts"]["added"], usize::from(eligible));
            prop_assert_eq!(&forward["counts"]["added"], 0);
            prop_assert_eq!(&reverse["counts"]["removed"], 0);
            let gap = if different_target {
                Some("different-target")
            } else if different_population {
                Some("different-population")
            } else if partial {
                Some("incomplete-coverage")
            } else {
                None
            };
            prop_assert_eq!(system_scope(&forward)["gap"].as_str(), gap);
            prop_assert!(!forward.to_string().contains("moved-private-population"));
        }

        #[test]
        fn property_diff_coverage_parallel_slots_and_fields(
            new_version in 1u16..200,
            origin_state in 0u8..3,
            replace_slot in any::<bool>(),
            obscured_identity in 0u8..3,
        ) {
            let fixture = store_fixture();
            let installation = fixture.directory.path().join("flatpak-system");
            for branch in ["stable", "beta"] {
                deploy(&installation, APP, branch);
            }
            let mut initial = row(APP, "stable", "1.0", "original") + &row(APP, "beta", "1.0", "original");
            if obscured_identity == 2 {
                deploy(&installation, "org.example.Other", "stable");
                initial.push_str(&row("org.example.Other", "stable", "1.0", "original"));
            }
            let first = capture(&fixture, &installation, "left", &initial);
            let secret = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
            let origin = ["alternate", "", secret.as_str()][usize::from(origin_state)];
            let next_slot = if replace_slot {
                fs::remove_file(active(&installation, APP, "beta")).unwrap();
                deploy(&installation, APP, "devel");
                "devel"
            } else {
                "beta"
            };
            let version = format!("2.{new_version}");
            let mut rows = row(APP, "stable", &version, origin) + &row(APP, next_slot, "1.0", "original");
            match obscured_identity {
                1 => {
                    deploy(&installation, &secret, "stable");
                    rows.push_str(&row(&secret, "stable", "1.0", "original"));
                }
                2 => {
                    rows.push_str(&row("org.example.Other", "stable", "1.0", "original"));
                    rows.push_str(&row("org.example.Other", "stable", "2.0", "original"));
                }
                _ => {}
            }
            let second = capture(&fixture, &installation, "left", &rows);
            let report = diff(&fixture, &first, &second);
            let scope = &system_scope(&report)["after"];
            prop_assert_eq!(&scope["withheld_identities"], usize::from(obscured_identity == 1));
            prop_assert_eq!(&scope["duplicate_identities"], usize::from(obscured_identity == 2));
            let facts = report["rows"].as_array().unwrap();
            let stable = |field| facts.iter().find(|fact| {
                fact["key"]["name"] == APP && fact["key"]["slot"] == "x86_64/stable" && fact["field"] == field
            }).unwrap();
            prop_assert_eq!(&stable("versions")["verdict"], "changed");
            prop_assert_eq!(&stable("versions")["after"]["value"], &json!([version]));
            prop_assert_eq!(&stable("origin")["verdict"], if origin_state == 0 { "changed" } else { "unknown" });
            prop_assert_eq!(&stable("origin")["after"]["state"], ["known", "unknown", "withheld"][usize::from(origin_state)]);
            let eligible = obscured_identity == 0 && origin_state != 2;
            prop_assert_eq!(&report["counts"]["removed"], usize::from(replace_slot && eligible));
            prop_assert_eq!(&report["counts"]["added"], usize::from(replace_slot));
            prop_assert!(!report.to_string().contains(&secret));
        }
    }
}

proptest! {
    #[test]
    fn property_diff_report_projection_order_intersection_and_privacy(
        old in prop::sample::select(vec![1u16, 99]),
        changes_value in any::<bool>(),
        reversal in any::<bool>(),
        selection in 0u8..4,
        reason in 0u8..5,
    ) {
        // Check every generated case against the model. The installed binary
        // only needs to run once per distinct input, even in the nightly job.
        type Witnesses = BTreeMap<(u16, bool, u8, u8), (String, String)>;
        thread_local! {
            static WITNESSES: RefCell<Witnesses> = RefCell::default();
        }
        let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        let base = pin("team", "r1");
        let before_value = format!("version-{old}");
        let after_value = format!("version-{}", old + u16::from(changes_value));
        let keys = ["compiler", "inherited", "private"];
        let reason_labels = [
            "different-declared-state", "different-origin", "same-state-and-origin", "withheld-evidence",
        ];
        let (structured, text) = WITNESSES.with_borrow_mut(|witnesses| {
            witnesses.entry((old, changes_value, selection, reason)).or_insert_with(|| {
                let fixture = Fixture::new();
                let inherited = json!({"key":"inherited","op":"omit"});
                let mut before = vec![
                    json!({"key":"compiler","op":"set","value":before_value}),
                    json!({"key":"private","op":"set","value":"public"}),
                    inherited,
                ];
                let mut after = vec![
                    json!({"key":"compiler","op":"set","value":after_value}),
                    json!({"key":"private","op":"set","value":marker}),
                ];
                let write = |before: &[Value], after: &[Value], reverse| {
                    let mut revisions = vec![
                        revision("team", "r1", Value::Null, before),
                        revision("team", "r2", base.clone(), after),
                    ];
                    if reverse {
                        revisions.reverse();
                    }
                    let input = json!({"profiles":revisions,"targets":[]});
                    assert!(input.to_string().contains(&marker));
                    fixture.write(&input);
                };
                let run = |format| {
                    let mut args = vec!["diff", "revision:team/r1", "revision:team/r2", "--input", "intent.json", "--format", format];
                    if let Some(key) = keys.get(usize::from(selection)) {
                        args.extend(["--setting", key]);
                    }
                    if let Some(reason) = reason_labels.get(usize::from(reason)) {
                        args.extend(["--reason", reason]);
                    }
                    let output = fixture.run(&args);
                    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
                    assert!(output.stderr.is_empty());
                    String::from_utf8(output.stdout).unwrap()
                };
                write(&before, &after, reversal);
                let structured = run("json");
                let text = run("text");
                before.reverse();
                after.reverse();
                write(&before, &after, !reversal);
                assert_eq!(run("json"), structured);
                assert_eq!(run("text"), text);
                (structured, text)
            }).clone()
        });
        prop_assert!(!structured.contains(&marker) && !text.contains(&marker));

        let report: Value = serde_json::from_str(&structured).unwrap();
        let rows = report["rows"].as_array().unwrap();
        let compiler = if !changes_value {
            ("provenance-changed", "different-origin", format!("set {before_value} (local, origin team/r1) -> set {after_value} (local-override, origin team/r2)"))
        } else {
            ("value-changed", "different-declared-state", format!("set {before_value} (local, origin team/r1) -> set {after_value} (local-override, origin team/r2)"))
        };
        let model = [
            compiler,
            ("equal", "same-state-and-origin", "omitted (local, origin team/r1) -> omitted (inherited, origin team/r1)".into()),
            ("unknown", "withheld-evidence", "set public (local, origin team/r1) -> withheld (local-override, origin team/r2)".into()),
        ];
        let mut totals = [0usize; 4];
        let mut expected_reasons = BTreeMap::new();
        let mut expected_lines = Vec::new();
        let mut selected_rows = rows.iter();
        for (index, (verdict, label, detail)) in model.into_iter().enumerate() {
            if keys.get(usize::from(selection)).is_some_and(|key| *key != keys[index])
                || reason_labels.get(usize::from(reason)).is_some_and(|reason| *reason != label)
            {
                continue;
            }
            let row = selected_rows.next().expect("the model's selected row is present");
            prop_assert_eq!(&row["key"], keys[index]);
            prop_assert_eq!(&row["verdict"], verdict);
            prop_assert_eq!(&row["reason"], label);
            if index == 0 {
                prop_assert_eq!(&row["before"]["value"], &before_value);
                prop_assert_eq!(&row["after"]["value"], &after_value);
                prop_assert_eq!(&row["after"]["origin"], &pin("team", "r2"));
            } else if index == 2 {
                prop_assert_eq!(&row["after"]["state"], "withheld");
                prop_assert!(row["after"].get("value").is_none());
            }
            totals[match verdict {
                "equal" => 0,
                "value-changed" => 1,
                "provenance-changed" => 2,
                _ => 3,
            }] += 1;
            *expected_reasons.entry(label).or_insert(0) += 1;
            expected_lines.push(format!("{}: {verdict} ({label}) | {detail}", keys[index]));
        }
        prop_assert!(selected_rows.next().is_none());
        let actual_lines: Vec<_> = text.lines().filter(|line| keys.iter().any(|key| line.starts_with(&format!("{key}: ")))).collect();
        prop_assert_eq!(actual_lines, expected_lines);
        let [equal, values, origins, unknown] = totals;
        prop_assert_eq!(&report["counts"], &json!({
            "equal":equal, "value_changed":values, "provenance_changed":origins, "unknown":unknown,
        }));
        prop_assert!(text.lines().any(|line| line == format!("Counts: {equal} equal, {values} value-changed, {origins} provenance-changed, {unknown} unknown")), "counts differ: {}", text);
        let reasons = json!(expected_reasons);
        prop_assert_eq!(&report["reason_counts"], &reasons);
        let printed_reasons: Value = serde_json::from_str(text.lines().find_map(|line| line.strip_prefix("Reasons: ")).unwrap()).unwrap();
        prop_assert_eq!(printed_reasons, reasons);
        prop_assert_eq!(&report["gaps"], &json!(["value-withheld"]));
        prop_assert!(text.contains("Gap: value-withheld"));
    }
}

#[cfg(target_os = "linux")]
proptest! {
    #[test]
    fn property_diff_report_malformed_identity_is_never_echoed(number in prop::sample::select(vec![1u16, 99]), mutation in 0u8..8) {
        type Witnesses = BTreeMap<(u16, u8), (Output, Output)>;
        thread_local! {
            static WITNESSES: RefCell<Witnesses> = RefCell::default();
        }
        WITNESSES.with_borrow_mut(|witnesses| {
            let (positive, rejected) = witnesses.entry((number, mutation)).or_insert_with(|| {
                let fixture = Fixture::new();
                fixture.write(&json!({
                    "profiles":[revision("team","r1",Value::Null,&[])],"targets":[]
                }));
                let name = json!(format!("<root-1>/dir:[{number}]-\"/Cargo.toml"));
                let valid = format!(r#"observed:{{"observed":{{"target":"this-machine","collector":"projects","scope":"project","class":"projects","name":{name},"slot":null,"field":"manifest"}},"target_id":null}}"#);
                let run = |setting| fixture.run(&[
                    "diff", "revision:team/r1", "revision:team/r1",
                    "--input", "intent.json", "--setting", setting, "--format", "json",
                ]);
                let positive = run(&valid);
                let invalid = match mutation {
                    0 => valid.replace(r#""slot":null,"#, ""),
                    1 => valid.replace(r#","target_id":null"#, ""),
                    2 => valid.replace(r#""field":"manifest""#, r#""field":"requested""#),
                    3 => valid.replace(r#""slot":null"#, r#""slot":null,"slot":null"#),
                    4 => valid.replace("<root-1>", "/private-marker"),
                    5 => valid.replace("manifest", "malformed-private-marker"),
                    6 => format!("{valid} trailing-private-marker"),
                    _ => format!("observed:[{name},null]"),
                };
                (positive, run(&invalid))
            });
            prop_assert!(positive.status.success(), "valid identity: {}", String::from_utf8_lossy(&positive.stderr));
            prop_assert_eq!(rejected.status.code(), Some(2));
            prop_assert!(rejected.stdout.is_empty());
            let diagnostic = std::str::from_utf8(&rejected.stderr).unwrap();
            prop_assert_eq!(diagnostic.trim(), "diff.invalid-filter");
            Ok(())
        })?;
    }
}

// The executable owns these modules. Compile the same pure builder here so
// generated cases can compare checked candidate bytes without exposing them in the CLI.
#[path = "../src/profiles/edit.rs"]
#[allow(dead_code, reason = "the CLI renderer is exercised in e2e_lifecycle")]
mod edit;
#[path = "../src/profiles/input.rs"]
#[allow(dead_code, reason = "the properties supply in-memory declarations")]
mod input;
#[path = "../src/profiles/preview.rs"]
#[allow(
    dead_code,
    reason = "the legacy CLI renderer is exercised in e2e_lifecycle"
)]
mod preview;
#[path = "../src/profiles/resolve.rs"]
#[allow(dead_code, reason = "the properties exercise revision resolution")]
mod resolve;

fn prepared_edit(
    declaration: &Value,
    request: &edit::EditRequest<'_>,
) -> Result<(Value, Value), &'static str> {
    let input = input::parse_declaration(&serde_json::to_vec(declaration).unwrap())?;
    let proposed = edit::prepare(input, request, &|_| true, |_, _, _| {
        Ok(edit::Review::default())
    })?;
    let candidate = serde_json::from_slice(&proposed.bytes).unwrap();
    let preview = serde_json::to_value(proposed.preview).unwrap();
    Ok((candidate, preview))
}

fn edit_declaration(profiles: Vec<Value>, assignment: Value, history: Value, label: bool) -> Value {
    let mut target = json!({
        "target_id":"workstation","kind":"workstation","assignment":assignment,
        "history":[{"record_id":"z","revision":history},{"record_id":"a","revision":assignment}]
    });
    if label {
        target["label"] = json!("named");
    }
    json!({"profiles":profiles,"targets":[target]})
}

#[test]
fn issue36_copy_source_shares_edit_budget() {
    let destination = revision(
        "team",
        "r1",
        Value::Null,
        &[json!({"key":"setting","op":"set","value":"old"})],
    );
    let mut entries: Vec<_> = (0..9_994)
        .map(|i| json!({"key":format!("other-{i}"),"op":"omit"}))
        .collect();
    let selected = json!({"key":"setting","op":"set","value":"new"});
    let request = edit::EditRequest {
        operation: edit::EditOperation::Copy,
        from: Some("revision:source/r1"),
        mapping: None,
        key: "setting",
        profile: "team",
        revision: "r1",
        new_revision: "next",
    };
    let input = |entries: &[Value]| {
        json!({"profiles":[
            destination,
            revision("source","r1",Value::Null,entries),
        ]})
    };
    entries.push(selected);
    assert!(prepared_edit(&input(&entries[1..]), &request).is_ok());
    assert!(prepared_edit(&input(&entries), &request).is_ok());
    entries.insert(0, json!({"key":"overflow","op":"omit"}));
    assert_eq!(
        prepared_edit(&input(&entries), &request).err(),
        Some("profiles.preview-too-large")
    );
}

proptest! {
    #[test]
    fn property_edit_copy_source_charges_each_path_step(depth in 0usize..8, width in 0usize..8) {
        let set = json!({"key":"setting","op":"set","value":"new"});
        let mut profiles = vec![
            revision("team", "r1", Value::Null, &[]),
            revision("source", "r0", Value::Null, &[set]),
        ];
        let entries: Vec<_> = (0..width)
            .map(|index| json!({"key":format!("other-{index}"),"op":"omit"}))
            .collect();
        for step in 1..=depth {
            profiles.push(revision(
                "source", &format!("r{step}"), pin("source", &format!("r{}", step - 1)), &entries,
            ));
        }
        let from = format!("revision:source/r{depth}");
        let request = edit::EditRequest {
            operation: edit::EditOperation::Copy, from: Some(&from), mapping: None,
            key: "setting", profile: "team", revision: "r1", new_revision: "next",
        };
        let declaration = serde_json::to_vec(&json!({"profiles":profiles})).unwrap();
        // Source root and selected entry cost two units. Each intervening
        // step costs one plus its entries, and the successor costs two.
        let required = 4 + depth * (1 + width);
        for (available, succeeds) in [(required - 1, false), (required, true)] {
            let input = input::parse_declaration(&declaration).unwrap();
            let result = edit::prepare(input, &request, &|_| true, |_, _, remaining| {
                *remaining = available;
                Ok(edit::Review::default())
            });
            if succeeds {
                let preview = serde_json::to_value(result.unwrap().preview).unwrap();
                prop_assert_eq!(&preview["source"]["origin"], &pin("source", "r0"));
            } else {
                prop_assert_eq!(result.err(), Some("profiles.preview-too-large"));
            }
        }
    }
}

proptest! {
    #[test]
    fn property_edit_local_round_trip_preserves_vectors(
        unrelated in prop::collection::vec(any::<Option<u16>>(), 1..20),
        selected_local in prop::option::of(any::<bool>()),
        inherited in prop::option::of(any::<bool>()),
        position in any::<usize>(),
        label in any::<bool>(),
    ) {
        use edit::{EditOperation, EditRequest};

        let compiler = |set: bool, value| if set {
            json!({"key":"compiler","op":"set","value":value})
        } else {
            json!({"key":"compiler","op":"omit"})
        };
        let parent = pin("base", "r1");
        let child = pin("child", "r1");
        let mut locals: Vec<_> = unrelated.iter().enumerate().map(|(index, value)| {
            let key = format!("local-{index}");
            match value {
                Some(value) => json!({"key":key,"op":"set","value":format!("v{value}")}),
                None => json!({"key":key,"op":"omit"}),
            }
        }).collect();
        let index = position % (locals.len() + 1);
        if let Some(local) = selected_local {
            locals.insert(index, compiler(local, "local"));
        }
        let input = edit_declaration(vec![
            revision("child", "r1", parent.clone(), &locals),
            json!({"profile_id":"base","revision_id":"r1",
                   "entries":inherited.map(|set| compiler(set, "inherited")).into_iter().collect::<Vec<_>>()})
        ], child, parent.clone(), label);

        for operation in [EditOperation::Revert, EditOperation::Omit] {
            let request = EditRequest {
                operation, from: None, mapping: None, key: "compiler", profile: "child",
                revision: "r1", new_revision: "next",
            };
            let actual = prepared_edit(&input, &request);
            let mut expected_entries = locals.clone();
            let effective = match operation {
                EditOperation::Revert => {
                    if selected_local.is_none() {
                        prop_assert_eq!(actual.err(), Some("profiles.edit.no-local-entry"));
                        continue;
                    }
                    expected_entries.remove(index);
                    match inherited {
                        Some(true) => json!({"state":"set","value":"inherited","origin":parent}),
                        Some(false) => json!({"state":"omitted","origin":parent}),
                        None => json!({"state":"absent"}),
                    }
                }
                EditOperation::Omit => {
                    let omit = compiler(false, "");
                    if selected_local.is_some() {
                        expected_entries[index] = omit;
                    } else {
                        expected_entries.push(omit);
                    }
                    json!({"state":"omitted","origin":pin("child","next")})
                }
                _ => unreachable!(),
            };
            let (candidate, preview) = actual.unwrap();
            let mut expected = input.clone();
            expected["profiles"].as_array_mut().unwrap().push(
                revision("child", "next", parent.clone(), &expected_entries)
            );
            prop_assert_eq!(candidate, expected);
            prop_assert_eq!(&preview["after"]["effective"], &effective);
        }
    }

    #[test]
    fn property_edit_local_single_edge_cycle_is_rejected(depth in 1usize..10, back_edge in any::<usize>()) {
        let mut profiles = vec![json!({"profile_id":"base","revision_id":"r0","entries":[]})];
        for index in 1..=depth {
            let id = format!("r{index}");
            let parent = pin("base", &format!("r{}", index - 1));
            profiles.push(revision("base", &id, parent, &[]));
        }
        let id = format!("r{depth}");
        let request = edit::EditRequest {
            operation: edit::EditOperation::Omit, from: None, mapping: None, key: "compiler",
            profile: "base", revision: &id, new_revision: "next",
        };
        let mut input = json!({"profiles":profiles,"targets":[]});
        prop_assert!(prepared_edit(&input, &request).is_ok());
        input["profiles"][0]["parent"] = pin("base", &format!("r{}", 1 + back_edge % depth));
        prop_assert_eq!(prepared_edit(&input, &request).err(), Some("profiles.cycle"));
    }
}

proptest! {
    #[test]
    fn property_edit_ancestry_promotion_follows_exact_pin_path(
        depth in 2usize..10,
        ancestor in any::<usize>(),
        source_value in any::<u16>(),
        reverse in any::<bool>(),
        label in any::<bool>(),
    ) {
        use edit::{EditOperation, EditRequest};

        let names: Vec<_> = (0..=depth).map(|index| format!("level-{index}")).collect();
        let ancestor = ancestor % depth;
        let selected = json!({"key":"compiler","op":"set","value":format!("v{source_value}")});
        let mut profiles = vec![
            json!({"profile_id":"independent","revision_id":"r1","entries":[
                {"key":"compiler","op":"set","value":"independent"}]})
        ];
        for (index, name) in names.iter().enumerate() {
            let entries = if index == depth {
                vec![selected.clone()]
            } else {
                vec![json!({"key":"keep","op":"omit"})]
            };
            for id in ["r1", "r0"] {
                let mut item = json!({"profile_id":name,"revision_id":id,"entries":entries});
                if index > 0 {
                    item["parent"] = pin(&names[index - 1], "r1");
                }
                profiles.push(item);
            }
        }
        if reverse {
            profiles.reverse();
        }
        let from = format!("revision:{}/r1", names[depth]);
        let mut request = EditRequest {
            operation: EditOperation::Promote, from: Some(&from), mapping: None, key: "compiler",
            profile: &names[ancestor], revision: "r1", new_revision: "next",
        };
        let input = edit_declaration(profiles, pin("independent", "r1"), pin(&names[depth], "r1"), label);
        let check = |input: &Value, request: &EditRequest<'_>| {
            let (candidate, preview) = prepared_edit(input, request).unwrap();
            let mut expected = input.clone();
            let profile = expected["profiles"].as_array_mut().unwrap();
            let mut successor = profile.iter().find(|item| {
                item["profile_id"] == request.profile && item["revision_id"] == request.revision
            }).unwrap().clone();
            successor["revision_id"] = json!("next");
            successor["entries"].as_array_mut().unwrap().push(selected.clone());
            profile.push(successor);
            prop_assert_eq!(candidate, expected);
            prop_assert_eq!(&preview["source"]["origin"], &pin(&names[depth], "r1"));
            prop_assert_eq!(&preview["after"]["effective"], &json!({
                "state":"set","value":selected["value"],"origin":pin(request.profile, "next")
            }));
            Ok(())
        };

        check(&input, &request)?;
        let mut inherited = input.clone();
        let profiles = inherited["profiles"].as_array_mut().unwrap();
        let leaf = profiles.iter().position(|item| item["profile_id"] == names[depth] && item["revision_id"] == "r1").unwrap();
        profiles[leaf]["entries"] = json!([]);
        let parent = profiles.iter_mut().find(|item| item["profile_id"] == names[depth - 1] && item["revision_id"] == "r1").unwrap();
        parent["entries"].as_array_mut().unwrap().push(selected.clone());
        prop_assert_eq!(prepared_edit(&inherited, &request).err(), Some("profiles.edit.unselectable"));
        request.operation = EditOperation::Copy;
        let (_, copied) = prepared_edit(&inherited, &request).unwrap();
        prop_assert_eq!(&copied["source"]["origin"], &pin(&names[depth - 1], "r1"));
        request.operation = EditOperation::Promote;
        request.revision = "r0";
        prop_assert_eq!(prepared_edit(&input, &request).err(), Some("profiles.edit.not-ancestor"));

        // Switch one edge to an existing sibling revision of the same profile.
        // The independent model is a chain of r1 pins with exactly one substitution.
        let mut relinked = input;
        let child = relinked["profiles"].as_array_mut().unwrap().iter_mut().find(|item| {
            item["profile_id"] == names[ancestor + 1] && item["revision_id"] == "r1"
        }).unwrap();
        child["parent"] = pin(&names[ancestor], "r0");
        check(&relinked, &request)?;
        request.revision = "r1";
        prop_assert_eq!(prepared_edit(&relinked, &request).err(), Some("profiles.edit.not-ancestor"));

        let child = relinked["profiles"].as_array_mut().unwrap().iter_mut().find(|item| {
            item["profile_id"] == names[ancestor + 1] && item["revision_id"] == "r1"
        }).unwrap();
        child["parent"] = pin(&names[depth], "r1");
        prop_assert_eq!(prepared_edit(&relinked, &request).err(), Some("profiles.cycle"));
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn property_edit_impact_branches_distinguish_omission_and_absence(
        depth in 1usize..10,
        matching_override in any::<bool>(),
        reverse in any::<bool>(),
    ) {
        let root = pin("root", "r1");
        let next = pin("root", "next");
        let independent = pin("independent", "r1");
        let omitted = json!({"key":"compiler","op":"omit"});
        let set = json!({"key":"compiler","op":"set","value":"local"});
        let mut profiles = vec![
            revision("root", "r1", Value::Null, &[]),
            revision("independent", "r1", Value::Null, std::slice::from_ref(&omitted)),
            revision("conflict", "r1", root.clone(), &[if matching_override { omitted.clone() } else { set }]),
            revision("deeper", "r1", pin("conflict", "r1"), &[]),
        ];
        let mut inherited = root.clone();
        for index in 0..depth {
            let name = format!("level-{index}");
            profiles.push(revision(&name, "r1", inherited, &[]));
            inherited = pin(&name, "r1");
        }
        for profile in &mut profiles {
            if profile["parent"].is_null() {
                profile.as_object_mut().unwrap().remove("parent");
            }
        }
        if reverse {
            profiles.reverse();
        }
        let target = |id, assignment| json!({
            "target_id":id,"kind":"vm","assignment":assignment,
            "history":[{"record_id":"original","revision":assignment}],
        });
        let mut declaration = json!({"profiles":profiles,"targets":[
            target("direct", root.clone()), target("independent", independent),
            target("inherited", inherited.clone()), target("deeper", pin("deeper","r1")),
        ]});
        let request = edit::EditRequest {
            operation: edit::EditOperation::Omit, from: None, mapping: None, key: "compiler",
            profile: "root", revision: "r1", new_revision: "next",
        };
        let (candidate, preview) = prepared_edit(&declaration, &request).unwrap();
        prop_assert_eq!(&candidate["targets"], &declaration["targets"]);
        prop_assert_eq!(&candidate["profiles"].as_array().unwrap()[..profiles.len()], profiles.as_slice());
        let targets = preview["impact"]["targets"].as_array().unwrap();
        prop_assert_eq!(targets.len(), 3);
        let target = |id| targets.iter().find(|target| target["target_id"] == id).unwrap();
        for affected in [target("direct"), target("inherited")] {
            prop_assert_eq!(&affected["current"], &json!({"state":"absent"}));
            prop_assert_eq!(&affected["candidate"], &json!({"state":"omitted","origin":next}));
            prop_assert_eq!(&affected["origin_only"], false);
        }
        prop_assert_eq!(&target("inherited")["assignment"], &inherited);
        prop_assert_eq!(target("inherited")["path"].as_array().unwrap().len(), depth + 1);
        let deeper = target("deeper");
        if matching_override {
            prop_assert_eq!(&deeper["candidate"], &json!({"state":"omitted","origin":pin("conflict","r1")}));
        } else {
            prop_assert_eq!(&deeper["disposition"], "blocked");
            prop_assert!(deeper["candidate"].is_null());
        }
        let child = declaration["profiles"].as_array_mut().unwrap().iter_mut()
            .find(|profile| profile["profile_id"] == "conflict").unwrap();
        child["parent"] = pin("deeper", "r1");
        prop_assert_eq!(prepared_edit(&declaration, &request).err(), Some("profiles.cycle"));
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 8, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn property_edit_impact_origin_only_changes_follow_inheritance(suffix in any::<u16>()) {
        let value = json!({"key":"compiler","op":"set","value":format!("v{suffix}")});
        let set = std::slice::from_ref(&value);
        let root = pin("root","r1");
        let declaration = json!({"profiles":[
            revision("root","r1",Value::Null,set),
            revision("source","r1",Value::Null,set),
            revision("inherited","r1",root.clone(),&[]),
            revision("local","r1",root,set),
        ]});
        let request = edit::EditRequest {
            operation: edit::EditOperation::Copy, from: Some("revision:source/r1"), mapping: None,
            key: "compiler", profile: "root", revision: "r1", new_revision: "next",
        };
        let (_, preview) = prepared_edit(&declaration, &request).unwrap();
        let descendants = preview["impact"]["descendants"].as_array().unwrap();
        prop_assert_eq!(&descendants[0]["origin_only"], true);
        prop_assert_eq!(&descendants[0]["current"]["origin"], &pin("root","r1"));
        prop_assert_eq!(&descendants[0]["candidate"]["origin"], &pin("root","next"));
        prop_assert_eq!(&descendants[1]["origin_only"], false);
        prop_assert_eq!(&descendants[1]["disposition"], "retain_local");
        prop_assert_eq!(&descendants[1]["current"], &descendants[1]["candidate"]);
    }

    #[test]
    fn property_edit_impact_charges_wide_children_before_allocating_reports(
        width in 85usize..=95,
    ) {
        let per_child = 9_995 / width;
        let root = pin("root", "r1");
        let entries: Vec<_> = (0..per_child-3).map(|index| {
            json!({"key":format!("other-{index}"),"op":"omit"})
        }).collect();
        let mut profiles = vec![revision("root","r1",Value::Null,&[])];
        profiles.extend((0..width).map(|index| {
            revision(&format!("child-{index}"),"r1",root.clone(),&entries)
        }));
        let used = 3 + width * per_child;
        let targets: Vec<_> = (0..10_000-used).map(|index| {
            json!({"target_id":format!("direct-{index}"),"kind":"vm","assignment":root})
        }).collect();
        let mut declaration = json!({"profiles":profiles,"targets":targets});
        let request = edit::EditRequest {
            operation: edit::EditOperation::Omit, from: None, mapping: None, key: "compiler",
            profile: "root", revision: "r1", new_revision: "next",
        };
        prop_assert!(prepared_edit(&declaration, &request).is_ok());
        declaration["profiles"][1]["entries"].as_array_mut().unwrap().push(json!({
            "key":"overflow","op":"omit"
        }));
        prop_assert_eq!(prepared_edit(&declaration, &request).err(), Some("profiles.preview-too-large"));
    }

    #[test]
    fn property_edit_impact_charges_deep_paths_before_copying_them(depth in 134usize..=139) {
        let mut profiles = vec![revision("root", "r1", Value::Null, &[])];
        let mut parent = pin("root", "r1");
        for index in 0..depth {
            let name = format!("level-{index}");
            profiles.push(revision(&name, "r1", parent, &[]));
            parent = pin(&name, "r1");
        }
        // Roots cost three units, the immediate child's effective entry costs
        // one, and each descendant path counts its root and every link.
        let used = 4 + (2..=depth + 1).sum::<usize>();
        let direct_targets: Vec<_> = (0..10_000usize.saturating_sub(used))
            .map(|index| json!({"target_id":format!("direct-{index}"),"kind":"vm","assignment":pin("root","r1")}))
            .collect();
        let mut declaration = json!({"profiles":profiles,"targets":direct_targets});
        let request = edit::EditRequest {
            operation: edit::EditOperation::Omit, from: None, mapping: None, key: "compiler",
            profile: "root", revision: "r1", new_revision: "next",
        };
        prop_assert!(prepared_edit(&declaration, &request).is_ok());
        declaration["targets"].as_array_mut().unwrap().push(json!({
            "target_id":"overflow","kind":"vm","assignment":pin("root","r1")
        }));
        prop_assert_eq!(prepared_edit(&declaration, &request).err(), Some("profiles.preview-too-large"));
    }
}

proptest! {
    #[test]
    fn property_edit_preserve_review_binding_and_repeated_edits(nonce in any::<u32>()) {
        use edit::{EditOperation, EditRequest};

        let base = pin("base", "r1");
        let leaf = pin("leaf", "r1");
        let first = edit_declaration(vec![
            json!({"profile_id":"base","revision_id":"r1","entries":[
                {"key":"compiler","op":"set","value":"clang"},
                {"key":"other","op":"set","value":"native"}
            ]}),
            revision("leaf", "r1", base.clone(), &[
                json!({"key":"compiler","op":"set","value":"gcc"}),
                json!({"key":"other","op":"omit"}),
            ]),
        ], leaf.clone(), base.clone(), true);
        let copy = EditRequest {
            operation: EditOperation::Copy,
            from: Some("revision:base/r1"),
            mapping: None,
            key: "compiler",
            profile: "leaf",
            revision: "r1",
            new_revision: "next",
        };
        let (candidate, preview) = prepared_edit(&first, &copy).unwrap();
        for (path, value) in [
            ("/profiles/0/entries/0/value", json!(format!("v{nonce}"))),
            ("/profiles/0/entries/1/value", json!(format!("v{nonce}"))),
            ("/targets/0/label", json!(format!("label{nonce}"))),
            ("/targets/0/history/0/record_id", json!(format!("record{nonce}"))),
            ("/targets/0/history/0/revision", leaf.clone()),
        ] {
            let mut changed = first.clone();
            *changed.pointer_mut(path).unwrap() = value;
            let (_, changed) = prepared_edit(&changed, &copy).unwrap();
            prop_assert_ne!(&changed["review_token"], &preview["review_token"], "{}", path);
        }
        let (_, restored) = prepared_edit(&first, &copy).unwrap();
        prop_assert_eq!(&restored["review_token"], &preview["review_token"]);

        let repeat = EditRequest {
            operation: EditOperation::Revert,
            from: None,
            revision: "next",
            new_revision: "later",
            ..copy
        };
        let (repeated, second_preview) = prepared_edit(&candidate, &repeat).unwrap();
        prop_assert_ne!(&second_preview["review_token"], &preview["review_token"]);
        let profiles = repeated["profiles"].as_array().unwrap();
        prop_assert_eq!(&profiles[..3], candidate["profiles"].as_array().unwrap());
        prop_assert_eq!(&repeated["targets"], &first["targets"]);
        prop_assert_eq!(&profiles[3]["entries"], &json!([{"key":"other","op":"omit"}]));
        prop_assert_eq!(&second_preview["after"]["effective"]["origin"], &base);

        let mut cyclic = first;
        cyclic["profiles"][0]["parent"] = leaf;
        prop_assert_eq!(prepared_edit(&cyclic, &repeat).err(), Some("profiles.cycle"));
    }
}

#[path = "../src/profiles/save.rs"]
mod save;

proptest! {
    #[test]
    fn property_edit_publish_fresh_or_occupied(
        winner in prop::collection::vec(any::<u8>(), 0..64),
        collision in 0..3u8,
        value in any::<u16>(),
    ) {
        use edit::{EditOperation, EditRequest, Review};

        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let input = root.join("intent.json");
        let destination = root.join("successor.json");
        let original = serde_json::to_vec(&json!({"profiles":[
            {"profile_id":"base","revision_id":"r1","entries":[
                {"key":"compiler","op":"set","value":format!("v{value}")}
            ]}
        ]})).unwrap();
        fs::write(&input, &original).unwrap();
        let request = EditRequest {
            operation: EditOperation::Omit,
            from: None,
            mapping: None,
            key: "compiler",
            profile: "base",
            revision: "r1",
            new_revision: "next",
        };
        let reload = || {
            edit::prepare(input::read_declaration(&input)?, &request, &|_| true, |_, _, _| {
                Ok(Review::default())
            })
        };
        let reviewed = reload().unwrap();
        if collision == 1 {
            fs::write(&destination, &winner).unwrap();
        }

        let first_read = std::cell::Cell::new(true);
        let result = save::confirm(&destination, &reviewed.preview.review_token, || {
            if !first_read.replace(false) && collision == 2 {
                let mut other = fs::OpenOptions::new().write(true).create_new(true)
                    .open(&destination).unwrap();
                std::io::Write::write_all(&mut other, &winner).unwrap();
            }
            reload()
        });
        if collision != 0 {
            prop_assert_eq!(result.err(), Some("profiles.edit.destination-occupied"));
            prop_assert_eq!(fs::read(&destination).unwrap(), winner);
        } else {
            prop_assert!(result.is_ok());
            let installed = fs::read(&destination).unwrap();
            prop_assert!(input::parse_declaration(&installed).is_ok());
            prop_assert_eq!(installed, reviewed.bytes);
        }
        prop_assert_eq!(fs::read(&input).unwrap(), original);
        prop_assert_eq!(root.read_dir().unwrap().count(), 2);
    }
}
