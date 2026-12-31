//! Generated histories through the installed command's local persistence boundary.
#![cfg(target_os = "linux")]

use proptest::prelude::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PRIVATE_MARKER: &str = "private-marker";

struct Fixture {
    directory: tempfile::TempDir,
    sources: [PathBuf; 2],
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let sources =
            ["private-marker-a", "private-marker-b"].map(|name| directory.path().join(name));
        fs::create_dir(directory.path().join("home")).unwrap();
        for source in &sources {
            fs::create_dir(source).unwrap();
        }
        Self { directory, sources }
    }

    fn run(&self, args: &[&str]) -> Output {
        let root = self.directory.path();
        Command::new(env!("CARGO_BIN_EXE_eidetic"))
            .env_clear()
            .env("HOME", root.join("home"))
            .env("PATH", root.join("no-providers"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .current_dir(root)
            .stdin(Stdio::null())
            .args(args)
            .output()
            .unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "history command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        self.assert_screened(&output.stdout);
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn assert_screened(&self, bytes: &[u8]) {
        let text = std::str::from_utf8(bytes).unwrap();
        assert!(!text.contains(PRIVATE_MARKER));
        assert!(!text.contains(self.directory.path().to_str().unwrap()));
    }

    fn save(&self, source: &Path) -> Value {
        self.json(&[
            "scan",
            "--include",
            "projects",
            "--root",
            source.to_str().unwrap(),
            "--save",
            "--format",
            "json",
        ])
    }

    fn compare(&self, before: &str, after: &str) -> Value {
        self.json(&["history", "compare", before, after, "--format", "json"])
    }

    fn list(&self) -> Value {
        self.json(&["history", "list", "--format", "json"])
    }

    fn assert_retained_screened(&self, captures: &[Value]) {
        let history = self.directory.path().join("state/eidetic/history");
        self.assert_screened(&fs::read(history.join("catalog.json")).unwrap());
        for capture in captures {
            let id = capture["id"].as_str().unwrap();
            let saved = fs::read(history.join("bodies").join(format!("{id}.json"))).unwrap();
            self.assert_screened(&saved);
            let body: Value = serde_json::from_slice(&saved).unwrap();
            for field in ["id", "sequence", "digest", "target"] {
                assert_eq!(body["capture"][field], capture[field]);
            }
        }
    }
}

fn project_coverage(report: &Value) -> &Value {
    report["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["collector"] == "projects")
        .unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn phase09_prop_cli_preserves_empty_and_partial_history(
        extra in prop::collection::vec((0usize..2, any::<bool>()), 0..4),
    ) {
        let fixture = Fixture::new();
        // Each case witnesses all three boundaries before exploring more transitions.
        let sequence = [(0, false), (0, false), (0, true), (1, false)]
            .into_iter().chain(extra);
        let mut ids = BTreeSet::new();
        let mut captures = Vec::new();
        let mut latest = BTreeMap::new();
        let mut previous_report = None;

        for (index, (source, partial)) in sequence.enumerate() {
            let root = &fixture.sources[source];
            let unsafe_directory = root.join("private-marker\n");
            if partial {
                fs::create_dir(&unsafe_directory).unwrap();
                fs::write(unsafe_directory.join("go.mod"), "").unwrap();
            }
            let saved = fixture.save(root);
            if partial {
                fs::remove_file(unsafe_directory.join("go.mod")).unwrap();
                fs::remove_dir(unsafe_directory).unwrap();
            }

            let id = saved["saved"]["id"].as_str().unwrap();
            let reference = saved["saved"]["reference"].as_str().unwrap();
            prop_assert!(ids.insert(id.to_owned()));
            prop_assert_eq!(reference, format!("id:{id}"));
            prop_assert_eq!(&saved["saved"]["sequence"], &(index + 1));
            let coverage = project_coverage(&saved["report"]);
            prop_assert_eq!(&coverage["status"], if partial { "partial" } else { "complete" });
            prop_assert_eq!(&coverage["items"], &0);
            if partial {
                prop_assert_eq!(&coverage["reasons"], &serde_json::json!(["identifier-withheld"]));
            } else {
                latest.insert(source, reference.to_owned());
            }
            captures.push((id.to_owned(), reference.to_owned(), saved["report"]["digest"].clone()));

            if index == 2 {
                let report = fixture.compare(&captures[0].1, reference);
                prop_assert_eq!(&project_coverage(&report)["gap"], "incomplete-coverage");
                prop_assert_eq!(&report["changes"], &serde_json::json!([]));
                previous_report = Some(report);
            }
        }

        let listed = fixture.list();
        let published = listed["captures"].as_array().unwrap();
        prop_assert_eq!(published.len(), captures.len());
        for (index, (capture, expected)) in published.iter().zip(&captures).enumerate() {
            prop_assert_eq!(&capture["id"], &expected.0);
            prop_assert_eq!(&capture["reference"], &expected.1);
            prop_assert_eq!(&capture["sequence"], &(index + 1));
            prop_assert_eq!(&capture["digest"], &captures[0].2);
        }
        let pointers = listed["last_complete"].as_array().unwrap();
        prop_assert_eq!(pointers.len(), latest.len());
        let references: BTreeSet<_> = pointers.iter()
            .map(|row| row["reference"].as_str().unwrap())
            .collect();
        prop_assert_eq!(references, latest.values().map(String::as_str).collect());
        fixture.assert_retained_screened(published);

        let moved = fixture.compare(&captures[0].1, &captures[3].1);
        prop_assert_eq!(&project_coverage(&moved)["gap"], "different-population");
        prop_assert_eq!(&moved["changes"], &serde_json::json!([]));
        prop_assert_eq!(fixture.compare(&captures[0].1, &captures[2].1), previous_report.unwrap());

        let rejected = fixture.run(&["history", "baseline", "private-marker/name", &captures[0].1]);
        prop_assert_eq!(rejected.status.code(), Some(2));
        prop_assert_eq!(rejected.stderr, b"history.invalid-baseline\n");
        prop_assert!(rejected.stdout.is_empty());
        prop_assert_eq!(fixture.list(), listed);
    }
}
