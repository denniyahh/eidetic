use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::process::{Command, Stdio};

const WORKFLOW: &str = include_str!("../../.github/workflows/property-tests.yml");
const STEP: &str = "      - name: Run Phase 10 selections\n";
const SUCCESS: &str = "test result: ok. 1 passed; 0 failed; 0 ignored";

pub(crate) const SELECTIONS: [(&str, &str); 7] = [
    (
        "diff-properties",
        "test --locked --test phase10_properties -- --test-threads=1 property_diff_",
    ),
    (
        "edit-properties",
        "test --locked --test phase10_properties -- --test-threads=1 property_edit_",
    ),
    (
        "diff-cli",
        "test --locked --test e2e_lifecycle -- --test-threads=1 test_diff_cli_",
    ),
    (
        "edit-cli",
        "test --locked --test e2e_lifecycle -- --test-threads=1 test_profiles_edit_cli_",
    ),
    (
        "screened-selection",
        "test --locked --bin eidetic -- --test-threads=1 diff_screened_selection",
    ),
    (
        "publication-boundaries",
        "test --locked --bin eidetic -- --test-threads=1 edit_publication_boundaries",
    ),
    (
        "ci-guards",
        "test --locked --bin eidetic -- --test-threads=1 phase10_ci_guards",
    ),
];
pub(crate) const FAILURES: [(&str, i32); 3] = [("empty", 1), ("missing", 8), ("failure", 7)];

pub(crate) fn workflow_script() -> String {
    WORKFLOW
        .split_once(STEP)
        .expect("workflow must include the independent Phase 10 selections step")
        .1
        .split("\n      - ")
        .next()
        .unwrap()
        .split_once("        run: |\n")
        .expect("Phase 10 selections must use a shell run block")
        .1
        .lines()
        .map_while(|line| {
            line.strip_prefix("          ")
                .or_else(|| line.is_empty().then_some(""))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(crate) fn run_workflow(script: &str, bad_result: Option<(&str, &str)>) -> (i32, Vec<String>) {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path();
    let cargo = root.join("cargo");
    fs::write(
        &cargo,
        format!(
            r#"#!/bin/bash
printf '%s\n' "$*" >> calls
if [[ "$*" == "$BAD_ARGS" ]]; then
  case "$BAD_MODE" in
    empty) printf '%s\n' 'test result: ok. 0 passed; 0 failed; 0 ignored'; exit 0 ;;
    missing) exit 8 ;;
    failure) printf '%s\n' '{SUCCESS}'; exit 7 ;;
    *) exit 9 ;;
  esac
fi
printf '%s\n' '{SUCCESS}'
"#
        ),
    )
    .unwrap();
    fs::set_permissions(cargo, fs::Permissions::from_mode(0o700)).unwrap();
    for (selection, _) in SELECTIONS {
        fs::write(
            root.join(format!("phase10-{selection}.log")),
            "test result: ok. 99 passed; 0 failed; 0 ignored\n",
        )
        .unwrap();
    }

    let (args, mode) = bad_result.unwrap_or_default();
    let output = Command::new("/usr/bin/timeout")
        .args(["--kill-after=1s", "10s", "/bin/bash", "-c", script])
        .current_dir(root)
        .env_clear()
        .env("HOME", root)
        .env("PATH", format!("{}:/usr/bin:/bin", root.display()))
        .env("RUNNER_TEMP", root)
        .env("BAD_ARGS", args)
        .env("BAD_MODE", mode)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let code = output
        .status
        .code()
        .expect("CI shell fixture exited by signal");
    let calls = fs::read_to_string(root.join("calls")).unwrap_or_else(|error| {
        panic!(
            "CI shell never called Cargo ({error}): {}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    if bad_result.is_none() && output.status.success() {
        for (selection, _) in SELECTIONS {
            let log = fs::read_to_string(root.join(format!("phase10-{selection}.log"))).unwrap();
            assert_eq!(
                log.trim_end(),
                SUCCESS,
                "stale or shared log for {selection}"
            );
        }
    }
    (code, calls.lines().map(str::to_owned).collect())
}
