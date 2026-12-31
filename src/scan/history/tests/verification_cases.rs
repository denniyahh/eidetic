use crate::process::run_bounded;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Duration;

const WORKFLOW: &str = include_str!("../../../../.github/workflows/property-tests.yml");
const PROPERTY_STEP: &str = "Run Phase 9 property target";
const HISTORY_STEP: &str = "Run Phase 9 history CLI tests";
const SUCCESS: &str = "test result: ok. 1 passed; 0 failed; 0 ignored";

fn workflow_script(step: &str) -> String {
    let heading = format!("      - name: {step}\n");
    WORKFLOW
        .split_once(&heading)
        .unwrap_or_else(|| panic!("workflow must include {step}"))
        .1
        .split("\n      - ")
        .next()
        .unwrap()
        .split_once("        run: |\n")
        .expect("step must use a bash run block")
        .1
        .lines()
        .map_while(|line| line.strip_prefix("          "))
        .collect::<Vec<_>>()
        .join("\n")
}

fn verify_step(step: &str, args: &str) {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("cargo");
    let actual_step = workflow_script(step);
    fs::write(
        &binary,
        format!(
            r#"#!/bin/bash
if [[ "$*" != "$EXPECTED_ARGS" ]]; then exit 9; fi
case "$MODE" in
  pass) printf '%s\n' '{SUCCESS}' ;;
  empty) printf '%s\n' 'test result: ok. 0 passed; 0 failed; 0 ignored' ;;
  missing) exit 8 ;;
  failure) printf '%s\n' '{SUCCESS}'; exit 7 ;;
  *) exit 6 ;;
esac
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(
        root.path().join("phase08-scan-command.log"),
        format!("{SUCCESS}\n"),
    )
    .unwrap();
    fs::write(
        root.path().join("phase08-properties.log"),
        format!("{SUCCESS}\n"),
    )
    .unwrap();

    let run = |expected_args: &str, mode: &str, script: &str| {
        let mut command = Command::new("/bin/bash");
        command
            .env_clear()
            .env("PATH", format!("{}:/usr/bin:/bin", root.path().display()))
            .env("RUNNER_TEMP", root.path())
            .env("EXPECTED_ARGS", expected_args)
            .env("MODE", mode)
            .arg("-c")
            .arg(script);
        run_bounded(
            command,
            "synthetic CI verification step",
            Duration::from_secs(5),
        )
        .unwrap()
        .status
        .success()
    };
    assert!(
        run(args, "pass", &actual_step),
        "the intended target and arguments must pass"
    );
    for mode in ["empty", "missing", "failure"] {
        assert!(!run(args, mode, &actual_step), "accepted {mode} output");
    }

    let disabled_count = actual_step.replacen(
        "^test result: ok[.] [1-9][0-9]* passed;",
        "^test result: ok[.] [0-9]+ passed;",
        1,
    );
    assert_ne!(disabled_count, actual_step);
    assert!(
        run(args, "empty", &disabled_count),
        "the positive count guard must reject an empty selection"
    );
    let disabled_pipefail = actual_step.replacen("set -o pipefail", "", 1);
    assert_ne!(disabled_pipefail, actual_step);
    assert!(
        run(args, "failure", &disabled_pipefail),
        "pipefail must preserve cargo's nonzero exit after a positive summary"
    );
    if step == HISTORY_STEP {
        for altered in [
            actual_step.replacen(" test_history_cli_", "", 1),
            actual_step.replacen(" test_history_cli_", " test_scan_cli_", 1),
        ] {
            assert_ne!(altered, actual_step);
            assert!(!run(args, "pass", &altered));
        }
    }
}

pub(super) fn verify_property_gate() {
    let heading = format!("      - name: {PROPERTY_STEP}\n");
    let step = WORKFLOW
        .split_once(&heading)
        .expect("named property gate")
        .1;
    let step = step.split("\n      - ").next().unwrap();
    assert!(
        step.lines()
            .any(|line| line == "          PROPTEST_CASES: 1")
    );
    verify_step(PROPERTY_STEP, "test --locked --test phase09_properties");
}

pub(super) fn verify_history_gate() {
    verify_step(
        HISTORY_STEP,
        "test --locked --test e2e_lifecycle -- --test-threads=1 test_history_cli_",
    );
}
