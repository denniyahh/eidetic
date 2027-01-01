use base64ct::{Base64, Encoding};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::tempdir;

/// Repository-local git variables (`git rev-parse --local-env-vars`). This crate cannot
/// import the binary's `process::GIT_LOCAL_ENV_VARS`, so it keeps its own copy.
const FIXTURE_GIT_LOCAL_ENV_VARS: [&str; 15] = [
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_OBJECT_DIRECTORY",
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_GRAFT_FILE",
    "GIT_INDEX_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_REPLACE_REF_BASE",
    "GIT_PREFIX",
    "GIT_SHALLOW_FILE",
    "GIT_COMMON_DIR",
];

const FIXTURE_GITCONFIG: &str =
    "[user]\n\tname = Eidetic Tester\n\temail = tester@example.com\n[commit]\n\tgpgsign = false\n";

/// The only `eidetic` Command constructor in this file: drops the host
/// `TYPESAFE_API_KEY` so no test run can reach the TypeSafe API with the
/// operator's key or have its exit code depend on a remote verdict, and points
/// `XDG_CONFIG_HOME` at [`eidetic_default_config_home`] so no run reads the host's
/// `~/.config/eidetic/config.toml` as its global config layer. A caller that needs a
/// global layer sets `XDG_CONFIG_HOME` inside its own temp root (the last value wins).
fn eidetic_command(bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    cmd.env_remove("TYPESAFE_API_KEY");
    cmd.env("XDG_CONFIG_HOME", eidetic_default_config_home());
    // Git discovery stops at the temp dir: a TMPDIR inside a checkout would otherwise
    // put every "no git" test inside that repository, and init would write to it.
    cmd.env("GIT_CEILING_DIRECTORIES", std::env::temp_dir());
    cmd
}

/// The global config directory a bare [`eidetic_command`] run resolves:
/// `<temp dir>/eidetic-e2e-no-global-config-<pid>`.
///
/// It is absolute, because directories 6.0.0 ignores a relative `XDG_CONFIG_HOME` and
/// falls back to `$HOME/.config` (the host's config). It is per test, because nextest
/// runs each test in its own process; under plain `cargo test` the e2e tests share one
/// such path, which is harmless because nothing creates it. It is never created: eidetic
/// only reads under its config dir, so the global layer is NotFound and empty.
fn eidetic_default_config_home() -> PathBuf {
    std::env::temp_dir().join(format!(
        "eidetic-e2e-no-global-config-{}",
        std::process::id()
    ))
}

fn taxonomy_command(root: &Path) -> Command {
    assert!(root.is_absolute());
    let mut command = eidetic_command(env!("CARGO_BIN_EXE_eidetic"));
    command
        .current_dir(root)
        .env("HOME", root.join("home"))
        .env("USERPROFILE", root.join("profile"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_DATA_HOME", root.join("data"))
        .stdin(Stdio::null());
    command
}

/// An `eidetic scan` command that can see only paths under `root`.
#[cfg(unix)]
fn scan_command(root: &Path) -> Command {
    let mut command = taxonomy_command(root);
    command
        .current_dir(root.join("work"))
        .env("HOME", root.join("private-marker-home"))
        .env("PATH", root.join("stub_bin"))
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .env("HOMEBREW_PREFIX", root.join("homebrew"))
        .env("RUSTUP_HOME", root.join("rustup"))
        .env("MISE_DATA_DIR", root.join("mise"))
        .env("FLATPAK_SYSTEM_DIR", root.join("flatpak-system"))
        .env("FLATPAK_USER_DIR", root.join("flatpak-user"))
        .env("FLATPAK_CONFIG_DIR", root.join("flatpak-config"))
        .arg("scan");
    command
}

/// An isolated root whose home has two directories and a link among the reported paths.
#[cfg(unix)]
fn scan_root() -> tempfile::TempDir {
    let root = tempdir().expect("create isolated scan root");
    let home = root.path().join("private-marker-home");
    for directory in [
        root.path().join("work"),
        root.path().join("stub_bin"),
        home.join(".config"),
        home.join(".local/bin"),
    ] {
        fs::create_dir_all(directory).unwrap();
    }
    std::os::unix::fs::symlink(".local/bin", home.join("bin")).unwrap();
    root
}

/// Runs a scan that must succeed silently and returns its stdout.
#[cfg(unix)]
fn scan_stdout(root: &Path, args: &[&str]) -> String {
    let mut command = scan_command(root);
    command.args(args);
    let output = bounded_fixture_output(command);
    assert_eq!(
        output.status.code(),
        Some(0),
        "eidetic scan exits 0 for an isolated home\n{}",
        outputs(&output)
    );
    assert!(output.stderr.is_empty(), "{}", outputs(&output));
    String::from_utf8(output.stdout).expect("UTF-8 scan report")
}

#[cfg(unix)]
fn scan_json(root: &Path) -> (String, serde_json::Value) {
    let json = scan_stdout(root, &["--format", "json"]);
    assert_eq!(json.lines().count(), 1, "JSON must be compact");
    let report = serde_json::from_str(&json).expect("JSON scan report");
    (json, report)
}

/// The rows of one report section that belong to `collector`.
#[cfg(unix)]
fn scan_rows<'a>(
    report: &'a serde_json::Value,
    section: &str,
    collector: &str,
) -> Vec<&'a serde_json::Value> {
    report[section]
        .as_array()
        .unwrap_or_else(|| panic!("{section} is a list"))
        .iter()
        .filter(|row| row["collector"] == collector)
        .collect()
}

/// Writes a fake program that logs its name and arguments to `calls`, outside the home, and
/// then runs `body`. `body` uses shell built-ins only, because PATH holds nothing but fakes.
/// Write every fake before the first command starts.
#[cfg(unix)]
fn scan_fake(root: &Path, below_root: &str, name: &str, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    let program = root.join(below_root).join(name);
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    let log = root.join("calls");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"{name} $*\" >> '{}'\n{body}\n",
        log.display()
    );
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A shell command that prints `text`, which holds no single quote.
#[cfg(unix)]
fn scan_print(text: &str) -> String {
    assert!(!text.contains('\''));
    format!("printf '%s\\n' '{text}'")
}

/// The calls of all fakes since the last look, one line each.
#[cfg(unix)]
fn scan_calls(root: &Path) -> Vec<String> {
    let log = root.join("calls");
    let calls = fs::read_to_string(&log).unwrap_or_default();
    let _ = fs::remove_file(log);
    calls.lines().map(str::to_owned).collect()
}

/// Writes a file and its parent directories.
#[cfg(unix)]
fn scan_file(root: &Path, below_root: &str, content: &str) {
    let path = root.join(below_root);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// A [`scan_root`] with something to report, and nothing to complain about, for every collector.
#[cfg(unix)]
fn scan_host() -> tempfile::TempDir {
    use serde_json::json;
    use std::os::unix::fs::symlink;

    let host = scan_root();
    let root = host.path();
    let deployments = json!({"deployments": [{
        "booted": true,
        "requested-packages": ["example-tool"],
        "requested-local-packages": ["example-local-1.2.3-1.x86_64"],
        "requested-base-removals": ["example-base"],
    }]});
    scan_fake(
        root,
        "stub_bin",
        "rpm-ostree",
        &scan_print(&deployments.to_string()),
    );
    let versions = "example-tool\t0:2.0.1-3\tx86_64\nexample-local\t1:1.2.3-1\tx86_64";
    scan_fake(root, "stub_bin", "rpm", &scan_print(versions));

    for (installation, id) in [
        ("flatpak-system", "org.example.Editor"),
        ("flatpak-user", "org.example.Viewer"),
    ] {
        let installation = root.join(installation);
        let branch = installation.join("app").join(id).join("x86_64/stable");
        fs::create_dir_all(branch.join("example-commit")).unwrap();
        symlink("example-commit", branch.join("active")).unwrap();
        fs::create_dir(installation.join("repo")).unwrap();
    }
    let flatpak = format!(
        "case \"$*\" in\n*--system*) {} ;;\n*) {} ;;\nesac",
        scan_print("org.example.Editor\t1.2.0\tstable\tx86_64\texample-remote"),
        scan_print("org.example.Viewer\t3.0\tstable\tx86_64\texample-remote"),
    );
    scan_fake(root, "stub_bin", "flatpak", &flatpak);

    for (item, tap) in [
        ("Cellar/example-tool@1.2/1.2.0", "example/tap"),
        ("Caskroom/example-app/.metadata", "example/cask"),
    ] {
        let receipt = json!({"installed_on_request": true, "source": {"tap": tap}});
        let path = format!("homebrew/{item}/INSTALL_RECEIPT.json");
        scan_file(root, &path, &receipt.to_string());
    }
    fs::create_dir(root.join("homebrew/Caskroom/example-app/7.0")).unwrap();

    scan_fake(
        root,
        "rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin",
        "rustc",
        &scan_print("rustc 1.90.0 (0000000 2026-01-01)"),
    );
    fs::create_dir_all(root.join("mise/installs/go/1.25.1")).unwrap();
    scan_fake(root, "stub_bin", "python3", &scan_print("Python 3.14.1"));
    scan_fake(root, "stub_bin", "node", &scan_print("v24.2.0"));

    let units = json!([
        {"unit_file": "example-sync.timer", "state": "enabled", "preset": "disabled"},
        {"unit_file": "example-job.service", "state": "static", "preset": null},
    ]);
    scan_fake(
        root,
        "stub_bin",
        "systemctl",
        &scan_print(&units.to_string()),
    );
    for path in [
        "private-marker-home/.config/systemd/user/example-sync.timer",
        "private-marker-home/.bashrc",
        "private-marker-home/.gitconfig",
        "work/Cargo.toml",
    ] {
        scan_file(root, path, "");
    }
    host
}

/// Every known collector and scope pair, in report order.
#[cfg(unix)]
const SCAN_PAIRS: [&str; 12] = [
    "rpm-ostree/system",
    "flatpak/system",
    "flatpak/user",
    "homebrew/system",
    "rustup/user",
    "mise/user",
    "python/system",
    "node/system",
    "user-services/user",
    "config/user",
    "directories/user",
    "projects/project",
];

/// The pair of a coverage or item row.
#[cfg(unix)]
fn scan_pair(row: &serde_json::Value) -> String {
    let field = |name: &str| {
        row[name]
            .as_str()
            .unwrap_or_else(|| panic!("{name}: {row}"))
    };
    format!("{}/{}", field("collector"), field("scope"))
}

/// The indented rows below a heading of the text report.
#[cfg(unix)]
fn scan_text_rows<'a>(text: &'a str, heading: &str) -> Vec<&'a str> {
    let mut lines = text.lines();
    assert!(
        lines.by_ref().any(|line| line == heading),
        "text has the heading {heading}\n{text}"
    );
    lines.take_while(|line| !line.is_empty()).collect()
}

/// Checks that both formats have the same digest, totals, coverage rows and items.
#[cfg(unix)]
fn assert_scan_formats_agree(text: &str, report: &serde_json::Value) {
    let lines: Vec<_> = text.lines().collect();
    let summary = &report["summary"];
    let headline = if report["incomplete"] == true {
        "Incomplete"
    } else {
        "Complete"
    };
    assert_eq!(
        lines[1],
        format!(
            "{headline}: {} complete, {} partial, {} unsupported, {} excluded, {} failed",
            summary["complete"],
            summary["partial"],
            summary["unsupported"],
            summary["excluded"],
            summary["failed"],
        ),
    );
    let digest = format!("Digest: {}", report["digest"].as_str().unwrap());
    assert!(lines.contains(&digest.as_str()), "{text}");

    let coverage: Vec<_> = report["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let field = |name: &str| row[name].as_str().unwrap();
            let withheld = match row["withheld"].as_u64().unwrap() {
                0 => String::new(),
                count => format!(", {count} withheld"),
            };
            let reasons: Vec<_> = row["reasons"]
                .as_array()
                .unwrap()
                .iter()
                .map(|reason| reason.as_str().unwrap())
                .collect();
            let reasons = if reasons.is_empty() {
                String::new()
            } else {
                format!(", reasons: {}", reasons.join(", "))
            };
            format!(
                "  {} {} {}, {} items{withheld}, source {}{reasons}",
                field("collector"),
                field("scope"),
                field("status"),
                row["items"],
                field("source"),
            )
        })
        .collect();
    assert_eq!(scan_text_rows(text, "Coverage"), coverage);
    assert_scan_item_rows(text, report);
}

/// Checks that text has one row with a state for each JSON item, in the same order.
#[cfg(unix)]
fn assert_scan_item_rows(text: &str, report: &serde_json::Value) {
    let items = report["items"].as_array().unwrap();
    assert_eq!(report["summary"]["items"], items.len());
    let rows = scan_text_rows(text, &format!("Items ({})", items.len()));
    assert_eq!(rows.len(), items.len(), "one row for each item\n{text}");
    for (row, item) in rows.iter().zip(items) {
        let field = |name: &str| item[name].as_str().unwrap();
        let slot = item["slot"]
            .as_str()
            .map_or(String::new(), |slot| format!(" [{slot}]"));
        let identity = format!(
            "  {} {} {} {}{slot}: ",
            field("collector"),
            field("scope"),
            field("class"),
            field("name"),
        );
        let hint = item["exclude"]
            .as_str()
            .map_or(String::new(), |hint| format!(" (exclude with {hint})"));
        let state = row
            .strip_prefix(&identity)
            .and_then(|rest| rest.strip_suffix(&hint))
            .unwrap_or_else(|| panic!("row {row:?} matches {item}"));
        assert!(!state.is_empty(), "row {row:?} has a state");
        assert!(
            !state.contains("exclude with"),
            "row {row:?} matches {item}"
        );
        if let Some(presence) = item["state"]["presence"].as_str() {
            assert_eq!(state, presence, "row {row:?} shows the state of {item}");
        }
    }
}

/// A directory without any permission until this is dropped. Drop it before the host, or the
/// cleanup fails.
#[cfg(unix)]
struct ScanDenied(PathBuf);

#[cfg(unix)]
impl ScanDenied {
    /// `None` when the current user can read the directory anyway, as root can.
    fn new(path: PathBuf) -> Option<Self> {
        let denied = Self(path);
        denied.set_mode(0o000);
        if fs::read_dir(&denied.0).is_ok() {
            eprintln!("skipped: this user can read a directory with mode 000");
            return None;
        }
        Some(denied)
    }

    fn set_mode(&self, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(mode)).unwrap();
    }
}

#[cfg(unix)]
impl Drop for ScanDenied {
    fn drop(&mut self) {
        self.set_mode(0o700);
    }
}

fn profiles_resolve(root: &Path, input: &Path, profile: &str, revision: &str) -> Command {
    let mut command = taxonomy_command(root);
    command.args(["profiles", "resolve", "--input"]).arg(input);
    command.args(["--profile", profile, "--revision", revision]);
    command
}

fn profiles_target(root: &Path, input: &Path, target: &str, format: &str) -> Command {
    let mut command = taxonomy_command(root);
    command.args(["profiles", "target", "--input"]).arg(input);
    command.args(["--target", target, "--format", format]);
    command
}

fn assert_profiles_error(output: Output, code: &str) {
    assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
    assert!(output.stdout.is_empty(), "{}", outputs(&output));
    let diagnostic = String::from_utf8(output.stderr).unwrap();
    assert!(diagnostic.starts_with(code), "{diagnostic}");
    assert!(diagnostic.len() <= 128 && !diagnostic.contains("private-marker"));
}

fn preview_ref(profile: &str, revision: &str) -> serde_json::Value {
    serde_json::json!({"profile_id": profile, "revision_id": revision})
}

fn preview_revision(
    profile: &str,
    revision: &str,
    parent: serde_json::Value,
    entries: serde_json::Value,
) -> serde_json::Value {
    let mut value = preview_ref(profile, revision);
    value["parent"] = parent;
    value["entries"] = entries;
    value
}

fn preview_run(root: &Path, profile: &str, base: &str, proposed: &str, format: &str) -> Output {
    taxonomy_command(root)
        .args([
            "profiles",
            "preview",
            "--input",
            "intent.json",
            "--profile",
            profile,
            "--base-revision",
            base,
            "--proposed-revision",
            proposed,
            "--format",
            format,
        ])
        .output()
        .unwrap()
}

fn preview_json(output: Output) -> serde_json::Value {
    assert!(output.status.success(), "{}", outputs(&output));
    serde_json::from_slice(&output.stdout).unwrap()
}

fn write_preview_fixture(root: &Path, declaration: &serde_json::Value) {
    fs::write(
        root.join("intent.json"),
        serde_json::to_vec(declaration).unwrap(),
    )
    .unwrap();
}

fn diff_command(root: &Path) -> Command {
    let mut command = eidetic_command(env!("CARGO_BIN_EXE_eidetic"));
    command
        .env_clear()
        .env("HOME", root.join("home"))
        .env("PATH", root.join("no-providers"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"))
        .current_dir(root)
        .stdin(Stdio::null());
    if let Some(profile) = std::env::var_os("LLVM_PROFILE_FILE") {
        command.env("LLVM_PROFILE_FILE", profile);
    }
    command
}

fn diff_fixture() -> tempfile::TempDir {
    let root = tempdir().unwrap();
    for directory in ["home", "no-providers"] {
        fs::create_dir(root.path().join(directory)).unwrap();
    }
    root
}

fn diff_inventory(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            files.push((path.clone(), None));
            files.extend(diff_inventory(&path));
        } else {
            files.push((path.clone(), Some(fs::read(path).unwrap())));
        }
    }
    files.sort();
    files
}

#[test]
fn test_diff_cli_documented_journey() {
    use serde_json::{Value, json};

    let readme = include_str!("../README.md");
    assert!(
        readme.contains("eidetic diff revision:development/r1 revision:development/r2")
            && readme.contains("eidetic profiles edit --input intent.json --operation copy"),
        "README must include the executable revision comparison and edit preview"
    );
    let fixture = diff_fixture();
    let root = fixture.path();
    let run = |line: &str, token: &str| {
        let mut words = line.split_whitespace();
        assert_eq!(words.next(), Some("eidetic"));
        bounded_fixture_output({
            let mut command = diff_command(root);
            command.args(words.map(|word| if word == "\"$token\"" { token } else { word }));
            command
        })
    };
    let help = run("eidetic diff --help", "");
    assert!(help.status.success(), "{}", outputs(&help));
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("revision:PROFILE/REVISION") && help.contains("desired"));
    let help = profiles_edit_help(root);
    assert!(help.contains("--save") && help.contains("--confirm"));

    let (_, example) = readme
        .split_once("### Compare and selectively adopt a setting\n")
        .unwrap();
    let [diff_text, diff_json, preview, save, reopen] = example
        .lines()
        .filter(|line| line.starts_with("eidetic "))
        .collect::<Vec<_>>()
        .try_into()
        .expect("README journey must list diff, preview, save and reopen commands");
    let (_, declaration) = readme
        .split_once("### Declared profiles and targets\n")
        .unwrap();
    let declaration = declaration.split_once("```json\n").unwrap().1;
    let declaration = declaration.split_once("\n```").unwrap().0;
    let input = root.join("intent.json");
    fs::write(&input, declaration).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        for provider in [
            "flatpak",
            "brew",
            "rpm-ostree",
            "rustup",
            "systemctl",
            "mise",
        ] {
            let stub = root.join("no-providers").join(provider);
            fs::write(&stub, "#!/bin/sh\nprintf invoked > provider-invoked\n").unwrap();
            fs::set_permissions(&stub, fs::Permissions::from_mode(0o700)).unwrap();
        }
        let mut control = Command::new(root.join("no-providers/flatpak"));
        control.current_dir(root);
        assert!(bounded_fixture_output(control).status.success());
        assert_eq!(fs::read(root.join("provider-invoked")).unwrap(), b"invoked");
        fs::remove_file(root.join("provider-invoked")).unwrap();
    }
    let inventory = diff_inventory(root);

    let text = run(diff_text, "");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    let report = preview_json(run(diff_json, ""));
    assert_eq!(report["schema_revision"], 1);
    assert_eq!(report["counts"]["value_changed"], 1);
    assert!(text.contains("Counts: 0 equal, 1 value-changed, 0 provenance-changed, 0 unknown"));
    assert_eq!(report["rows"][0]["before"]["value"], "clang-17");
    assert_eq!(report["rows"][0]["after"]["value"], "clang-18");
    assert_eq!(
        report["rows"][0]["after"]["origin"],
        preview_ref("development", "r2")
    );

    let reviewed = preview_json(run(preview, ""));
    assert_eq!(reviewed["schema_revision"], 1);
    assert_eq!(reviewed["after"]["effective"]["value"], "clang-18");
    assert_eq!(reviewed["dependencies"]["state"], "unknown");
    assert_eq!(
        reviewed["impact"]["descendants"][0]["disposition"],
        "conflict"
    );
    assert_eq!(
        reviewed["impact"]["descendants"][0]["path"],
        json!([
            preview_ref("development", "r1"),
            preview_ref("vm-dev", "r1")
        ])
    );
    let original: Value = serde_json::from_str(declaration).unwrap();
    let pins = original["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|target| {
            json!({
                "target_id": target["target_id"], "assignment": target["assignment"],
            })
        })
        .collect::<Vec<_>>();
    assert_eq!(reviewed["assignments"], json!(pins));
    let token = reviewed["review_token"].as_str().unwrap();
    let text_preview = run(&preview.replace("--format json", "--format text"), "");
    assert!(text_preview.status.success(), "{}", outputs(&text_preview));
    let text_preview = String::from_utf8(text_preview.stdout).unwrap();
    for fragment in ["conflict", "vm-dev/r1", "Unchanged assignments:", token] {
        assert!(
            text_preview.contains(fragment),
            "missing {fragment} in {text_preview}"
        );
    }
    let spec = include_str!("../docs/SPECIFICATION.md");
    let (_, edit_examples) = spec.split_once("#### Edit, review and publish\n").unwrap();
    let (_, edit_examples) = edit_examples.split_once("```sh\n").unwrap();
    let (edit_examples, _) = edit_examples.split_once("\n```").unwrap();
    let previews = edit_examples.lines().collect::<Vec<_>>();
    assert_eq!(previews.len(), 4);
    for (line, operation, compiler_state) in [
        (previews[0], "copy", "set"),
        (previews[1], "promote", "set"),
        (previews[2], "revert", "set"),
        (previews[3], "omit", "omitted"),
    ] {
        let result = preview_json(run(&format!("{line} --format json"), ""));
        assert_eq!(result["operation"], operation);
        assert_eq!(result["after"]["effective"]["state"], compiler_state);
    }
    assert_eq!(diff_inventory(root), inventory);

    let mut changed = original.clone();
    changed["profiles"][1]["entries"][0]["value"] = json!("clang-19");
    write_preview_fixture(root, &changed);
    assert_profiles_error(run(save, token), "profiles.edit.stale-review");
    fs::write(&input, declaration).unwrap();
    assert_eq!(diff_inventory(root), inventory);

    let published = preview_json(run(save, token));
    assert_eq!(published["status"], "published");
    assert_eq!(published["review_token"], token);
    assert_eq!(published["assignments"], json!(pins));
    let installed = root.join("intent-reviewed.json");
    let installed_bytes = fs::read(&installed).unwrap();
    let successor: Value = serde_json::from_slice(&installed_bytes).unwrap();
    for (current, previous) in successor["targets"]
        .as_array()
        .unwrap()
        .iter()
        .zip(original["targets"].as_array().unwrap())
    {
        assert_eq!(current["assignment"], previous["assignment"]);
    }
    assert_eq!(
        successor["targets"][0]["history"],
        original["targets"][0]["history"]
    );
    assert_profiles_error(run(save, token), "profiles.edit.destination-occupied");
    assert_eq!(fs::read(&installed).unwrap(), installed_bytes);
    let reopened = preview_json(run(reopen, ""));
    assert_eq!(reopened["entries"][0]["value"], "clang-18");
    assert_eq!(
        reopened["entries"][0]["origin"],
        preview_ref("development", "r3")
    );
    assert_eq!(
        preview_json(run(
            &diff_json.replace("intent.json", "intent-reviewed.json"),
            ""
        )),
        report
    );
    assert_eq!(
        diff_inventory(root)
            .into_iter()
            .filter(|(path, _)| path != &installed)
            .collect::<Vec<_>>(),
        inventory
    );
}

#[test]
fn test_diff_cli_filters() {
    let fixture = diff_fixture();
    let mut command = diff_command(fixture.path());
    command.args(["diff", "--help"]);
    let help = bounded_fixture_output(command);
    assert!(help.status.success(), "{}", outputs(&help));
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(
        help.contains("--setting <SETTING>"),
        "diff help must advertise the exact setting filter"
    );
    assert!(
        help.contains("--reason <REASON>"),
        "diff help must advertise the exact reason filter"
    );
    use serde_json::{Value, json};
    write_preview_fixture(
        fixture.path(),
        &json!({
            "profiles":[
                preview_revision("safe", "r1", Value::Null, json!([
                    {"key":"compiler","op":"set","value":"version-1"}
                ])),
                preview_revision("safe", "r2", preview_ref("safe","r1"), json!([
                    {"key":"compiler","op":"set","value":"version-2"},
                    {"key":"-compiler-alt","op":"omit"}
                ]))
            ], "targets":[]
        }),
    );
    let run = |format, filters: &[&str]| {
        let mut command = diff_command(fixture.path());
        command
            .args([
                "diff",
                "revision:safe/r1",
                "revision:safe/r2",
                "--input",
                "intent.json",
                "--format",
                format,
            ])
            .args(filters);
        bounded_fixture_output(command)
    };
    let filtered = preview_json(run(
        "json",
        &[
            "--setting",
            "compiler",
            "--reason",
            "different-declared-state",
        ],
    ));
    assert_eq!(filtered["rows"].as_array().unwrap().len(), 1);
    assert_eq!(filtered["rows"][0]["key"], "compiler");
    assert_eq!(filtered["counts"]["value_changed"], 1);
    let text = run(
        "text",
        &[
            "--setting",
            "compiler",
            "--reason",
            "different-declared-state",
        ],
    );
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("1 value-changed"));
    assert!(text.contains("origin safe/r1") && text.contains("origin safe/r2"));
    assert!(!text.contains("compiler-alt"));
    let dashed_key = preview_json(run("json", &["--setting", "-compiler-alt"]));
    assert_eq!(dashed_key["rows"].as_array().unwrap().len(), 1);
    assert_eq!(dashed_key["rows"][0]["key"], "-compiler-alt");
    let empty = preview_json(run(
        "json",
        &["--setting", "compiler", "--reason", "different-origin"],
    ));
    assert_eq!(empty["rows"], json!([]));
    assert_eq!(empty["before"], filtered["before"]);

    #[cfg(target_os = "linux")]
    assert_diff_observed_filters();
}

#[cfg(target_os = "linux")]
fn assert_diff_observed_filters() {
    use serde_json::{Value, json};

    let fixture = scan_host();
    let root = fixture.path();
    fs::create_dir_all(root.join("flatpak-config/installations.d")).unwrap();
    scan_file(
        root,
        "flatpak-system/app/org.example.Editor/x86_64/beta/active",
        "",
    );
    let capture = |version: &str, origin: &str| {
        let listing = format!(
            "org.example.Editor\t{version}\tstable\tx86_64\t{origin}\norg.example.Editor\t1.0\tbeta\tx86_64\texample-remote"
        );
        scan_fake(root, "stub_bin", "flatpak", &scan_print(&listing));
        let saved: Value = serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "flatpak",
                "--exclude",
                "flatpak/user",
                "--save",
                "--format",
                "json",
            ],
        ))
        .unwrap();
        saved["saved"]["reference"].as_str().unwrap().to_owned()
    };
    let before = capture("1.0", "example-remote");
    let after = capture("2.0", "");
    let store = root.join("state/eidetic/history");
    let inventory = diff_inventory(&store);
    let run = |format, filters: &[&str]| {
        let mut command = diff_command(root);
        command
            .args(["diff", &before, &after, "--format", format])
            .args(filters);
        let output = bounded_fixture_output(command);
        assert!(output.status.success(), "{}", outputs(&output));
        assert!(output.stderr.is_empty());
        assert_eq!(diff_inventory(&store), inventory);
        output
    };
    let unfiltered = preview_json(run("json", &[]));
    let rows = unfiltered["rows"].as_array().unwrap();
    let find = |slot: &str, field: &str| {
        rows.iter()
            .find(|row| row["key"]["slot"] == slot && row["field"] == field)
            .unwrap()
    };
    let stable = find("x86_64/stable", "versions");
    let beta = find("x86_64/beta", "versions");
    let unknown = find("x86_64/stable", "origin");
    assert_eq!(stable["verdict"], "changed");
    assert_eq!(beta["verdict"], "equal");
    assert_eq!(unknown["verdict"], "unknown");
    let setting = stable["setting"].as_str().unwrap();
    assert_ne!(stable["setting"], beta["setting"]);
    for filters in [
        vec!["--setting", setting],
        vec!["--reason", "known-values-differ"],
        vec!["--setting", setting, "--reason", "known-values-differ"],
    ] {
        let selected = preview_json(run("json", &filters));
        assert_eq!(selected["rows"], json!([stable]));
        assert_eq!(
            selected["counts"],
            json!({"equal":0,"changed":1,"added":0,"removed":0,"unknown":0,"unaligned":0})
        );
        assert_eq!(selected["reason_counts"], json!({"known-values-differ":1}));
        assert_eq!(selected["coverage"], unfiltered["coverage"]);
        let text = String::from_utf8(run("text", &filters).stdout).unwrap();
        assert!(text.contains("1 changed"));
        assert!(text.contains(setting));
        assert!(!text.contains("x86_64/beta"));
        assert!(text.contains(r#"["2.0"]"#));
    }
    let filters = ["--setting", setting, "--reason", "same-value"];
    let empty = preview_json(run("json", &filters));
    assert_eq!(empty["rows"], json!([]));
    assert_eq!(empty["before"], unfiltered["before"]);
    assert_eq!(empty["after"], unfiltered["after"]);
    assert_eq!(empty["coverage"], unfiltered["coverage"]);
    assert!(
        empty["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .any(|scope| !scope["gap"].is_null())
    );
    let text = String::from_utf8(run("text", &filters).stdout).unwrap();
    assert!(text.contains("0 changed"));
    assert!(text.contains("Gap:"));
}

#[test]
fn test_diff_cli_revision_origins() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let mut help_command = diff_command(root);
    help_command.arg("--help");
    let help = bounded_fixture_output(help_command);
    assert!(help.status.success(), "{}", outputs(&help));
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .lines()
            .any(|line| line.split_whitespace().next() == Some("diff")),
        "successful root help must list the diff command"
    );

    let team = preview_ref("team", "r1");
    let vm = preview_ref("vm", "r2");
    write_preview_fixture(
        root,
        &json!({"profiles": [
            preview_revision("team", "r1", Value::Null, json!([
                {"key":"same","op":"set","value":"stable"},
                {"key":"equal-override","op":"set","value":"stable"},
                {"key":"tool","op":"set","value":"v1"}
            ])),
            preview_revision("vm", "r2", team.clone(), json!([
                {"key":"omission","op":"omit"},
                {"key":"equal-override","op":"set","value":"stable"},
                {"key":"tool","op":"set","value":"v2"}
            ]))
        ]}),
    );
    let inventory = diff_inventory(root);
    let run = |before, after, format| {
        let mut command = diff_command(root);
        command.args(["diff", before, after, "--input", "intent.json"]);
        if let Some(format) = format {
            command.args(["--format", format]);
        }
        let output = bounded_fixture_output(command);
        assert!(output.status.success(), "{}", outputs(&output));
        assert!(output.stderr.is_empty());
        assert!(
            diff_inventory(root) == inventory,
            "diff changed the fixture"
        );
        output
    };
    let before = "revision:team/r1";
    let after = "revision:vm/r2";
    let report = preview_json(run(before, after, Some("json")));
    let reverse = preview_json(run(after, before, Some("json")));
    assert_eq!(report["schema_revision"], 1);
    assert_eq!(report["before"]["revision"], team);
    assert_eq!(report["after"]["revision"], vm);
    assert_eq!(reverse["before"], report["after"]);
    assert_eq!(reverse["after"], report["before"]);
    assert_eq!(report["coverage"], "complete");
    assert_eq!(report["gaps"], json!([]));
    assert_eq!(
        report["counts"],
        json!({
            "equal": 1, "value_changed": 2, "provenance_changed": 1, "unknown": 0
        })
    );
    assert_eq!(report["counts"], reverse["counts"]);
    let rows = report["rows"].as_array().unwrap();
    for (row, reversed) in rows.iter().zip(reverse["rows"].as_array().unwrap()) {
        assert_eq!(row["key"], reversed["key"]);
        assert_eq!(row["before"], reversed["after"]);
        assert_eq!(row["after"], reversed["before"]);
        assert_eq!(row["verdict"], reversed["verdict"]);
    }
    assert_eq!(rows[0]["key"], "equal-override");
    assert_eq!(rows[0]["verdict"], "provenance-changed");
    assert_eq!(rows[0]["before"]["origin"], team);
    assert_eq!(rows[0]["after"]["origin"], vm);
    assert_eq!(rows[0]["after"]["provenance"], "local-override");
    assert_eq!(rows[1]["key"], "omission");
    assert_eq!(rows[1]["before"], json!({"state":"absent"}));
    assert_eq!(rows[1]["after"]["state"], "omitted");
    assert_eq!(rows[1]["after"]["origin"], vm);
    assert_eq!(rows[2]["after"]["origin"], team);
    assert_eq!(rows[2]["after"]["provenance"], "inherited");
    assert_eq!(rows[2]["verdict"], "equal");
    assert_eq!(rows[3]["verdict"], "value-changed");

    let default_text = run(before, after, None).stdout;
    assert_eq!(default_text, run(before, after, Some("text")).stdout);
    let text = String::from_utf8(default_text).unwrap();
    for fragment in [
        "team/r1",
        "vm/r2",
        "equal-override",
        "local-override",
        "inherited",
        "absent",
        "omitted",
        "provenance-changed",
        "value-changed",
    ] {
        assert!(text.contains(fragment), "missing {fragment} in {text}");
    }
}

#[test]
fn test_diff_cli_target_assignments() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let run = |args: &[&str]| {
        let mut command = diff_command(root);
        command.args(args);
        bounded_fixture_output(command)
    };
    let help = run(&["diff", "--help"]);
    assert!(help.status.success(), "{}", outputs(&help));
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("target:ID"),
        "successful diff help must list exact target selectors"
    );

    #[cfg(unix)]
    for name in ["rpm-ostree", "flatpak", "brew", "rustup", "git"] {
        use std::os::unix::fs::PermissionsExt;
        let trap = root.join("no-providers").join(name);
        fs::write(&trap, "#!/bin/sh\n: > provider-called\nexit 1\n").unwrap();
        fs::set_permissions(trap, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let before = preview_ref("-team", "-r1");
    let after = preview_ref("desk", "r2");
    let declaration = json!({
        "profiles": [
            preview_revision("-team", "-r1", Value::Null, json!([
                {"key":"tool","op":"set","value":"v1"}
            ])),
            preview_revision("desk", "r2", before.clone(), json!([
                {"key":"tool","op":"set","value":"v2"}
            ]))
        ],
        "targets": [
            {"target_id":"-vm","kind":"vm","assignment":before,
             "history":[{"record_id":"last-vm","revision":after}]},
            {"target_id":"laptop","kind":"workstation","assignment":after,
             "history":[{"record_id":"last-laptop","revision":before}]}
        ],
    });
    write_preview_fixture(root, &declaration);
    let inventory = diff_inventory(root);
    let compare = |left, right, format| {
        run(&[
            "diff",
            left,
            right,
            "--input",
            "intent.json",
            "--format",
            format,
        ])
    };
    let checked = preview_json(compare("target:-vm", "target:laptop", "json"));
    assert_eq!(checked["before"]["target_id"], "-vm");
    assert_eq!(checked["before"]["revision"], before);
    assert_eq!(checked["after"]["target_id"], "laptop");
    assert_eq!(checked["after"]["revision"], after);
    assert_eq!(checked["rows"][0]["before"]["value"], "v1");
    assert_eq!(checked["rows"][0]["after"]["value"], "v2");
    assert_eq!(checked["before"]["source"], "target-assignment");
    let text = compare("target:-vm", "target:laptop", "text");
    assert!(text.status.success(), "{}", outputs(&text));
    assert!(text.stderr.is_empty());
    let text = String::from_utf8(text.stdout).unwrap();
    for fragment in ["-vm", "-team/-r1", "laptop", "desk/r2", "set v1", "set v2"] {
        assert!(text.contains(fragment), "missing {fragment} in {text}");
    }
    assert!(
        diff_inventory(root) == inventory,
        "diff changed the fixture"
    );

    assert_eq!(
        checked,
        preview_json(compare(
            "target:-vm@-team/-r1",
            "target:laptop@desk/r2",
            "json"
        ))
    );
    assert_profiles_error(
        compare("target:-vm@desk/r2", "target:laptop", "json"),
        "diff.pin-mismatch",
    );
    assert_profiles_error(
        compare("target:-vm", "target:laptop@-team/-r1", "json"),
        "diff.pin-mismatch",
    );
    for (left, right, error) in [
        ("target:missing", "target:laptop", "profiles.unknown-target"),
        ("target:-vm", "revision:desk/r2", "diff.mixed-selectors"),
        ("revision:desk/r2", "target:-vm", "diff.mixed-selectors"),
        ("target:-vm@bad", "target:laptop", "diff.invalid-selector"),
        ("target:-vm@", "target:laptop", "diff.invalid-selector"),
        (
            "target:-vm@desk/r2/extra",
            "target:laptop",
            "diff.invalid-selector",
        ),
        (
            "revision:desk/missing",
            "revision:desk/r2",
            "profiles.unknown-revision",
        ),
    ] {
        assert_profiles_error(compare(left, right, "json"), error);
    }
    #[cfg(target_os = "linux")]
    {
        let mut command = diff_command(root);
        command.args([
            "diff",
            "target:-vm",
            "target:laptop",
            "--input",
            "intent.json",
        ]);
        command.stdout(
            fs::OpenOptions::new()
                .write(true)
                .open("/dev/full")
                .unwrap(),
        );
        assert_profiles_error(command.output().unwrap(), "diff.output-error");
    }
    assert!(
        diff_inventory(root) == inventory,
        "diff changed the fixture"
    );

    let mut history_control = declaration.clone();
    history_control["targets"][0]["history"][0]["revision"] = before.clone();
    history_control["targets"][1]["history"][0]["revision"] = after.clone();
    write_preview_fixture(root, &history_control);
    assert_eq!(
        checked,
        preview_json(compare("target:-vm", "target:laptop", "json"))
    );
    let mut duplicate = declaration.clone();
    duplicate["targets"]
        .as_array_mut()
        .unwrap()
        .push(declaration["targets"][0].clone());
    write_preview_fixture(root, &duplicate);
    assert_profiles_error(
        compare("target:-vm", "target:laptop", "json"),
        "profiles.duplicate-target",
    );
    let mut cycle = declaration.clone();
    cycle["profiles"][0]["parent"] = after;
    write_preview_fixture(root, &cycle);
    assert_profiles_error(
        compare("target:-vm", "target:laptop", "json"),
        "profiles.cycle",
    );
    fs::write(root.join("intent.json"), "{malformed").unwrap();
    assert_profiles_error(
        compare("target:-vm", "target:laptop", "json"),
        "profiles.invalid-input",
    );
    assert!(!root.join("state").exists());
    assert!(!root.join("provider-called").exists());
}

#[test]
fn test_diff_cli_screens_declaration_and_diagnostics() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let secret = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
    assert_eq!(secret.len(), 40);
    let declaration = json!({"profiles":[
        preview_revision(&secret, "r1", Value::Null, json!([
            {"key":"private-origin","op":"set","value":"ordinary"}
        ])),
        preview_revision("safe", "r1", preview_ref(&secret, "r1"), json!([
            {"key":"private-value","op":"set","value":secret},
            {"key":secret,"op":"set","value":"ordinary"}
        ])),
        preview_revision("safe", "r2", Value::Null, json!([
            {"key":"private-value","op":"set","value":"ordinary"}
        ]))
    ],"targets":[
        {"target_id":secret,"kind":"other","assignment":preview_ref("safe","r1")},
        {"target_id":"ordinary","kind":"other","assignment":preview_ref(&secret,"r1")},
        {"target_id":"safe","kind":"other","assignment":preview_ref("safe","r2")}
    ]});
    write_preview_fixture(root, &declaration);
    let inventory = diff_inventory(root);
    assert!(
        fs::read_to_string(root.join("intent.json"))
            .unwrap()
            .contains(&secret)
    );
    let run = |args: &[&str]| {
        let mut command = diff_command(root);
        command.args(args);
        let output = bounded_fixture_output(command);
        assert!(!String::from_utf8_lossy(&output.stdout).contains(&secret));
        assert!(!String::from_utf8_lossy(&output.stderr).contains(&secret));
        assert!(
            diff_inventory(root) == inventory,
            "diff changed the fixture"
        );
        output
    };
    for (before, after, safe_side, hidden_side) in [
        ("revision:safe/r2", "revision:safe/r1", "before", "after"),
        ("revision:safe/r1", "revision:safe/r2", "after", "before"),
    ] {
        let report = preview_json(run(&[
            "diff",
            before,
            after,
            "--input",
            "intent.json",
            "--format",
            "json",
        ]));
        assert_eq!(report["coverage"], "partial");
        assert_eq!(
            report["gaps"],
            json!(["identity-withheld", "origin-withheld", "value-withheld"])
        );
        assert_eq!(
            report["counts"],
            json!({"equal":0,"value_changed":0,"provenance_changed":0,"unknown":2})
        );
        let rows = report["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["key"], "private-origin");
        assert_eq!(rows[0][hidden_side], json!({"state":"withheld"}));
        assert_eq!(rows[1]["key"], "private-value");
        assert_eq!(rows[1]["verdict"], "unknown");
        assert_eq!(rows[1][hidden_side]["state"], "withheld");
        assert!(rows[1][hidden_side].get("value").is_none());
        assert_eq!(rows[1][safe_side]["value"], "ordinary");
        let text = run(&["diff", before, after, "--input", "intent.json"]);
        assert!(text.status.success(), "{}", outputs(&text));
        assert!(String::from_utf8_lossy(&text.stdout).contains("value-withheld"));
    }

    let invalid_flag = format!("--{secret}");
    let invalid_revision = format!("revision:{secret}/r1");
    let invalid_target = format!("target:{secret}");
    let invalid_expected = format!("target:safe@safe/{secret}");
    for (args, diagnostic) in [
        (
            vec![
                "diff",
                "revision:safe/r1",
                "revision:safe/r2",
                "--input",
                "intent.json",
                &invalid_flag,
            ],
            "diff.invalid-arguments",
        ),
        (
            vec![
                "diff",
                "revision:safe/r1",
                "revision:safe/r2",
                "--input",
                "intent.json",
                "--format",
                &secret,
            ],
            "diff.invalid-arguments",
        ),
        (
            vec!["profiles", "edit", &invalid_flag],
            "profiles.edit.invalid-arguments",
        ),
        (
            vec![
                "diff",
                &invalid_revision,
                "revision:safe/r2",
                "--input",
                "intent.json",
            ],
            "diff.invalid-selector",
        ),
        (
            vec![
                "diff",
                "revision:safe/r2",
                &invalid_revision,
                "--input",
                "intent.json",
            ],
            "diff.invalid-selector",
        ),
        (
            vec![
                "diff",
                &invalid_target,
                "target:safe",
                "--input",
                "intent.json",
            ],
            "diff.invalid-selector",
        ),
        (
            vec![
                "diff",
                "target:safe",
                &invalid_expected,
                "--input",
                "intent.json",
            ],
            "diff.invalid-selector",
        ),
        (
            vec![
                "diff",
                "target:safe",
                "target:ordinary",
                "--input",
                "intent.json",
            ],
            "diff.assignment-withheld",
        ),
    ] {
        assert_profiles_error(run(&args), diagnostic);
    }
    let legacy_error = run(&["profiles", "resolve", "--ordinary-invalid-flag"]);
    assert_eq!(legacy_error.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&legacy_error.stderr).contains("--ordinary-invalid-flag"));
    for args in [
        &["--version"][..],
        &["help", "diff"][..],
        &["diff", "--help"][..],
    ] {
        let output = run(args);
        assert!(output.status.success(), "{}", outputs(&output));
        assert!(!output.stdout.is_empty() && output.stderr.is_empty());
    }
}

#[test]
fn test_profiles_preview_three_way() {
    use serde_json::{Value, json};
    let temp = tempdir().unwrap();
    let root = temp.path();
    let set = |key: &str, value: &str| json!({"key":key,"op":"set","value":value});
    let omit = |key: &str| json!({"key":key,"op":"omit"});
    let pinned = preview_ref("development", "r1");
    let proposed = preview_ref("development", "r2");
    let child = preview_ref("vm-dev", "r1");
    let mut declaration = json!({"profiles":[
        preview_revision("development","r1",Value::Null,json!([
            set("compiler","clang-17"),set("remove","old"),set("local-remove","old"),
            set("local-omit-remove","old"),set("local-omit-keep","old"),set("local-omit-change","old"),
            set("origin","same"),set("divergent","old")
        ])),
        preview_revision("development","r2",Value::Null,json!([
            set("compiler","clang-18"),set("add","new"),set("local-omit-keep","old"),
            set("local-omit-change","new"),set("local-omit-add","new"),set("origin","same"),
            omit("new-omission"),set("divergent","new")
        ])),
        preview_revision("vm-dev","r1",pinned.clone(),json!([
            set("compiler","clang-17"),set("local-remove","old"),omit("local-omit-remove"),
            omit("local-omit-keep"),omit("local-omit-change"),omit("local-omit-add"),
            set("divergent","override")
        ])),
    ]});
    let run = |format| preview_run(root, "development", "r1", "r2", format);
    write_preview_fixture(root, &declaration);
    let report = preview_json(run("json"));
    assert_eq!(report["pinned_parent"], pinned);
    assert_eq!(report["proposed_parent"], proposed);
    assert_eq!(report["children"][0]["child"], child);
    let row = |key: &str| {
        report["children"][0]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["key"] == key)
            .unwrap()
    };
    let state = |value: &str, origin: &Value| json!({"state":"set","value":value,"origin":origin});
    let omitted = |origin: &Value| json!({"state":"omitted","origin":origin});
    let absent = json!({"state":"absent"});
    assert_eq!(
        *row("compiler"),
        json!({
            "key":"compiler","base":state("clang-17",&pinned),"proposed":state("clang-18",&proposed),
            "local":state("clang-17",&child),"candidate":null,"disposition":"conflict","reason":"incompatible_intent"
        })
    );
    for (key, disposition, reason, candidate) in [
        (
            "add",
            "inherit_proposed",
            "parent_value_changed",
            state("new", &proposed),
        ),
        (
            "remove",
            "inherit_proposed",
            "parent_value_changed",
            absent.clone(),
        ),
        (
            "origin",
            "inherited_unchanged",
            "parent_value_unchanged",
            state("same", &proposed),
        ),
        (
            "new-omission",
            "inherited_unchanged",
            "parent_value_unchanged",
            omitted(&proposed),
        ),
        (
            "local-omit-remove",
            "agreement",
            "same_intent",
            omitted(&child),
        ),
        (
            "local-omit-keep",
            "retain_local",
            "local_preserved",
            omitted(&child),
        ),
        (
            "local-remove",
            "conflict",
            "incompatible_intent",
            Value::Null,
        ),
        (
            "local-omit-add",
            "conflict",
            "incompatible_intent",
            Value::Null,
        ),
        (
            "local-omit-change",
            "conflict",
            "incompatible_intent",
            Value::Null,
        ),
        ("divergent", "conflict", "incompatible_intent", Value::Null),
    ] {
        assert_eq!(row(key)["disposition"], disposition);
        assert_eq!(row(key)["reason"], reason);
        assert_eq!(row(key)["candidate"], candidate);
    }
    assert_eq!(row("new-omission")["base"], absent);
    assert_eq!(row("local-omit-add")["local"], omitted(&child));
    let output = run("text");
    assert!(output.status.success(), "{}", outputs(&output));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.lines().any(|line| [
            "compiler",
            "conflict",
            "incompatible_intent",
            "clang-17",
            "clang-18",
            "development/r1",
            "development/r2",
            "vm-dev/r1"
        ]
        .iter()
        .all(|value| line.contains(value))),
        "{text}"
    );

    let changed = |fixture: &Value| {
        write_preview_fixture(root, fixture);
        preview_json(run("json"))["children"][0]["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["key"] == "compiler")
            .unwrap()
            .clone()
    };
    declaration["profiles"][1]["entries"][0]["value"] = json!("clang-17");
    let retained = changed(&declaration);
    assert_eq!(retained["disposition"], "retain_local");
    assert_eq!(retained["candidate"], state("clang-17", &child));
    declaration["profiles"][1]["entries"][0]["value"] = json!("clang-18");
    declaration["profiles"][2]["entries"][0]["value"] = json!("clang-18");
    let agreed = changed(&declaration);
    assert_eq!(agreed["disposition"], "agreement");
    assert_eq!(agreed["candidate"], state("clang-18", &child));

    for (base, proposal) in [("missing", "r2"), ("r1", "missing")] {
        assert_profiles_error(
            preview_run(root, "development", base, proposal, "json"),
            "profiles.unknown-revision",
        );
        assert!(run("json").status.success());
    }
    for (base, proposal) in [("r1", "r1"), ("r2", "r1")] {
        assert_eq!(
            preview_json(preview_run(root, "development", base, proposal, "json"))["children"],
            json!([])
        );
    }

    write_preview_fixture(
        root,
        &json!({"profiles":[
            preview_revision("parent","r1",Value::Null,json!([])),
            preview_revision("child","r1",preview_ref("parent","r1"),json!([])),
            preview_revision("parent","r2",preview_ref("child","r1"),json!([])),
            preview_revision("parent","r3",preview_ref("parent","r1"),json!([])),
            preview_revision("parent","r4",Value::Null,json!([])),
        ]}),
    );
    for revision in ["r2", "r3"] {
        assert_profiles_error(
            preview_run(root, "parent", "r1", revision, "json"),
            "profiles.preview-cycle",
        );
        assert!(
            preview_run(root, "parent", "r1", "r4", "json")
                .status
                .success()
        );
    }

    let rows = (0..100)
        .map(|n| set(&format!("key-{n}"), "value"))
        .collect::<Vec<_>>();
    let mut profiles = vec![
        preview_revision("development", "r1", Value::Null, json!(rows)),
        preview_revision("development", "r2", Value::Null, json!([])),
    ];
    profiles.extend(
        (0..100)
            .map(|n| preview_revision(&format!("child-{n:03}"), "r1", pinned.clone(), json!([]))),
    );
    let mut boundary = json!({"profiles": profiles});
    let check_boundary = |fixture: &Value| {
        write_preview_fixture(root, fixture);
        let report = preview_json(run("json"));
        let children = report["children"].as_array().unwrap();
        assert_eq!(children.len(), 100);
        assert!(
            children
                .iter()
                .all(|child| child["entries"].as_array().unwrap().len() == 100)
        );
    };
    check_boundary(&boundary);
    boundary["profiles"][2]["entries"] = json!([set("extra", "value")]);
    write_preview_fixture(root, &boundary);
    for format in ["json", "text"] {
        assert_profiles_error(run(format), "profiles.preview-too-large");
    }
    boundary["profiles"][2]["entries"] = json!([]);
    check_boundary(&boundary);
}

#[test]
fn test_profiles_preview_target_impact() {
    use serde_json::{Value, json};
    let temp = tempdir().unwrap();
    let root = temp.path();
    let set = |key: &str, value: &str| json!({"key":key,"op":"set","value":value});
    let base = preview_ref("development", "r1");
    let proposed = preview_ref("development", "r2");
    let direct = preview_ref("vm-dev", "r1");
    let unrelated = preview_ref("vm-dev", "r2");
    let leaf = preview_ref("leaf", "r7");
    let container = preview_ref("container", "r1");
    let target = |id: &str, kind: &str, assignment: &Value, history: Value| json!({"target_id":id,"kind":kind,"assignment":assignment,"history":history});
    let history = json!([
        {"record_id":"z-before","revision":unrelated},
        {"record_id":"a-after","revision":leaf}
    ]);
    let mut declaration = json!({"profiles":[
        preview_revision("development","r1",Value::Null,json!([set("compiler","clang-17"),set("format","old")])),
        preview_revision("development","r2",Value::Null,json!([set("compiler","clang-18"),set("format","new")])),
        preview_revision("vm-dev","r1",base.clone(),json!([set("compiler","clang-17")])),
        preview_revision("vm-dev","r2",proposed.clone(),json!([])),
        preview_revision("leaf","r7",direct.clone(),json!([])),
        preview_revision("container","r1",Value::Null,json!([set("compiler","clang-17")])),
    ],"targets":[
        target("outside","vm",&unrelated,json!([])),
        target("leaf-target","vm",&leaf,history.clone()),
        target("direct-z","vm",&direct,json!([])),
        target("inside-container","container",&container,json!([])),
        target("direct-a","vm",&direct,json!([])),
    ]});

    let run = |format| preview_run(root, "development", "r1", "r2", format);
    let report_target = |id, format| {
        profiles_target(root, &root.join("intent.json"), id, format)
            .output()
            .unwrap()
    };
    let target_reports = || {
        [
            "outside",
            "leaf-target",
            "direct-z",
            "inside-container",
            "direct-a",
        ]
        .map(|target| {
            let text = report_target(target, "text");
            assert!(text.status.success(), "{}", outputs(&text));
            (preview_json(report_target(target, "json")), text.stdout)
        })
    };
    write_preview_fixture(root, &declaration);
    for path in [
        ".eidetic", "home", "profile", "config", "cache", "state", "data",
    ] {
        fs::create_dir(root.join(path)).unwrap();
        fs::write(root.join(path).join("sentinel"), "original").unwrap();
    }
    let before = snapshot_tree(root);
    let before_targets = target_reports();
    let json_output = run("json");
    let preview_bytes = json_output.stdout.clone();
    let report = preview_json(json_output);
    let child = &report["children"][0];
    assert_eq!(child["child"], direct);
    assert_eq!(
        child["affected_targets"],
        json!([
            {"target_id":"direct-a","assignment":direct,"path":[direct],"requires_downstream_review":false},
            {"target_id":"direct-z","assignment":direct,"path":[direct],"requires_downstream_review":false},
            {"target_id":"leaf-target","assignment":leaf,"path":[leaf,direct],"requires_downstream_review":true}
        ])
    );
    assert!(
        child["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["key"] == "compiler" && row["disposition"] == "conflict")
    );
    let text_output = run("text");
    assert!(text_output.status.success(), "{}", outputs(&text_output));
    let text = String::from_utf8(text_output.stdout).unwrap();
    for id in ["direct-a", "direct-z"] {
        assert!(
            text.lines().any(|line| line.contains(id)
                && line.contains("assignment vm-dev/r1")
                && line.contains("path vm-dev/r1")
                && line.contains("requires downstream review: false")),
            "{text}"
        );
    }
    assert!(
        text.lines().any(|line| line.contains("leaf-target")
            && line.contains("assignment leaf/r7")
            && line.contains("path leaf/r7 -> vm-dev/r1")
            && line.contains("requires downstream review: true")),
        "{text}"
    );
    assert!(!text.contains("inside-container") && !text.contains("outside"));
    assert_eq!(target_reports(), before_targets);
    assert_eq!(before_targets[1].0["history"], history);
    assert_eq!(
        before_targets[3].0["intent"]["entries"][0]["value"],
        "clang-17"
    );
    assert_eq!(
        before_targets[2].0["intent"]["entries"][0]["value"],
        "clang-17"
    );
    assert_eq!(snapshot_tree(root), before);

    let sentinel = root.join("home/sentinel");
    fs::write(&sentinel, "modified").unwrap();
    assert_ne!(snapshot_tree(root), before);
    fs::write(sentinel, "original").unwrap();
    assert_eq!(snapshot_tree(root), before);

    declaration["targets"][1]["assignment"] = unrelated.clone();
    write_preview_fixture(root, &declaration);
    let report = preview_json(run("json"));
    assert_eq!(
        report["children"][0]["affected_targets"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(
        !report["children"][0]["affected_targets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["target_id"] == "leaf-target")
    );
    assert_eq!(
        preview_json(report_target("leaf-target", "json"))["history"],
        history
    );
    declaration["targets"][1]["assignment"] = leaf.clone();
    declaration["targets"].as_array_mut().unwrap().reverse();
    let profiles = declaration["profiles"].as_array_mut().unwrap();
    profiles.reverse();
    for revision in profiles {
        revision["entries"].as_array_mut().unwrap().reverse();
    }
    write_preview_fixture(root, &declaration);
    assert_eq!(run("json").stdout, preview_bytes);
    assert_eq!(
        preview_json(report_target("leaf-target", "json"))["history"],
        history
    );

    let keys = (0..99)
        .map(|n| set(&format!("key-{n}"), "value"))
        .collect::<Vec<_>>();
    let bounded_child = preview_ref("child-0", "r1");
    let bounded_leaf = preview_ref("leaf", "r1");
    let mut profiles = vec![
        preview_revision("development", "r1", Value::Null, json!(keys)),
        preview_revision("development", "r2", Value::Null, json!([])),
        preview_revision("leaf", "r1", bounded_child.clone(), json!([])),
    ];
    profiles.extend(
        (0..101).map(|n| preview_revision(&format!("child-{n}"), "r1", base.clone(), json!([]))),
    );
    let mut boundary =
        json!({"profiles":profiles,"targets":[target("vm","vm",&bounded_child,json!([]))]});
    let check = |fixture: &Value| {
        write_preview_fixture(root, fixture);
        let report = preview_json(run("json"));
        let children = report["children"].as_array().unwrap();
        assert_eq!(children.len(), 101);
        assert!(
            children
                .iter()
                .all(|child| child["entries"].as_array().unwrap().len() == 99)
        );
        assert_eq!(
            children[0]["affected_targets"][0]["path"],
            json!([bounded_child])
        );
    };
    check(&boundary);
    boundary["targets"][0]["assignment"] = bounded_leaf;
    write_preview_fixture(root, &boundary);
    for format in ["json", "text"] {
        assert_profiles_error(run(format), "profiles.preview-too-large");
    }
    boundary["targets"][0]["assignment"] = bounded_child.clone();
    check(&boundary);
}

#[test]
fn test_profiles_require_named_objects() {
    use serde_json::{Value, json};

    let temp = tempdir().unwrap();
    let root = temp.path();
    let declaration = json!({
        "profiles": [
            preview_revision("team", "r1", Value::Null, json!([{"key":"compiler","op":"set","value":"clang"}])),
            preview_revision("team", "r2", preview_ref("team","r1"), json!([])),
        ],
        "targets": [
            {"target_id":"vm","label":"dev","kind":"vm","assignment":preview_ref("team","r2"),
             "history":[{"record_id":"entry","revision":preview_ref("team","r1")}]}
        ],
    });
    let run = || {
        profiles_target(root, &root.join("intent.json"), "vm", "json")
            .output()
            .unwrap()
    };
    write_preview_fixture(root, &declaration);
    let valid = preview_json(run());
    assert_eq!(valid["intent"]["entries"][0]["value"], "clang");
    assert_eq!(valid["history"][0]["record_id"], "entry");

    let arrays = [
        (
            "declaration",
            "",
            json!([declaration["profiles"], declaration["targets"]]),
        ),
        (
            "profile",
            "/profiles/0",
            json!(["team", "r1", null, declaration["profiles"][0]["entries"]]),
        ),
        (
            "entry",
            "/profiles/0/entries/0",
            json!(["compiler", "set", "clang"]),
        ),
        ("reference", "/profiles/1/parent", json!(["team", "r1"])),
        (
            "target",
            "/targets/0",
            json!([
                "vm",
                "dev",
                "vm",
                declaration["targets"][0]["assignment"],
                declaration["targets"][0]["history"]
            ]),
        ),
        (
            "history",
            "/targets/0/history/0",
            json!(["entry", preview_ref("team", "r1")]),
        ),
    ];
    let mut accepted_arrays = Vec::new();
    for (boundary, pointer, positional) in arrays {
        let mut invalid = declaration.clone();
        *invalid.pointer_mut(pointer).unwrap() = positional;
        write_preview_fixture(root, &invalid);
        let output = run();
        if output.status.success() {
            assert_eq!(preview_json(output), valid, "{boundary}");
            accepted_arrays.push(boundary);
        } else {
            assert_profiles_error(output, "profiles.invalid-input");
        }
        write_preview_fixture(root, &declaration);
        assert_eq!(preview_json(run()), valid, "repaired {boundary}");
    }
    assert!(
        accepted_arrays.is_empty(),
        "positional arrays accepted as named records: {accepted_arrays:?}"
    );

    let baseline = serde_json::to_string(&declaration).unwrap();
    for (needle, replacement) in [
        (
            r#""record_id":"entry""#,
            r#""record_id":"entry","record_id":"duplicate""#,
        ),
        (
            r#""record_id":"entry""#,
            r#""record_id":"entry","unexpected":"private-marker""#,
        ),
        (r#""label":"dev""#, r#""label":null"#),
    ] {
        let invalid = baseline.replacen(needle, replacement, 1);
        assert_ne!(invalid, baseline);
        fs::write(root.join("intent.json"), invalid).unwrap();
        assert_profiles_error(run(), "profiles.invalid-input");
        fs::write(root.join("intent.json"), &baseline).unwrap();
        assert_eq!(preview_json(run()), valid);
    }
}

#[test]
fn test_profiles_dash_prefixed_arguments() {
    use serde_json::{Value, json};

    let temp = tempdir().unwrap();
    let root = temp.path();
    let dash_ref = preview_ref("-team", "-r1");
    write_preview_fixture(
        root,
        &json!({
            "profiles":[
                preview_revision("-team","-r1",Value::Null,json!([])),
                preview_revision("-team","-r2",Value::Null,json!([]))
            ],
            "targets":[{"target_id":"-vm","kind":"vm","assignment":dash_ref}],
        }),
    );
    let run = |args: &[&str]| taxonomy_command(root).args(args).output().unwrap();
    let resolved = preview_json(run(&[
        "profiles",
        "resolve",
        "--input",
        "intent.json",
        "--profile=-team",
        "--revision=-r1",
        "--format",
        "json",
    ]));
    assert_eq!(resolved["revision"], dash_ref);
    let target = preview_json(run(&[
        "profiles",
        "target",
        "--input",
        "intent.json",
        "--target=-vm",
        "--format",
        "json",
    ]));
    assert_eq!(target["target"]["target_id"], "-vm");
    let preview = preview_json(run(&[
        "profiles",
        "preview",
        "--input",
        "intent.json",
        "--profile=-team",
        "--base-revision=-r1",
        "--proposed-revision=-r2",
        "--format",
        "json",
    ]));
    assert_eq!(preview["pinned_parent"], dash_ref);
    assert_eq!(preview["proposed_parent"], preview_ref("-team", "-r2"));

    for (command, examples) in [
        ("resolve", &["--profile=-team", "--revision=-r1"][..]),
        ("target", &["--target=-vm"][..]),
        (
            "preview",
            &[
                "--profile=-team",
                "--base-revision=-r1",
                "--proposed-revision=-r2",
            ][..],
        ),
    ] {
        let help = run(&["profiles", command, "--help"]);
        assert!(help.status.success(), "{}", outputs(&help));
        let help = String::from_utf8(help.stdout).unwrap();
        for example in examples {
            assert!(help.contains(example), "{command} help lacks {example}");
        }
    }
}

#[test]
fn test_profiles_target_history() {
    use serde_json::{Value, json};

    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("targets.json");
    let r1 = json!({"profile_id": "team", "revision_id": "r1"});
    let r2 = json!({"profile_id": "team", "revision_id": "r2"});
    let missing = json!({"profile_id": "team", "revision_id": "missing"});
    let history_a = json!([
        {"record_id": "last-id", "revision": r1},
        {"record_id": "first-id", "revision": r1}
    ]);
    let history_b = json!([{"record_id": "last-id", "revision": r2}]);
    let declaration = json!({
        "profiles": [
            {"profile_id": "team", "revision_id": "r1", "entries": []},
            {"profile_id": "team", "revision_id": "r2", "entries": []}
        ],
        "targets": [
            {"target_id": "laptop", "kind": "workstation", "label": "shared", "assignment": r2, "history": history_a},
            {"target_id": "vm", "kind": "vm", "label": "shared", "assignment": r2, "history": history_b},
            {"target_id": "sandbox", "kind": "container", "assignment": r1}
        ]
    });
    let run = |declaration: &Value, id, format| {
        fs::write(&input, serde_json::to_vec(declaration).unwrap()).unwrap();
        profiles_target(root.path(), &input, id, format)
            .output()
            .unwrap()
    };
    let report = |declaration: &Value, id| {
        let output = run(declaration, id, "json");
        assert!(output.status.success(), "{}", outputs(&output));
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let laptop = report(&declaration, "laptop");
    let vm = report(&declaration, "vm");
    assert_eq!(
        laptop["target"],
        json!({"target_id": "laptop", "kind": "workstation", "label": "shared"})
    );
    assert_eq!(
        vm["target"],
        json!({"target_id": "vm", "kind": "vm", "label": "shared"})
    );
    assert_eq!(laptop["assignment"], r2);
    assert_eq!(vm["assignment"], r2);
    assert_eq!(laptop["history"], history_a);
    assert_eq!(vm["history"], history_b);
    let sandbox = report(&declaration, "sandbox");
    assert_eq!(
        sandbox["target"],
        json!({"target_id":"sandbox","kind":"container"})
    );
    assert_eq!(sandbox["history"], json!([]));

    let mut changed = declaration.clone();
    changed["targets"][0]["assignment"] = r1.clone();
    let reassigned = report(&changed, "laptop");
    assert_eq!(reassigned["assignment"], r1);
    assert_eq!(reassigned["history"], history_a);
    assert_eq!(report(&changed, "vm"), vm);

    let text = run(&declaration, "laptop", "text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("laptop") && text.contains("workstation") && text.contains("shared"));
    assert!(text.contains("team/r2") && text.contains("team/r1"));
    assert!(text.find("last-id").unwrap() < text.find("first-id").unwrap());

    assert_profiles_error(
        run(&declaration, "private-marker", "json"),
        "profiles.unknown-target",
    );
    assert_eq!(report(&declaration, "laptop"), laptop);
    for (path, invalid, diagnostic) in [
        (
            "/targets/0/assignment",
            missing.clone(),
            "profiles.unknown-revision",
        ),
        (
            "/targets/0/history/0/revision",
            missing,
            "profiles.unknown-revision",
        ),
        (
            "/targets/1/target_id",
            json!("laptop"),
            "profiles.duplicate-target",
        ),
        (
            "/targets/0/history/1/record_id",
            json!("last-id"),
            "profiles.duplicate-history-record",
        ),
        (
            "/targets/0/kind",
            json!("private-marker"),
            "profiles.invalid-input",
        ),
        (
            "/targets/0/label",
            json!("private-marker bad"),
            "profiles.invalid-input",
        ),
        (
            "/targets/0/label",
            json!(format!("private-marker{}", "x".repeat(51))),
            "profiles.invalid-input",
        ),
        (
            "/targets/0/history/0/record_id",
            json!("private-marker/bad"),
            "profiles.invalid-input",
        ),
        (
            "/targets/0/history/0/record_id",
            json!(format!("private-marker{}", "x".repeat(51))),
            "profiles.invalid-input",
        ),
    ] {
        let mut broken = declaration.clone();
        let original = std::mem::replace(broken.pointer_mut(path).unwrap(), invalid);
        assert_profiles_error(run(&broken, "laptop", "json"), diagnostic);
        if path == "/targets/0/history/0/revision" {
            assert_profiles_error(
                profiles_resolve(root.path(), &input, "team", "r1")
                    .args(["--format", "json"])
                    .output()
                    .unwrap(),
                diagnostic,
            );
        }
        *broken.pointer_mut(path).unwrap() = original;
        assert_eq!(report(&broken, "laptop"), laptop);
    }
}

#[test]
fn test_profiles_target_intent_origins() {
    use serde_json::{Value, json};

    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("intent.json");
    let development = json!({"profile_id": "development", "revision_id": "r2"});
    let vm = json!({"profile_id": "vm-dev", "revision_id": "r1"});
    let mut declaration = json!({
        "profiles": [
            {
                "profile_id": "development", "revision_id": "r2",
                "entries": [{"key": "compiler", "op": "set", "value": "clang-18"}]
            },
            {
                "profile_id": "vm-dev", "revision_id": "r1", "parent": development,
                "entries": [{"key": "compiler", "op": "set", "value": "clang-17"}]
            }
        ],
        "targets": [
            {"target_id": "laptop", "kind": "workstation", "assignment": development},
            {"target_id": "vm", "kind": "vm", "label": "dev-vm", "assignment": vm,
                "history": [{"record_id": "initial", "revision": development}]}
        ]
    });
    let run = |declaration: &Value, id, format| {
        fs::write(&input, serde_json::to_vec(declaration).unwrap()).unwrap();
        let output = profiles_target(root.path(), &input, id, format)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", outputs(&output));
        String::from_utf8(output.stdout).unwrap()
    };
    let report = |declaration: &Value, id| {
        serde_json::from_str::<Value>(&run(declaration, id, "json")).unwrap()
    };
    let laptop = report(&declaration, "laptop");
    let pinned = report(&declaration, "vm");
    let entry = |value, origin| json!({"key": "compiler", "state": "set", "value": value, "origin": origin});
    assert_eq!(
        laptop["intent"],
        json!({"revision": development, "entries": [entry("clang-18", development.clone())]}),
        "laptop target report must contain effective intent"
    );
    assert_eq!(
        pinned["intent"],
        json!({"revision": vm, "entries": [entry("clang-17", vm.clone())]})
    );
    let observation = "clang-17";
    assert_ne!(laptop["intent"]["entries"][0]["value"], observation);
    assert_eq!(pinned["intent"]["entries"][0]["value"], observation);
    assert!(
        run(&declaration, "laptop", "text").contains("compiler = clang-18 (origin development/r2)")
    );
    assert!(run(&declaration, "vm", "text").contains("compiler = clang-17 (origin vm-dev/r1)"));

    assert_eq!(
        pinned["target"],
        json!({"target_id": "vm", "kind": "vm", "label": "dev-vm"})
    );
    assert_eq!(pinned["assignment"], vm);
    assert_eq!(
        pinned["history"],
        json!([{"record_id": "initial", "revision": development}])
    );
    declaration["profiles"][1]["entries"] = json!([]);
    let inherited = report(&declaration, "vm");
    assert_eq!(
        inherited["intent"],
        json!({"revision": vm, "entries": [entry("clang-18", development.clone())]})
    );
    for field in ["target", "assignment", "history"] {
        assert_eq!(inherited[field], pinned[field]);
    }
    assert_eq!(report(&declaration, "laptop"), laptop);
}

#[test]
fn test_profiles_resolve_standalone() {
    use serde_json::{Value, json};

    let root = tempdir().unwrap();
    let input = root.path().join("intent.json");
    let declaration = json!({"profiles": [{"profile_id": "team-base", "revision_id": "r1", "parent": null,
        "entries": [{"key": "compiler", "op": "set", "value": "clang-17"}]}]});
    fs::write(&input, declaration.to_string()).unwrap();
    let run = || {
        profiles_resolve(root.path(), &input, "team-base", "r1")
            .args(["--format", "json"])
            .output()
            .unwrap()
    };
    let output = run();
    assert_eq!(
        output.status.code(),
        Some(0),
        "standalone profile must resolve: {}",
        outputs(&output)
    );
    let revision = json!({"profile_id": "team-base", "revision_id": "r1"});
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        json!({
            "revision": revision,
            "entries": [{"key": "compiler", "state": "set", "value": "clang-17", "origin": revision}]
        })
    );
    assert_eq!(output.stdout, run().stdout);
    let text = profiles_resolve(root.path(), &input, "team-base", "r1")
        .output()
        .unwrap();
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.lines().any(|line| {
        ["compiler", "clang-17", "team-base/r1"]
            .iter()
            .all(|token| line.contains(token))
    }));

    let valid = declaration.to_string();
    for broken in [
        format!("{valid}private-marker"),
        valid.replace("\"key\":", "\"private-marker\":123,\"key\":"),
        valid.replace("\"set\"", "\"private-marker\""),
        valid.replace(",\"value\":\"clang-17\"", ""),
        valid.replace("\"clang-17\"", "null"),
        valid.replace("\"clang-17\"", "{\"private-marker\":true}"),
        valid.replace("\"set\"", "\"omit\""),
        valid.replace("\"set\",\"value\":\"clang-17\"", "\"omit\",\"value\":null"),
        valid.replace("\"clang-17\"", "\"private-marker invalid\""),
        valid.replace("\"clang-17\"", "\"private-marker/invalid\""),
        valid.replace("\"clang-17\"", "\"\""),
    ] {
        fs::write(&input, broken).unwrap();
        assert_profiles_error(run(), "profiles.invalid-input");
        fs::write(&input, &valid).unwrap();
        assert_eq!(run().stdout, output.stdout);
    }
    fs::write(
        &input,
        valid.replace("\"set\",\"value\":\"clang-17\"", "\"omit\""),
    )
    .unwrap();
    assert!(run().status.success());
    fs::write(&input, &valid).unwrap();

    let token64 = "a".repeat(64);
    let token65 = "a".repeat(65);
    for token in ["team-base", "r1", "compiler", "clang-17"] {
        let run_boundary = |width: &str| {
            fs::write(
                &input,
                valid.replace(&format!("\"{token}\""), &format!("\"{width}\"")),
            )
            .unwrap();
            profiles_resolve(
                root.path(),
                &input,
                if token == "team-base" {
                    width
                } else {
                    "team-base"
                },
                if token == "r1" { width } else { "r1" },
            )
            .args(["--format", "json"])
            .output()
            .unwrap()
        };
        assert!(run_boundary(&token64).status.success());
        assert_profiles_error(run_boundary(&token65), "profiles.invalid-input");
        assert!(run_boundary(&token64).status.success());
    }

    let mut padded = valid;
    padded.extend(std::iter::repeat_n(' ', 1024 * 1024 - padded.len()));
    fs::write(&input, &padded).unwrap();
    assert_eq!(run().stdout, output.stdout);
    padded.push(' ');
    fs::write(&input, &padded).unwrap();
    assert_profiles_error(run(), "profiles.input-too-large");
    padded.pop();
    fs::write(&input, &padded).unwrap();
    assert_eq!(run().stdout, output.stdout);

    #[cfg(unix)]
    {
        let fifo = root.path().join("fifo");
        assert!(
            Command::new("mkfifo")
                .arg(&fifo)
                .status()
                .unwrap()
                .success()
        );
        for path in [root.path(), fifo.as_path()] {
            assert_profiles_error(
                bounded_fixture_output(profiles_resolve(root.path(), path, "team-base", "r1")),
                "profiles.invalid-input",
            );
            let mut valid_input = profiles_resolve(root.path(), &input, "team-base", "r1");
            valid_input.args(["--format", "json"]);
            assert_eq!(bounded_fixture_output(valid_input).stdout, output.stdout);
        }
    }
    #[cfg(not(unix))]
    {
        assert_profiles_error(
            profiles_resolve(root.path(), root.path(), "team-base", "r1")
                .output()
                .unwrap(),
            "profiles.invalid-input",
        );
        assert_eq!(run().stdout, output.stdout);
    }
}

#[test]
fn test_profiles_resolve_linked() {
    use serde_json::{Value, json};

    let root = tempdir().unwrap();
    let input = root.path().join("intent.json");
    let reference = |profile_id: &str, revision_id: &str| json!({"profile_id": profile_id, "revision_id": revision_id});
    let grand = reference("grandparent", "r1");
    let older = reference("team-base", "r1");
    let child = reference("vm-dev", "r1");
    let declaration = json!({"profiles": [
        {"profile_id": "grandparent", "revision_id": "r1", "entries": [
            {"key": "compiler", "op": "set", "value": "clang-17"},
            {"key": "shared", "op": "set", "value": "same"},
            {"key": "inherited-omit", "op": "omit"},
            {"key": "restored", "op": "omit"}
        ]},
        {"profile_id": "team-base", "revision_id": "r1", "parent": grand, "entries": []},
        {"profile_id": "team-base", "revision_id": "r2", "entries": [
            {"key": "compiler", "op": "set", "value": "clang-18"}
        ]},
        {"profile_id": "vm-dev", "revision_id": "r1", "parent": older, "entries": [
            {"key": "shared", "op": "set", "value": "same"},
            {"key": "local-omit", "op": "omit"},
            {"key": "restored", "op": "set", "value": "restored"}
        ]},
        {"profile_id": "team-base", "revision_id": "r3", "parent": older, "entries": []}
    ]});
    let run = |fixture: &Value, profile: &str, revision: &str| {
        fs::write(&input, fixture.to_string()).unwrap();
        profiles_resolve(root.path(), &input, profile, revision)
            .args(["--format", "json"])
            .output()
            .unwrap()
    };
    let output = run(&declaration, "vm-dev", "r1");
    assert!(output.status.success(), "{}", outputs(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let compiler = json!({"key": "compiler", "state": "set", "value": "clang-17", "origin": grand});
    assert_eq!(
        report["entries"][0], compiler,
        "linked child inherits the compiler from the exact grandparent"
    );
    assert_eq!(
        report,
        json!({
            "revision": child,
            "entries": [
                compiler,
                {"key": "inherited-omit", "state": "omitted", "origin": grand},
                {"key": "local-omit", "state": "omitted", "origin": child},
                {"key": "restored", "state": "set", "value": "restored", "origin": child},
                {"key": "shared", "state": "set", "value": "same", "origin": child}
            ]
        })
    );
    let sibling = run(&declaration, "team-base", "r3");
    assert!(sibling.status.success(), "{}", outputs(&sibling));
    let sibling: Value = serde_json::from_slice(&sibling.stdout).unwrap();
    assert_eq!(sibling["entries"][0], compiler);
    assert_profiles_error(
        run(&declaration, "vm-dev", "private-marker"),
        "profiles.unknown-revision",
    );
    assert_eq!(run(&declaration, "vm-dev", "r1").stdout, output.stdout);

    let mut self_loop = declaration.clone();
    self_loop["profiles"][3]["parent"] = child.clone();
    let mut two_node_loop = declaration.clone();
    two_node_loop["profiles"][1]["parent"] = child;
    let mut missing = declaration.clone();
    missing["profiles"][2]["parent"] = reference("private-marker", "r1");
    let mut duplicate_revision = declaration.clone();
    duplicate_revision["profiles"]
        .as_array_mut()
        .unwrap()
        .push(declaration["profiles"][0].clone());
    let mut duplicate_key = declaration.clone();
    duplicate_key["profiles"][3]["entries"]
        .as_array_mut()
        .unwrap()
        .push(json!({"key": "shared", "op": "omit"}));
    for (broken, code) in [
        (self_loop, "profiles.cycle"),
        (two_node_loop, "profiles.cycle"),
        (missing, "profiles.unknown-revision"),
        (duplicate_revision, "profiles.duplicate-revision"),
        (duplicate_key, "profiles.duplicate-key"),
    ] {
        assert_profiles_error(run(&broken, "vm-dev", "r1"), code);
        assert_eq!(run(&declaration, "vm-dev", "r1").stdout, output.stdout);
    }
}

fn system_viewer<'a>(report: &'a serde_json::Value, batch: &str) -> &'a serde_json::Value {
    report["rows"]
        .as_array()
        .expect("report rows")
        .iter()
        .find(|row| {
            row["batch"] == batch
                && row["scope"]["value"] == "system"
                && row["name"] == "org.example.Viewer"
        })
        .unwrap_or_else(|| panic!("missing system viewer in {batch}"))
}

#[cfg(target_os = "linux")]
fn save_directories(root: &Path) -> serde_json::Value {
    let json = scan_stdout(
        root,
        &["--include", "directories", "--save", "--format", "json"],
    );
    serde_json::from_str(&json).unwrap()
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_save_publishes_screened_capture() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = scan_root();
    let root = fixture.path();
    let before = snapshot_tree(root);
    let plain: serde_json::Value = serde_json::from_str(&scan_stdout(
        root,
        &["--include", "directories", "--format", "json"],
    ))
    .unwrap();
    assert!(plain.get("saved").is_none());
    assert_eq!(snapshot_tree(root), before);
    let response = save_directories(root);
    let saved = &response["saved"];
    let id = saved["id"].as_str().unwrap();
    assert_eq!(id.len(), 24);
    assert!(id.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    assert_eq!(saved["reference"], format!("id:{id}"));
    assert_eq!(response["report"]["items"], plain["items"]);
    assert_eq!(response["report"]["coverage"], plain["coverage"]);
    let dir = root.join("state/eidetic/history");
    let catalog = dir.join("catalog.json");
    let body = dir.join("bodies").join(format!("{id}.json"));
    for path in [
        &dir,
        &dir.join("bodies"),
        &catalog,
        &body,
        &dir.join("writer.lock"),
    ] {
        let metadata = fs::symlink_metadata(path).unwrap();
        assert_eq!(
            metadata.permissions().mode() & 0o777,
            if metadata.is_dir() { 0o700 } else { 0o600 }
        );
    }
    for path in [&catalog, &body] {
        let data = fs::read_to_string(path).unwrap();
        assert!(!data.contains("private-marker-home"));
        assert!(!data.contains(root.to_str().unwrap()));
        assert!(!data.contains("--exclude"));
    }
    let catalog: serde_json::Value = serde_json::from_slice(&fs::read(catalog).unwrap()).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&fs::read(body).unwrap()).unwrap();
    assert_eq!(catalog["captures"][0], body["capture"]);
    assert_eq!(body["capture"]["id"], id);
    assert_eq!(body["capture"]["sequence"], 1);
    assert_eq!(body["capture"]["target"]["kind"], "local-unassigned");
    assert_eq!(body["capture"]["digest"], plain["digest"]);
    assert_eq!(body["items"].as_array().unwrap().len(), 9);
    assert_eq!(
        body["coverage"].as_array().unwrap().len(),
        plain["coverage"].as_array().unwrap().len()
    );
    assert_eq!(body["coverage"][0]["withheld_values"], 0);
}

#[cfg(target_os = "linux")]
fn history_list(root: &Path, format: &str) -> Output {
    let mut command = taxonomy_command(root);
    command.args(["history", "list", "--format", format]);
    bounded_fixture_output(command)
}

#[cfg(target_os = "linux")]
fn history_compare(root: &Path, before: &str, after: &str, format: &str) -> Output {
    let mut command = taxonomy_command(root);
    command
        .env("PATH", root.join("stub_bin"))
        .args(["history", "compare", before, after, "--format", format]);
    bounded_fixture_output(command)
}

#[cfg(target_os = "linux")]
fn saved_diff(root: &Path, before: &str, after: &str, format: &str) -> Output {
    let mut command = diff_command(root);
    command.args(["diff", before, after, "--format", format]);
    bounded_fixture_output(command)
}

#[cfg(not(target_os = "linux"))]
#[test]
fn test_diff_cli_saved_unsupported() {
    let fixture = diff_fixture();
    let mut command = diff_command(fixture.path());
    command.args([
        "diff",
        "baseline:known",
        "baseline:known",
        "--format",
        "json",
    ]);
    let output = bounded_fixture_output(command);
    assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"history.unsupported\n");
    assert!(!fixture.path().join("state").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_saved_identity() {
    let fixture = scan_root();
    let root = fixture.path();
    let mut help = diff_command(root);
    help.args(["diff", "--help"]);
    let help = bounded_fixture_output(help);
    assert!(help.status.success(), "{}", outputs(&help));
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("baseline:NAME"),
        "diff help must advertise saved baseline selectors"
    );

    let first = save_directories(root);
    let second = save_directories(root);
    let before = first["saved"]["reference"].as_str().unwrap();
    let after = second["saved"]["reference"].as_str().unwrap();
    assert_ne!(before, after);
    assert!(history_baseline(root, "known", before).status.success());
    fs::remove_dir_all(root.join("stub_bin")).unwrap();
    let store = root.join("state/eidetic/history");
    let inventory = diff_inventory(&store);
    let run = |a, b, format| {
        let output = saved_diff(root, a, b, format);
        assert!(output.status.success(), "{}", outputs(&output));
        assert!(output.stderr.is_empty(), "{}", outputs(&output));
        assert_eq!(diff_inventory(&store), inventory);
        output.stdout
    };
    for format in ["json", "text"] {
        assert_eq!(
            run("baseline:known", after, format),
            run(before, after, format)
        );
        assert_eq!(
            run("baseline:known", before, format),
            run(before, before, format)
        );
    }
    let report: serde_json::Value = serde_json::from_slice(&run(before, after, "json")).unwrap();
    assert_eq!(report["before"]["id"], first["saved"]["id"]);
    assert_eq!(report["after"]["id"], second["saved"]["id"]);
    assert_eq!(report["counts"]["changed"], 0);
    assert!(
        report["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["verdict"] == "equal")
    );
    let legacy = preview_json(history_compare(root, before, after, "json"));
    assert_eq!(legacy["changes"], serde_json::json!([]));

    let refused = |a, b, diagnostic| {
        let output = saved_diff(root, a, b, "json");
        assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, format!("{diagnostic}\n").as_bytes());
    };
    refused("id:../private-marker", after, "history.invalid-selector");
    refused("--private-marker", after, "history.invalid-selector");
    refused(before, "private-marker", "history.invalid-selector");
    refused(before, "baseline:unknown", "history.unknown-baseline");
    let id = first["saved"]["id"].as_str().unwrap();
    let body = root.join(format!("state/eidetic/history/bodies/{id}.json"));
    let mut retained: serde_json::Value =
        serde_json::from_slice(&fs::read(&body).unwrap()).unwrap();
    retained["version"] = serde_json::json!(65535);
    fs::write(&body, serde_json::to_vec(&retained).unwrap()).unwrap();
    refused(before, before, "history.incompatible");
    fs::write(&body, b"invalid JSON").unwrap();
    refused(before, after, "history.invalid");
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_historical_intent() {
    use serde_json::{Value, json};

    let fixture = scan_root();
    let root = fixture.path();
    let mut help = diff_command(root);
    help.args(["diff", "--help"]);
    let help = bounded_fixture_output(help);
    assert!(help.status.success(), "{}", outputs(&help));
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("desired"),
        "diff help must advertise comparing a saved capture against desired intent"
    );

    let mut declaration = history_pin_declaration("base", "r1");
    declaration["profiles"][0]["entries"] = json!([
        {"key": "compiler", "op": "set", "value": "1.80.0"},
    ]);
    write_preview_fixture(root, &declaration);
    let capture = |target: &str| {
        let result: Value = serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "directories",
                "--save",
                "--format",
                "json",
                "--profile-input",
                root.join("intent.json").to_str().unwrap(),
                "--target",
                target,
            ],
        ))
        .unwrap();
        result["saved"]["reference"].as_str().unwrap().to_owned()
    };
    let first = capture("workstation");
    let run = |before: &str, after: &str, input: Option<&str>, format: &str| {
        let mut command = diff_command(root);
        command.args(["diff", before, after, "--format", format]);
        if let Some(input) = input {
            command.args(["--input", input]);
        }
        bounded_fixture_output(command)
    };
    let report = |after, input| preview_json(run(&first, after, input, "json"));
    let original = report("desired", Some("intent.json"));
    assert_eq!(
        original["intent"]["before"]["source"],
        "supplied-declaration"
    );
    assert_eq!(
        original["intent"]["before"]["revision"]["revision_id"],
        "r1"
    );
    assert_eq!(
        original["intent"]["before"]["entries"]["compiler"]["value"],
        "1.80.0"
    );
    assert!(!original["rows"].as_array().unwrap().is_empty());

    let store = root.join("state/eidetic/history");
    let capture_file = store
        .join("bodies")
        .join(format!("{}.json", first.strip_prefix("id:").unwrap()));
    let first_bytes = fs::read(&capture_file).unwrap();
    let original_input = fs::read(root.join("intent.json")).unwrap();
    let before_save = diff_inventory(&store);
    let reviewed = preview_json(bounded_fixture_output({
        let mut command = profiles_edit_command(root, "omit", "base", "r1");
        command.args(["--format", "json"]);
        command
    }));
    let published = preview_json(bounded_fixture_output({
        let mut command = profiles_edit_command(root, "omit", "base", "r1");
        command.args([
            "--format",
            "json",
            "--save",
            "history-successor.json",
            "--confirm",
            reviewed["review_token"].as_str().unwrap(),
        ]);
        command
    }));
    assert_eq!(published["status"], "published");
    assert_eq!(fs::read(root.join("intent.json")).unwrap(), original_input);
    assert_eq!(diff_inventory(&store), before_save);
    assert_eq!(report("desired", Some("history-successor.json")), original);

    declaration["targets"][0]["assignment"]["revision_id"] = json!("r2");
    write_preview_fixture(root, &declaration);
    let second = capture("workstation");
    let plain = save_directories(root);
    let plain = plain["saved"]["reference"].as_str().unwrap();
    let inventory = diff_inventory(&store);
    assert_eq!(report("desired", Some("intent.json")), original);
    assert_eq!(report("desired", Some("history-successor.json")), original);
    assert_eq!(fs::read(capture_file).unwrap(), first_bytes);
    let pair = report(&second, Some("intent.json"));
    assert_eq!(pair["intent"]["before"]["revision"]["revision_id"], "r1");
    assert_eq!(pair["intent"]["after"]["revision"]["revision_id"], "r2");
    let missing = report("desired", None);
    assert_eq!(missing["intent"]["before"]["source"], "unknown");
    assert_eq!(missing["rows"], original["rows"]);
    let alt = report("revision:base/r2", Some("intent.json"));
    assert_eq!(alt["intent"]["before"]["source"], "supplied-declaration");
    assert_eq!(alt["intent"]["hypothetical"]["source"], "hypothetical");
    assert_eq!(
        alt["intent"]["hypothetical"]["revision"]["revision_id"],
        "r2"
    );
    let unassigned = preview_json(run(plain, "revision:base/r2", Some("intent.json"), "json"));
    assert_eq!(unassigned["intent"]["before"]["source"], "unknown");
    assert_eq!(
        unassigned["intent"]["hypothetical"],
        alt["intent"]["hypothetical"]
    );
    let text = run(&first, "desired", Some("intent.json"), "text");
    assert!(text.status.success(), "{}", outputs(&text));
    assert!(String::from_utf8_lossy(&text.stdout).contains("base/r1 (supplied-declaration)"));

    declaration["profiles"].as_array_mut().unwrap().remove(0);
    write_preview_fixture(root, &declaration);
    let absent = report("desired", Some("intent.json"));
    assert_eq!(absent["intent"]["before"]["source"], "unknown");
    assert_eq!(absent["rows"], original["rows"]);
    let unknown = run(&first, "revision:base/r1", Some("intent.json"), "json");
    assert_eq!(unknown.status.code(), Some(2));
    assert!(unknown.stdout.is_empty());
    fs::write(root.join("intent.json"), b"malformed declaration").unwrap();
    for input in ["missing.json", "intent.json"] {
        let invalid = run(&first, "desired", Some(input), "json");
        assert_eq!(invalid.status.code(), Some(2));
        assert!(invalid.stdout.is_empty());
    }
    assert_eq!(diff_inventory(&store), inventory);
}

#[cfg(target_os = "linux")]
const DIFF_TOOLCHAIN: &str = "stable-x86_64-unknown-linux-gnu";

#[cfg(target_os = "linux")]
fn save_diff_runtime(root: &Path, target: &str) -> serde_json::Value {
    serde_json::from_str(&scan_stdout(
        root,
        &[
            "--include",
            "rustup",
            "--save",
            "--format",
            "json",
            "--profile-input",
            root.join("intent.json").to_str().unwrap(),
            "--target",
            target,
        ],
    ))
    .unwrap()
}

#[cfg(target_os = "linux")]
fn diff_runtime_identity(name: &str) -> serde_json::Value {
    serde_json::json!({
        "target": "this-machine", "collector": "rustup", "scope": "user",
        "class": "language-runtimes", "name": name, "slot": null, "field": "versions",
    })
}

#[cfg(target_os = "linux")]
fn observed_diff_with_mapping(root: &Path, before: &str, after: &str, format: &str) -> Output {
    let mut command = diff_command(root);
    command.args([
        "diff",
        before,
        after,
        "--input",
        "intent.json",
        "--mapping",
        "mapping.json",
        "--format",
        format,
    ]);
    bounded_fixture_output(command)
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_compiler_pins() {
    use serde_json::{Value, json};

    let fixture = scan_root();
    let root = fixture.path();
    let mut command = diff_command(root);
    command.args(["diff", "--help"]);
    let help = bounded_fixture_output(command);
    assert!(help.status.success(), "{}", outputs(&help));
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("--mapping <FILE>"),
        "diff help must advertise the optional mapping file"
    );

    let vm = json!({"profile_id": "vm", "revision_id": "r1"});
    let base = json!({"profile_id": "base", "revision_id": "r1"});
    let laptop = json!({"profile_id": "laptop", "revision_id": "r1"});
    write_preview_fixture(
        root,
        &json!({
            "profiles": [
                {"profile_id":"vm","revision_id":"r1","entries":[
                    {"key":"compiler","op":"set","value":"1.90.0"}
                ]},
                {"profile_id":"base","revision_id":"r1","entries":[
                    {"key":"compiler","op":"set","value":"1.91.0"}
                ]},
                {"profile_id":"laptop","revision_id":"r1","parent":base,"entries":[]},
            ],
            "targets": [
                {"target_id":"vm","kind":"vm","assignment":vm},
                {"target_id":"laptop","kind":"workstation","assignment":laptop},
            ]
        }),
    );
    let directory = format!("rustup/toolchains/{DIFF_TOOLCHAIN}");
    scan_fake(
        root,
        &format!("{directory}/bin"),
        "rustc",
        &scan_print("rustc 1.90.0 (0000000 2026-01-01)"),
    );
    let left = save_diff_runtime(root, "vm");
    let right = save_diff_runtime(root, "laptop");
    let left_ref = left["saved"]["reference"].as_str().unwrap();
    let right_ref = right["saved"]["reference"].as_str().unwrap();
    let edge = |capture: &Value, target_id: &str, pin: &Value| {
        json!({
            "capture_id": capture["saved"]["id"],
            "target": {"kind":"declared","target_id":target_id,
                "profile_id":pin["profile_id"],"revision_id":pin["revision_id"]},
            "revision":pin, "key":"compiler", "observed":diff_runtime_identity(DIFF_TOOLCHAIN),
        })
    };
    let vm_edge = edge(&left, "vm", &vm);
    let laptop_edge = edge(&right, "laptop", &laptop);
    let mapping = root.join("mapping.json");
    let store = root.join("state/eidetic/history");
    let inventory = diff_inventory(&store);
    let write = |fields: Value| {
        fs::write(
            &mapping,
            json!({"schema_revision":1, "fields":fields}).to_string(),
        )
        .unwrap();
    };
    let compare =
        |before, after| preview_json(observed_diff_with_mapping(root, before, after, "json"));
    let explanation = |report: &Value, side| {
        report["intent"]["observations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["side"] == side && row["observed"]["field"] == "versions")
            .unwrap()
            .clone()
    };
    write(json!([vm_edge, laptop_edge]));
    let report = compare(left_ref, right_ref);
    let matched = explanation(&report, "before");
    assert_eq!(matched["verdict"], "intentional");
    assert_eq!(matched["origin"], vm);
    assert_eq!(matched["source"], "supplied-mapping");
    let drift = explanation(&report, "after");
    assert_eq!(drift["verdict"], "drift");
    assert_eq!(drift["origin"], base);
    assert_eq!(report["counts"]["changed"], 0);
    let text = observed_diff_with_mapping(root, left_ref, right_ref, "text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    for word in ["intentional", "drift", "vm/r1", "base/r1"] {
        assert!(text.contains(word), "missing {word}");
    }
    // The same live identity on different targets uses different exact settings.
    assert_ne!(matched["setting"], drift["setting"]);
    let run_filter = |setting, reason| {
        let mut command = diff_command(root);
        command.args([
            "diff",
            left_ref,
            right_ref,
            "--input",
            "intent.json",
            "--mapping",
            "mapping.json",
            "--format",
            "json",
            "--setting",
            setting,
            "--reason",
            reason,
        ]);
        preview_json(bounded_fixture_output(command))
    };
    for (exact, reason, row) in [
        (&matched["setting"], "matches-declared-value", &matched),
        (&drift["setting"], "contradicts-declared-value", &drift),
    ] {
        for setting in [exact.as_str().unwrap(), "compiler"] {
            let selected = run_filter(setting, reason);
            assert_eq!(selected["intent"]["observations"], json!([row]));
            assert_eq!(selected["rows"].as_array().unwrap().len(), 1);
            assert_eq!(selected["counts"]["unaligned"], 1);
            assert_eq!(selected["coverage"], report["coverage"]);
            assert_eq!(selected["intent"]["mapping_source"], "supplied-mapping");
        }
    }
    let empty = run_filter(
        matched["setting"].as_str().unwrap(),
        "contradicts-declared-value",
    );
    assert_eq!(empty["rows"], json!([]));
    assert_eq!(empty["intent"]["observations"], json!([]));
    assert_eq!(empty["coverage"], report["coverage"]);
    write(json!([laptop_edge]));
    let removed = compare(left_ref, right_ref);
    assert_eq!(explanation(&removed, "before")["verdict"], "unknown");
    assert_eq!(explanation(&removed, "after"), drift);
    assert_eq!(removed["rows"], report["rows"]);
    assert_eq!(removed["coverage"], report["coverage"]);

    for (pointer, value) in [
        ("/observed/slot", json!("other")),
        ("/observed/collector", json!("mise")),
        ("/observed/field", json!("origin")),
        ("/revision/revision_id", json!("r2")),
        ("/capture_id", right["saved"]["id"].clone()),
    ] {
        let mut wrong = vm_edge.clone();
        *wrong.pointer_mut(pointer).unwrap() = value;
        write(json!([wrong, laptop_edge]));
        let result = compare(left_ref, right_ref);
        assert_eq!(
            explanation(&result, "before")["verdict"],
            "unknown",
            "{pointer}"
        );
        assert_eq!(explanation(&result, "after"), drift, "{pointer}");
    }
    let mut competing = vm_edge.clone();
    competing["observed"]["field"] = json!("origin");
    write(json!([vm_edge, laptop_edge, competing]));
    let result = compare(left_ref, right_ref);
    let conflicted = explanation(&result, "before");
    assert_eq!(conflicted["verdict"], "unknown");
    assert_eq!(conflicted["reason"], "mapping-ambiguous");
    assert_eq!(conflicted["selectable"], false);
    assert_eq!(explanation(&result, "after"), drift);
    assert_eq!(diff_inventory(&store), inventory);
    fs::rename(root.join(&directory), root.join("linked-toolchain")).unwrap();
    std::os::unix::fs::symlink(root.join("linked-toolchain"), root.join(&directory)).unwrap();
    let linked = save_diff_runtime(root, "laptop");
    let linked_ref = linked["saved"]["reference"].as_str().unwrap();
    write(json!([edge(&linked, "laptop", &laptop)]));
    let report = compare(linked_ref, "desired");
    assert_eq!(explanation(&report, "before")["verdict"], "unknown");
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_private_inputs() {
    use serde_json::{Value, json};

    let fixture = scan_host();
    let root = fixture.path();
    let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
    let receipt = json!({"installed_on_request":true,"source":{"tap":marker}}).to_string();
    let second_receipt = "homebrew/Cellar/example-tool@1.2/1.3.0/INSTALL_RECEIPT.json";
    scan_file(root, second_receipt, &receipt);
    assert!(
        fs::read_to_string(root.join(second_receipt))
            .unwrap()
            .contains(&marker)
    );
    let mut declaration = history_pin_declaration("base", "r1");
    declaration["profiles"][0]["entries"] = json!([
        {"key":"compiler","op":"set","value":"1.2.0"},
        {"key":"private-setting","op":"set","value":marker},
    ]);
    write_preview_fixture(root, &declaration);
    let saved: Value = serde_json::from_str(&scan_stdout(
        root,
        &[
            "--include",
            "homebrew",
            "--save",
            "--profile-input",
            root.join("intent.json").to_str().unwrap(),
            "--target",
            "workstation",
            "--format",
            "json",
        ],
    ))
    .unwrap();
    let stored = root.join("state/eidetic/history");
    let inventory = diff_inventory(&stored);
    assert!(
        inventory
            .iter()
            .filter_map(|(_, bytes)| bytes.as_ref())
            .all(|bytes| {
                !bytes
                    .windows(marker.len())
                    .any(|part| part == marker.as_bytes())
            })
    );
    let selector = saved["saved"]["reference"].as_str().unwrap();
    let observed = json!({
        "target":"this-machine","collector":"homebrew","scope":"system","class":"development-tools",
        "name":"example-tool@1.2","slot":null,"field":"versions"
    });
    let mapping = json!({"schema_revision":1,"fields":[{
        "capture_id":saved["saved"]["id"],
        "target":{"kind":"declared","target_id":"workstation","profile_id":"base","revision_id":"r1"},
        "revision":preview_ref("base", "r1"),"key":"compiler","observed":observed
    }]});
    fs::write(root.join("mapping.json"), mapping.to_string()).unwrap();
    let checked = |output: Output| {
        assert!(!String::from_utf8_lossy(&output.stdout).contains(&marker));
        assert!(!String::from_utf8_lossy(&output.stderr).contains(&marker));
        output
    };
    let report = preview_json(checked(observed_diff_with_mapping(
        root, selector, "desired", "json",
    )));
    let rows = report["rows"].as_array().unwrap();
    let versions = rows
        .iter()
        .find(|row| row["key"]["name"] == observed["name"] && row["field"] == "versions")
        .unwrap();
    assert_eq!(
        versions["before"],
        json!({"state":"withheld"}),
        "a multi-version observation must withhold all ambiguous values"
    );
    assert_eq!(versions["reason"], "ambiguous-observation");
    assert!(rows.iter().any(|row| row["key"]["name"] == observed["name"]
        && row["field"] == "presence"
        && row["before"]["value"] == true));
    let explanation = report["intent"]["observations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["observed"] == observed)
        .unwrap();
    assert_eq!(explanation["selectable"], false);
    assert_eq!(explanation["source"], "supplied-mapping");
    let text = checked(observed_diff_with_mapping(
        root, selector, "desired", "text",
    ));
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("ambiguous-observation"));
    assert!(!text.contains("1.3.0"));
    assert_eq!(diff_inventory(&stored), inventory);
    let run = |arguments: &[&str]| {
        let mut command = diff_command(root);
        command.args(["diff"]).args(arguments);
        checked(bounded_fixture_output(command))
    };

    let filtered = preview_json(run(&[
        selector,
        "desired",
        "--input",
        "intent.json",
        "--mapping",
        "mapping.json",
        "--setting",
        "compiler",
        "--reason",
        "ambiguous-observation",
        "--format",
        "json",
    ]));
    assert_eq!(filtered["rows"], json!([versions]));
    assert_eq!(filtered["gaps"], report["gaps"]);
    assert_eq!(filtered["intent"]["observations"][0]["selectable"], false);
    assert_eq!(filtered["intent"]["mapping_source"], "supplied-mapping");
    assert_eq!(
        report["intent"]["before"]["entries"]["private-setting"]["state"],
        "withheld"
    );
    for (args, error) in [
        (
            vec![selector, "desired", "--reason", marker.as_str()],
            "diff.invalid-filter",
        ),
        (
            vec![selector, "desired", "--setting", marker.as_str()],
            "diff.invalid-filter",
        ),
        (
            vec![selector, "desired", "--input", marker.as_str()],
            "diff.invalid-path",
        ),
        (
            vec![selector, "desired", "--format", marker.as_str()],
            "diff.invalid-arguments",
        ),
        (vec![selector, marker.as_str()], "history.invalid-selector"),
    ] {
        assert_profiles_error(run(&args), error);
    }
    for (pointer, bad) in [
        ("/fields/0/key", json!(marker)),
        ("/fields/0/target/target_id", json!(marker)),
        ("/fields/0/revision/profile_id", json!(marker)),
        ("/fields/0/observed/name", json!(marker)),
        (
            "/fields/0/observed/slot",
            json!(format!("/private/{marker}")),
        ),
    ] {
        let mut invalid = mapping.clone();
        *invalid.pointer_mut(pointer).unwrap() = bad;
        fs::write(root.join("mapping.json"), invalid.to_string()).unwrap();
        assert_profiles_error(
            checked(observed_diff_with_mapping(
                root, selector, "desired", "json",
            )),
            "diff.invalid-mapping",
        );
    }
    let mut invalid = mapping.clone();
    invalid["fields"][0]
        .as_object_mut()
        .unwrap()
        .insert(marker.clone(), json!(marker));
    fs::write(root.join("mapping.json"), invalid.to_string()).unwrap();
    assert_profiles_error(
        checked(observed_diff_with_mapping(
            root, selector, "desired", "text",
        )),
        "diff.invalid-mapping",
    );

    assert_eq!(diff_inventory(&stored), inventory);
    let body = stored
        .join("bodies")
        .join(format!("{}.json", saved["saved"]["id"].as_str().unwrap()));
    fs::write(&body, format!(r#"{{"broken":"{marker}"}}"#)).unwrap();
    assert_profiles_error(run(&[selector, "desired"]), "history.invalid");
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_relationship_evidence() {
    use serde_json::{Value, json};

    let fixture = scan_host();
    let root = fixture.path();
    let pin = json!({"profile_id":"base","revision_id":"r1"});
    let target = json!({"kind":"declared","target_id":"workstation",
        "profile_id":"base","revision_id":"r1"});
    let mut declaration = history_pin_declaration("base", "r1");
    declaration["profiles"][0]["entries"] = json!([
        {"key":"compiler","op":"set","value":"1.25.1"},
        {"key":"runtime","op":"set","value":"enabled"},
    ]);
    write_preview_fixture(root, &declaration);
    let save = || -> Value {
        serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "rustup",
                "--include",
                "mise",
                "--include",
                "homebrew",
                "--save",
                "--profile-input",
                root.join("intent.json").to_str().unwrap(),
                "--target",
                "workstation",
                "--format",
                "json",
            ],
        ))
        .unwrap()
    };
    let capture = save();
    let id = capture["saved"]["id"].as_str().unwrap();
    let selector = capture["saved"]["reference"].as_str().unwrap();
    let mut alternative = diff_runtime_identity("go");
    alternative["collector"] = json!("mise");
    let extra = json!({
        "target":"this-machine","collector":"homebrew","scope":"system","class":"development-tools",
        "name":"example-tool@1.2","slot":null,"field":"versions",
    });
    let mapping_example = include_str!("../docs/SPECIFICATION.md")
        .split_once("#### Mapping evidence\n")
        .unwrap()
        .1
        .split_once("```json\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    let mapping: Value = serde_json::from_str(&mapping_example.replace("CAPTURE_ID", id)).unwrap();
    let edge = &mapping["alternatives"][0];
    let management = &mapping["unmanaged"][0];
    let dependency =
        json!({"from":{"revision":pin,"key":"compiler"},"to":{"revision":pin,"key":"runtime"}});
    let store = root.join("state/eidetic/history");
    let inventory = diff_inventory(&store);
    let run = |mapping: &Value, format| {
        fs::write(root.join("mapping.json"), mapping.to_string()).unwrap();
        observed_diff_with_mapping(root, selector, "desired", format)
    };
    let row = |report: &Value, identity: &Value| {
        report["intent"]["observations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| &row["observed"] == identity)
            .unwrap()
            .clone()
    };
    let supported = preview_json(run(&mapping, "json"));
    assert_eq!(
        row(&supported, &alternative)["verdict"],
        "provisional-substitution",
        "applicable provider correspondence must support a provisional substitution"
    );
    assert_eq!(row(&supported, &alternative)["selectable"], false);
    assert_eq!(row(&supported, &extra)["verdict"], "unmanaged-addition");
    assert_eq!(supported["intent"]["dependencies"][0]["state"], "known");
    assert_eq!(
        supported["intent"]["dependencies"][0]["edges"],
        json!([dependency])
    );
    let text = run(&mapping, "text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    for word in [
        "provisional-substitution",
        "unmanaged-addition",
        "compiler",
        "runtime",
    ] {
        assert!(text.contains(word), "missing {word}");
    }

    for (section, identity, unrelated) in [
        ("alternatives", &alternative, &extra),
        ("unmanaged", &extra, &alternative),
    ] {
        let mut absent = mapping.clone();
        absent[section] = json!([]);
        let result = preview_json(run(&absent, "json"));
        assert_eq!(row(&result, identity)["verdict"], "unknown");
        assert_eq!(row(&result, unrelated), row(&supported, unrelated));
        assert_eq!(result["rows"], supported["rows"]);
        assert_eq!(result["coverage"], supported["coverage"]);
    }
    let mut false_assertion = mapping.clone();
    false_assertion["unmanaged"][0]["unmanaged"] = json!(false);
    let result = preview_json(run(&false_assertion, "json"));
    assert_eq!(row(&result, &extra)["verdict"], "unknown");
    let requested = result["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"]["name"] == extra["name"] && row["field"] == "requested")
        .unwrap();
    assert_eq!(requested["before"]["value"], "by-user");

    let mut wrong_provider = mapping.clone();
    wrong_provider["alternatives"][0]["alternative"]["name"] = json!("unobserved");
    let result = preview_json(run(&wrong_provider, "json"));
    assert_eq!(row(&result, &alternative)["verdict"], "unknown");
    let mut duplicate = mapping.clone();
    duplicate["alternatives"] = json!([edge, edge]);
    let result = preview_json(run(&duplicate, "json"));
    assert_eq!(row(&result, &alternative)["verdict"], "unknown");
    let mut mixed = mapping.clone();
    let mut mixed_assertion = management.clone();
    mixed_assertion["observed"] = alternative.clone();
    mixed["unmanaged"] = json!([management, mixed_assertion]);
    let result = preview_json(run(&mixed, "json"));
    assert_eq!(row(&result, &alternative)["verdict"], "unknown");
    assert_eq!(row(&result, &alternative)["selectable"], false);

    for edges in [
        json!([]),
        json!([dependency, dependency]),
        json!([dependency, {"from":dependency["to"],"to":dependency["from"]}]),
        json!([{"from":dependency["from"],"to":{"revision":pin,"key":"missing"}}]),
    ] {
        let mut changed = mapping.clone();
        changed["dependencies"] = edges;
        let result = preview_json(run(&changed, "json"));
        assert_eq!(result["intent"]["dependencies"][0]["state"], "unknown");
        assert_eq!(result["intent"]["dependencies"][0]["edges"], json!([]));
    }
    assert_eq!(diff_inventory(&store), inventory);

    scan_file(
        root,
        "homebrew/Cellar/example-tool@1.2/1.3.0/INSTALL_RECEIPT.json",
        r#"{"installed_on_request":true,"source":{"tap":"example/tap"}}"#,
    );
    let capture = save();
    let selector = capture["saved"]["reference"].as_str().unwrap();
    let direct = json!({"schema_revision":1,"fields":[{
        "capture_id":capture["saved"]["id"], "target":target,
        "revision":pin, "key":"compiler", "observed":extra,
    }]});
    fs::write(root.join("mapping.json"), direct.to_string()).unwrap();
    let report = preview_json(observed_diff_with_mapping(
        root, selector, "desired", "json",
    ));
    let versions = report["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["key"]["name"] == extra["name"] && row["field"] == "versions")
        .unwrap();
    assert_eq!(versions["before"], json!({"state":"withheld"}));
    assert_eq!(row(&report, &extra)["verdict"], "unknown");
    assert_eq!(row(&report, &extra)["selectable"], false);
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_coverage_recovery() {
    fn projects(report: &serde_json::Value) -> &serde_json::Value {
        report["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["collector"] == "projects" && row["scope"] == "project")
            .unwrap()
    }

    let fixture = scan_root();
    let root = fixture.path();
    let project = root.join("project");
    fs::create_dir(&project).unwrap();
    let manifest = project.join("Cargo.toml");
    fs::write(&manifest, "").unwrap();
    let save = |path: &Path| -> serde_json::Value {
        serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "projects",
                "--root",
                path.to_str().unwrap(),
                "--save",
                "--format",
                "json",
            ],
        ))
        .unwrap()
    };
    let initial = save(&project);
    let before = initial["saved"]["reference"].as_str().unwrap();
    assert_eq!(initial["report"]["summary"]["complete"], 1);
    assert!(history_baseline(root, "known", before).status.success());
    let denial = ScanDenied::new(project.clone()).expect("fixture user must lack directory access");
    let inaccessible = save(&project);
    drop(denial);
    assert_eq!(inaccessible["report"]["summary"]["failed"], 1);
    assert!(manifest.is_file());

    fs::remove_file(manifest).unwrap();
    let recovered = save(&project);
    assert_eq!(recovered["report"]["summary"]["complete"], 1);
    assert_eq!(recovered["report"]["summary"]["items"], 0);
    let moved_root = root.join("moved-private-marker");
    fs::create_dir(&moved_root).unwrap();
    let moved = save(&moved_root);
    let store = root.join("state/eidetic/history");
    let inventory = diff_inventory(&store);
    let diff = |a, b| {
        let report = preview_json(saved_diff(root, a, b, "json"));
        assert_eq!(diff_inventory(&store), inventory);
        report
    };
    let denied = diff(
        "baseline:known",
        inaccessible["saved"]["reference"].as_str().unwrap(),
    );
    assert_eq!(projects(&denied)["after"]["status"], "failed");
    assert_eq!(
        projects(&denied)["after"]["reasons"],
        serde_json::json!(["access-denied"])
    );
    assert_eq!(projects(&denied)["gap"], "unproven-population");
    assert!(!denied["rows"].as_array().unwrap().is_empty());
    assert!(
        denied["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["verdict"] == "unaligned")
    );

    let unrelated = diff(
        "baseline:known",
        moved["saved"]["reference"].as_str().unwrap(),
    );
    assert_eq!(projects(&unrelated)["gap"], "different-population");
    assert!(!unrelated.to_string().contains("moved-private-marker"));
    assert!(
        unrelated["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["verdict"] == "unaligned")
    );

    let after = recovered["saved"]["reference"].as_str().unwrap();
    let forward = diff("baseline:known", after);
    let reverse = diff(after, "baseline:known");
    assert!(
        forward["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["verdict"] == "removed"),
        "restored complete comparable coverage must prove a removal"
    );
    assert_eq!(forward["counts"]["removed"], 1);
    assert_eq!(forward["counts"]["added"], 0);
    assert_eq!(reverse["counts"]["added"], 1);
    assert_eq!(reverse["counts"]["removed"], 0);
    assert_eq!(projects(&forward)["after"]["absence_eligible"], true);
    assert_eq!(projects(&denied)["after"]["absence_eligible"], false);
    let text = saved_diff(root, "baseline:known", after, "text");
    assert!(text.status.success(), "{}", outputs(&text));
    assert!(text.stderr.is_empty());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("1 removed"));
    assert!(text.contains("complete-comparable-coverage"));
    assert!(!text.contains(root.to_str().unwrap()));
    assert_eq!(diff_inventory(&store), inventory);
}

#[cfg(target_os = "linux")]
#[test]
fn test_diff_cli_explicit_presence() {
    let fixture = scan_root();
    let root = fixture.path();
    let config = root.join("private-marker-home/.bashrc");
    fs::create_dir(root.join("runtime")).unwrap();
    scan_file(
        root,
        "private-marker-home/.config/systemd/user/example-job.service",
        "private-content",
    );
    let save = |state, preset: Option<&str>| {
        let units = serde_json::json!([
            {"unit_file": "example-job.service", "state": state, "preset": preset},
        ]);
        scan_fake(
            root,
            "stub_bin",
            "systemctl",
            &scan_print(&units.to_string()),
        );
        let capture: serde_json::Value = serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "config",
                "--include",
                "user-services",
                "--save",
                "--format",
                "json",
            ],
        ))
        .unwrap();
        capture["saved"]["reference"].as_str().unwrap().to_owned()
    };
    let absent = save("disabled", None);
    fs::write(&config, "first-private-content").unwrap();
    let present = save("enabled", Some("disabled"));
    fs::write(&config, "second-private-content").unwrap();
    let edited = save("enabled", Some("disabled"));

    for (before, after, kind, presence) in [
        (&absent, &present, "added", ["absent", "file"]),
        (&present, &absent, "removed", ["file", "absent"]),
        (&present, &edited, "equal", ["file", "file"]),
    ] {
        let report = preview_json(saved_diff(root, before, after, "json"));
        let row = report["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["key"]["name"] == "~/.bashrc")
            .unwrap();
        assert_eq!(row["field"], "presence");
        assert_eq!(row["before"]["value"], presence[0]);
        assert_eq!(row["after"]["value"], presence[1]);
        assert_eq!(row["verdict"], kind);
        assert!(!report.to_string().contains("private-content"));
    }
    let report = preview_json(saved_diff(root, &absent, &present, "json"));
    let service_field = |field| {
        report["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["key"]["name"] == "example-job.service" && row["field"] == field)
            .unwrap()
    };
    assert_eq!(service_field("state")["verdict"], "changed");
    assert_eq!(service_field("preset")["verdict"], "unknown");
    assert_eq!(service_field("preset")["before"]["state"], "unknown");
    assert_eq!(service_field("preset")["after"]["value"], "disabled");
    assert_eq!(service_field("local")["verdict"], "equal");
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_reopens_all_rpm_ostree_request_slots() {
    use serde_json::{Value, json};

    let fixture = scan_root();
    let root = fixture.path();
    let rpm_file = "example-tool-2.0.1-3.x86_64";
    let deployments = json!({"deployments": [{
        "booted": true,
        "requested-packages": ["example-tool"],
        "requested-local-packages": [rpm_file],
        "requested-local-fileoverride-packages": [rpm_file],
        "requested-base-local-replacements": [rpm_file],
        "requested-base-remote-replacements": [["example-source", ["example-tool"]]],
        "requested-base-removals": ["example-tool"],
    }]});
    scan_fake(
        root,
        "stub_bin",
        "rpm-ostree",
        &scan_print(&deployments.to_string()),
    );
    scan_fake(
        root,
        "stub_bin",
        "rpm",
        &scan_print("example-tool\t0:2.0.1-3\tx86_64"),
    );
    let saved: Value = serde_json::from_str(&scan_stdout(
        root,
        &["--include", "rpm-ostree", "--save", "--format", "json"],
    ))
    .unwrap();
    let slots: Vec<_> = scan_rows(&saved["report"], "items", "rpm-ostree")
        .into_iter()
        .map(|item| item["slot"].as_str())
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
        ]
    );
    let reference = saved["saved"]["reference"].as_str().unwrap();
    let own = history_compare(root, reference, reference, "json");
    assert!(own.status.success(), "{}", outputs(&own));
    let named = history_baseline(root, "rpm-baseline", reference);
    assert!(named.status.success(), "{}", outputs(&named));
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_compares_complete_to_empty() {
    let fixture = scan_root();
    let root = fixture.path();
    let work = root.join("work");
    let manifest = work.join("Cargo.toml");
    let capture = || -> serde_json::Value {
        serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "projects",
                "--root",
                work.to_str().unwrap(),
                "--save",
                "--format",
                "json",
            ],
        ))
        .unwrap()
    };
    fs::write(&manifest, "").unwrap();
    let before = capture();
    fs::remove_file(manifest).unwrap();
    let after = capture();
    assert_eq!(before["report"]["summary"]["complete"], 1);
    assert_eq!(after["report"]["summary"]["complete"], 1);
    let comparison = history_compare(
        root,
        before["saved"]["reference"].as_str().unwrap(),
        after["saved"]["reference"].as_str().unwrap(),
        "json",
    );
    assert!(
        comparison.status.success(),
        "a complete retained scope can be compared against a complete empty scope\n{}",
        outputs(&comparison)
    );
    let report: serde_json::Value = serde_json::from_slice(&comparison.stdout).unwrap();
    let changes = report["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["kind"], "removed");
    assert_eq!(changes[0]["collector"], "projects");
}

#[cfg(target_os = "linux")]
fn history_baseline(root: &Path, name: &str, reference: &str) -> Output {
    let mut command = taxonomy_command(root);
    command.args(["history", "baseline", name, reference]);
    bounded_fixture_output(command)
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_compare_survives_later_edits() {
    let fixture = scan_root();
    let root = fixture.path();
    let declaration = root.join("private-marker-profiles.json");
    let save = |profile: &str, revision: &str, version: &str| -> serde_json::Value {
        fs::write(
            &declaration,
            history_pin_declaration(profile, revision).to_string(),
        )
        .unwrap();
        scan_fake(root, "stub_bin", "node", &format!("printf 'v{version}\\n'"));
        serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "node",
                "--save",
                "--format",
                "json",
                "--profile-input",
                declaration.to_str().unwrap(),
                "--target",
                "workstation",
            ],
        ))
        .unwrap()
    };
    let before = save("base", "r1", "22.1.0");
    let after = save("base", "r2", "22.2.0");
    let before_id = before["saved"]["reference"].as_str().unwrap();
    let after_id = after["saved"]["reference"].as_str().unwrap();
    for (baseline, reference) in [("before-upgrade", before_id), ("after-upgrade", after_id)] {
        let named = history_baseline(root, baseline, reference);
        assert!(named.status.success(), "{}", outputs(&named));
    }
    let expect_comparison = |first: &str, second: &str, format| {
        let result = history_compare(root, first, second, format);
        assert!(
            result.status.success(),
            "the retained selectors resolve offline\n{}",
            outputs(&result)
        );
        assert!(result.stderr.is_empty(), "{}", outputs(&result));
        result.stdout
    };
    let json = expect_comparison(before_id, after_id, "json");
    let plain = expect_comparison(before_id, after_id, "text");
    let report: serde_json::Value = serde_json::from_slice(&json).unwrap();
    assert_eq!(report["schema_revision"], 1);
    assert_eq!(report["before"]["target"]["revision_id"], "r1");
    assert_eq!(report["after"]["target"]["revision_id"], "r2");
    assert_eq!(report["before"]["id"], before["saved"]["id"]);
    assert_eq!(report["after"]["id"], after["saved"]["id"]);
    assert_eq!(
        report["before"]["captured_at"],
        before["report"]["captured_at"]
    );
    assert_eq!(
        report["after"]["captured_at"],
        after["report"]["captured_at"]
    );
    let changes = report["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 1);
    let change = &changes[0];
    assert_eq!(change["kind"], "modified");
    assert_eq!(change["reason"], "known-values-differ");
    assert_eq!(change["collector"], "node");
    assert_eq!(change["source"], "node --version");
    assert_eq!(change["changed_fields"], serde_json::json!(["versions"]));
    assert_eq!(
        change["before"]["versions"]["known"],
        serde_json::json!(["22.1.0"])
    );
    assert_eq!(
        change["after"]["versions"]["known"],
        serde_json::json!(["22.2.0"])
    );
    let text = std::str::from_utf8(&plain).unwrap();
    for visible in [
        before_id,
        after_id,
        "target=workstation:base/r1",
        "target=workstation:base/r2",
        "Changes: 1",
        "modified node/system",
        "source=node --version",
        "reason=known-values-differ",
        "before: version 22.1.0",
        "after: version 22.2.0",
    ] {
        assert!(text.contains(visible), "missing {visible}");
    }
    for (format, original) in [("json", json), ("text", plain)] {
        assert_eq!(
            expect_comparison("baseline:before-upgrade", after_id, format),
            original
        );
        assert_eq!(
            expect_comparison(before_id, "baseline:after-upgrade", format),
            original
        );
        // Save the paired baseline result in both formats before editing the declaration.
        fs::write(root.join(format!("original-{format}")), original).unwrap();
    }

    let later = save("next-profile", "r1", "22.3.0");
    assert_ne!(later["saved"]["id"], after["saved"]["id"]);
    fs::remove_file(declaration).unwrap();
    fs::remove_file(root.join("stub_bin/node")).unwrap();
    let unexpected_body = root.join(format!(
        "state/eidetic/history/bodies/{}.json",
        later["saved"]["id"].as_str().unwrap()
    ));
    // A third body is outside this selected comparison even if its contents are unreadable.
    fs::write(unexpected_body, "{bad json").unwrap();
    for format in ["json", "text"] {
        let original = fs::read(root.join(format!("original-{format}"))).unwrap();
        assert_eq!(
            expect_comparison("baseline:before-upgrade", after_id, format),
            original
        );
        assert_eq!(
            expect_comparison(before_id, "baseline:after-upgrade", format),
            original
        );
        let output = std::str::from_utf8(&original).unwrap();
        for private in [
            "private-marker",
            "next-profile",
            "inode",
            "complete_scopes",
            root.to_str().unwrap(),
        ] {
            assert!(
                !output.contains(private),
                "comparison disclosed a private marker"
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_compare_with_scope_gap() {
    let fixture = scan_root();
    let root = fixture.path();
    let before_root = root.join("work");
    let after_root = root.join("alternate-private-marker");
    fs::create_dir(&after_root).unwrap();
    fs::write(before_root.join("Cargo.toml"), "").unwrap();
    let capture = |dir: &Path| -> serde_json::Value {
        serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "projects",
                "--root",
                dir.to_str().unwrap(),
                "--save",
                "--format",
                "json",
            ],
        ))
        .unwrap()
    };
    let before = capture(&before_root);
    let after = capture(&after_root);
    let first = before["saved"]["reference"].as_str().unwrap();
    let second = after["saved"]["reference"].as_str().unwrap();
    let good = history_compare(root, first, second, "json");
    assert!(good.status.success(), "{}", outputs(&good));
    let json: serde_json::Value = serde_json::from_slice(&good.stdout).unwrap();
    assert_eq!(json["changes"], serde_json::json!([]));
    let projects = json["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["collector"] == "projects")
        .unwrap();
    assert_eq!(projects["before"]["status"], "complete");
    assert_eq!(projects["after"]["status"], "complete");
    assert_eq!(projects["gap"], "different-population");
    assert!(
        !String::from_utf8(good.stdout)
            .unwrap()
            .contains("alternate-private-marker")
    );
    let good = history_compare(root, first, second, "text");
    assert!(good.status.success(), "{}", outputs(&good));
    let text = String::from_utf8(good.stdout).unwrap();
    assert!(
        text.contains("projects/project before=complete after=complete gap=different-population")
    );
    assert!(text.contains("Changes: 0"));
    assert!(!text.contains("alternate-private-marker"));
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_moved_home_roots_withhold_removals() {
    use std::time::{Duration, UNIX_EPOCH};

    for nested in [false, true] {
        let fixture = scan_root();
        let root = fixture.path();
        let home = root.join("private-marker-home");
        let old = home.join("alpha");
        let new = home.join("beta");
        let observed = |base: &Path| {
            if nested {
                base.join("projects")
            } else {
                base.to_owned()
            }
        };
        let old_root = observed(&old);
        fs::create_dir_all(old_root.join("nested")).unwrap();
        let manifest = old_root.join("nested/Cargo.toml");
        fs::write(&manifest, "").unwrap();
        // A fixed previous generation makes the rename distinct even on
        // filesystems where quick successive writes get the same timestamp.
        fs::File::open(&home)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(1)))
            .unwrap();

        let capture = |work: &Path| -> String {
            let child = work.join("nested");
            let report: serde_json::Value = serde_json::from_str(&scan_stdout(
                root,
                &[
                    "--include",
                    "projects",
                    "--root",
                    work.to_str().unwrap(),
                    "--root",
                    child.to_str().unwrap(),
                    "--save",
                    "--format",
                    "json",
                ],
            ))
            .unwrap();
            assert_eq!(report["report"]["summary"]["complete"], 1);
            report["saved"]["reference"].as_str().unwrap().to_owned()
        };
        let compare = |before: &str, after: &str| -> serde_json::Value {
            let output = history_compare(root, before, after, "json");
            assert!(output.status.success(), "{}", outputs(&output));
            serde_json::from_slice(&output.stdout).unwrap()
        };
        let before = capture(&old_root);
        fs::remove_file(&manifest).unwrap();
        let empty = capture(&old_root);
        assert_eq!(compare(&before, &empty)["changes"][0]["kind"], "removed");
        fs::rename(&old, &new).unwrap();
        fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        fs::write(&manifest, "[workspace]\n").unwrap();

        let after = capture(&observed(&new));
        let report = compare(&before, &after);
        assert_eq!(report["changes"], serde_json::json!([]));
        let projects = report["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["collector"] == "projects")
            .unwrap();
        assert_eq!(projects["gap"], "different-population");
        assert!(manifest.is_file());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_moved_nested_roots_withhold_removals_beyond_outer_walk() {
    use std::time::{Duration, UNIX_EPOCH};

    let fixture = scan_root();
    let root = fixture.path();
    let outer = root.join("work");
    let parent = outer.join("one/two/three");
    let old = parent.join("alpha");
    let moved = parent.join("beta");
    let manifest = old.join("Cargo.toml");
    fs::create_dir_all(&old).unwrap();
    fs::write(&manifest, "").unwrap();
    fs::File::open(&parent)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(1)))
        .unwrap();

    let capture = |nested: Option<&Path>| -> serde_json::Value {
        let mut args = vec![
            "--include",
            "projects",
            "--root",
            outer.to_str().unwrap(),
            "--save",
            "--format",
            "json",
        ];
        if let Some(nested) = nested {
            args.extend(["--root", nested.to_str().unwrap()]);
        }
        let report: serde_json::Value = serde_json::from_str(&scan_stdout(root, &args)).unwrap();
        assert_eq!(report["report"]["summary"]["complete"], 1);
        report
    };
    let compare = |before: &serde_json::Value, after: &serde_json::Value| -> serde_json::Value {
        let result = history_compare(
            root,
            before["saved"]["reference"].as_str().unwrap(),
            after["saved"]["reference"].as_str().unwrap(),
            "json",
        );
        assert!(result.status.success(), "{}", outputs(&result));
        serde_json::from_slice(&result.stdout).unwrap()
    };

    // Alpha is at depth four, so its manifest is beyond the outer walk.
    assert_eq!(capture(None)["report"]["summary"]["items"], 0);
    let before = capture(Some(&old));
    assert_eq!(before["report"]["summary"]["items"], 1);
    fs::remove_file(&manifest).unwrap();
    let empty = capture(Some(&old));
    assert_eq!(compare(&before, &empty)["changes"][0]["kind"], "removed");

    fs::write(&manifest, "").unwrap();
    fs::rename(&old, &moved).unwrap();
    fs::create_dir(&old).unwrap();
    fs::write(&manifest, "[workspace]\n").unwrap();
    let after = capture(Some(&moved));
    assert_eq!(after["report"]["summary"]["items"], 1);
    let report = compare(&before, &after);
    assert_eq!(report["changes"], serde_json::json!([]));
    let scope = report["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["collector"] == "projects")
        .unwrap();
    assert_eq!(scope["gap"], "different-population");
    assert!(manifest.is_file());
    let listing = history_list(root, "json");
    assert!(listing.status.success(), "{}", outputs(&listing));
    let listing: serde_json::Value = serde_json::from_slice(&listing.stdout).unwrap();
    let newest = listing["last_complete"].as_array().unwrap();
    for capture in [&empty, &after] {
        assert!(
            newest
                .iter()
                .any(|row| row["reference"] == capture["saved"]["reference"])
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_project_labels_survive_unrelated_directory_edits() {
    use std::time::{Duration, UNIX_EPOCH};

    for home_relative in [false, true] {
        let fixture = scan_root();
        let root = fixture.path();
        let home = root.join("private-marker-home");
        let outer = if home_relative {
            home.join("outer")
        } else {
            root.join("outer")
        };
        let nested = outer.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let manifest = outer.join("Cargo.toml");
        fs::write(&manifest, "").unwrap();
        for directory in [&home, &outer] {
            fs::File::open(directory)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(1)))
                .unwrap();
        }
        let save = || -> serde_json::Value {
            serde_json::from_str(&scan_stdout(
                root,
                &[
                    "--include",
                    "projects",
                    "--root",
                    outer.to_str().unwrap(),
                    "--root",
                    nested.to_str().unwrap(),
                    "--save",
                    "--format",
                    "json",
                ],
            ))
            .unwrap()
        };
        let before = save();
        fs::remove_file(manifest).unwrap();
        fs::write(home.join("unrelated"), "").unwrap();
        let after = save();
        let compare = history_compare(
            root,
            before["saved"]["reference"].as_str().unwrap(),
            after["saved"]["reference"].as_str().unwrap(),
            "json",
        );
        assert!(compare.status.success(), "{}", outputs(&compare));
        let changes: serde_json::Value = serde_json::from_slice(&compare.stdout).unwrap();
        let scope = changes["coverage"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["collector"] == "projects")
            .unwrap();
        assert_eq!(scope["gap"], serde_json::Value::Null);
        assert_eq!(changes["changes"][0]["kind"], "removed");
        let list: serde_json::Value =
            serde_json::from_slice(&history_list(root, "json").stdout).unwrap();
        let latest = list["last_complete"].as_array().unwrap();
        assert_eq!(latest.len(), 1);
        assert_eq!(latest[0]["reference"], after["saved"]["reference"]);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_compare_refuses_invalid_retained_inputs() {
    let fixture = scan_root();
    let root = fixture.path();
    let saved = save_directories(root);
    let reference = saved["saved"]["reference"].as_str().unwrap();
    assert!(history_baseline(root, "known", reference).status.success());
    assert!(
        history_compare(root, "baseline:known", reference, "json")
            .status
            .success()
    );
    let id = saved["saved"]["id"].as_str().unwrap();
    let different = if id.starts_with('a') { 'b' } else { 'a' };
    let missing = format!("id:{different}{}", &id[1..]);
    let refused = |before, after, diagnostic: &str| {
        let result = history_compare(root, before, after, "json");
        assert_eq!(result.status.code(), Some(2), "{}", outputs(&result));
        assert!(result.stdout.is_empty());
        assert_eq!(result.stderr, format!("{diagnostic}\n").as_bytes());
    };
    for bad in [
        "--private-marker",
        "id:../private-marker",
        "baseline:../private-marker",
        id,
    ] {
        refused(bad, reference, "history.invalid-selector");
        refused(reference, bad, "history.invalid-selector");
    }
    refused(reference, &missing, "history.unknown-id");
    refused(
        reference,
        "baseline:private-marker",
        "history.unknown-baseline",
    );

    let body = root.join(format!("state/eidetic/history/bodies/{id}.json"));
    let mut retained: serde_json::Value =
        serde_json::from_slice(&fs::read(&body).unwrap()).unwrap();
    retained["version"] = serde_json::json!(65535);
    fs::write(&body, serde_json::to_vec(&retained).unwrap()).unwrap();
    refused(reference, reference, "history.incompatible");
    retained["future_field"] = serde_json::json!([]);
    fs::write(&body, serde_json::to_vec(&retained).unwrap()).unwrap();
    refused(reference, reference, "history.incompatible");
    retained["version"] = serde_json::json!(1);
    fs::write(&body, serde_json::to_vec(&retained).unwrap()).unwrap();
    refused(reference, reference, "history.invalid");
    fs::remove_file(body).unwrap();
    refused(reference, reference, "history.invalid");
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_names_partial_snapshots() {
    let fixture = scan_root();
    let root = fixture.path();
    let outside_contract = root.join("work/private-marker\n");
    fs::create_dir(&outside_contract).unwrap();
    fs::write(outside_contract.join("go.mod"), "").unwrap();
    let work = root.join("work");
    let saved: serde_json::Value = serde_json::from_str(&scan_stdout(
        root,
        &[
            "--include",
            "projects",
            "--root",
            work.to_str().unwrap(),
            "--save",
            "--baseline",
            "before-upgrade",
            "--format",
            "json",
        ],
    ))
    .unwrap();
    assert!(saved["report"]["summary"]["partial"].as_u64().unwrap() > 0);
    let reference = saved["saved"]["reference"].as_str().unwrap();
    let id = saved["saved"]["id"].as_str().unwrap();
    let body = root.join(format!("state/eidetic/history/bodies/{id}.json"));
    let committed = fs::read(&body).unwrap();
    let added = history_baseline(root, "archive", reference);
    assert!(added.status.success(), "{}", outputs(&added));
    assert_eq!(fs::read(body).unwrap(), committed);

    let listed = history_list(root, "json");
    assert!(listed.status.success(), "{}", outputs(&listed));
    let listed: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(listed["captures"].as_array().unwrap().len(), 1);
    assert_eq!(listed["captures"][0]["summary"], saved["report"]["summary"]);
    assert_eq!(
        listed["baselines"],
        serde_json::json!([
            {"name":"archive", "reference":"baseline:archive", "id":id},
            {"name":"before-upgrade", "reference":"baseline:before-upgrade", "id":id}
        ])
    );
    let text = history_list(root, "text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains(&format!("baseline:before-upgrade {reference}")));
    assert!(text.contains("partial=1"));
    assert!(!text.contains("private-marker"));
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_baseline_collision_preserves_mapping() {
    let fixture = scan_root();
    let root = fixture.path();
    scan_fake(root, "stub_bin", "node", "printf 'v22.1.0\\n'");
    let absent = format!("id:{}", "0".repeat(24));
    let pristine = snapshot_tree(root);
    let missing = history_baseline(root, "safe", &absent);
    assert_eq!(missing.stderr, b"history.unknown-id\n");
    let mut unnamed_scan = scan_command(root);
    unnamed_scan.args(["--baseline", "safe", "--include", "node"]);
    let unnamed_scan = bounded_fixture_output(unnamed_scan);
    assert_eq!(unnamed_scan.stderr, b"history.invalid-baseline-options\n");
    assert_eq!(snapshot_tree(root), pristine);

    let first = save_directories(root);
    let second = save_directories(root);
    let first = first["saved"]["reference"].as_str().unwrap();
    let second = second["saved"]["reference"].as_str().unwrap();
    let named = history_baseline(root, "before-upgrade", first);
    assert!(named.status.success(), "{}", outputs(&named));
    let before = snapshot_tree(root);
    let output = history_baseline(root, "before-upgrade", second);
    assert!(!output.status.success(), "{}", outputs(&output));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"history.baseline-exists\n");

    let mut colliding_save = scan_command(root);
    colliding_save.args([
        "--save",
        "--baseline",
        "before-upgrade",
        "--include",
        "node",
    ]);
    let output = bounded_fixture_output(colliding_save);
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, b"history.baseline-exists\n");

    for (name, reference, expected) in [
        ("../private-marker", second, "history.invalid-baseline"),
        (".", second, "history.invalid-baseline"),
        ("safe", "id:../private-marker", "history.invalid-selector"),
        ("safe", absent.as_str(), "history.unknown-id"),
    ] {
        let output = history_baseline(root, name, reference);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, format!("{expected}\n").as_bytes());
    }
    assert_eq!(snapshot_tree(root), before);
    scan_stdout(root, &["--include", "node"]);
    assert!(
        scan_calls(root)
            .iter()
            .any(|call| call.starts_with("node "))
    );
}

#[cfg(target_os = "linux")]
fn history_pin_declaration(profile: &str, assignment: &str) -> serde_json::Value {
    serde_json::json!({
        "profiles": [
            {"profile_id": profile, "revision_id": "r1", "entries": []},
            {"profile_id": profile, "revision_id": "r2", "entries": []}
        ],
        "targets": [{
            "target_id": "workstation",
            "label": "private-marker-label",
            "kind": "workstation",
            "assignment": {"profile_id": profile, "revision_id": assignment}
        }]
    })
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_saves_exact_profile_pin() {
    let fixture = scan_root();
    let root = fixture.path();
    let declaration = root.join("private-marker-declaration.json");
    let plain = save_directories(root);
    for revision in ["r1", "r2"] {
        fs::write(
            &declaration,
            history_pin_declaration("base", revision).to_string(),
        )
        .unwrap();
        let saved = scan_stdout(
            root,
            &[
                "--include",
                "directories",
                "--save",
                "--format",
                "json",
                "--profile-input",
                declaration.to_str().unwrap(),
                "--target",
                "workstation",
            ],
        );
        let saved: serde_json::Value = serde_json::from_str(&saved).unwrap();
        assert_eq!(saved["report"]["digest"], plain["report"]["digest"]);
    }
    fs::remove_file(&declaration).unwrap();
    let listing = history_list(root, "json");
    assert!(listing.status.success(), "{}", outputs(&listing));
    let view: serde_json::Value = serde_json::from_slice(&listing.stdout).unwrap();
    let captures = view["captures"].as_array().unwrap();
    assert_eq!(captures.len(), 3);
    assert_eq!(captures[0]["target"]["kind"], "local-unassigned");
    for (capture, revision) in captures[1..].iter().zip(["r1", "r2"]) {
        assert_eq!(
            capture["target"],
            serde_json::json!({
                "kind": "declared", "target_id": "workstation", "profile_id": "base",
                "revision_id": revision,
            })
        );
        let id = capture["id"].as_str().unwrap();
        let path = root.join(format!("state/eidetic/history/bodies/{id}.json"));
        let raw = fs::read_to_string(path).unwrap();
        assert!(!raw.contains("private-marker"));
        let body: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(body["capture"]["target"], capture["target"]);
    }
    let listing = history_list(root, "text");
    assert!(listing.status.success(), "{}", outputs(&listing));
    let text = String::from_utf8(listing.stdout).unwrap();
    assert!(text.contains("workstation:base/r1"));
    assert!(text.contains("workstation:base/r2"));
    assert!(!text.contains("private-marker"));
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_refuses_invalid_profile_pin() {
    let fixture = scan_root();
    let root = fixture.path();
    let declaration = root.join("private-marker-declaration.json");
    let declaration_path = declaration.to_str().unwrap();
    fs::write(
        &declaration,
        history_pin_declaration("base", "r1").to_string(),
    )
    .unwrap();
    let rejected = |save: bool, args: &[&str], error: &[u8]| {
        let before = snapshot_tree(root);
        let mut command = taxonomy_command(root);
        command.args(["scan", "--include", "directories", "--format", "json"]);
        if save {
            command.arg("--save");
        }
        command.args(args);
        let output = bounded_fixture_output(command);
        assert!(!output.status.success(), "{}", outputs(&output));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr, error);
        assert_eq!(snapshot_tree(root), before);
    };
    let missing_pair = b"history.invalid-profile-options\n";
    rejected(true, &["--profile-input", declaration_path], missing_pair);
    rejected(true, &["--target", "workstation"], missing_pair);
    rejected(
        false,
        &[
            "--profile-input",
            declaration_path,
            "--target",
            "workstation",
        ],
        missing_pair,
    );
    save_directories(root);
    let invalid_pin = b"history.invalid-profile-pin\n";
    rejected(
        true,
        &[
            "--profile-input",
            declaration_path,
            "--target",
            "private-marker-unknown",
        ],
        invalid_pin,
    );
    rejected(
        true,
        &[
            "--profile-input",
            declaration_path,
            "--target",
            "/private-marker",
        ],
        invalid_pin,
    );
    fs::write(
        &declaration,
        history_pin_declaration("base", "private-marker-dangling").to_string(),
    )
    .unwrap();
    rejected(
        true,
        &[
            "--profile-input",
            declaration_path,
            "--target",
            "workstation",
        ],
        invalid_pin,
    );
    let marker = ["ghp", "111122223333444455556666777788889999"].join("_");
    fs::write(
        &declaration,
        history_pin_declaration(&marker, "r1").to_string(),
    )
    .unwrap();
    rejected(
        true,
        &[
            "--profile-input",
            declaration_path,
            "--target",
            "workstation",
        ],
        invalid_pin,
    );
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_list_reopens_committed_captures() {
    let fixture = scan_root();
    let root = fixture.path();
    let list = || {
        let output = history_list(root, "json");
        assert!(output.status.success(), "{}", outputs(&output));
        assert!(output.stderr.is_empty());
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    let before = snapshot_tree(root);
    assert_eq!(list()["captures"], serde_json::json!([]));
    assert_eq!(snapshot_tree(root), before);
    let first = save_directories(root);
    let second = save_directories(root);
    let dir = root.join("state/eidetic/history");
    let catalog = dir.join("catalog.json");
    let lock = fs::File::open(dir.join("writer.lock")).unwrap();
    lock.try_lock().unwrap();
    let before = snapshot_tree(root);
    let view = list();
    assert_eq!(view, list());
    assert_eq!(view["schema_revision"], 1);
    let rows = view["captures"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0]["id"], rows[1]["id"]);
    assert_eq!(rows[0]["digest"], rows[1]["digest"]);
    let text = history_list(root, "text");
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    for (i, response) in [first, second].iter().enumerate() {
        let row = &rows[i];
        assert_eq!(row["sequence"], i + 1);
        assert_eq!(row["id"], response["saved"]["id"]);
        assert_eq!(row["reference"], response["saved"]["reference"]);
        assert_eq!(row["target"]["kind"], "local-unassigned");
        for field in ["digest", "summary", "captured_at"] {
            assert_eq!(row[field], response["report"][field]);
        }
        assert!(text.contains(row["reference"].as_str().unwrap()));
        assert!(text.contains(row["digest"].as_str().unwrap()));
    }
    assert_eq!(snapshot_tree(root), before);
    drop(lock);
    let valid = fs::read(&catalog).unwrap();
    fs::write(&catalog, b"private-marker-home").unwrap();
    let failed = history_list(root, "json");
    assert!(!failed.status.success());
    assert!(failed.stdout.is_empty());
    assert_eq!(failed.stderr, b"history.invalid\n");
    let plain = scan_stdout(root, &["--include", "directories", "--format", "json"]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&plain).unwrap()["digest"],
        rows[0]["digest"]
    );
    fs::write(&catalog, valid).unwrap();
    assert_eq!(list(), view);
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_list_refuses_unsafe_or_missing_entries() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let fixture = scan_root();
    let root = fixture.path();
    let response = save_directories(root);
    let dir = root.join("state/eidetic/history");
    let catalog = dir.join("catalog.json");
    let id = response["saved"]["id"].as_str().unwrap();
    let body = dir.join("bodies").join(format!("{id}.json"));
    let refused = || {
        let bad = history_list(root, "json");
        assert!(!bad.status.success());
        assert!(bad.stdout.is_empty());
        assert_eq!(bad.stderr, b"history.invalid\n");
    };
    fs::set_permissions(&body, fs::Permissions::from_mode(0o644)).unwrap();
    refused();
    fs::set_permissions(&body, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(history_list(root, "json").status.success());
    let moved = dir.join("private-marker-home");
    fs::rename(&catalog, &moved).unwrap();
    refused();
    symlink(&moved, &catalog).unwrap();
    refused();
    fs::remove_file(&catalog).unwrap();
    fs::rename(moved, catalog).unwrap();
    assert!(history_list(root, "json").status.success());
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_invalid_root_leaves_history_uninitialized() {
    let fixture = scan_root();
    let root = fixture.path();
    let mut command = scan_command(root);
    command.args(["--include", "projects", "--root", "missing", "--save"]);
    let output = bounded_fixture_output(command);
    assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
    assert_eq!(output.stderr, b"scan.invalid-root\n");
    assert!(!root.join("state/eidetic").exists());
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_checks_parent_ownership_and_privacy_separately() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let fixture = scan_root();
    let root = fixture.path();
    let parent = root.join("state/eidetic");
    let mode = |path: &Path, value| {
        fs::set_permissions(path, fs::Permissions::from_mode(value)).unwrap();
    };
    fs::create_dir_all(&parent).unwrap();
    mode(&parent, 0o755);
    let empty = history_list(root, "json");
    assert!(empty.status.success(), "{}", outputs(&empty));
    let empty: serde_json::Value = serde_json::from_slice(&empty.stdout).unwrap();
    assert!(empty["captures"].as_array().unwrap().is_empty());
    assert!(!parent.join("history").exists());
    let saved = save_directories(root);
    let reference = saved["saved"]["reference"].as_str().unwrap();
    assert!(
        history_baseline(root, "initial", reference)
            .status
            .success()
    );

    mode(&parent.join("history"), 0o755);
    assert_eq!(history_list(root, "json").stderr, b"history.invalid\n");
    mode(&parent.join("history"), 0o700);
    mode(&parent, 0o775);
    assert_eq!(history_list(root, "json").stderr, b"history.invalid\n");
    mode(&parent, 0o755);
    let moved = parent.with_file_name("actual");
    fs::rename(&parent, &moved).unwrap();
    symlink(moved, parent).unwrap();
    assert_eq!(history_list(root, "json").stderr, b"history.invalid\n");
}

#[cfg(target_os = "linux")]
#[test]
fn test_history_cli_new_catalog_schema_reports_incompatible() {
    let fixture = scan_root();
    let root = fixture.path();
    save_directories(root);
    let file = root.join("state/eidetic/history/catalog.json");
    let mut catalog: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    catalog["version"] = serde_json::json!(2);
    catalog["future_field"] = serde_json::json!([]);
    fs::write(&file, serde_json::to_vec(&catalog).unwrap()).unwrap();
    assert_eq!(history_list(root, "json").stderr, b"history.incompatible\n");
    catalog["version"] = serde_json::json!(1);
    fs::write(&file, serde_json::to_vec(&catalog).unwrap()).unwrap();
    assert_eq!(history_list(root, "json").stderr, b"history.invalid\n");
}

#[cfg(not(target_os = "linux"))]
#[test]
fn test_history_cli_unsupported_save() {
    let fixture = tempdir().unwrap();
    let mut command = taxonomy_command(fixture.path());
    command.args(["scan", "--include", "directories", "--save"]);
    let output = command.output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim(),
        "history.unsupported"
    );
    assert!(!fixture.path().join("state").exists());
}

#[cfg(unix)]
#[test]
fn test_scan_cli_directories_round_trip() {
    let root = scan_root();
    let home = root.path().join("private-marker-home");
    let work = root.path().join("work");
    let before = (snapshot_tree(&home), snapshot_tree(&work));

    let (json, report) = scan_json(root.path());
    let text = scan_stdout(root.path(), &[]);
    for private in [
        "private-marker-home",
        root.path().to_str().unwrap(),
        root.path().canonicalize().unwrap().to_str().unwrap(),
    ] {
        assert!(!json.contains(private), "JSON omits the home path: {json}");
        assert!(!text.contains(private), "text omits the home path: {text}");
    }

    assert_eq!(report["schema_revision"], 1);
    assert_eq!(report["stability"], "provisional");
    assert_eq!(
        report["contract"],
        serde_json::json!({"representation_version": 2, "normalization_version": 2}),
    );
    let digest = report["digest"].as_str().expect("digest is text");
    assert_eq!(digest.len(), 64);
    assert!(
        digest
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')),
        "digest is lowercase hex: {digest}"
    );

    let items = scan_rows(&report, "items", "directories");
    let presence: std::collections::BTreeMap<_, _> = items
        .iter()
        .map(|item| {
            (
                item["name"].as_str().unwrap(),
                item["state"]["presence"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(items.len(), 9, "each directory label is listed once");
    assert_eq!(
        presence,
        std::collections::BTreeMap::from([
            ("~/.config", "directory"),
            ("~/.local/bin", "directory"),
            ("~/bin", "symlink"),
            ("~/.local/share/applications", "absent"),
            ("~/.config/systemd/user", "absent"),
            ("~/.local/share/chezmoi", "absent"),
            ("~/.cargo", "absent"),
            ("~/.rustup", "absent"),
            ("~/.local/share/mise", "absent"),
        ]),
    );
    for item in items {
        assert_eq!(item["scope"], "user");
        assert_eq!(item["class"], "unclassified");
        assert_eq!(item["slot"], serde_json::Value::Null);
        assert!(!item["source"].as_str().unwrap().is_empty());
        assert_eq!(item["exclude"], "--exclude directories");
    }

    let coverage = scan_rows(&report, "coverage", "directories");
    assert_eq!(coverage.len(), 1);
    assert_eq!(coverage[0]["scope"], "user");
    assert_eq!(coverage[0]["status"], "complete");
    assert_eq!(coverage[0]["reasons"], serde_json::json!([]));
    assert_eq!(coverage[0]["items"], 9);
    assert_eq!(coverage[0]["withheld"], 0);

    let lines: Vec<_> = text.lines().collect();
    assert_eq!(lines[0], "Eidetic scan (schema 1, provisional)");
    assert_scan_formats_agree(&text, &report);
    let source = coverage[0]["source"].as_str().unwrap();
    assert!(
        lines.contains(&format!("  directories user complete, 9 items, source {source}").as_str()),
        "{text}"
    );

    let (_, second) = scan_json(root.path());
    assert_eq!(second["digest"], report["digest"]);
    assert_eq!(
        (snapshot_tree(&home), snapshot_tree(&work)),
        before,
        "a scan leaves the home and working directories unchanged"
    );
}

#[cfg(unix)]
#[test]
fn test_scan_cli_text_lists_each_item() {
    let root = scan_root();
    let text = scan_stdout(root.path(), &[]);
    let lines: Vec<_> = text.lines().collect();
    for (label, state) in [
        ("~/.config", "directory"),
        ("~/bin", "symlink"),
        ("~/.cargo", "absent"),
    ] {
        let row = format!(
            "  directories user unclassified {label}: {state} (exclude with --exclude directories)"
        );
        assert!(
            lines.contains(&row.as_str()),
            "text lists {label} with its state\n{text}"
        );
    }

    let (_, report) = scan_json(root.path());
    assert_scan_item_rows(&text, &report);
}

#[cfg(unix)]
#[test]
fn test_scan_cli_full_inventory() {
    use std::collections::BTreeSet;

    let host = scan_host();
    let root = host.path();
    let home = root.join("private-marker-home");
    let before = (snapshot_tree(&home), snapshot_tree(&root.join("work")));
    let text = scan_stdout(root, &[]);
    let (_, report) = scan_json(root);

    // Written out in full, so that a wrong state cannot match itself.
    let rows = scan_text_rows(&text, &format!("Items ({})", report["summary"]["items"]));
    for expected in [
        "  rpm-ostree system packages example-tool: version 0:2.0.1-3; requested by-user; origin layered",
        "  flatpak system applications org.example.Editor [x86_64/stable]: version 1.2.0; requested unknown; origin example-remote",
        "  flatpak user applications org.example.Viewer [x86_64/stable]: version 3.0; requested unknown; origin example-remote",
        "  homebrew system development-tools example-tool@1.2: version 1.2.0; requested by-user; origin example/tap",
        "  rustup user language-runtimes stable-x86_64-unknown-linux-gnu: version 1.90.0; requested unknown; origin unknown",
        "  mise user language-runtimes go: version 1.25.1; requested unknown; origin unknown",
        "  python system language-runtimes python: version 3.14.1; requested unknown; origin unknown",
        "  node system language-runtimes node: version 24.2.0; requested unknown; origin unknown",
        "  user-services user services example-sync.timer: state enabled; preset disabled; definition local-file",
        "  config user configuration ~/.gitconfig: file",
        "  directories user unclassified ~/.config: directory (exclude with --exclude directories)",
        "  projects project projects <root-1>/Cargo.toml: manifest Cargo.toml",
    ] {
        assert!(
            rows.contains(&expected),
            "text has the row {expected:?}\n{text}"
        );
    }
    assert_scan_formats_agree(&text, &report);

    let coverage = report["coverage"].as_array().unwrap();
    let pairs: Vec<_> = coverage.iter().map(scan_pair).collect();
    assert_eq!(pairs, SCAN_PAIRS);
    for row in coverage {
        assert_eq!(row["status"], "complete", "{row}");
        assert_eq!(row["reasons"], serde_json::json!([]), "{row}");
        assert_eq!(row["withheld"], 0, "{row}");
    }
    assert_eq!(report["incomplete"], false);

    let items = report["items"].as_array().unwrap();
    let with_items: BTreeSet<_> = items.iter().map(scan_pair).collect();
    assert_eq!(with_items, SCAN_PAIRS.map(String::from).into());
    let classes: BTreeSet<_> = items
        .iter()
        .map(|item| {
            assert!(!item["source"].as_str().unwrap().is_empty(), "{item}");
            item["class"].as_str().unwrap()
        })
        .collect();
    let expected = [
        "applications",
        "configuration",
        "development-tools",
        "language-runtimes",
        "packages",
        "projects",
        "services",
        "unclassified",
    ];
    assert_eq!(classes, expected.into());

    let (_, second) = scan_json(root);
    assert_eq!(second["digest"], report["digest"]);
    assert_eq!(
        (snapshot_tree(&home), snapshot_tree(&root.join("work"))),
        before,
        "a scan leaves the home and working directories unchanged"
    );
}

#[cfg(unix)]
#[test]
fn test_scan_cli_failures_keep_other_results() {
    use serde_json::{Value, json};
    use std::collections::BTreeMap;

    let healthy_host = scan_host();
    let healthy_text = scan_stdout(healthy_host.path(), &[]);
    let (_, healthy) = scan_json(healthy_host.path());

    let host = scan_host();
    let root = host.path();
    scan_fake(root, "stub_bin", "rpm-ostree", "echo '{\"deployments\": ['");
    fs::remove_file(root.join("stub_bin/systemctl")).unwrap();
    // One byte more than a tool may print, after an answer that is valid on its own.
    scan_fake(
        root,
        "stub_bin",
        "node",
        &format!("{}; printf '%4194304s' ''", scan_print("v24.2.0")),
    );
    let mut broken = BTreeMap::from([
        ("rpm-ostree/system", ("failed", "malformed-output")),
        ("user-services/user", ("unsupported", "provider-missing")),
        ("node/system", ("partial", "output-limit")),
    ]);
    let denied = ScanDenied::new(root.join("flatpak-system"));
    if denied.is_some() {
        broken.insert("flatpak/system", ("failed", "access-denied"));
    }
    let text = scan_stdout(root, &[]);
    let (_, report) = scan_json(root);
    drop(denied);

    assert!(
        text.lines().nth(1).unwrap().starts_with("Incomplete: "),
        "{text}"
    );
    assert_eq!(report["incomplete"], true);
    assert_scan_formats_agree(&text, &report);
    for row in report["coverage"].as_array().unwrap() {
        if let Some((status, reason)) = broken.get(&*scan_pair(row)) {
            assert_eq!(row["status"], *status, "{row}");
            assert_eq!(row["reasons"], json!([reason]), "{row}");
        }
    }

    let other_rows = |report: &Value, section: &str| -> Vec<Value> {
        let mut rows = report[section].as_array().unwrap().clone();
        rows.retain(|row| !broken.contains_key(&*scan_pair(row)));
        rows
    };
    let other_lines = |text: &str, report: &Value, section: &str| -> Vec<String> {
        let heading = match section {
            "coverage" => "Coverage".into(),
            _ => format!("Items ({})", report["summary"]["items"]),
        };
        let mut rows = scan_text_rows(text, &heading);
        rows.retain(|row| {
            let words: Vec<_> = row.split_whitespace().take(2).collect();
            !broken.contains_key(&*words.join("/"))
        });
        rows.into_iter().map(str::to_owned).collect()
    };
    for section in ["coverage", "items"] {
        let expected = other_rows(&healthy, section);
        assert!(!expected.is_empty());
        assert_eq!(other_rows(&report, section), expected);
        assert_eq!(
            other_lines(&text, &report, section),
            other_lines(&healthy_text, &healthy, section)
        );
    }
}

#[cfg(unix)]
#[test]
fn test_scan_cli_private_marker_is_absent() {
    use serde_json::json;
    use std::os::unix::fs::symlink;

    let host = scan_host();
    let root = host.path();
    // The name of the home holds the marker already.
    let complain = "echo 'private-marker in stderr' >&2";
    scan_fake(root, "stub_bin", "node", &format!("{complain}; exit 1"));
    let units = json!([
        {"unit_file": "example-sync@private-marker.service", "state": "enabled", "preset": null},
    ]);
    let units = format!("{complain}; {}", scan_print(&units.to_string()));
    scan_fake(root, "stub_bin", "systemctl", &units);
    // A name that is not a package name is withheld.
    let deployments = json!({"deployments": [{
        "booted": true,
        "requested-packages": ["--private-marker"],
        "requested-local-packages": [],
        "requested-base-removals": [],
    }]});
    let deployments = scan_print(&deployments.to_string());
    scan_fake(root, "stub_bin", "rpm-ostree", &deployments);
    let receipt = json!({
        "installed_on_request": true,
        "homebrew_version": "private-marker",
        "source": {"tap": "example/tap", "path": "private-marker"},
    });
    scan_file(
        root,
        "homebrew/Cellar/example-tool@1.2/1.2.0/INSTALL_RECEIPT.json",
        &receipt.to_string(),
    );
    scan_file(root, "private-marker-home/.gitconfig", "private-marker");
    scan_file(root, "work/Cargo.toml", "private-marker");
    fs::create_dir(root.join("private-marker-toolchain")).unwrap();
    let link = root.join("rustup/toolchains/example-linked");
    symlink(root.join("private-marker-toolchain"), link).unwrap();

    for format in ["text", "json"] {
        let mut command = scan_command(root);
        command
            .env("EXAMPLE_TOKEN", "private-marker")
            .args(["--format", format]);
        let output = bounded_fixture_output(command);
        assert_eq!(output.status.code(), Some(0), "{}", outputs(&output));
        for (name, bytes) in [("stdout", &output.stdout), ("stderr", &output.stderr)] {
            let shown = String::from_utf8_lossy(bytes);
            assert!(
                !shown.contains("private-marker"),
                "{name} of the {format} report has no marker\n{shown}"
            );
            assert!(!shown.contains(root.to_str().unwrap()), "{shown}");
        }
    }

    // Each input was read, or the search above would prove nothing.
    let (_, report) = scan_json(root);
    for (pair, status, reasons) in [
        (
            "rpm-ostree/system",
            "partial",
            json!(["identifier-withheld"]),
        ),
        ("homebrew/system", "complete", json!([])),
        ("node/system", "partial", json!(["provider-error"])),
        (
            "user-services/user",
            "partial",
            json!(["identifier-withheld", "instance-withheld"]),
        ),
    ] {
        let rows = report["coverage"].as_array().unwrap();
        let row = rows.iter().find(|row| scan_pair(row) == pair).unwrap();
        assert_eq!(row["status"], status, "{row}");
        assert_eq!(row["reasons"], reasons, "{row}");
    }
    for (collector, name) in [
        ("homebrew", "example-tool@1.2"),
        ("rustup", "example-linked"),
        ("user-services", "example-sync@.service"),
        ("config", "~/.gitconfig"),
        ("projects", "<root-1>/Cargo.toml"),
    ] {
        let items = scan_rows(&report, "items", collector);
        assert!(
            items.iter().any(|item| item["name"] == name),
            "{collector} lists {name}"
        );
    }
}

#[cfg(unix)]
#[test]
fn test_scan_cli_selection() {
    use std::collections::BTreeSet;

    /// The pair whose collector makes this call.
    fn caller(call: &str) -> &'static str {
        match call.split(' ').next().unwrap() {
            "rpm-ostree" | "rpm" => "rpm-ostree/system",
            "flatpak" if call.contains("--system") => "flatpak/system",
            "flatpak" => "flatpak/user",
            "rustc" => "rustup/user",
            "python3" => "python/system",
            "node" => "node/system",
            "systemctl" => "user-services/user",
            _ => panic!("an unexpected call: {call}"),
        }
    }

    let host = scan_host();
    let root = host.path();
    scan_stdout(root, &[]);
    let callers: BTreeSet<_> = scan_calls(root).iter().map(|call| caller(call)).collect();
    assert_eq!(
        callers.len(),
        7,
        "every fake runs in a full scan: {callers:?}"
    );

    let exclude_all: Vec<_> = SCAN_PAIRS
        .iter()
        .flat_map(|pair| ["--exclude", pair])
        .collect();
    let every: BTreeSet<_> = SCAN_PAIRS.into();
    let without = |pairs: &[&str]| -> BTreeSet<&str> {
        let kept = every.iter().filter(|pair| !pairs.contains(pair));
        kept.copied().collect()
    };
    for (flags, included, excluded) in [
        (
            &["--include", "flatpak", "--include", "config"][..],
            BTreeSet::from(["flatpak/system", "flatpak/user", "config/user"]),
            BTreeSet::new(),
        ),
        (
            &["--exclude", "rpm-ostree", "--exclude", "node"],
            without(&["rpm-ostree/system", "node/system"]),
            BTreeSet::from(["rpm-ostree/system", "node/system"]),
        ),
        (
            &[
                "--include",
                "python",
                "--include",
                "node",
                "--exclude",
                "node",
            ],
            BTreeSet::from(["python/system"]),
            BTreeSet::from(["node/system"]),
        ),
        (
            &["--exclude", "flatpak/system"],
            without(&["flatpak/system"]),
            BTreeSet::from(["flatpak/system"]),
        ),
        (&exclude_all, BTreeSet::new(), every.clone()),
    ] {
        let text = scan_stdout(root, flags);
        let mut json_flags = vec!["--format", "json"];
        json_flags.extend(flags);
        let json = scan_stdout(root, &json_flags);
        let report: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_scan_formats_agree(&text, &report);

        let coverage = report["coverage"].as_array().unwrap();
        let pairs: Vec<_> = coverage.iter().map(scan_pair).collect();
        assert_eq!(pairs, SCAN_PAIRS, "{flags:?} keeps one row for each pair");
        for (pair, row) in SCAN_PAIRS.iter().zip(coverage) {
            let (status, reasons) = if excluded.contains(pair) {
                ("excluded", serde_json::json!(["excluded-by-request"]))
            } else if included.contains(pair) {
                ("complete", serde_json::json!([]))
            } else {
                ("excluded", serde_json::json!(["not-selected"]))
            };
            assert_eq!(row["status"], status, "{flags:?}: {row}");
            assert_eq!(row["reasons"], reasons, "{flags:?}: {row}");
        }
        assert_eq!(report["incomplete"], false, "{flags:?}");
        let with_items: BTreeSet<_> = report["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(scan_pair)
            .collect();
        assert!(with_items.iter().eq(&included), "{flags:?}: {with_items:?}");

        let expected: BTreeSet<_> = callers.intersection(&included).copied().collect();
        let ran: BTreeSet<_> = scan_calls(root).iter().map(|call| caller(call)).collect();
        assert_eq!(ran, expected, "{flags:?} runs only what it selects");
    }
}

#[cfg(unix)]
#[test]
fn test_scan_cli_invalid_input() {
    let host = scan_host();
    let root = host.path();
    let missing = root.join("private-marker-missing");
    let file = root.join("private-marker-file");
    fs::write(&file, "").unwrap();
    for (flags, message) in [
        (["--include", "example"], "expected NAME or NAME/SCOPE from"),
        (["--exclude", "example"], "expected NAME or NAME/SCOPE from"),
        (
            ["--exclude", "homebrew/user"],
            "expected NAME or NAME/SCOPE from",
        ),
        (["--root", missing.to_str().unwrap()], "scan.invalid-root"),
        (["--root", file.to_str().unwrap()], "scan.invalid-root"),
    ] {
        let mut command = scan_command(root);
        command.args(flags);
        let output = bounded_fixture_output(command);
        assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
        assert!(output.stdout.is_empty(), "{}", outputs(&output));
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{stderr}");
        assert!(!stderr.contains("private-marker"), "{stderr}");
        assert_eq!(scan_calls(root), [] as [String; 0], "nothing ran");
    }
}

/// A removed working directory is not a permission problem.
#[cfg(target_os = "linux")]
#[test]
fn test_scan_cli_removed_working_directory() {
    let host = scan_host();
    let root = host.path();
    let removed = root.join("removed");
    fs::create_dir(&removed).unwrap();
    let scan = scan_command(root);
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", "/bin/rmdir ../removed && exec \"$@\"", "sh"])
        .arg(scan.get_program())
        .args(scan.get_args())
        .args(["--include", "projects", "--format", "json"])
        .env_clear()
        .envs(
            scan.get_envs()
                .filter_map(|(name, value)| Some((name, value?))),
        )
        .current_dir(&removed)
        .stdin(Stdio::null());
    let output = bounded_fixture_output(command);
    assert!(output.status.success(), "{}", outputs(&output));
    assert!(!removed.exists(), "the directory is gone");
    let report = serde_json::from_slice(&output.stdout).expect("JSON report");
    let projects = scan_rows(&report, "coverage", "projects");
    assert_eq!(projects[0]["status"], "failed");
    assert_eq!(
        projects[0]["reasons"],
        serde_json::json!(["items-unreadable"]),
        "a removed directory is not a denied one"
    );
}

/// Every write to this device fails.
#[cfg(target_os = "linux")]
#[test]
fn test_scan_cli_output_error() {
    let host = scan_host();
    for format in ["text", "json"] {
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let output = scan_command(host.path())
            .args(["--format", format])
            .stdout(full)
            .output()
            .expect("run eidetic scan");
        assert_eq!(output.status.code(), Some(2), "{}", outputs(&output));
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.starts_with("scan.output-error"), "{stderr}");
        assert!(!stderr.contains("private-marker"), "{stderr}");
    }
}

#[cfg(unix)]
#[test]
fn test_scan_cli_never_runs_managers() {
    let host = scan_host();
    let root = host.path();
    let managers = [
        "brew", "mise", "rustup", "cargo", "rustc", "sudo", "dnf", "curl",
    ];
    for name in managers {
        // The compiler inside a toolchain logs as rustc too.
        scan_fake(root, "stub_bin", name, "echo manager >> \"$0.ran\"");
    }
    let ran = || -> Vec<_> {
        let marks = managers.map(|name| (name, root.join("stub_bin").join(format!("{name}.ran"))));
        let marks = marks.into_iter().filter(|(_, mark)| mark.exists());
        marks.map(|(name, _)| name).collect()
    };
    let (_, report) = scan_json(root);
    scan_stdout(root, &[]);
    assert_eq!(ran(), [] as [&str; 0], "a scan runs no manager");
    assert_eq!(report["summary"]["complete"], SCAN_PAIRS.len());

    // The fakes do record a call.
    for name in managers {
        let status = Command::new(root.join("stub_bin").join(name)).status();
        assert!(status.unwrap().success());
    }
    assert_eq!(ran(), managers);
}

#[test]
fn test_taxonomy_demo_reports_fedora() {
    let root = tempdir().expect("create empty demo working directory");
    let help = taxonomy_command(root.path())
        .arg("--help")
        .output()
        .expect("run eidetic help");
    assert!(help.status.success(), "eidetic help failed");
    let help = String::from_utf8(help.stdout).expect("UTF-8 help");
    for command in ["doctor", "init", "project", "scan", "sync", "taxonomy"] {
        assert!(
            help.lines()
                .any(|line| line.split_whitespace().next() == Some(command)),
            "eidetic help must list {command}"
        );
    }

    let json = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "json"])
        .output()
        .expect("run JSON taxonomy demo");
    assert!(json.status.success());
    assert!(json.stderr.is_empty());
    let output = String::from_utf8(json.stdout).expect("UTF-8 JSON");
    assert_eq!(output.lines().count(), 1, "JSON must be compact");
    let report: serde_json::Value = serde_json::from_str(&output).expect("JSON report");
    assert_eq!(report["schema_revision"], 1);
    let application = system_viewer(&report, "fedora-before");
    assert_eq!(application["class"], "applications");
    assert_eq!(application["source"], "flatpak");
    assert_eq!(application["scope"]["value"], "system");
    assert_eq!(application["ownership"]["state"], "unknown");

    let human = taxonomy_command(root.path())
        .args(["taxonomy", "demo"])
        .output()
        .expect("run default taxonomy demo");
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    let human = String::from_utf8(human.stdout).expect("UTF-8 text");
    assert!(human.lines().any(|line| {
        line.contains("batch=fedora-before")
            && line.contains("applications")
            && line.contains("org.example.Viewer")
            && line.contains("scope=system")
            && line.contains("source=flatpak")
            && line.contains("ownership=unknown")
    }));

    let invalid = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "xml"])
        .output()
        .expect("run taxonomy demo with unsupported format");
    assert_eq!(invalid.status.code(), Some(2));
    assert!(invalid.stdout.is_empty());
    assert!(!invalid.stderr.is_empty());
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}

#[test]
fn test_taxonomy_classes_preserve_unknowns() {
    let root = tempdir().expect("create empty demo working directory");
    let json = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "json"])
        .output()
        .expect("run JSON taxonomy demo");
    assert!(json.status.success());
    assert!(json.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).expect("JSON report");
    let rows = report["rows"].as_array().expect("report rows");
    let classes = [
        "system-foundation",
        "hardware-capabilities",
        "packages",
        "language-runtimes",
        "development-tools",
        "applications",
        "configuration",
        "shell-environment",
        "identity-references",
        "agent-infrastructure",
        "services",
        "projects",
        "developer-data",
        "preferences",
        "ephemeral-state",
        "unclassified",
    ];
    assert!(
        classes
            .iter()
            .all(|class| rows.iter().any(|row| row["class"] == *class)),
        "demo must cover all taxonomy classes"
    );

    let fedora = |name: &str| {
        rows.iter()
            .find(|row| row["batch"] == "fedora-before" && row["name"] == name)
            .unwrap_or_else(|| panic!("missing synthetic Fedora row {name}"))
    };
    let application = system_viewer(&report, "fedora-before");
    let hardware = fedora("virtualization");
    let preference = fedora("theme");
    let recovery = fedora("recovery-tool");
    let cache = fedora("preview-cache");
    let package = fedora("example-overlay");
    assert_eq!(application["utilization"]["state"], "unknown");
    assert_eq!(hardware["utilization"]["state"], "known-absent");
    assert_eq!(preference["utilization"]["state"], "observed");
    assert_eq!(preference["utilization"]["value"], 0);
    assert_eq!(recovery["importance"]["value"], "high");
    assert_eq!(recovery["utilization"]["value"], 1);
    assert_eq!(cache["importance"]["value"], "low");
    assert_eq!(cache["utilization"]["value"], 100);
    assert_eq!(cache["removal_authority"]["state"], "unknown");
    assert_eq!(package["requested_package"]["value"], true);
    assert_eq!(package["dependency_status"]["state"], "unknown");
    assert_eq!(package["ownership"]["state"], "unknown");
    assert_eq!(package["source"], "rpm-ostree");
    assert_eq!(package["outcome"], "captured");

    let human = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "text"])
        .output()
        .expect("run text taxonomy demo");
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    let human = String::from_utf8(human.stdout).expect("UTF-8 text");
    for class in classes {
        assert!(
            human
                .lines()
                .any(|line| line.contains(&format!(" | {class} | ")))
        );
    }
    for (name, usage) in [
        ("org.example.Viewer", "unknown"),
        ("virtualization", "known-absent"),
        ("theme", "0"),
    ] {
        assert!(human.lines().any(|line| {
            line.contains(&format!(" | {name} | "))
                && line.contains("batch=fedora-before")
                && (name != "org.example.Viewer" || line.contains("scope=system"))
                && line.contains(&format!("utilization={usage}"))
        }));
    }
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}

#[test]
fn test_taxonomy_upgrade_keeps_key() {
    let root = tempdir().expect("create empty demo working directory");
    let json = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "json"])
        .output()
        .expect("run JSON taxonomy demo");
    assert!(json.status.success());
    assert!(json.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).expect("JSON report");
    let before = system_viewer(&report, "fedora-before");
    let after = system_viewer(&report, "fedora-after");
    assert_eq!(before["version"]["value"], "1.0.0");
    assert_eq!(after["version"]["value"], "1.1.0");
    let component = serde_json::json!({"class": "applications", "name": "org.example.Viewer"});
    let key = serde_json::json!({
        "component": component,
        "target": "fedora-workstation",
        "scope": {"kind": "system"},
        "provider": "flatpak",
        "slot": "viewer-primary",
    });
    assert_eq!(before["component_id"], component);
    assert_eq!(after["component_id"], component);
    assert_eq!(before["installation_key"], key);
    assert_eq!(after["installation_key"], key);

    let human = taxonomy_command(root.path())
        .args(["taxonomy", "demo"])
        .output()
        .expect("run text taxonomy demo");
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    let human = String::from_utf8(human.stdout).expect("UTF-8 text");
    for (batch, version) in [("fedora-before", "1.0.0"), ("fedora-after", "1.1.0")] {
        assert!(human.lines().any(|line| {
            line.contains(" | org.example.Viewer | ")
                && line.contains(&format!("batch={batch}"))
                && line.contains(&format!("version={version}"))
                && line.contains(
                    "installation=applications/org.example.Viewer@fedora-workstation/system/flatpak/viewer-primary",
                )
        }));
    }
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}

#[test]
fn test_taxonomy_parallel_installs() {
    let root = tempdir().expect("create empty demo working directory");
    let json = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "json"])
        .output()
        .expect("run JSON taxonomy demo");
    assert!(json.status.success());
    assert!(json.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).expect("JSON report");
    let rows = report["rows"].as_array().expect("report rows");
    let installs: Vec<_> = rows
        .iter()
        .filter(|row| row["batch"] == "fedora-before" && row["name"] == "org.example.Viewer")
        .collect();
    assert_eq!(
        installs.len(),
        4,
        "demo must retain all parallel and unresolved Fedora observations"
    );
    let component = serde_json::json!({"class": "applications", "name": "org.example.Viewer"});
    let resolved = [
        ("system", None, "viewer-primary"),
        ("user", Some("demo-user"), "viewer-primary"),
        ("user", Some("demo-user"), "viewer-parallel"),
    ];
    for (kind, principal, slot) in resolved {
        let scope = match principal {
            Some(principal) => serde_json::json!({"kind": kind, "principal": principal}),
            None => serde_json::json!({"kind": kind}),
        };
        let key = serde_json::json!({
            "component": component,
            "target": "fedora-workstation",
            "scope": scope,
            "provider": "flatpak",
            "slot": slot,
        });
        assert_eq!(
            installs
                .iter()
                .filter(|row| row["installation_key"] == key && row["scope"]["value"] == kind)
                .count(),
            1,
            "missing or repeated installation key {key}",
        );
    }
    let unresolved = installs
        .iter()
        .find(|row| row["installation_key"].is_null())
        .expect("unresolved observation");
    assert_eq!(unresolved["identity_status"], "unresolved");
    assert_eq!(unresolved["component_id"], component);
    assert_eq!(unresolved["scope"]["value"], "user");
    assert_eq!(unresolved["scope_principal"]["value"], "demo-user");
    assert_eq!(unresolved["installation_slot"]["state"], "unknown");

    let human = taxonomy_command(root.path())
        .args(["taxonomy", "demo"])
        .output()
        .expect("run default taxonomy demo");
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    let human = String::from_utf8(human.stdout).expect("UTF-8 text");
    let rows: Vec<_> = human
        .lines()
        .filter(|line| {
            line.contains(" | org.example.Viewer | ") && line.contains("batch=fedora-before")
        })
        .collect();
    assert_eq!(rows.len(), 4);
    for (kind, principal, slot) in resolved {
        let scope = principal.map_or_else(
            || kind.to_owned(),
            |principal| format!("{kind}/{principal}"),
        );
        let key = format!(
            "installation=applications/org.example.Viewer@fedora-workstation/{scope}/flatpak/{slot}"
        );
        assert!(rows.iter().any(|row| row.ends_with(&key)), "missing {key}");
    }
    assert!(
        rows.iter()
            .any(|row| row.ends_with("installation=unresolved"))
    );
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}

#[test]
fn test_taxonomy_relationships_show_gaps() {
    let root = tempdir().expect("create empty demo working directory");
    let json = taxonomy_command(root.path())
        .args(["taxonomy", "demo", "--format", "json"])
        .output()
        .expect("run JSON taxonomy demo");
    assert!(json.status.success());
    assert!(json.stderr.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).expect("JSON report");
    let graph = report["relationships"]
        .as_array()
        .and_then(|graphs| {
            graphs
                .iter()
                .find(|graph| graph["batch"] == "fedora-before")
        })
        .expect("demo must include the Fedora installation relationships");
    let rows = report["rows"].as_array().expect("report rows");
    let key = |name| {
        &rows
            .iter()
            .find(|row| {
                row["batch"] == "fedora-before"
                    && row["name"] == name
                    && row["scope"]["value"] == "system"
            })
            .expect("relationship endpoint")["installation_key"]
    };
    let viewer = key("org.example.Viewer");
    let overlay = key("example-overlay");
    assert!(viewer.is_object());
    assert!(overlay.is_object());
    assert_eq!(
        graph["edges"],
        serde_json::json!([
            {"kind": "depends-on", "installation": viewer, "dependency": overlay},
            {"kind": "requires", "installation": viewer, "capability": "document-preview"},
            {"kind": "requires", "installation": viewer, "capability": "offline-index"},
            {"kind": "provides", "installation": overlay, "capability": "document-preview"}
        ])
    );
    assert_eq!(
        graph["capabilities"],
        serde_json::json!([
            {
                "id": "document-preview",
                "acceptance_check": {"status": "named", "name": "preview-roundtrip"},
                "provider_status": "unverified",
                "providers": [{"installation": overlay, "status": "unverified"}]
            },
            {
                "id": "offline-index",
                "acceptance_check": {"status": "missing-check"},
                "provider_status": "missing-provider",
                "providers": []
            }
        ])
    );

    let human = taxonomy_command(root.path())
        .args(["taxonomy", "demo"])
        .output()
        .expect("run text taxonomy demo");
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    let human = String::from_utf8(human.stdout).expect("UTF-8 text");
    let viewer = "applications/org.example.Viewer@fedora-workstation/system/flatpak/viewer-primary";
    let overlay = "packages/example-overlay@fedora-workstation/system/rpm-ostree/overlay";
    for expected in [
        format!("edge | fedora-before | depends-on | {viewer} | {overlay}"),
        format!("edge | fedora-before | requires | {viewer} | document-preview"),
        format!("edge | fedora-before | requires | {viewer} | offline-index"),
        format!("edge | fedora-before | provides | {overlay} | document-preview"),
        "capability | fedora-before | document-preview | check=preview-roundtrip | providers=unverified".to_owned(),
        format!("provider | fedora-before | document-preview | {overlay} | unverified"),
        "capability | fedora-before | offline-index | check=missing-check | providers=missing-provider".to_owned(),
    ] {
        assert!(human.lines().any(|line| line == expected), "missing {expected}");
    }
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}

#[test]
fn test_taxonomy_cross_platform_is_read_only() {
    use serde_json::Value;

    let run = |format, marker| {
        let root = tempdir().expect("create isolated demo root");
        fs::create_dir(root.path().join("home")).unwrap();
        fs::write(root.path().join("home/control.txt"), "demo fixture control").unwrap();
        let before = snapshot_tree(root.path());
        let output = taxonomy_command(root.path())
            .args(["taxonomy", "demo", "--format", format])
            .env("EIDETIC_TAXONOMY_FIXTURE_MARKER", marker)
            .output()
            .expect("run isolated taxonomy demo");
        assert_eq!(output.status.code(), Some(0));
        assert!(output.stderr.is_empty());
        assert_eq!(snapshot_tree(root.path()), before);
        String::from_utf8(output.stdout).unwrap()
    };
    let json = run("json", "inert-marker-one");
    assert_eq!(json, run("json", "inert-marker-two"));
    let text = run("text", "inert-marker-one");
    assert_eq!(text, run("text", "inert-marker-two"));
    for report in [&json, &text] {
        assert!(!report.contains("inert-marker-"));
        assert!(!report.contains("demo fixture control"));
    }
    let report: Value = serde_json::from_str(&json).unwrap();
    let rows = report["rows"].as_array().unwrap();
    let version_rows: Vec<_> = rows
        .iter()
        .filter(|row| row["comparison"]["field"] == "version")
        .collect();
    assert!(
        !version_rows.is_empty(),
        "demo must compare observed versions"
    );
    for row in version_rows {
        assert_eq!(
            row["comparison"]["value"], row["version"],
            "version evidence about {} must agree",
            row["name"]
        );
    }
    let mac: Vec<_> = rows
        .iter()
        .filter(|row| row["platform"] == "macos")
        .collect();
    assert_eq!(
        mac.len(),
        4,
        "demo must include the synthetic macOS observations"
    );
    assert_eq!(rows.len(), 24);
    assert_eq!(
        rows.iter()
            .filter(|row| row["platform"] == "fedora")
            .count(),
        20
    );
    let mac_row = |name| *mac.iter().find(|row| row["name"] == name).unwrap();
    let viewer = system_viewer(&report, "macos-current");
    let brew = mac_row("brew-preview");
    let native = mac_row("native-preview");
    let release = mac_row("macos");
    let component = serde_json::json!({"class":"applications", "name":"org.example.Viewer"});
    assert_eq!(viewer["component_id"], component);
    assert_eq!(viewer["portability"]["value"], "cross-target");
    assert_eq!(viewer["ownership"]["state"], "unknown");
    assert_eq!(
        viewer["installation_key"],
        serde_json::json!({
            "component": component, "target": "macos-workstation", "scope": {"kind": "system"},
            "provider": "native-app", "slot": "viewer-primary"
        })
    );
    let fedora = system_viewer(&report, "fedora-after");
    assert_eq!(fedora["component_id"], viewer["component_id"]);
    assert_ne!(fedora["installation_key"], viewer["installation_key"]);
    assert_eq!(brew["class"], "development-tools");
    assert_eq!(brew["source"], "homebrew");
    assert_eq!(native["class"], "development-tools");
    assert_eq!(native["source"], "native-tool");
    assert_eq!(release["class"], "system-foundation");
    assert_eq!(release["identity_status"], "unresolved");
    assert!(release["installation_key"].is_null());

    let graphs = report["relationships"].as_array().unwrap();
    assert_eq!(graphs.len(), 3);
    assert_eq!(
        graphs[0],
        serde_json::json!({"batch":"fedora-after","coverage":"uncollected","edges":[],"capabilities":[]})
    );
    for graph in &graphs[1..] {
        assert_eq!(graph["coverage"], "observed");
    }
    let graph = graphs
        .iter()
        .find(|graph| graph["batch"] == "macos-current")
        .unwrap();
    let viewer = &viewer["installation_key"];
    let brew = &brew["installation_key"];
    let native = &native["installation_key"];
    assert_eq!(
        graph["edges"],
        serde_json::json!([
            {"kind":"depends-on", "installation":viewer, "dependency":native},
            {"kind":"requires", "installation":viewer, "capability":"document-preview"},
            {"kind":"requires", "installation":viewer, "capability":"workspace-search"},
            {"kind":"provides", "installation":brew, "capability":"document-preview"},
            {"kind":"provides", "installation":native, "capability":"document-preview"},
            {"kind":"provides", "installation":native, "capability":"workspace-search"},
        ])
    );
    assert_eq!(
        graph["capabilities"],
        serde_json::json!([
            {
                "id":"document-preview", "acceptance_check":{"status":"named","name":"preview-roundtrip"},
                "provider_status":"unverified",
                "providers":[{"installation":brew,"status":"unverified"},{"installation":native,"status":"unverified"}]
            },
            {
                "id":"workspace-search", "acceptance_check":{"status":"missing-check"},
                "provider_status":"unverified", "providers":[{"installation":native,"status":"unverified"}]
            }
        ])
    );
    assert_taxonomy_text_matches_json(&text, &report);

    // Exercise reserved observed labels without changing the embedded fixtures.
    let mut reserved = report.clone();
    for (field, value) in [("ownership", "unknown"), ("mutability", "known-absent")] {
        reserved["rows"][0][field] = serde_json::json!({"state":"observed","value":value});
    }
    reserved["relationships"][1]["capabilities"][1]["acceptance_check"] =
        serde_json::json!({"status":"named","name":"missing-check"});
    let quoted = text
        .replacen("ownership=unknown", r#"ownership="unknown""#, 1)
        .replacen("mutability=unknown", r#"mutability="known-absent""#, 1)
        .replacen("check=missing-check", r#"check="missing-check""#, 1);
    assert_taxonomy_text_matches_json(&quoted, &reserved);
}

fn assert_taxonomy_text_matches_json(text: &str, report: &serde_json::Value) {
    use serde_json::Value;

    fn label(value: &Value) -> String {
        value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned)
    }

    fn evidence(value: &Value) -> String {
        match value["state"].as_str().expect("evidence state") {
            "observed" => match value["value"].as_str() {
                Some("unknown" | "known-absent") => value["value"].to_string(),
                _ => label(&value["value"]),
            },
            "known-absent" => "known-absent".to_owned(),
            "unknown" => "unknown".to_owned(),
            state => panic!("unexpected evidence state {state}"),
        }
    }

    fn installation(key: &Value) -> String {
        if key.is_null() {
            return "unresolved".to_owned();
        }
        let scope = &key["scope"];
        let kind = label(&scope["kind"]);
        let scope = match scope["principal"].as_str() {
            Some(principal) => format!("{kind}/{principal}"),
            None => kind,
        };
        format!(
            "{}/{}@{}/{scope}/{}/{}",
            label(&key["component"]["class"]),
            label(&key["component"]["name"]),
            label(&key["target"]),
            label(&key["provider"]),
            label(&key["slot"])
        )
    }

    let mut lines = text.lines();
    assert_eq!(
        lines.next().unwrap(),
        format!("Taxonomy demo (schema {})", report["schema_revision"])
    );
    for row in report["rows"].as_array().unwrap() {
        let line = lines.next().expect("matching observation line");
        let mut columns = line.split(" | ");
        for field in ["platform", "class", "name"] {
            assert_eq!(columns.next().unwrap(), label(&row[field]));
        }
        for (key, value) in [
            ("scope", evidence(&row["scope"])),
            ("source", label(&row["source"])),
            ("ownership", evidence(&row["ownership"])),
            ("outcome", label(&row["outcome"])),
        ]
        .into_iter()
        .chain(
            [
                "portability",
                "mutability",
                "sensitivity",
                "reproduction_strategy",
                "importance",
                "utilization",
                "lifecycle",
                "requested_package",
                "dependency_status",
                "removal_authority",
            ]
            .map(|key| (key, evidence(&row[key]))),
        ) {
            assert_eq!(columns.next().unwrap(), format!("{key}={value}"));
        }
        assert_eq!(
            columns.next().unwrap(),
            format!(
                "compare.{}={}",
                label(&row["comparison"]["field"]),
                evidence(&row["comparison"]["value"])
            )
        );
        assert_eq!(
            columns.next().unwrap(),
            format!("batch={}", label(&row["batch"]))
        );
        assert_eq!(
            columns.next().unwrap(),
            format!(
                "component={}/{}",
                label(&row["component_id"]["class"]),
                label(&row["component_id"]["name"])
            )
        );
        for key in [
            "target",
            "scope_principal",
            "installation_slot",
            "version",
            "content_hash",
            "captured_at",
        ] {
            assert_eq!(
                columns.next().unwrap(),
                format!("{key}={}", evidence(&row[key]))
            );
        }
        let key = &row["installation_key"];
        assert_eq!(
            row["identity_status"],
            if key.is_null() {
                "unresolved"
            } else {
                "resolved"
            }
        );
        assert_eq!(
            columns.next().unwrap(),
            format!("installation={}", installation(key))
        );
        assert_eq!(columns.next(), None);
    }
    for graph in report["relationships"].as_array().unwrap() {
        let batch = label(&graph["batch"]);
        assert_eq!(
            lines.next().unwrap(),
            format!(
                "relationships | {batch} | coverage={}",
                label(&graph["coverage"])
            )
        );
        for edge in graph["edges"].as_array().unwrap() {
            let kind = label(&edge["kind"]);
            let from = installation(&edge["installation"]);
            let to = match kind.as_str() {
                "depends-on" => installation(&edge["dependency"]),
                "requires" | "provides" => label(&edge["capability"]),
                _ => panic!("unexpected relationship {kind}"),
            };
            assert_eq!(
                lines.next().unwrap(),
                format!("edge | {batch} | {kind} | {from} | {to}")
            );
        }
        for capability in graph["capabilities"].as_array().unwrap() {
            let id = label(&capability["id"]);
            let check = &capability["acceptance_check"];
            let check = match check["status"].as_str() {
                Some("named") if check["name"] == "missing-check" => check["name"].to_string(),
                Some("named") => label(&check["name"]),
                Some("missing-check") => "missing-check".to_owned(),
                status => panic!("unexpected acceptance check {status:?}"),
            };
            let providers = label(&capability["provider_status"]);
            assert_eq!(
                lines.next().unwrap(),
                format!("capability | {batch} | {id} | check={check} | providers={providers}")
            );
            for candidate in capability["providers"].as_array().unwrap() {
                let key = installation(&candidate["installation"]);
                assert_eq!(candidate["status"], "unverified");
                assert_eq!(
                    lines.next().unwrap(),
                    format!("provider | {batch} | {id} | {key} | unverified")
                );
            }
        }
    }
    assert_eq!(lines.next(), None, "text contained extra rows");
}

/// The only git Command constructor in this file: ignores inherited repo-local
/// variables, reads `global_config` as its only global config, never prompts.
fn scrubbed_git(dir: &Path, global_config: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir);
    for name in FIXTURE_GIT_LOCAL_ENV_VARS {
        cmd.env_remove(name);
    }
    cmd.env("GIT_CONFIG_GLOBAL", global_config)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .stdin(Stdio::null());
    cmd
}

#[test]
fn test_fixture_commands_stop_git_discovery_at_the_temp_dir() {
    let ceiling = std::env::temp_dir();
    let global = ceiling.join("unused-gitconfig");
    for cmd in [eidetic_command("eidetic"), scrubbed_git(&ceiling, &global)] {
        let value = cmd
            .get_envs()
            .find(|(name, _)| *name == "GIT_CEILING_DIRECTORIES")
            .and_then(|(_, value)| value);
        assert_eq!(value, Some(ceiling.as_os_str()), "{:?}", cmd.get_program());
    }
}

/// Runs a fixture git step and panics with its args and stderr if it fails.
fn run_checked(mut cmd: Command, args: &[&str]) -> Output {
    let out = cmd
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("fixture step `git {}` did not start: {e}", args.join(" ")));
    assert!(
        out.status.success(),
        "fixture step `git {}` failed ({}): {}",
        args.join(" "),
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// Hermetic git runner for fixtures, with its own gitconfig (test identity, no signing).
struct GitFixture {
    _home: tempfile::TempDir,
    gitconfig: PathBuf,
}

impl GitFixture {
    fn new() -> Self {
        let home = tempdir().expect("create fixture gitconfig dir");
        let gitconfig = home.path().join("gitconfig");
        fs::write(&gitconfig, FIXTURE_GITCONFIG).expect("write fixture gitconfig");
        Self {
            _home: home,
            gitconfig,
        }
    }

    fn cmd(&self, dir: &Path) -> Command {
        scrubbed_git(dir, &self.gitconfig)
    }

    fn run(&self, dir: &Path, args: &[&str]) {
        run_checked(self.cmd(dir), args);
    }

    fn output(&self, dir: &Path, args: &[&str]) -> String {
        let out = run_checked(self.cmd(dir), args);
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}

#[test]
fn test_cli_e2e_init_and_sync_lifecycle() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let proj = tempdir().unwrap();

    // 1. Run `eidetic init` with --path
    let init_status = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &proj.path().to_string_lossy(),
            "--type",
            "rust",
        ])
        .status()
        .expect("eidetic init execution");
    assert!(init_status.success(), "eidetic init must succeed");

    // Verify state.json was created
    let state_file = proj.path().join(".eidetic/state.json");
    assert!(
        state_file.exists(),
        ".eidetic/state.json must be created by init"
    );
    let state_content = fs::read_to_string(&state_file).unwrap();
    assert!(state_content.contains("\"version\": 3"));
    assert!(state_content.contains(".gitconfig"));
    assert!(state_content.contains("mise.toml"));

    // 2. Run `eidetic sync status` - all managed files must be InSync
    let status_output = eidetic_command(bin)
        .current_dir(proj.path())
        .args(["sync", "status"])
        .output()
        .expect("eidetic sync status execution");
    assert!(status_output.status.success());
    let stdout = String::from_utf8_lossy(&status_output.stdout);
    assert!(
        stdout.contains(".gitconfig: In Sync"),
        "Output was: {stdout}"
    );
    assert!(
        stdout.contains("mise.toml: In Sync"),
        "Output was: {stdout}"
    );

    // 3. Edit local file
    let loc_mise = proj.path().join("mise.toml");
    fs::write(&loc_mise, "# Locally modified\n[tools]\nrust = '1.99'\n").unwrap();

    let status_output2 = eidetic_command(bin)
        .current_dir(proj.path())
        .args(["sync", "status"])
        .output()
        .expect("eidetic sync status execution");
    assert_status_exit(&status_output2, 1, "mise.toml: Locally Modified");
    let stdout2 = String::from_utf8_lossy(&status_output2.stdout);
    assert!(
        stdout2.contains(".gitconfig: In Sync"),
        "Output was: {stdout2}"
    );
}

#[test]
fn test_sync_status_crlf_only_change_in_sync() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let proj = tempdir().unwrap();

    let init = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &proj.path().to_string_lossy(),
            "--type",
            "rust",
        ])
        .output()
        .expect("eidetic init execution");
    assert!(
        init.status.success(),
        "eidetic init must succeed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let status = || -> String {
        let mut cmd = eidetic_command(bin);
        cmd.current_dir(proj.path())
            .args(["sync", "status"])
            .stdin(Stdio::null());
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            cmd.env_remove(name);
        }
        let out = cmd.output().expect("eidetic sync status execution");
        String::from_utf8_lossy(&out.stdout).to_string()
    };

    let gitconfig = proj.path().join(".gitconfig");
    let lf = fs::read_to_string(&gitconfig).unwrap();
    assert!(
        lf.contains('\n') && !lf.contains('\r'),
        "precondition: init writes .gitconfig with LF line endings"
    );
    let crlf = lf.replace('\n', "\r\n");
    fs::write(&gitconfig, &crlf).unwrap();
    let stdout = status();
    assert!(
        stdout.contains(".gitconfig: In Sync"),
        "a CRLF-only rewrite must stay In Sync. Output was: {stdout}"
    );

    // Negative control: a real edit to one line of the CRLF file is drift.
    fs::write(&gitconfig, crlf.replacen("\r\n", " ; edited\r\n", 1)).unwrap();
    let stdout = status();
    assert!(
        stdout.contains(".gitconfig: Locally Modified"),
        "an edited CRLF file must be Locally Modified. Output was: {stdout}"
    );
}

#[test]
fn test_cli_project_init_and_doctor_host_flags() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let proj = tempdir().unwrap();

    // Verify `eidetic project init <path>` subcommand syntax works
    let init_status = eidetic_command(bin)
        .args([
            "project",
            "init",
            &proj.path().to_string_lossy(),
            "--type",
            "node",
        ])
        .status()
        .expect("eidetic project init execution");
    assert!(init_status.success(), "eidetic project init must succeed");
    assert!(proj.path().join(".eidetic/state.json").exists());

    // Verify `eidetic doctor --host` executes
    let doctor_output = eidetic_command(bin)
        .args(["doctor", "--host"])
        .output()
        .expect("eidetic doctor --host execution");
    let code = doctor_output.status.code().unwrap_or(-1);
    // Exit code must be either 0, 1 (warnings), or 2 (critical security failed)
    assert!(
        code == 0 || code == 1 || code == 2,
        "doctor --host returned unexpected exit code {code}"
    );
}

#[test]
fn test_doctor_critical_security_exit_code_2_and_negative_control() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let fake_home = tempdir().unwrap();

    // Run doctor in an isolated environment missing allowed_signers
    let doctor_output = eidetic_command(bin)
        .args(["doctor", "--host"])
        .env("HOME", fake_home.path())
        .env("XDG_CONFIG_HOME", fake_home.path().join(".config"))
        .env("GIT_CONFIG_GLOBAL", fake_home.path().join(".gitconfig"))
        .output()
        .expect("eidetic doctor execution");

    // Per docs/SPECIFICATION.md:80, missing allowed signers must exit 2
    assert_eq!(
        doctor_output.status.code(),
        Some(2),
        "doctor must exit 2 on critical security invariant failure (missing allowed_signers)"
    );

    // Negative control: satisfy the critical security invariants
    let config_dir = fake_home.path().join(".config");
    fs::create_dir_all(config_dir.join("git")).unwrap();
    fs::write(
        config_dir.join("git/allowed_signers"),
        ed25519_signer_line("alice@example.com"),
    )
    .unwrap();

    // Configure git signing in isolated environment: the global config the eidetic
    // binary reads under HOME=<fake home> (pinned below so both sides use one file)
    let home_gitconfig = fake_home.path().join(".gitconfig");
    run_checked(
        scrubbed_git(fake_home.path(), &home_gitconfig),
        &["config", "--global", "gpg.format", "ssh"],
    );
    run_checked(
        scrubbed_git(fake_home.path(), &home_gitconfig),
        &["config", "--global", "commit.gpgsign", "true"],
    );

    let doctor_fixed = eidetic_command(bin)
        .args(["doctor", "--host"])
        .env("HOME", fake_home.path())
        .env("XDG_CONFIG_HOME", &config_dir)
        .env("GIT_CONFIG_GLOBAL", &home_gitconfig)
        .output()
        .expect("eidetic doctor execution");

    assert_ne!(
        doctor_fixed.status.code(),
        Some(2),
        "doctor must NOT exit 2 once critical security invariants are satisfied"
    );
}

/// Encodes runtime-built SSH wire bytes for a signer fixture.
fn signer_line(principal: &str, key_type: &str, blob: &[u8]) -> String {
    format!("{principal} {key_type} {}\n", Base64::encode_string(blob))
}

/// Builds an Ed25519 wire blob using synthetic key bytes.
fn ed25519_blob(key: [u8; 32]) -> Vec<u8> {
    let mut blob = b"\0\0\0\x0bssh-ed25519\0\0\0\x20".to_vec();
    blob.extend_from_slice(&key);
    blob
}

/// Creates a structurally valid signer line from a synthetic key.
fn ed25519_signer_line(principal: &str) -> String {
    signer_line(principal, "ssh-ed25519", &ed25519_blob([7; 32]))
}

/// An isolated home with the host doctor's signing prerequisites satisfied.
#[cfg(unix)]
struct DoctorHome {
    _dir: tempfile::TempDir,
    home: PathBuf,
    config: PathBuf,
    gitconfig: PathBuf,
    bin: PathBuf,
}

#[cfg(unix)]
impl DoctorHome {
    fn new() -> Self {
        let dir = tempdir().unwrap();
        let home = dir.path().to_path_buf();
        #[cfg(target_os = "macos")]
        let config = home.join("Library/Application Support");
        #[cfg(not(target_os = "macos"))]
        let config = home.join(".config");
        let gitconfig = home.join(".gitconfig");
        let bin = home.join("bin");
        fs::create_dir_all(config.join("git")).unwrap();
        fs::create_dir_all(config.join("agents")).unwrap();
        fs::create_dir(&bin).unwrap();
        fs::write(
            config.join("git/allowed_signers"),
            ed25519_signer_line("alice@example.com"),
        )
        .unwrap();
        fs::write(config.join("agents/AGENTS.md"), "# Fixture agents\n").unwrap();
        for (key, value) in [("gpg.format", "ssh"), ("commit.gpgsign", "true")] {
            run_checked(
                scrubbed_git(&home, &gitconfig),
                &["config", "--global", key, value],
            );
        }
        let git = which::which("git").expect("git not found on PATH");
        std::os::unix::fs::symlink(git, bin.join("git")).unwrap();
        Self {
            _dir: dir,
            home,
            config,
            gitconfig,
            bin,
        }
    }

    fn with_tool_shims(&self, tools: &[&str]) {
        use std::os::unix::fs::PermissionsExt;
        for tool in tools {
            let path = self.bin.join(tool);
            fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    fn without_git(&self) {
        fs::remove_file(self.bin.join("git")).unwrap();
    }

    fn doctor(&self, args: &[&str]) -> Output {
        let mut command = eidetic_command(env!("CARGO_BIN_EXE_eidetic"));
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            command.env_remove(name);
        }
        command
            .args(args)
            .current_dir(&self.home)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", &self.config)
            .env("GIT_CONFIG_GLOBAL", &self.gitconfig)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("PATH", &self.bin)
            .env("NO_COLOR", "1")
            .stdin(Stdio::null())
            .output()
            .expect("run doctor")
    }
}

#[cfg(unix)]
const DOCTOR_OPTIONAL_TOOLS: [&str; 5] = ["cargo", "zig", "gitleaks", "mise", "podman"];

enum ExitDiagnostic {
    Clean(Option<&'static str>),
    Stderr(&'static [&'static str]),
}

struct ExitCase {
    command: &'static str,
    label: &'static str,
    code: i32,
    diagnostic: ExitDiagnostic,
    run: fn() -> Output,
}

fn with_exit_project(
    run: impl FnOnce(&Path, &dyn Fn(&Path, &[&str]) -> Output) -> Output,
) -> Output {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    run(&project, &eidetic)
}

fn run_exit_init(project: &Path, eidetic: &dyn Fn(&Path, &[&str]) -> Output) -> Output {
    eidetic(
        project,
        &[
            "init",
            "--path",
            project.to_str().unwrap(),
            "--type",
            "rust",
        ],
    )
}

fn introduce_exit_table_conflict(project: &Path) {
    append_to(&project.join(".gitignore"), "\nlocal_exit_table/\n");
    append_to(
        &project.join(GITIGNORE_TEMPLATE),
        "\nupstream_exit_table/\n",
    );
}

#[test]
fn test_exit_contract_table() {
    use std::collections::{BTreeMap, BTreeSet};

    const REACHABLE: &[(&str, &[i32])] = &[
        #[cfg(unix)]
        ("doctor", &[0, 1, 2]),
        #[cfg(not(unix))]
        ("doctor", &[2]),
        ("sync status", &[0, 1, 2]),
        ("sync pull", &[0, 1, 2]),
        ("sync push", &[0, 1, 2]),
        ("sync resolve", &[0, 2]),
        ("init", &[0, 2]),
        ("cli", &[0, 2]),
    ];
    const CORRUPT_STATE: &[&str] = &["state.json", "corrupt"];

    let rows = [
        #[cfg(unix)]
        ExitCase {
            command: "doctor",
            label: "healthy host",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(Some("All required baselines verified")),
            run: || DoctorHome::new().doctor(&["doctor", "--host"]),
        },
        #[cfg(unix)]
        ExitCase {
            command: "doctor",
            label: "missing canonical agents file",
            code: 1,
            diagnostic: ExitDiagnostic::Stderr(&["Doctor found warnings that need attention."]),
            run: || {
                let home = DoctorHome::new();
                fs::remove_file(home.config.join("agents/AGENTS.md")).unwrap();
                home.doctor(&["doctor", "--host"])
            },
        },
        #[cfg(unix)]
        ExitCase {
            command: "doctor",
            label: "missing trusted signers",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&[
                "Doctor detected critical security invariant failure(s).",
            ]),
            run: || {
                let home = DoctorHome::new();
                fs::remove_file(home.config.join("git/allowed_signers")).unwrap();
                home.doctor(&["doctor", "--host"])
            },
        },
        ExitCase {
            command: "doctor",
            label: "unsupported output format",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["invalid value 'yaml'"]),
            run: || {
                eidetic_command(env!("CARGO_BIN_EXE_eidetic"))
                    .args(["doctor", "--format", "yaml"])
                    .output()
                    .unwrap()
            },
        },
        ExitCase {
            command: "sync status",
            label: "clean project",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(Some("mise.toml: In Sync")),
            run: || with_exit_project(|project, eidetic| eidetic(project, &["sync", "status"])),
        },
        ExitCase {
            command: "sync status",
            label: "managed file edited locally",
            code: 1,
            diagnostic: ExitDiagnostic::Stderr(&["managed file(s) need attention"]),
            run: || {
                with_exit_project(|project, eidetic| {
                    append_to(&project.join("mise.toml"), "\n# Exit table local edit\n");
                    eidetic(project, &["sync", "status"])
                })
            },
        },
        ExitCase {
            command: "sync status",
            label: "corrupt state",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(CORRUPT_STATE),
            run: || {
                with_exit_project(|project, eidetic| {
                    fs::write(project.join(".eidetic/state.json"), b"{not json").unwrap();
                    eidetic(project, &["sync", "status"])
                })
            },
        },
        ExitCase {
            command: "sync pull",
            label: "nothing to pull",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(Some("No pending upstream updates")),
            run: || with_exit_project(|project, eidetic| eidetic(project, &["sync", "pull"])),
        },
        ExitCase {
            command: "sync pull",
            label: "conflicting changes",
            code: 1,
            diagnostic: ExitDiagnostic::Stderr(&["conflicting local and upstream changes"]),
            run: || {
                with_exit_project(|project, eidetic| {
                    introduce_exit_table_conflict(project);
                    eidetic(project, &["sync", "pull"])
                })
            },
        },
        ExitCase {
            command: "sync pull",
            label: "corrupt state",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(CORRUPT_STATE),
            run: || {
                with_exit_project(|project, eidetic| {
                    fs::write(project.join(".eidetic/state.json"), b"{not json").unwrap();
                    eidetic(project, &["sync", "pull"])
                })
            },
        },
        ExitCase {
            command: "sync push",
            label: "publish a managed edit",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(None),
            run: || {
                with_exit_project(|project, eidetic| {
                    append_to(&project.join(".gitconfig"), "\n# Exit table local edit\n");
                    eidetic(project, &["sync", "push"])
                })
            },
        },
        ExitCase {
            command: "sync push",
            label: "synthetic secret rejected",
            code: 1,
            diagnostic: ExitDiagnostic::Stderr(&["Push rejected on"]),
            run: || {
                with_exit_project(|project, eidetic| {
                    append_to(
                        &project.join(".gitconfig"),
                        &format!("\n# {}\n", cli_token()),
                    );
                    eidetic(project, &["sync", "push"])
                })
            },
        },
        #[cfg(unix)]
        ExitCase {
            command: "sync push",
            label: "managed path is a symlink",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["could not compare the project with upstream"]),
            run: || {
                with_exit_project(|project, eidetic| {
                    let local = project.join(".gitconfig");
                    let target = project.join("exit-table-fixture.txt");
                    fs::write(&target, "fixture\n").unwrap();
                    fs::remove_file(&local).unwrap();
                    std::os::unix::fs::symlink(&target, &local).unwrap();
                    eidetic(project, &["sync", "push"])
                })
            },
        },
        #[cfg(not(unix))]
        ExitCase {
            command: "sync push",
            label: "corrupt state",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(CORRUPT_STATE),
            run: || {
                with_exit_project(|project, eidetic| {
                    fs::write(project.join(".eidetic/state.json"), b"{not json").unwrap();
                    eidetic(project, &["sync", "push"])
                })
            },
        },
        ExitCase {
            command: "sync push",
            label: "proposal without a remote",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["sync push --pr requires a remote"]),
            run: || {
                with_exit_project(|project, eidetic| eidetic(project, &["sync", "push", "--pr"]))
            },
        },
        ExitCase {
            command: "sync resolve",
            label: "resolve an open conflict",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(Some("Resolved .gitignore")),
            run: || {
                with_exit_project(|project, eidetic| {
                    introduce_exit_table_conflict(project);
                    let pull = eidetic(project, &["sync", "pull"]);
                    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
                    eidetic(project, &["sync", "resolve", ".gitignore"])
                })
            },
        },
        ExitCase {
            command: "sync resolve",
            label: "no open conflict",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["No open conflict"]),
            run: || {
                with_exit_project(|project, eidetic| {
                    eidetic(project, &["sync", "resolve", ".gitignore"])
                })
            },
        },
        ExitCase {
            command: "init",
            label: "new project",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(None),
            run: || {
                let temp = tempdir().unwrap();
                let eidetic = sync_cli(temp.path());
                let project = project_with_local_templates(temp.path(), "project");
                run_exit_init(&project, &eidetic)
            },
        },
        ExitCase {
            command: "init",
            label: "target is a file",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["is an existing regular file"]),
            run: || {
                let temp = tempdir().unwrap();
                let eidetic = sync_cli(temp.path());
                let file = temp.path().join("fixture.txt");
                fs::write(&file, []).unwrap();
                eidetic(
                    temp.path(),
                    &["init", "--path", file.to_str().unwrap(), "--type", "rust"],
                )
            },
        },
        #[cfg(unix)]
        ExitCase {
            command: "init",
            label: "held repository configuration lock",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["git config", "could not lock config file"]),
            run: || {
                let temp = tempdir().unwrap();
                let eidetic = sync_cli_with_env(temp.path(), vec![("LC_ALL".into(), "C".into())]);
                let project = project_with_local_templates(temp.path(), "project");
                GitFixture::new().run(&project, &["init", "-q"]);
                fs::write(project.join(".git/config.lock"), []).unwrap();
                run_exit_init(&project, &eidetic)
            },
        },
        ExitCase {
            command: "cli",
            label: "help flag",
            code: 0,
            diagnostic: ExitDiagnostic::Clean(Some("Usage:")),
            run: || {
                eidetic_command(env!("CARGO_BIN_EXE_eidetic"))
                    .arg("--help")
                    .output()
                    .unwrap()
            },
        },
        ExitCase {
            command: "cli",
            label: "unknown flag",
            code: 2,
            diagnostic: ExitDiagnostic::Stderr(&["unexpected argument"]),
            run: || {
                eidetic_command(env!("CARGO_BIN_EXE_eidetic"))
                    .arg("--bogus-flag")
                    .output()
                    .unwrap()
            },
        },
    ];

    let row_count = rows.len();
    let mut actual = BTreeMap::new();
    for row in rows {
        let out = (row.run)();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            out.status.code(),
            Some(row.code),
            "{} ({})\n{}",
            row.command,
            row.label,
            outputs(&out)
        );
        match row.diagnostic {
            ExitDiagnostic::Clean(stdout) => {
                for failure in ["Exit code 1.", "Exit code 2.", "✗", "need attention"] {
                    assert!(
                        !stderr.contains(failure),
                        "{} ({}) unexpectedly printed {failure:?}\n{}",
                        row.command,
                        row.label,
                        outputs(&out)
                    );
                }
                if let Some(expected) = stdout {
                    assert!(
                        String::from_utf8_lossy(&out.stdout).contains(expected),
                        "{} ({}) did not print {expected:?}\n{}",
                        row.command,
                        row.label,
                        outputs(&out)
                    );
                }
            }
            ExitDiagnostic::Stderr(expected) => {
                for message in expected {
                    assert!(
                        stderr.contains(message),
                        "{} ({}) did not print {message:?}\n{}",
                        row.command,
                        row.label,
                        outputs(&out)
                    );
                }
            }
        }
        actual
            .entry(row.command)
            .or_insert_with(BTreeSet::new)
            .insert(row.code);
    }
    let expected = REACHABLE
        .iter()
        .map(|&(command, codes)| (command, codes.iter().copied().collect()))
        .collect();
    assert_eq!(
        actual, expected,
        "exit contract table lacks reachable outcomes"
    );
    assert_eq!(row_count, if cfg!(unix) { 21 } else { 17 });
}

#[cfg(unix)]
#[test]
fn test_readme_status_example() {
    let (_, marked) = include_str!("../README.md")
        .split_once("<!-- eidetic-sync-status-example -->")
        .expect("marked status example");
    let script = marked
        .trim_start()
        .strip_prefix("```sh\n")
        .and_then(|block| block.split_once("\n```"))
        .expect("shell status example")
        .0;
    let bin_dir = Path::new(env!("CARGO_BIN_EXE_eidetic")).parent().unwrap();
    let inherited_path = std::env::var_os("PATH").unwrap_or_default();
    let path = std::env::join_paths(
        std::iter::once(bin_dir.to_path_buf()).chain(std::env::split_paths(&inherited_path)),
    )
    .unwrap();

    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let home = temp.path().join("fake_home");
    let config = home.join(".config");
    let run = || {
        let mut shell = Command::new("sh");
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            shell.env_remove(name);
        }
        shell
            .args(["-c", script])
            .current_dir(&project)
            .stdin(Stdio::null())
            .env("PATH", &path)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", &config)
            .env("XDG_CACHE_HOME", temp.path().join("cache"))
            .env("GIT_CONFIG_GLOBAL", config.join("git/config"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
            .env_remove("TYPESAFE_API_KEY")
            .output()
            .expect("run README status example")
    };

    let clean = run();
    assert_eq!(clean.status.code(), Some(0), "{}", outputs(&clean));
    assert!(String::from_utf8_lossy(&clean.stdout).contains("Sync status is clean."));

    append_to(&project.join("mise.toml"), "\n# README example edit\n");
    let drift = run();
    assert_eq!(drift.status.code(), Some(0), "{}", outputs(&drift));
    assert!(String::from_utf8_lossy(&drift.stdout).contains("Sync drift needs attention."));

    fs::write(project.join(".eidetic/state.json"), b"{not json").unwrap();
    let failed = run();
    assert_eq!(failed.status.code(), Some(2), "{}", outputs(&failed));
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert!(
        stderr.contains("Sync status failed."),
        "{}",
        outputs(&failed)
    );
    assert!(stderr.contains("state.json"), "{}", outputs(&failed));
}

#[cfg(unix)]
fn doctor_tool_status(report: &serde_json::Value, tool: &str) -> serde_json::Value {
    let name = format!("CLI tool: {tool}");
    report["host"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["name"] == name)
        .unwrap_or_else(|| panic!("missing doctor report for {tool}"))["status"]
        .clone()
}

#[cfg(unix)]
#[test]
fn test_doctor_host_exit_codes_follow_the_contract() {
    let home = DoctorHome::new();
    let healthy = home.doctor(&["doctor", "--host"]);
    assert_eq!(healthy.status.code(), Some(0), "{}", outputs(&healthy));
    assert!(String::from_utf8_lossy(&healthy.stdout).contains("All required baselines verified"));
    assert!(healthy.stderr.is_empty(), "{}", outputs(&healthy));

    let home = DoctorHome::new();
    fs::remove_file(home.config.join("agents/AGENTS.md")).unwrap();
    let warning = home.doctor(&["doctor", "--host"]);
    assert_eq!(warning.status.code(), Some(1), "{}", outputs(&warning));
    assert_eq!(
        String::from_utf8_lossy(&warning.stderr).trim(),
        "Doctor found warnings that need attention. Exit code 1."
    );
    for tool in DOCTOR_OPTIONAL_TOOLS {
        assert!(String::from_utf8_lossy(&healthy.stdout).contains(&format!(
            "ℹ [Host Toolchains] CLI tool: {tool}: Optional tool '{tool}' not found"
        )));
    }

    let home = DoctorHome::new();
    fs::remove_file(home.config.join("git/allowed_signers")).unwrap();
    let critical = home.doctor(&["doctor", "--host"]);
    assert_eq!(critical.status.code(), Some(2), "{}", outputs(&critical));
    assert_eq!(
        String::from_utf8_lossy(&critical.stderr).trim(),
        "Doctor detected critical security invariant failure(s). Exit code 2."
    );

    let home = DoctorHome::new();
    home.with_tool_shims(&DOCTOR_OPTIONAL_TOOLS);
    let installed = home.doctor(&["doctor", "--host", "--format", "json"]);
    assert_eq!(installed.status.code(), Some(0), "{}", outputs(&installed));
    let report: serde_json::Value = serde_json::from_slice(&installed.stdout).unwrap();
    for tool in DOCTOR_OPTIONAL_TOOLS {
        assert_eq!(doctor_tool_status(&report, tool)["status"], "Pass");
    }

    let home = DoctorHome::new();
    home.without_git();
    let missing = home.doctor(&["doctor", "--host", "--format", "json"]);
    assert_eq!(missing.status.code(), Some(2), "{}", outputs(&missing));
    let report: serde_json::Value = serde_json::from_slice(&missing.stdout).unwrap();
    assert_eq!(
        doctor_tool_status(&report, "git"),
        serde_json::json!({"status": "Fail", "message": "Required tool 'git' is missing on PATH"})
    );
}

#[cfg(unix)]
#[test]
fn test_doctor_json_exit_codes_match_text_mode() {
    let rows = [
        ("healthy", None, 0),
        ("warning", Some("agents/AGENTS.md"), 1),
        ("critical", Some("git/allowed_signers"), 2),
    ];
    for (label, missing, expected) in rows {
        let home = DoctorHome::new();
        if let Some(missing) = missing {
            fs::remove_file(home.config.join(missing)).unwrap();
        }
        let text = home.doctor(&["doctor", "--host"]);
        assert_eq!(
            text.status.code(),
            Some(expected),
            "{label}: {}",
            outputs(&text)
        );
        let json = home.doctor(&["doctor", "--host", "--format", "json"]);
        let report: serde_json::Value = serde_json::from_slice(&json.stdout)
            .unwrap_or_else(|error| panic!("{label} doctor JSON: {error}"));
        assert_eq!(
            json.status.code(),
            Some(expected),
            "{label}: {}",
            outputs(&json)
        );
        assert!(json.stderr.is_empty(), "{label}: {}", outputs(&json));
        if expected == 0 {
            for tool in DOCTOR_OPTIONAL_TOOLS {
                assert_eq!(
                    doctor_tool_status(&report, tool),
                    serde_json::json!({
                        "status": "Info",
                        "message": format!("Optional tool '{tool}' not found"),
                    })
                );
            }
            assert_eq!(doctor_tool_status(&report, "git")["status"], "Pass");
            assert!(
                report["host"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|check| { check["status"]["status"] != "Warning" })
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn test_doctor_format_accepts_only_text_and_json() {
    let home = DoctorHome::new();
    for value in ["yaml", "JSON"] {
        let output = home.doctor(&["doctor", "--host", "--format", value]);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{value}: {}",
            outputs(&output)
        );
        assert!(output.stdout.is_empty(), "{value}: {}", outputs(&output));
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains(&format!("invalid value '{value}'")),
            "{error}"
        );
        assert!(error.contains("[possible values: text, json]"), "{error}");
    }

    let json = home.doctor(&["doctor", "--host", "--format", "json"]);
    assert_eq!(json.status.code(), Some(0), "{}", outputs(&json));
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert!(report["host"].is_array());
    let text = home.doctor(&["doctor", "--host", "--format", "text"]);
    assert_eq!(text.status.code(), Some(0), "{}", outputs(&text));
    assert!(String::from_utf8_lossy(&text.stdout).contains("All required baselines verified"));
}

#[cfg(unix)]
#[test]
fn test_doctor_repo_on_non_repository_exits_2() {
    let home = DoctorHome::new();
    let temp = tempdir().unwrap();
    let outside = temp.path().join("not-a-repo");
    fs::create_dir(&outside).unwrap();
    let discover = scrubbed_git(&outside, &home.gitconfig)
        .args(["rev-parse", "--git-dir"])
        .output()
        .unwrap();
    assert!(
        !discover.status.success(),
        "fixture unexpectedly belongs to a repository"
    );

    let host = home.doctor(&["doctor", "--host"]);
    assert_eq!(host.status.code(), Some(0), "{}", outputs(&host));
    let outside = outside.to_str().unwrap();
    let text = home.doctor(&["doctor", "--repo", outside]);
    assert_eq!(text.status.code(), Some(2), "{}", outputs(&text));
    assert_eq!(
        String::from_utf8_lossy(&text.stderr).trim(),
        "Doctor detected failing checks. Exit code 2."
    );
    assert!(String::from_utf8_lossy(&text.stdout).contains("is not a git repository"));

    let json = home.doctor(&["doctor", "--repo", outside, "--format", "json"]);
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert!(report["repo"].as_array().unwrap().iter().any(|check| {
        check["status"]["status"] == "Fail"
            && check["status"]["message"]
                .as_str()
                .is_some_and(|message| message.contains("is not a git repository"))
    }));
    assert_eq!(json.status.code(), Some(2), "{}", outputs(&json));
    assert!(json.stderr.is_empty(), "{}", outputs(&json));
}

#[cfg(unix)]
fn doctor_signers_report(output: &Output) -> serde_json::Value {
    doctor_host_report(output, "Allowed SSH Signers file")
}

#[cfg(unix)]
fn doctor_host_report(output: &Output, name: &str) -> serde_json::Value {
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("doctor JSON");
    report["host"]
        .as_array()
        .unwrap()
        .iter()
        .find(|check| check["name"] == name)
        .unwrap_or_else(|| panic!("missing host check {name}"))
        .clone()
}

#[cfg(unix)]
#[test]
fn test_doctor_accepts_opaque_signer_comments() {
    use std::time::{Duration, Instant};

    let home = DoctorHome::new();
    let path = home.config.join("git/allowed_signers");
    let signer = ed25519_signer_line("alice@example.com");
    let key = signer.trim_end().split_ascii_whitespace().last().unwrap();
    let ssh_keygen = which::which("ssh-keygen").ok();
    if ssh_keygen.is_none() {
        eprintln!("OpenSSH comparison unavailable: ssh-keygen is missing");
    }

    let prefix = format!("# fixture header\r\n{} fixture comment ", signer.trim_end());
    let mut outcomes = Vec::new();
    for (label, comment_byte) in [("ASCII comment", b'A'), ("opaque comment", 0xff)] {
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.extend_from_slice(&[comment_byte, b'\r', b'\n']);
        fs::write(&path, bytes).unwrap();
        if let Some(program) = &ssh_keygen {
            let mut child = Command::new(program)
                .args(["-Y", "match-principals", "-I", "alice@example.com", "-f"])
                .arg(&path)
                .current_dir(&home.home)
                .env_clear()
                .env("HOME", &home.home)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("run ssh-keygen match-principals");
            let deadline = Instant::now() + Duration::from_secs(5);
            let status = loop {
                if let Some(status) = child.try_wait().expect("wait for ssh-keygen") {
                    break status;
                }
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    child.wait().expect("reap timed-out ssh-keygen");
                    panic!("ssh-keygen control timed out");
                }
                std::thread::sleep(Duration::from_millis(10));
            };
            assert!(status.success(), "OpenSSH rejected {label}: {status}");
        }
        outcomes.push((
            label,
            home.doctor(&["doctor", "--host"]),
            home.doctor(&["doctor", "--host", "--format", "json"]),
        ));
    }

    for (label, text, json) in outcomes {
        assert_eq!(text.status.code(), Some(0), "{label}: {}", outputs(&text));
        assert_eq!(json.status.code(), Some(0), "{label}: {}", outputs(&json));
        assert_eq!(doctor_signers_report(&json)["status"]["status"], "Pass");
        for out in [text, json] {
            let rendered = outputs(&out);
            assert!(!rendered.contains("fixture comment"));
            assert!(!rendered.contains(key));
        }
    }

    let mut malformed = prefix.into_bytes();
    let body_position = malformed.len() - " fixture comment ".len() - 1;
    malformed[body_position] = 0xff;
    malformed.extend_from_slice(b"A\r\n");
    fs::write(&path, malformed).unwrap();
    for args in [
        &["doctor", "--host"][..],
        &["doctor", "--host", "--format", "json"][..],
    ] {
        let out = home.doctor(args);
        assert_eq!(out.status.code(), Some(2), "{}", outputs(&out));
        let rendered = outputs(&out);
        for fragment in [path.to_str().unwrap(), "line 2", "not valid Base64"] {
            assert!(
                rendered.contains(fragment),
                "missing {fragment}: {rendered}"
            );
        }
        assert!(!rendered.contains("fixture comment"));
        assert!(!rendered.contains(&key[..key.len() - 1]));
    }
}

#[cfg(unix)]
#[test]
fn test_doctor_reports_truncated_ed25519_signer_as_critical() {
    let home = DoctorHome::new();
    let path = home.config.join("git/allowed_signers");
    let blob = ed25519_blob([7; 32]);
    let truncated = &blob[..blob.len() - 4];
    let body = Base64::encode_string(truncated);
    fs::write(
        &path,
        signer_line("alice@example.com", "ssh-ed25519", truncated),
    )
    .unwrap();

    let json = home.doctor(&["doctor", "--host", "--format", "json"]);
    let report = doctor_signers_report(&json);
    assert_eq!(report["status"]["status"], "Critical");
    assert_eq!(json.status.code(), Some(2));
    let message = report["status"]["message"].as_str().unwrap();
    for fragment in [path.to_str().unwrap(), "line 1", "truncated"] {
        assert!(message.contains(fragment), "missing {fragment}");
    }
    assert!(!String::from_utf8_lossy(&json.stdout).contains(&body));

    let text = home.doctor(&["doctor", "--host"]);
    assert_eq!(text.status.code(), Some(2));
    let stdout = String::from_utf8_lossy(&text.stdout);
    for fragment in [path.to_str().unwrap(), "line 1", "truncated"] {
        assert!(stdout.contains(fragment), "missing {fragment}");
    }
    assert!(!stdout.contains(&body));

    fs::write(&path, ed25519_signer_line("alice@example.com")).unwrap();
    let valid = home.doctor(&["doctor", "--host", "--format", "json"]);
    assert_eq!(doctor_signers_report(&valid)["status"]["status"], "Pass");
    assert_ne!(valid.status.code(), Some(2));
}

#[cfg(unix)]
#[test]
fn test_doctor_host_uses_effective_global_signing() {
    let home = DoctorHome::new();
    let included = home.home.join("signing.gitconfig");
    let include = "[include]\n\tpath = signing.gitconfig\n";
    let git = |args: &[&str]| {
        scrubbed_git(&home.home, &home.gitconfig)
            .args(args)
            .output()
            .unwrap()
    };
    let read_format = || {
        git(&[
            "config",
            "--global",
            "--includes",
            "--null",
            "--get",
            "gpg.format",
        ])
    };
    let read_signing = || {
        git(&[
            "config",
            "--global",
            "--includes",
            "--null",
            "--type=bool",
            "--get",
            "commit.gpgsign",
        ])
    };
    let doctor = |label: &str, code, format: &str, signing: &str| {
        let out = home.doctor(&["doctor", "--host", "--format", "json"]);
        assert_eq!(out.status.code(), Some(code), "{label}: {}", outputs(&out));
        for (check, expected) in [
            ("Global Git SSH Signing Format", format),
            ("Global Git Commit Signing", signing),
        ] {
            assert_eq!(
                doctor_host_report(&out, check)["status"]["status"],
                expected,
                "{label}: {check}"
            );
        }
        out
    };
    let write_included = |signing: &str| {
        fs::write(
            &included,
            format!("[gpg]\n\tformat = ssh\n[commit]\n\tgpgsign = {signing}\n"),
        )
        .unwrap();
    };

    doctor("direct literal true", 0, "Pass", "Pass");
    fs::write(&home.gitconfig, include).unwrap();
    for (spelling, value, code, status) in [
        ("yes", "true", 0, "Pass"),
        ("On", "true", 0, "Pass"),
        ("1", "true", 0, "Pass"),
        ("no", "false", 2, "Critical"),
        ("Off", "false", 2, "Critical"),
        ("0", "false", 2, "Critical"),
    ] {
        write_included(spelling);
        let format = read_format();
        assert!(format.status.success());
        assert_eq!(format.stdout, b"ssh\0");
        let signing = read_signing();
        assert!(signing.status.success());
        assert_eq!(signing.stdout, format!("{value}\0").as_bytes());
        let out = doctor(spelling, code, "Pass", status);
        if value == "false" {
            assert!(outputs(&out).contains("Global git commit.gpgsign is not enabled"));
        }
    }

    let invalid = "fixture-invalid-bool";
    write_included(invalid);
    let signing = read_signing();
    assert!(!signing.status.success());
    assert!(String::from_utf8_lossy(&signing.stderr).contains(invalid));
    let out = doctor("invalid signing value", 2, "Pass", "Critical");
    let rendered = outputs(&out);
    assert!(rendered.contains("Failed to read Git config commit.gpgsign"));
    assert!(!rendered.contains(invalid));

    fs::write(&included, "[gpg]\n\tformat = ssh\n").unwrap();
    let signing = read_signing();
    assert_eq!(signing.status.code(), Some(1));
    assert!(signing.stdout.is_empty() && signing.stderr.is_empty());
    let missing = doctor("unset signing value", 2, "Pass", "Critical");
    assert!(outputs(&missing).contains("Global git commit.gpgsign is not configured"));

    let override_values = "[gpg]\n\tformat = \" ssh \"\n[commit]\n\tgpgsign = off\n";
    write_included("yes");
    fs::write(&home.gitconfig, format!("{include}{override_values}")).unwrap();
    assert_eq!(read_format().stdout, b" ssh \0");
    assert_eq!(read_signing().stdout, b"false\0");
    doctor("later values take precedence", 2, "Critical", "Critical");
    fs::write(&home.gitconfig, format!("{override_values}{include}")).unwrap();
    doctor("later include takes precedence", 0, "Pass", "Pass");

    fs::write(&home.gitconfig, "[broken fixture config\n").unwrap();
    assert!(!read_format().status.success());
    assert!(!read_signing().status.success());
    let out = doctor("failed Git config read", 2, "Critical", "Critical");
    let rendered = outputs(&out);
    assert!(rendered.contains("Failed to read Git config gpg.format"));
    assert!(rendered.contains("Failed to read Git config commit.gpgsign"));
    assert!(!rendered.contains("bad config line"));
    assert!(!rendered.contains("broken fixture config"));
}

#[cfg(unix)]
#[test]
fn test_doctor_rejects_malformed_global_git_queries() {
    use std::os::unix::fs::PermissionsExt;

    let home = DoctorHome::new();
    let git = home.bin.join("git");
    home.without_git();
    for (command, expected) in [
        (
            "printf 'fixture-payload'",
            "did not return one NUL-terminated value",
        ),
        (
            r"printf 'ssh\000fixture-payload\000'",
            "did not return one NUL-terminated value",
        ),
        (r"printf 'ssh\000'; exit 1", "Failed to read Git config"),
        (
            "printf 'fixture-payload' >&2; exit 1",
            "Failed to read Git config",
        ),
    ] {
        fs::write(
            &git,
            format!(
                "#!/bin/sh\ncase \"$*\" in\n  *gpg.format|*commit.gpgsign) {command} ;;\n  *) exit 1 ;;\nesac\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&git, fs::Permissions::from_mode(0o755)).unwrap();
        let out = home.doctor(&["doctor", "--host", "--format", "json"]);
        assert_eq!(out.status.code(), Some(2), "{}", outputs(&out));
        assert_eq!(doctor_signers_report(&out)["status"]["status"], "Pass");
        for name in ["Global Git SSH Signing Format", "Global Git Commit Signing"] {
            let status = &doctor_host_report(&out, name)["status"];
            assert_eq!(status["status"], "Critical", "{name}");
            assert!(
                status["message"].as_str().unwrap().contains(expected),
                "{name}"
            );
        }
        assert!(!outputs(&out).contains("fixture-payload"));
    }

    fs::write(
        &git,
        r#"#!/bin/sh
case "$*" in
  *gpg.format) printf 'ssh\000' ;;
  *commit.gpgsign) printf 'fixture-payload\000' ;;
  *gpg.ssh.allowedSignersFile) printf '\000' ;;
  *) exit 1 ;;
esac
"#,
    )
    .unwrap();
    let out = home.doctor(&["doctor", "--host", "--format", "json"]);
    assert_eq!(out.status.code(), Some(2), "{}", outputs(&out));
    let rendered = outputs(&out);
    assert!(rendered.contains("did not return a valid boolean"));
    assert!(rendered.contains("did not return a valid path"));
    assert!(!rendered.contains("fixture-payload"));
}

#[cfg(unix)]
#[test]
fn test_doctor_configured_signer_path() {
    let home = DoctorHome::new();
    let path = home.config.join("alternate signers");
    let baseline = home.config.join("git/allowed_signers");
    let key = "gpg.ssh.allowedSignersFile";
    // Set the key through an include and use path-valued Git config expansion.
    let include = home.home.join("signer-config");
    run_checked(
        scrubbed_git(&home.home, &include),
        &["config", "--global", key, "~/.config/alternate signers"],
    );
    run_checked(
        scrubbed_git(&home.home, &home.gitconfig),
        &[
            "config",
            "--global",
            "include.path",
            include.to_str().unwrap(),
        ],
    );

    let valid = ed25519_signer_line("alice@example.com");
    let blob = ed25519_blob([7; 32]);
    fs::write(
        &path,
        signer_line("alice@example.com", "ssh-ed25519", &blob[..blob.len() - 4]),
    )
    .unwrap();
    let assert_selection = |expected: &Path, source: &str, status: &str, critical: bool| {
        let json = home.doctor(&["doctor", "--host", "--format", "json"]);
        assert_eq!(doctor_signers_report(&json)["status"]["status"], status);
        assert_eq!(json.status.code() == Some(2), critical);
        let reports: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
        assert!(
            reports["host"].as_array().unwrap().iter().any(|report| {
                report["name"].as_str().is_some_and(|name| {
                    name.contains(source) && name.contains(expected.to_str().unwrap())
                })
            }),
            "missing signer source {source} in JSON"
        );

        let text = home.doctor(&["doctor", "--host"]);
        assert_eq!(text.status.code() == Some(2), critical);
        assert!(
            String::from_utf8_lossy(&text.stdout)
                .lines()
                .any(|line| { line.contains(source) && line.contains(expected.to_str().unwrap()) }),
            "missing signer source {source} in text"
        );
    };
    assert_selection(&path, "Git-configured", "Critical", true);
    fs::remove_file(&path).unwrap();
    assert_selection(&path, "Git-configured", "Critical", true);
    fs::write(&path, &valid).unwrap();
    assert_selection(&path, "Git-configured", "Pass", false);
    run_checked(
        scrubbed_git(&home.home, &include),
        &["config", "--global", "--unset", key],
    );
    assert_selection(&baseline, "XDG baseline", "Pass", false);

    // A failed config lookup must stay Critical even when the XDG file is valid.
    fs::write(&include, "[broken\n").unwrap();
    let json = home.doctor(&["doctor", "--host", "--format", "json"]);
    let report = doctor_signers_report(&json);
    assert_eq!(report["status"]["status"], "Critical");
    assert_eq!(json.status.code(), Some(2));
    assert!(report["status"]["message"].as_str().unwrap().contains(key));
}

#[test]
fn test_init_fails_on_existing_regular_file_and_preserves_custom_gitignore() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();

    // 1. Defect 5 reproduction: destination is an existing regular file
    let file_dest = temp.path().join("existing_file.txt");
    fs::write(&file_dest, "regular file content").unwrap();

    let init_fail = eidetic_command(bin)
        .args([
            "project",
            "init",
            &file_dest.to_string_lossy(),
            "--type",
            "node",
        ])
        .status()
        .expect("eidetic init execution");
    assert!(
        !init_fail.success(),
        "init must fail when destination is a regular file"
    );

    // 2. Defect 5 reproduction: re-running initialization must not overwrite custom .gitignore
    let proj_dir = temp.path().join("new_project");
    fs::create_dir_all(&proj_dir).unwrap();
    let custom_rule = "my_custom_secret_build_output/\n";
    fs::write(proj_dir.join(".gitignore"), custom_rule).unwrap();

    let init_success = eidetic_command(bin)
        .args([
            "project",
            "init",
            &proj_dir.to_string_lossy(),
            "--type",
            "rust",
        ])
        .status()
        .expect("eidetic init execution");
    assert!(
        init_success.success(),
        "init must succeed for directory destination"
    );

    let gitignore_after = fs::read_to_string(proj_dir.join(".gitignore")).unwrap();
    assert!(
        gitignore_after.contains("my_custom_secret_build_output/"),
        "Custom .gitignore rules must NOT be overwritten by init"
    );
    assert!(
        gitignore_after.contains("graphify-out/*"),
        "Eidetic required ignores must be appended to existing .gitignore"
    );
}

#[test]
fn test_doctor_empty_allowed_signers_exits_code_2() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let fake_home = tempdir().unwrap();
    let config_dir = fake_home.path().join(".config");
    fs::create_dir_all(config_dir.join("git")).unwrap();
    // Empty signers file (comments only)
    fs::write(
        config_dir.join("git/allowed_signers"),
        "# Only a comment\n\n",
    )
    .unwrap();

    let doctor_output = eidetic_command(bin)
        .args(["doctor", "--host"])
        .env("HOME", fake_home.path())
        .env("XDG_CONFIG_HOME", &config_dir)
        .output()
        .expect("eidetic doctor execution");

    assert_eq!(
        doctor_output.status.code(),
        Some(2),
        "doctor must exit 2 when allowed_signers has no valid SSH signing key fingerprints"
    );
}

#[test]
fn test_doctor_repo_assertions_detect_unconfigured_include_and_hooks() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let repo_dir = temp.path().join("test_repo");
    fs::create_dir_all(&repo_dir).unwrap();

    // Initialize git repo
    let git = GitFixture::new();
    git.run(&repo_dir, &["init", "-b", "main"]);

    // Case 1: missing .gitconfig and missing hooks
    let fake_home = temp.path().join("home");
    fs::create_dir_all(&fake_home).unwrap();
    let doctor_out = eidetic_command(bin)
        .args([
            "doctor",
            "--repo",
            &repo_dir.to_string_lossy(),
            "--format",
            "json",
        ])
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", fake_home.join(".config"))
        .env("GIT_CONFIG_GLOBAL", fake_home.join(".gitconfig"))
        .output()
        .expect("eidetic doctor execution");

    let stdout = String::from_utf8_lossy(&doctor_out.stdout);
    assert!(
        stdout.contains("Missing root .gitconfig template")
            || stdout.contains("does not include root .gitconfig")
    );
    assert!(stdout.contains("Repository core.hooksPath is unset"));

    // Case 2: inert files (empty .gitconfig, hooksPath=/dev/null, empty hook)
    fs::write(repo_dir.join(".gitconfig"), "").unwrap();
    git.run(
        &repo_dir,
        &["config", "--local", "core.hooksPath", "/dev/null"],
    );
    let hooks_dir = repo_dir.join("scripts/hooks");
    fs::create_dir_all(&hooks_dir).unwrap();
    fs::write(hooks_dir.join("pre-commit"), "").unwrap();

    let doctor_out2 = eidetic_command(bin)
        .args([
            "doctor",
            "--repo",
            &repo_dir.to_string_lossy(),
            "--format",
            "json",
        ])
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", fake_home.join(".config"))
        .env("GIT_CONFIG_GLOBAL", fake_home.join(".gitconfig"))
        .output()
        .expect("eidetic doctor execution");
    let stdout2 = String::from_utf8_lossy(&doctor_out2.stdout);
    assert!(
        stdout2.contains("empty (0 bytes)") || stdout2.contains("does not include root .gitconfig")
    );
    assert!(stdout2.contains("expected 'scripts/hooks'"));
}

fn repo_report_status<'a>(report: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    &report["repo"]
        .as_array()
        .expect("doctor repository reports")
        .iter()
        .find(|check| check["name"] == name)
        .unwrap_or_else(|| panic!("missing repository report {name}"))["status"]
}

fn doctor_repo_report(
    eidetic: &impl Fn(&Path, &[&str]) -> Output,
    path: &Path,
) -> serde_json::Value {
    let output = eidetic(path, &["doctor", "--format", "json"]);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("doctor report is not JSON: {error} {}", outputs(&output)))
}

#[cfg(unix)]
const DOCTOR_HOOKS: [&str; 3] = ["commit-msg", "pre-commit", "pre-push"];

#[cfg(unix)]
fn doctor_hook_fixture(root: &Path, git: &GitFixture) -> (DoctorHome, PathBuf) {
    let eidetic = sync_cli(root);
    let project = project_with_local_templates(root, "project");
    git.run(&project, &["init", "-q"]);
    reinit_rust(&eidetic, &project);
    for hook in DOCTOR_HOOKS {
        let path = format!("scripts/hooks/{hook}");
        git.run(&project, &["add", "--", &path]);
        git.run(&project, &["update-index", "--chmod=+x", "--", &path]);
    }
    commit_without_project_hooks(git, &project, "chore: commit doctor fixture hooks");
    (DoctorHome::new(), project)
}

#[cfg(unix)]
fn doctor_hook_report(home: &DoctorHome, project: &Path) -> (Output, serde_json::Value) {
    let output = home.doctor(&[
        "doctor",
        "--repo",
        project.to_str().unwrap(),
        "--format",
        "json",
    ]);
    let report = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("doctor report is not JSON: {error} {}", outputs(&output)));
    (output, report)
}

#[cfg(unix)]
#[test]
fn test_doctor_hook_modes_disk_and_index() {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (home, project) = doctor_hook_fixture(temp.path(), &git);
    let relative = "scripts/hooks/pre-push";
    let hook_file = project.join(relative);
    let (clean, report) = doctor_hook_report(&home, &project);
    assert_eq!(clean.status.code(), Some(0), "{}", outputs(&clean));
    for hook in DOCTOR_HOOKS {
        assert_eq!(
            repo_report_status(&report, &format!("Hook: {hook}"))["status"],
            "Pass"
        );
    }

    for (disk_mode, index_flag, disk_warning, index_warning) in [
        (0o644, "--chmod=+x", true, false),
        (0o755, "--chmod=-x", false, true),
        (0o644, "--chmod=-x", true, true),
    ] {
        fs::set_permissions(&hook_file, fs::Permissions::from_mode(disk_mode)).unwrap();
        git.run(&project, &["update-index", index_flag, "--", relative]);
        let (output, report) = doctor_hook_report(&home, &project);
        let status = repo_report_status(&report, "Hook: pre-push");
        assert_eq!(
            status["status"], "Warning",
            "disk={disk_mode:o}, index={index_flag}: {status}"
        );
        assert_eq!(output.status.code(), Some(1), "{}", outputs(&output));
        let message = status["message"].as_str().unwrap();
        assert_eq!(
            message.contains("not executable on disk"),
            disk_warning,
            "{message}"
        );
        assert_eq!(
            message.contains("run 'chmod +x scripts/hooks/pre-push'"),
            disk_warning,
            "{message}"
        );
        assert_eq!(message.contains("in git index"), index_warning, "{message}");
        assert_eq!(
            message.contains("git update-index --chmod=+x scripts/hooks/pre-push"),
            index_warning,
            "{message}"
        );
        assert_eq!(
            report["repo"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|check| check["name"] == "Hook: pre-push")
                .count(),
            1
        );
    }
}

#[test]
fn test_doctor_include_resolution_rows() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(&project, &["init", "-q"]);
    reinit_rust(&eidetic, &project);
    let other = project.join("other.gitconfig");
    fs::write(&other, "[fixture]\n\tactive = true\n").unwrap();
    let config_file = project.join(".git/config");
    let absolute = project.join(".gitconfig");

    let rows = [
        ("../.gitconfig", "Pass", None),
        (
            ".gitconfig",
            "Warning",
            Some(project.join(".git/.gitconfig")),
        ),
        (absolute.to_str().unwrap(), "Pass", None),
        ("~/../project/.gitconfig", "Pass", None),
        ("../other.gitconfig", "Warning", Some(other)),
        (
            "../missing.gitconfig",
            "Warning",
            Some(project.join("missing.gitconfig")),
        ),
    ];
    for (value, expected, resolved) in rows {
        git.run(
            &project,
            &["config", "--local", "--unset-all", "include.path"],
        );
        git.run(&project, &["config", "--local", "include.path", value]);
        let before = fs::read(&config_file).unwrap();
        let report = doctor_repo_report(&eidetic, &project);
        assert_eq!(
            fs::read(&config_file).unwrap(),
            before,
            "doctor wrote local config"
        );
        let status = repo_report_status(&report, "Tracked .gitconfig Include");
        assert_eq!(
            status["status"], expected,
            "include.path = {value}: {status}"
        );
        if let Some(path) = resolved {
            let message = status["message"].as_str().unwrap();
            if value == ".gitconfig" {
                assert!(message.contains(path.to_str().unwrap()), "{message}");
            } else {
                assert!(
                    message.contains(path.file_name().unwrap().to_str().unwrap()),
                    "{message}"
                );
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn test_doctor_hook_index_failure_is_fail() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (home, project) = doctor_hook_fixture(temp.path(), &git);
    let index = project.join(".git/index");
    let saved = fs::read(&index).unwrap();
    let corrupt = b"invalid fixture index";
    fs::write(&index, corrupt).unwrap();
    let check = scrubbed_git(&project, &home.gitconfig)
        .args(["ls-files", "--stage", "--", "scripts/hooks/pre-push"])
        .output()
        .unwrap();
    assert!(
        !check.status.success(),
        "Git unexpectedly accepted the fixture index"
    );

    let (broken, reports) = doctor_hook_report(&home, &project);
    assert_eq!(
        fs::read(&index).unwrap(),
        corrupt,
        "doctor changed the index"
    );
    fs::write(&index, &saved).unwrap();
    let (restored, restored_reports) = doctor_hook_report(&home, &project);
    assert_eq!(
        fs::read(&index).unwrap(),
        saved,
        "doctor changed the restored index"
    );
    for hook in DOCTOR_HOOKS {
        let report_name = format!("Hook: {hook}");
        let status = repo_report_status(&reports, &report_name);
        assert_eq!(status["status"], "Fail", "{report_name}: {status}");
        assert!(status["message"].as_str().unwrap().contains(&format!(
            "Could not read the git index mode of scripts/hooks/{hook}"
        )));
        assert_eq!(
            repo_report_status(&restored_reports, &report_name)["status"],
            "Pass"
        );
    }
    assert_eq!(broken.status.code(), Some(2), "{}", outputs(&broken));
    assert_eq!(restored.status.code(), Some(0), "{}", outputs(&restored));
}

#[cfg(unix)]
#[test]
fn test_doctor_hook_reports_both_disk_and_index() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (home, project) = doctor_hook_fixture(temp.path(), &git);
    let relative = "scripts/hooks/pre-commit";
    let hook = project.join(relative);
    let index = project.join(".git/index");
    let executable = fs::read(&index).unwrap();
    git.run(&project, &["update-index", "--chmod=-x", "--", relative]);
    let non_executable = fs::read(&index).unwrap();
    assert_ne!(non_executable, executable);
    fs::write(&index, &executable).unwrap();
    let (clean, clean_report) = doctor_hook_report(&home, &project);
    assert_eq!(clean.status.code(), Some(0), "{}", outputs(&clean));
    assert_eq!(
        repo_report_status(&clean_report, "Hook: pre-commit")["status"],
        "Pass"
    );

    for (empty, disk_message) in [(true, "is empty (0 bytes)"), (false, "Missing hook:")] {
        if empty {
            fs::write(&hook, []).unwrap();
        } else {
            fs::remove_file(&hook).unwrap();
        }
        let corrupt = b"invalid fixture index";
        fs::write(&index, corrupt).unwrap();
        let probe = git
            .cmd(&project)
            .args(["ls-files", "--stage", "--", relative])
            .output()
            .unwrap();
        assert!(
            !probe.status.success(),
            "Git accepted the corrupt fixture index"
        );
        let (with_error, error_report) = doctor_hook_report(&home, &project);
        assert_eq!(fs::read(&index).unwrap(), corrupt);

        fs::write(&index, &executable).unwrap();
        let (restored, restored_report) = doctor_hook_report(&home, &project);
        let restored_hook = repo_report_status(&restored_report, "Hook: pre-commit");
        assert_eq!(restored_hook["status"], "Warning", "{restored_hook}");
        assert!(
            restored_hook["message"]
                .as_str()
                .unwrap()
                .contains(disk_message)
        );
        assert_eq!(restored.status.code(), Some(1), "{}", outputs(&restored));
        assert_eq!(fs::read(&index).unwrap(), executable);

        let failing_hook = repo_report_status(&error_report, "Hook: pre-commit");
        assert_eq!(
            failing_hook["status"], "Fail",
            "disk finding hid index error: {failing_hook}"
        );
        let message = failing_hook["message"].as_str().unwrap();
        assert!(message.contains(disk_message), "{message}");
        assert!(
            message.contains("Could not read the git index mode of scripts/hooks/pre-commit"),
            "{message}"
        );
        assert_eq!(
            with_error.status.code(),
            Some(2),
            "{}",
            outputs(&with_error)
        );

        fs::write(&index, &non_executable).unwrap();
        let (both_warn, warn_report) = doctor_hook_report(&home, &project);
        let hook_status = repo_report_status(&warn_report, "Hook: pre-commit");
        assert_eq!(hook_status["status"], "Warning", "{hook_status}");
        let message = hook_status["message"].as_str().unwrap();
        assert!(message.contains(disk_message), "{message}");
        assert!(
            message.contains("git update-index --chmod=+x scripts/hooks/pre-commit"),
            "{message}"
        );
        assert_eq!(both_warn.status.code(), Some(1), "{}", outputs(&both_warn));
        assert_eq!(fs::read(&index).unwrap(), non_executable);
        for report in [&error_report, &warn_report] {
            assert_eq!(
                report["repo"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|check| check["name"] == "Hook: pre-commit")
                    .count(),
                1
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn test_doctor_hook_index_ignores_tracked_descendants() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (home, project) = doctor_hook_fixture(temp.path(), &git);
    let hook = "scripts/hooks/pre-commit";
    let report_name = "Hook: pre-commit";
    let (installed, installed_report) = doctor_hook_report(&home, &project);
    assert_eq!(installed.status.code(), Some(0), "{}", outputs(&installed));
    assert_eq!(
        repo_report_status(&installed_report, report_name)["status"],
        "Pass"
    );

    git.run(&project, &["update-index", "--force-remove", "--", hook]);
    let hook_path = project.join(hook);
    fs::remove_file(&hook_path).unwrap();
    fs::create_dir(&hook_path).unwrap();
    let descendant = "scripts/hooks/pre-commit/fixture.txt";
    fs::write(project.join(descendant), b"Inert tracked descendant.\n").unwrap();
    git.run(&project, &["add", "--", descendant]);
    let listed = run_checked(
        git.cmd(&project),
        &["ls-files", "--stage", "-z", "--", hook],
    );
    assert!(
        listed
            .stdout
            .ends_with(format!("\t{descendant}\0").as_bytes())
    );
    assert_eq!(listed.stdout.iter().filter(|&&byte| byte == 0).count(), 1);

    let (out, report) = doctor_hook_report(&home, &project);
    let hook = repo_report_status(&report, report_name);
    assert_eq!(
        hook["status"], "Warning",
        "tracked descendant must leave a disk warning: {hook}"
    );
    let message = hook["message"].as_str().unwrap();
    assert!(message.contains("is not a regular file"), "{message}");
    assert!(!message.contains("malformed index"), "{message}");
    assert_eq!(out.status.code(), Some(1), "{}", outputs(&out));
    assert_eq!(
        report["repo"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["name"] == report_name)
            .count(),
        1
    );
}

#[cfg(unix)]
#[test]
fn test_doctor_hook_requires_stage_zero() {
    use std::io::Write as _;

    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (home, project) = doctor_hook_fixture(temp.path(), &git);
    let relative = "scripts/hooks/pre-commit";
    let disk = project.join(relative);
    let data = fs::read(&disk).unwrap();
    let index = project.join(".git/index");
    let list = || git.output(&project, &["ls-files", "--stage", "--", relative]);
    let original = list();
    let mut fields = original.split_ascii_whitespace();
    assert_eq!(fields.next(), Some("100755"));
    let oid = fields.next().unwrap();
    assert_eq!(fields.next(), Some("0"));
    assert_eq!(fields.next(), Some(relative));

    for (stages, expected, code) in [
        (&[0][..], "Pass", 0),
        (&[2][..], "Warning", 1),
        (&[1, 2, 3][..], "Warning", 1),
    ] {
        let mut child = git
            .cmd(&project)
            .args(["update-index", "--index-info"])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "0 {}\t{relative}", "0".repeat(oid.len())).unwrap();
        for stage in stages {
            writeln!(input, "100755 {oid} {stage}\t{relative}").unwrap();
        }
        drop(input);
        let updated = child.wait_with_output().unwrap();
        assert!(updated.status.success(), "{}", outputs(&updated));
        let expected_index = stages
            .iter()
            .map(|stage| format!("100755 {oid} {stage}\t{relative}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(list(), expected_index, "independent Git index query");
        let before = fs::read(&index).unwrap();

        let (out, report) = doctor_hook_report(&home, &project);
        let status = repo_report_status(&report, "Hook: pre-commit");
        assert_eq!(
            status["status"], expected,
            "index stages {stages:?}: {status}"
        );
        assert_eq!(out.status.code(), Some(code), "{}", outputs(&out));
        if code == 1 {
            assert!(
                status["message"]
                    .as_str()
                    .unwrap()
                    .contains("unresolved merge")
            );
        }
        assert_eq!(fs::read(&index).unwrap(), before);
        assert_eq!(fs::read(&disk).unwrap(), data);
    }
}

#[cfg(unix)]
#[test]
fn test_doctor_uses_git_effective_hooks_path() {
    use std::os::unix::{
        ffi::{OsStrExt, OsStringExt},
        fs::symlink,
    };

    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (home, project) = doctor_hook_fixture(temp.path(), &git);
    let subdir = project.join("sub");
    let intended = project.join("scripts/hooks");
    let relative_alias = project.join("scripts/alias");
    let elsewhere = project.join("alternate");
    let other_hooks = elsewhere.join("hooks");
    let trailing = project.join("scripts/hooks ");
    let leading = project.join(" scripts/hooks");
    let raw = PathBuf::from(std::ffi::OsString::from_vec(b"fixture-hooks-\xff".to_vec()));
    for directory in [
        &subdir,
        &other_hooks,
        &trailing,
        &leading,
        &project.join(&raw),
    ] {
        fs::create_dir_all(directory).unwrap();
    }
    fs::create_dir(elsewhere.join("stage")).unwrap();
    symlink(elsewhere.join("stage"), project.join("scripts/detour")).unwrap();
    symlink(&intended, relative_alias).unwrap();

    let key = "core.hooksPath";
    let config = project.join(".git/config");
    let index = project.join(".git/index");
    let query = || {
        git.cmd(&project)
            .args([
                "config",
                "--includes",
                "--null",
                "--type=path",
                "--get",
                key,
            ])
            .output()
            .unwrap()
    };
    let set = |value: &Path| {
        let out = git
            .cmd(&project)
            .args(["config", "--local", key])
            .arg(value)
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", outputs(&out));
    };
    let inspect = |label: &Path, expected_status, code| {
        let config_before = fs::read(&config).unwrap();
        let index_before = fs::read(&index).unwrap();
        let (out, report) = doctor_hook_report(&home, &subdir);
        let status = repo_report_status(&report, "Repository core.hooksPath");
        assert_eq!(
            status["status"], expected_status,
            "effective path {label:?}: {status}"
        );
        assert_eq!(out.status.code(), Some(code), "{}", outputs(&out));
        for hook in DOCTOR_HOOKS {
            assert_eq!(
                repo_report_status(&report, &format!("Hook: {hook}"))["status"],
                "Pass",
                "doctor should still inspect the managed hooks"
            );
        }
        assert_eq!(fs::read(&config).unwrap(), config_before);
        assert_eq!(fs::read(&index).unwrap(), index_before);
        status.clone()
    };

    for (value, effective, code) in [
        (PathBuf::from("scripts/hooks"), intended.clone(), 0),
        (PathBuf::from("scripts/hooks "), trailing, 1),
        (PathBuf::from(" scripts/hooks"), leading, 1),
        (PathBuf::from("./scripts/./hooks"), intended.clone(), 0),
        (intended.clone(), intended.clone(), 0),
        (PathBuf::from("scripts/alias"), intended.clone(), 0),
        (
            PathBuf::from("scripts/detour/../hooks"),
            other_hooks.clone(),
            1,
        ),
        (PathBuf::from("alternate/hooks"), other_hooks, 1),
        (raw.clone(), project.join(raw), 1),
    ] {
        set(&value);
        let result = query();
        assert!(result.status.success(), "{}", outputs(&result));
        assert_eq!(
            result.stdout.strip_suffix(&[0]),
            Some(value.as_os_str().as_bytes()),
            "Git config must preserve the exact value"
        );
        let target = git
            .cmd(&project)
            .args(["rev-parse", "--path-format=absolute", "--git-path", "hooks"])
            .output()
            .unwrap();
        assert!(target.status.success(), "{}", outputs(&target));
        let observed = Path::new(std::ffi::OsStr::from_bytes(
            target.stdout.strip_suffix(b"\n").unwrap(),
        ));
        assert_eq!(
            fs::canonicalize(observed).unwrap(),
            fs::canonicalize(effective).unwrap()
        );

        let status = inspect(&value, if code == 0 { "Pass" } else { "Warning" }, code);
        if code == 1 {
            assert!(
                status["message"]
                    .as_str()
                    .unwrap()
                    .contains("expected 'scripts/hooks'")
            );
        }
    }

    set(Path::new(""));
    let empty = query();
    assert!(empty.status.success());
    assert_eq!(empty.stdout, b"\0");
    let status = inspect(Path::new(""), "Warning", 1);
    assert!(status["message"].as_str().unwrap().contains("is empty"));

    git.run(&project, &["config", "--local", "--unset-all", key]);
    let unset = query();
    assert_eq!(unset.status.code(), Some(1));
    assert!(unset.stdout.is_empty() && unset.stderr.is_empty());
    let status = inspect(Path::new("(unset)"), "Warning", 1);
    assert!(status["message"].as_str().unwrap().contains("is unset"));

    let mut broken = fs::read(&config).unwrap();
    broken.extend_from_slice(b"\n[core]\n\thooksPath\n");
    fs::write(&config, broken).unwrap();
    let failure = query();
    assert!(!failure.status.success() && !failure.stderr.is_empty());
    let status = inspect(Path::new("(failed query)"), "Fail", 2);
    assert!(
        status["message"]
            .as_str()
            .unwrap()
            .contains("Could not read core.hooksPath")
    );
}

fn linked_doctor_repo(
    root: &Path,
    git: &GitFixture,
    eidetic: &impl Fn(&Path, &[&str]) -> Output,
) -> (PathBuf, PathBuf) {
    let main = project_with_local_templates(root, "project");
    git.run(&main, &["init", "-q"]);
    reinit_rust(eidetic, &main);
    git.run(&main, &["add", "--", ".gitconfig"]);
    commit_without_project_hooks(git, &main, "chore: add doctor fixture config");
    let linked = root.join("linked");
    git.run(
        &main,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "linked-doctor",
            linked.to_str().unwrap(),
        ],
    );
    (main, linked)
}

#[test]
fn test_doctor_include_passes_in_linked_worktree() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let (main, linked) = linked_doctor_repo(temp.path(), &git, &eidetic);
    let config_file = main.join(".git/config");
    let other = main.join("other.gitconfig");
    fs::write(&other, "[fixture]\n\tactive = true\n").unwrap();

    for (value, expected) in [("../.gitconfig", "Pass"), ("../other.gitconfig", "Warning")] {
        git.run(&main, &["config", "--local", "include.path", value]);
        let before = fs::read(&config_file).unwrap();
        let output = eidetic(
            &main,
            &[
                "doctor",
                "--repo",
                linked.to_str().unwrap(),
                "--format",
                "json",
            ],
        );
        assert_eq!(
            fs::read(&config_file).unwrap(),
            before,
            "doctor wrote shared config"
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let status = repo_report_status(&report, "Tracked .gitconfig Include");
        assert_eq!(status["status"], expected, "{value}: {status}");
        assert!(!String::from_utf8_lossy(&output.stdout).contains("is not a git repository"));
        if expected == "Warning" {
            assert!(
                status["message"]
                    .as_str()
                    .unwrap()
                    .contains("other.gitconfig"),
                "{status}"
            );
        }
    }
}

#[test]
fn test_doctor_worktree_only_include() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let (main, linked) = linked_doctor_repo(temp.path(), &git, &eidetic);
    git.run(&main, &["config", "--local", "--unset-all", "include.path"]);
    git.run(
        &main,
        &["config", "--local", "extensions.worktreeConfig", "true"],
    );
    let common_config = main.join(".git/config");
    let git_dir = git.output(&linked, &["rev-parse", "--absolute-git-dir"]);
    let worktree_config = PathBuf::from(git_dir.trim_end()).join("config.worktree");
    fs::write(
        linked.join("other.gitconfig"),
        "[fixture]\n\tactive = true\n",
    )
    .unwrap();
    let nested = linked.join("nested");
    fs::create_dir(&nested).unwrap();

    let cases = [
        ("../../../../linked/.gitconfig", "Pass"),
        ("../../../../linked/other.gitconfig", "Warning"),
    ];
    for (value, expected) in cases {
        git.run(&linked, &["config", "--worktree", "include.path", value]);
        let common_before = fs::read(&common_config).unwrap();
        let worktree_before = fs::read(&worktree_config).unwrap();
        let report = doctor_repo_report(&eidetic, &nested);
        assert_eq!(
            fs::read(&common_config).unwrap(),
            common_before,
            "doctor wrote shared config"
        );
        assert_eq!(
            fs::read(&worktree_config).unwrap(),
            worktree_before,
            "doctor wrote worktree config"
        );
        let status = repo_report_status(&report, "Tracked .gitconfig Include");
        assert_eq!(status["status"], expected, "{value}: {status}");
        if expected == "Warning" {
            assert!(
                status["message"]
                    .as_str()
                    .unwrap()
                    .contains("other.gitconfig"),
                "{status}"
            );
        }
    }
}

#[test]
fn test_doctor_from_subdirectory_audits_enclosing_repo() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(&project, &["init", "-q"]);
    reinit_rust(&eidetic, &project);
    git.run(&project, &["add", "-f", ".eidetic/state.json"]);
    let subdir = project.join("sub");
    fs::create_dir(&subdir).unwrap();

    for output in [
        eidetic(
            &project,
            &[
                "doctor",
                "--repo",
                subdir.to_str().unwrap(),
                "--format",
                "json",
            ],
        ),
        eidetic(&subdir, &["doctor", "--format", "json"]),
    ] {
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(
            !String::from_utf8_lossy(&output.stdout).contains("is not a git repository"),
            "{}",
            outputs(&output)
        );
        assert_eq!(
            repo_report_status(&report, "Tracked .gitconfig Include")["status"],
            "Pass"
        );
        assert_eq!(
            repo_report_status(&report, "Repository core.hooksPath")["status"],
            "Pass"
        );
        assert_eq!(
            repo_report_status(&report, "Hook: pre-commit")["status"],
            "Pass"
        );
        assert_eq!(
            repo_report_status(&report, "Per-machine sync state (.eidetic/state.json)")["status"],
            "Warning"
        );
    }

    let gitfile = tempdir().unwrap();
    fs::write(
        gitfile.path().join(".git"),
        format!("gitdir: {}\n", gitfile.path().join("missing").display()),
    )
    .unwrap();
    let invalid = eidetic(
        &project,
        &[
            "doctor",
            "--repo",
            gitfile.path().to_str().unwrap(),
            "--format",
            "json",
        ],
    );
    let report: serde_json::Value = serde_json::from_slice(&invalid.stdout).unwrap();
    let status = repo_report_status(&report, "Git Repository");
    assert_eq!(status["status"], "Fail");
    let message = status["message"].as_str().unwrap();
    assert!(message.contains("is not a git repository"));
    assert!(
        message.contains("not a git repository:") || message.contains("gitfile"),
        "{message}"
    );
}

#[test]
fn test_sync_push_pr_does_not_advance_ancestor_state() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let local_proj = temp.path().join("local_proj");
    fs::create_dir_all(&local_proj).unwrap();

    // 1. Initialize project with eidetic init
    let init_status = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &local_proj.to_string_lossy(),
            "--type",
            "rust",
        ])
        .status()
        .expect("eidetic init execution");
    assert!(init_status.success());

    // 2. Read baseline ancestor hash of mise.toml
    let state_file = local_proj.join(".eidetic/state.json");
    let state_before: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    let mise_hash_before = state_before["files"]["mise.toml"]["ancestor_hash"]
        .as_str()
        .unwrap()
        .to_string();

    // 3. Capture baseline content and edit local mise.toml
    let loc_mise = local_proj.join("mise.toml");
    let init_content = fs::read_to_string(&loc_mise).unwrap();
    fs::write(&loc_mise, format!("{init_content}\n# Custom edit\n")).unwrap();

    // 4. Setup a fake remote repo with a templates directory containing baseline
    let git = GitFixture::new();
    let remote_dir = temp.path().join("remote_dir");
    git.run(temp.path(), &["init", "-b", "main", "remote_dir"]);
    let tdir = remote_dir.join("templates/projects/agents");
    fs::create_dir_all(&tdir).unwrap();
    fs::write(tdir.join("mise.toml.jinja"), &init_content).unwrap();
    git.run(&remote_dir, &["add", "-A"]);
    git.run(&remote_dir, &["commit", "-m", "base commit"]);

    // 5. Run `eidetic sync push --remote <remote_dir> --pr` in hermetic environment
    let fake_home = temp.path().join("fake_home");
    fs::create_dir_all(&fake_home).unwrap();
    let fake_config = fake_home.join(".config");
    fs::create_dir_all(fake_config.join("git")).unwrap();
    let gitconfig = fake_config.join("git/config");
    fs::write(
        &gitconfig,
        "[user]\n  name = Eidetic Tester\n  email = tester@example.com\n[commit]\n  gpgsign = false\n",
    )
    .unwrap();
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();

    let push_pr_out = eidetic_command(bin)
        .current_dir(&local_proj)
        .args([
            "sync",
            "push",
            "--remote",
            &remote_dir.to_string_lossy(),
            "--pr",
        ])
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", &fake_config)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("XDG_CACHE_HOME", &cache_dir)
        .output()
        .expect("eidetic sync push --pr execution");
    assert!(
        push_pr_out.status.success(),
        "eidetic sync push --pr must exit 0! Out: {}\nErr: {}",
        String::from_utf8_lossy(&push_pr_out.stdout),
        String::from_utf8_lossy(&push_pr_out.stderr)
    );

    // 6. Verify: Canonical ancestor state in .eidetic/state.json must NOT advance to local edit!
    let state_after: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    let mise_hash_after = state_after["files"]["mise.toml"]["ancestor_hash"]
        .as_str()
        .unwrap();
    assert_eq!(
        mise_hash_after, mise_hash_before,
        "PR push must NOT advance canonical ancestor state before PR merge!"
    );
}

#[cfg(unix)]
#[test]
fn test_sync_local_push_coordinates_on_template_root() {
    let temp = tempdir().unwrap();
    let (env, requests) =
        typesafe_stub_environment(temp.path(), StubReply::Exit(1), true, Vec::new());
    let with_stub = sync_cli_command(temp.path(), env);
    let keyless = sync_cli_command(temp.path(), Vec::new());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&sync_cli(temp.path()), &project);
    let paths = [
        project.join(GITIGNORE_TEMPLATE),
        project.join(AGENTS_TEMPLATE),
        project.join(".eidetic/state.json"),
    ];
    let before = paths.each_ref().map(|path| fs::read(path).unwrap());
    let path = project.join("templates/.eidetic/cache/local-push/push.lock");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let held = fs::File::create(&path).unwrap();
    held.try_lock()
        .expect("hold fixture lock before spawning a push");

    let contention = [
        bounded_fixture_output(with_stub(&project, &["sync", "push"])),
        bounded_fixture_output(keyless(&project, &["sync", "push", "--force"])),
    ];
    assert_eq!(paths.each_ref().map(|path| fs::read(path).unwrap()), before);
    assert!(!requests.exists());
    drop(held);
    let released = bounded_fixture_output(with_stub(&project, &["sync", "push"]));
    assert_eq!(released.status.code(), Some(0), "{}", outputs(&released));
    assert_eq!(paths.each_ref().map(|path| fs::read(path).unwrap()), before);
    assert!(!requests.exists());

    assert_eq!(
        contention.each_ref().map(|result| result.status.code()),
        [Some(2), Some(2)],
        "local writers must honor the independently held lock"
    );
    for out in contention {
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("Timed out after 10s waiting for local template push lock"),
            "{stderr}"
        );
        assert!(stderr.contains("local-push/push.lock"), "{stderr}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains("Running Sanitization Gate"));
    }
}

fn bounded_fixture_output(mut command: Command) -> Output {
    use std::time::{Duration, Instant};
    let stdout = tempfile::NamedTempFile::new().unwrap();
    let stderr = tempfile::NamedTempFile::new().unwrap();
    let mut child = command
        .stdout(stdout.reopen().unwrap())
        .stderr(stderr.reopen().unwrap())
        .spawn()
        .expect("spawn fixture CLI");
    let deadline = Instant::now() + Duration::from_secs(30);
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll fixture CLI") {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            child.wait().expect("reap timed-out fixture CLI");
            panic!("fixture CLI exceeded its 30 second bound");
        }
        std::thread::yield_now();
    };
    Output {
        status,
        stdout: fs::read(stdout.path()).unwrap(),
        stderr: fs::read(stderr.path()).unwrap(),
    }
}

#[test]
fn test_sync_push_pr_requires_remote() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    assert!(!project.join(".eidetic.toml").exists());
    let state = project.join(".eidetic/state.json");
    let before = fs::read(&state).unwrap();
    let template = project.join(GITIGNORE_TEMPLATE);
    let template_before = fs::read(&template).unwrap();

    let ordinary = eidetic(&project, &["sync", "push"]);
    assert_eq!(ordinary.status.code(), Some(0), "{}", outputs(&ordinary));
    let proposals = [
        eidetic(&project, &["sync", "push", "--pr"]),
        eidetic(&project, &["sync", "push", "--pr", "--force"]),
        eidetic(&project, &["sync", "push", "--pr", "--remote", ""]),
    ];
    assert_eq!(fs::read(&state).unwrap(), before);
    assert_eq!(fs::read(&template).unwrap(), template_before);
    assert_eq!(
        proposals.each_ref().map(|out| out.status.code()),
        [Some(2), Some(2), Some(2)],
        "local-only proposal exits with and without force or an empty explicit remote"
    );
    for proposal in proposals {
        let stderr = String::from_utf8_lossy(&proposal.stderr);
        assert!(
            stderr.contains("sync push --pr requires a remote"),
            "{stderr}"
        );
        assert!(
            stderr.contains("--remote") && stderr.contains("sync.central_repo"),
            "{stderr}"
        );
    }
}

#[test]
fn test_auto_pr_plain_push_requires_remote() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let manifest = project.join(".eidetic.toml");
    fs::write(&manifest, "[sync]\nauto_pr = true\n").unwrap();
    let state = project.join(".eidetic/state.json");
    let state_before = fs::read(&state).unwrap();
    let tree_before = snapshot_tree(&project);

    // No --pr flag: the config alone sends the push down the PR path, so it needs a remote.
    let refused = eidetic(&project, &["sync", "push"]);
    let text = outputs(&refused);
    assert_eq!(refused.status.code(), Some(2), "{text}");
    assert!(text.contains("requires a remote"), "{text}");
    assert!(text.contains("sync.auto_pr"), "{text}");
    assert!(!text.contains("Running Sanitization Gate"), "{text}");
    assert_eq!(fs::read(&state).unwrap(), state_before);
    assert_eq!(snapshot_tree(&project), tree_before);

    // Negative control: the same project with auto_pr = false pushes directly.
    fs::write(&manifest, "[sync]\nauto_pr = false\n").unwrap();
    let direct = eidetic(&project, &["sync", "push"]);
    assert_eq!(direct.status.code(), Some(0), "{}", outputs(&direct));
}

#[test]
fn test_auto_pr_plain_push_takes_pr_path() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("local_proj");
    fs::create_dir_all(&project).unwrap();
    reinit_rust(&eidetic, &project);
    fs::write(project.join(".eidetic.toml"), "[sync]\nauto_pr = true\n").unwrap();

    let state_file = project.join(".eidetic/state.json");
    let ancestor = || {
        let state: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
        state["files"]["mise.toml"]["ancestor_hash"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let mise_hash_before = ancestor();
    let loc_mise = project.join("mise.toml");
    let init_content = fs::read_to_string(&loc_mise).unwrap();
    fs::write(&loc_mise, format!("{init_content}\n# Custom edit\n")).unwrap();

    let git = GitFixture::new();
    let remote_dir = temp.path().join("remote_dir");
    git.run(temp.path(), &["init", "-b", "main", "remote_dir"]);
    let tdir = remote_dir.join("templates/projects/agents");
    fs::create_dir_all(&tdir).unwrap();
    fs::write(tdir.join("mise.toml.jinja"), &init_content).unwrap();
    git.run(&remote_dir, &["add", "-A"]);
    git.run(&remote_dir, &["commit", "-m", "base commit"]);

    // A plain push (no --pr) with auto_pr = true has the observables of --pr.
    let remote = remote_dir.to_string_lossy();
    let out = eidetic(&project, &["sync", "push", "--remote", &remote]);
    let text = outputs(&out);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(text.contains("Proposed changes pushed to branch"), "{text}");
    assert_eq!(
        ancestor(),
        mise_hash_before,
        "an auto_pr push must not advance the ancestor state before the PR merges"
    );
}

#[test]
fn test_status_omits_excluded_files() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let manifest = project.join(".eidetic.toml");

    // Negative control: with no exclude key, status lists the scratch scripts.
    let full = eidetic(&project, &["sync", "status"]);
    let full_out = String::from_utf8_lossy(&full.stdout).to_string();
    assert!(
        full_out.contains("scratch/new-worktree.sh"),
        "{}",
        outputs(&full)
    );

    fs::write(&manifest, "[sync]\nexclude = [\"scratch/**\"]\n").unwrap();
    let out = eidetic(&project, &["sync", "status"]);
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(out.status.code(), Some(0), "{}", outputs(&out));
    assert!(stdout.contains("mise.toml: In Sync"), "{}", outputs(&out));
    assert!(!stdout.contains("scratch/"), "{}", outputs(&out));

    // An invalid pattern stops status with exit 2, naming the file and the key.
    fs::write(&manifest, "[sync]\nexclude = [\"a[\"]\n").unwrap();
    let bad = eidetic(&project, &["sync", "status"]);
    let text = outputs(&bad);
    assert_eq!(bad.status.code(), Some(2), "{text}");
    assert!(text.contains(".eidetic.toml"), "{text}");
    assert!(text.contains("sync.exclude"), "{text}");
}

#[cfg(unix)]
fn write_push_fixture_manifest(project: &Path, remote: &str) {
    let value = toml::Value::String(remote.into());
    fs::write(
        project.join(".eidetic.toml"),
        format!(
            "[environment]\nversion = \"1.0.0\"\nprofile = \"fixture\"\n\
             [matrix.universal]\ngeneric = true\n\
             [matrix.project]\ntype = \"rust\"\n\
             [sync]\ncentral_repo = {value}\n"
        ),
    )
    .unwrap();
}

#[cfg(unix)]
#[test]
fn test_sync_push_pr_requires_remote_before_side_effects() {
    let temp = tempdir().unwrap();
    let (eidetic, count) = typesafe_stub_reply(temp.path(), benign_typesafe_reply());
    let project = typesafe_edited_project(temp.path(), &eidetic);
    let ordinary_edit = "Fixture ordinary edit";
    append_to(
        &project.join(".gitignore"),
        &format!("\n# {ordinary_edit}\n"),
    );
    let tracked = [
        project.join(GITIGNORE_TEMPLATE),
        project.join(AGENTS_TEMPLATE),
        project.join(".eidetic/state.json"),
    ];
    let before = tracked.each_ref().map(|path| fs::read(path).unwrap());
    let assert_refusal = |args: &[&str]| {
        let out = eidetic(&project, args);
        let text = outputs(&out);
        assert_eq!(out.status.code(), Some(2), "{text}");
        assert!(text.contains("sync push --pr requires a remote"), "{text}");
        for notice in [
            "Running Sanitization Gate",
            "Successfully synchronized",
            "Proposed changes pushed",
        ] {
            assert!(!text.contains(notice), "{text}");
        }
        assert!(!count.exists(), "a refused proposal sent a fixture request");
        assert_eq!(
            tracked.each_ref().map(|path| fs::read(path).unwrap()),
            before
        );
    };

    assert_refusal(&["sync", "push", "--pr"]);
    assert_refusal(&["sync", "push", "--pr", "--force"]);
    write_push_fixture_manifest(&project, "");
    assert_refusal(&["sync", "push", "--pr"]);
    fs::remove_file(project.join(".eidetic.toml")).unwrap();

    let direct = eidetic(&project, &["sync", "push"]);
    assert_eq!(direct.status.code(), Some(0), "{}", outputs(&direct));
    assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
    assert!(
        fs::read_to_string(&tracked[0])
            .unwrap()
            .contains(ordinary_edit)
    );
}

#[test]
fn test_sync_push_remote_failure_does_not_advance_ancestor_state() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let local_proj = temp.path().join("local_proj");
    fs::create_dir_all(&local_proj).unwrap();

    // 1. Initialize project
    let init_status = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &local_proj.to_string_lossy(),
            "--type",
            "rust",
        ])
        .status()
        .expect("eidetic init execution");
    assert!(init_status.success());

    // 2. Read baseline ancestor hash of mise.toml
    let state_file = local_proj.join(".eidetic/state.json");
    let state_before: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    let mise_hash_before = state_before["files"]["mise.toml"]["ancestor_hash"]
        .as_str()
        .unwrap()
        .to_string();

    // 3. Capture baseline content and edit local mise.toml
    let loc_mise = local_proj.join("mise.toml");
    let init_content = fs::read_to_string(&loc_mise).unwrap();
    fs::write(&loc_mise, format!("{init_content}\n# Custom edit\n")).unwrap();

    // 4. Setup a bare remote git repo with an active pre-receive rejection hook
    let git = GitFixture::new();
    let bare_remote = temp.path().join("bare_remote.git");
    let bare_url = bare_remote.to_string_lossy();
    git.run(temp.path(), &["init", "--bare", "-b", "main", &bare_url]);

    // Seed the bare remote with an initial main branch containing baseline template
    let seed_dir = temp.path().join("seed_repo");
    git.run(
        temp.path(),
        &["init", "-b", "main", &seed_dir.to_string_lossy()],
    );
    let tdir = seed_dir.join("templates/projects/agents");
    fs::create_dir_all(&tdir).unwrap();
    fs::write(tdir.join("mise.toml.jinja"), &init_content).unwrap();
    git.run(&seed_dir, &["add", "-A"]);
    git.run(&seed_dir, &["commit", "-m", "seed commit"]);
    git.run(&seed_dir, &["remote", "add", "origin", &bare_url]);
    git.run(&seed_dir, &["push", "origin", "main"]);

    // Install a rejecting pre-receive hook in the bare remote to simulate remote reject / network policy drop
    let hooks_dir = bare_remote.join("hooks");
    fs::create_dir_all(&hooks_dir).unwrap();
    let reject_hook = hooks_dir.join("pre-receive");
    fs::write(
        &reject_hook,
        "#!/bin/sh\necho 'REJECTED: simulated network push policy error' >&2\nexit 1\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&reject_hook, fs::Permissions::from_mode(0o755)).unwrap();
    }

    let fake_home = temp.path().join("fake_home");
    fs::create_dir_all(&fake_home).unwrap();
    let fake_config = fake_home.join(".config");
    fs::create_dir_all(fake_config.join("git")).unwrap();
    let gitconfig = fake_config.join("git/config");
    fs::write(
        &gitconfig,
        "[user]\n  name = Eidetic Tester\n  email = tester@example.com\n[commit]\n  gpgsign = false\n",
    )
    .unwrap();
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();

    // 5. Run `eidetic sync push --remote <bare_remote>`
    // Remote git push will fail because of the rejecting pre-receive hook
    let push_fail = eidetic_command(bin)
        .current_dir(&local_proj)
        .args(["sync", "push", "--remote", &bare_remote.to_string_lossy()])
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", &fake_config)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("XDG_CACHE_HOME", &cache_dir)
        .output()
        .expect("eidetic sync push execution");

    // A remote hook rejection is a hard failure (exit 2), unlike an upstream race (1).
    assert_eq!(
        push_fail.status.code(),
        Some(2),
        "eidetic sync push must exit 2 when the remote rejects the push! Err: {}",
        String::from_utf8_lossy(&push_fail.stderr)
    );
    let stderr = String::from_utf8_lossy(&push_fail.stderr);
    let stdout = String::from_utf8_lossy(&push_fail.stdout);
    assert!(
        stderr.contains("Failed to push to remote") || stdout.contains("Failed to push to remote"),
        "CLI must report remote push failure! Out: {stdout}\nErr: {stderr}"
    );

    // 6. Verify ancestor state in .eidetic/state.json did NOT advance!
    let state_after: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    let mise_hash_after = state_after["files"]["mise.toml"]["ancestor_hash"]
        .as_str()
        .unwrap();
    assert_eq!(
        mise_hash_after, mise_hash_before,
        "Failed remote push must NOT advance canonical ancestor state!"
    );

    // 7. Verify status still reports file as Locally Modified (ready to push)
    let status_out = eidetic_command(bin)
        .current_dir(&local_proj)
        .args(["sync", "status", "--remote", &bare_remote.to_string_lossy()])
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", &fake_config)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("XDG_CACHE_HOME", &cache_dir)
        .output()
        .expect("eidetic sync status execution");
    let status_stdout = String::from_utf8_lossy(&status_out.stdout);
    assert!(
        status_stdout.contains("Locally Modified (ready to push)"),
        "Status must still report Locally Modified after failed push! Output: {status_stdout}"
    );

    // 8. Negative Control: Remove the rejecting hook and push again
    fs::remove_file(&reject_hook).unwrap();
    let push_success = eidetic_command(bin)
        .current_dir(&local_proj)
        .args(["sync", "push", "--remote", &bare_remote.to_string_lossy()])
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", &fake_config)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("XDG_CACHE_HOME", &cache_dir)
        .output()
        .expect("eidetic sync push execution");
    assert!(
        push_success.status.success(),
        "eidetic sync push must succeed once remote rejection is cleared! Stderr: {}",
        String::from_utf8_lossy(&push_success.stderr)
    );

    let state_final: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    let mise_hash_final = state_final["files"]["mise.toml"]["ancestor_hash"]
        .as_str()
        .unwrap();
    assert_ne!(
        mise_hash_final, mise_hash_before,
        "Successful push MUST advance ancestor state to the newly synchronized hash!"
    );
}

/// Every path under `root` (relative) with the bytes of each file; directories map to None.
fn snapshot_tree(root: &Path) -> std::collections::BTreeMap<PathBuf, Option<Vec<u8>>> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .map(|entry| {
            let entry = entry.expect("walk decoy repository");
            let rel = entry.path().strip_prefix(root).unwrap().to_path_buf();
            let bytes = entry
                .file_type()
                .is_file()
                .then(|| fs::read(entry.path()).expect("read decoy file"));
            (rel, bytes)
        })
        .collect()
}

#[test]
fn test_sync_ignores_inherited_git_dir() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();

    // Project created with eidetic init; its mise.toml seeds the remote template.
    let local_proj = temp.path().join("local_proj");
    fs::create_dir_all(&local_proj).unwrap();
    let init = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &local_proj.to_string_lossy(),
            "--type",
            "rust",
        ])
        .output()
        .expect("eidetic init execution");
    assert!(
        init.status.success(),
        "eidetic init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    let init_content = fs::read_to_string(local_proj.join("mise.toml")).unwrap();

    // Bare remote seeded with templates/projects/agents/mise.toml.jinja.
    let bare_remote = temp.path().join("bare_remote.git");
    let bare_url = bare_remote.to_string_lossy().to_string();
    git.run(temp.path(), &["init", "--bare", "-b", "main", &bare_url]);
    let seed_dir = temp.path().join("seed_repo");
    git.run(
        temp.path(),
        &["init", "-b", "main", &seed_dir.to_string_lossy()],
    );
    let tdir = seed_dir.join("templates/projects/agents");
    fs::create_dir_all(&tdir).unwrap();
    fs::write(tdir.join("mise.toml.jinja"), &init_content).unwrap();
    git.run(&seed_dir, &["add", "-A"]);
    git.run(&seed_dir, &["commit", "-m", "seed commit"]);
    git.run(&seed_dir, &["remote", "add", "origin", &bare_url]);
    git.run(&seed_dir, &["push", "origin", "main"]);

    // Decoy repository that an inherited GIT_DIR points at.
    let decoy = temp.path().join("decoy.git");
    git.run(
        temp.path(),
        &["init", "--bare", "-q", &decoy.to_string_lossy()],
    );
    let decoy_before = snapshot_tree(&decoy);

    // Negative control: plain git honours the inherited GIT_DIR and lands in the decoy.
    let probe = run_checked(
        {
            let mut cmd = git.cmd(temp.path());
            cmd.env("GIT_DIR", &decoy);
            cmd
        },
        &["rev-parse", "--absolute-git-dir"],
    );
    assert_eq!(
        PathBuf::from(String::from_utf8_lossy(&probe.stdout).trim()),
        fs::canonicalize(&decoy).unwrap(),
        "negative control: git with GIT_DIR set must resolve the decoy"
    );

    let fake_home = temp.path().join("fake_home");
    let fake_config = fake_home.join(".config");
    fs::create_dir_all(fake_config.join("git")).unwrap();
    let gitconfig = fake_config.join("git/config");
    fs::write(
        &gitconfig,
        "[user]\n  name = Eidetic Tester\n  email = tester@example.com\n[commit]\n  gpgsign = false\n",
    )
    .unwrap();
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();
    let eidetic_with_decoy = |args: &[&str]| {
        eidetic_command(bin)
            .current_dir(&local_proj)
            .args(args)
            .env("GIT_DIR", &decoy)
            .env("HOME", &fake_home)
            .env("XDG_CONFIG_HOME", &fake_config)
            .env("GIT_CONFIG_GLOBAL", &gitconfig)
            .env("XDG_CACHE_HOME", &cache_dir)
            .output()
            .expect("eidetic execution")
    };

    // sync status against the real remote while GIT_DIR points at the decoy. The first
    // run clones into an empty cache; the second takes the existing-cache path (fetch,
    // checkout -B, reset --hard, clean), where an inherited GIT_DIR redirects git.
    for run in ["clone", "fetch"] {
        let status = eidetic_with_decoy(&["sync", "status", "--remote", &bare_url]);
        let status_stdout = String::from_utf8_lossy(&status.stdout);
        assert!(
            status.status.success(),
            "eidetic sync status ({run} run) must succeed with an inherited GIT_DIR. Out: {status_stdout}\nErr: {}",
            String::from_utf8_lossy(&status.stderr)
        );
        assert!(
            status_stdout.contains("Remote Upstream"),
            "status output ({run} run) lacks the remote line: {status_stdout}"
        );
        let cache_checkouts: Vec<PathBuf> = fs::read_dir(cache_dir.join("eidetic"))
            .expect("eidetic cache dir exists")
            .map(|entry| entry.unwrap().path())
            .filter(|path| {
                let name = path.file_name().unwrap().to_string_lossy();
                name.starts_with("remote-") && name.ends_with("-main") && path.join(".git").is_dir()
            })
            .collect();
        assert_eq!(
            cache_checkouts.len(),
            1,
            "expected one cache checkout with its own .git ({run} run): {cache_checkouts:?}"
        );
        assert_eq!(
            snapshot_tree(&decoy),
            decoy_before,
            "eidetic sync status ({run} run) modified the decoy repository named by GIT_DIR"
        );
    }

    // sync push of a local edit: the real remote advances, the decoy stays untouched.
    let main_before = git.output(&bare_remote, &["rev-parse", "refs/heads/main"]);
    fs::write(
        local_proj.join("mise.toml"),
        format!("{init_content}\n# edit pushed with an inherited GIT_DIR\n"),
    )
    .unwrap();
    let push = eidetic_with_decoy(&["sync", "push", "--remote", &bare_url]);
    assert!(
        push.status.success(),
        "eidetic sync push must succeed with an inherited GIT_DIR. Out: {}\nErr: {}",
        String::from_utf8_lossy(&push.stdout),
        String::from_utf8_lossy(&push.stderr)
    );
    assert_ne!(
        git.output(&bare_remote, &["rev-parse", "refs/heads/main"]),
        main_before,
        "eidetic sync push did not advance the real remote's main. Out: {}",
        String::from_utf8_lossy(&push.stdout)
    );
    assert_eq!(
        snapshot_tree(&decoy),
        decoy_before,
        "eidetic sync push modified the decoy repository named by GIT_DIR"
    );
}

/// Runs `eidetic sync push` on a local edit with `GIT_GRAFT_FILE` set to a decoy path in Eidetic's
/// own process environment and a `git` shim first on `PATH`. Returns the push's output and
/// one `(GIT_GRAFT_FILE value or "unset", args)` for each git process the shim saw.
#[cfg(unix)]
fn push_logging_git_graft_file(open_pr: bool) -> (Output, Vec<(String, String)>) {
    use std::os::unix::fs::PermissionsExt;

    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();

    // Project created with eidetic init; its mise.toml seeds the remote template.
    let local_proj = temp.path().join("local_proj");
    fs::create_dir_all(&local_proj).unwrap();
    let init = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &local_proj.to_string_lossy(),
            "--type",
            "rust",
        ])
        .output()
        .expect("eidetic init execution");
    assert!(
        init.status.success(),
        "eidetic init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    let init_content = fs::read_to_string(local_proj.join("mise.toml")).unwrap();

    // Bare remote seeded with templates/projects/agents/mise.toml.jinja.
    let bare_remote = temp.path().join("bare_remote.git");
    let bare_url = bare_remote.to_string_lossy().to_string();
    git.run(temp.path(), &["init", "--bare", "-b", "main", &bare_url]);
    let seed_dir = temp.path().join("seed_repo");
    git.run(
        temp.path(),
        &["init", "-b", "main", &seed_dir.to_string_lossy()],
    );
    let tdir = seed_dir.join("templates/projects/agents");
    fs::create_dir_all(&tdir).unwrap();
    fs::write(tdir.join("mise.toml.jinja"), &init_content).unwrap();
    git.run(&seed_dir, &["add", "-A"]);
    git.run(&seed_dir, &["commit", "-m", "seed commit"]);
    git.run(&seed_dir, &["remote", "add", "origin", &bare_url]);
    git.run(&seed_dir, &["push", "origin", "main"]);

    let fake_home = temp.path().join("fake_home");
    let fake_config = fake_home.join(".config");
    fs::create_dir_all(fake_config.join("git")).unwrap();
    let gitconfig = fake_config.join("git/config");
    fs::write(
        &gitconfig,
        "[user]\n  name = Eidetic Tester\n  email = tester@example.com\n[commit]\n  gpgsign = false\n",
    )
    .unwrap();
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();

    // The shim logs what each git process sees, then runs the real git.
    let host_path = std::env::var_os("PATH").expect("PATH is set");
    let real_git = std::env::split_paths(&host_path)
        .map(|dir| dir.join("git"))
        .find(|candidate| candidate.is_file())
        .expect("git on PATH");
    let shim_dir = temp.path().join("shim");
    fs::create_dir_all(&shim_dir).unwrap();
    let log = temp.path().join("git-graft-file.log");
    let shim = shim_dir.join("git");
    fs::write(
        &shim,
        format!(
            "#!/bin/sh\nprintf '%s\\t%s\\n' \"${{GIT_GRAFT_FILE-unset}}\" \"$*\" >> '{log}'\nexec '{real}' \"$@\"\n",
            log = log.display(),
            real = real_git.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let decoy = temp.path().join("decoy-grafts");
    fs::write(&decoy, "").unwrap();

    // Negative control: nothing removes the variable here, so the shim logs the decoy.
    let control = Command::new(&shim)
        .arg("--version")
        .env("GIT_GRAFT_FILE", &decoy)
        .stdin(Stdio::null())
        .output()
        .expect("run the git shim");
    assert!(control.status.success(), "the git shim failed");
    assert_eq!(
        fs::read_to_string(&log).unwrap(),
        format!("{}\t--version\n", decoy.display()),
        "the shim did not log the value it was given"
    );
    fs::write(&log, "").unwrap();

    fs::write(
        local_proj.join("mise.toml"),
        format!("{init_content}\n# edit pushed with an inherited GIT_GRAFT_FILE\n"),
    )
    .unwrap();
    let mut shim_path = vec![shim_dir];
    shim_path.extend(std::env::split_paths(&host_path));
    let mut args = vec!["sync", "push", "--remote", &bare_url];
    if open_pr {
        args.push("--pr");
    }
    let push = eidetic_command(bin)
        .current_dir(&local_proj)
        .args(&args)
        .env("GIT_GRAFT_FILE", &decoy)
        .env("PATH", std::env::join_paths(shim_path).unwrap())
        .env("HOME", &fake_home)
        .env("XDG_CONFIG_HOME", &fake_config)
        .env("GIT_CONFIG_GLOBAL", &gitconfig)
        .env("XDG_CACHE_HOME", &cache_dir)
        .output()
        .expect("eidetic sync push execution");

    let lines = fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(|line| {
            let (value, args) = line.split_once('\t').expect("value and args");
            (value.to_string(), args.to_string())
        })
        .collect();
    (push, lines)
}

/// The push exited 0; the one git process running `push` saw the null device, and every
/// other git process saw the variable unset. Whole fields are compared, so the inherited
/// decoy or any other value fails.
#[cfg(unix)]
fn assert_only_the_push_sees_the_null_device(open_pr: bool) {
    let (push, lines) = push_logging_git_graft_file(open_pr);
    assert!(
        push.status.success(),
        "eidetic sync push failed. Out: {}\nErr: {}",
        String::from_utf8_lossy(&push.stdout),
        String::from_utf8_lossy(&push.stderr)
    );
    let (pushes, others): (Vec<_>, Vec<_>) = lines
        .iter()
        .partition(|(_, args)| args.split_whitespace().any(|word| word == "push"));
    assert_eq!(pushes.len(), 1, "expected one push process: {lines:?}");
    assert_eq!(pushes[0].0, "/dev/null", "the push's value: {lines:?}");
    assert!(!others.is_empty(), "no other git process ran: {lines:?}");
    for (value, args) in others {
        assert_eq!(value, "unset", "the value seen by git {args}");
    }
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_alone_gets_the_null_grafts_file() {
    assert_only_the_push_sees_the_null_device(false);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_alone_gets_the_null_grafts_file() {
    assert_only_the_push_sees_the_null_device(true);
}

#[test]
fn test_sync_corrupt_state_fails_loudly() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let proj = tempdir().unwrap();

    let init = eidetic_command(bin)
        .args([
            "init",
            "--path",
            &proj.path().to_string_lossy(),
            "--type",
            "rust",
        ])
        .output()
        .expect("eidetic init execution");
    assert!(
        init.status.success(),
        "eidetic init must succeed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let state_file = proj.path().join(".eidetic/state.json");
    let original = fs::read(&state_file).expect("init writes .eidetic/state.json");

    let eidetic = |args: &[&str]| -> Output {
        let mut cmd = eidetic_command(bin);
        cmd.current_dir(proj.path()).args(args).stdin(Stdio::null());
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            cmd.env_remove(name);
        }
        cmd.output().expect("eidetic execution")
    };
    let describe = |out: &Output| {
        format!(
            "exit {:?}\nOut: {}\nErr: {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    };

    // Corrupt JSON: status and pull fail with exit 2 and never reset the file.
    let corrupt = b"{not json";
    fs::write(&state_file, corrupt).unwrap();
    for args in [&["sync", "status"][..], &["sync", "pull"][..]] {
        let out = eidetic(args);
        assert_eq!(
            out.status.code(),
            Some(2),
            "`eidetic {}` on a corrupt state.json must exit 2. {}",
            args.join(" "),
            describe(&out)
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("state.json") && stderr.contains("corrupt"),
            "`eidetic {}` must name the corrupt state file. {}",
            args.join(" "),
            describe(&out)
        );
        assert_eq!(
            fs::read(&state_file).unwrap(),
            corrupt,
            "`eidetic {}` modified the corrupt state.json",
            args.join(" ")
        );
    }

    // A state file from a newer eidetic is refused, not reset.
    let future = br#"{"version": 99, "files": {}}"#;
    fs::write(&state_file, future).unwrap();
    let out = eidetic(&["sync", "status"]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "a newer state.json must exit 2. {}",
        describe(&out)
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("newer"),
        "a newer state.json must be reported as newer. {}",
        describe(&out)
    );
    assert_eq!(fs::read(&state_file).unwrap(), future);

    // Negative control: the original state loads and status succeeds.
    fs::write(&state_file, &original).unwrap();
    let out = eidetic(&["sync", "status"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "status on the original state must succeed. {}",
        describe(&out)
    );
}

/// Runs `eidetic init --type rust` at `path` and returns the generated mise.toml.
fn init_rust_project(bin: &str, path: &Path) -> String {
    fs::create_dir_all(path).unwrap();
    let init = eidetic_command(bin)
        .args(["init", "--path", &path.to_string_lossy(), "--type", "rust"])
        .output()
        .expect("eidetic init execution");
    assert!(
        init.status.success(),
        "eidetic init failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );
    fs::read_to_string(path.join("mise.toml")).unwrap()
}

/// A bare remote at `<root>/<name>.git` whose main holds only
/// templates/projects/agents/mise.toml.jinja with `mise`; returns its path.
fn seed_mise_remote(git: &GitFixture, root: &Path, name: &str, mise: &str) -> PathBuf {
    seed_mise_remote_at(git, root, name, MISE_TEMPLATE, mise)
}

/// A bare remote at `<root>/<name>.git` whose main holds only `template` (a path under
/// the repo root) with `mise`; returns its path.
fn seed_mise_remote_at(
    git: &GitFixture,
    root: &Path,
    name: &str,
    template: &str,
    mise: &str,
) -> PathBuf {
    let bare = root.join(format!("{name}.git"));
    let bare_url = bare.to_string_lossy().to_string();
    git.run(root, &["init", "--bare", "-q", "-b", "main", &bare_url]);
    let seed = root.join(format!("{name}-seed"));
    git.run(root, &["init", "-q", "-b", "main", &seed.to_string_lossy()]);
    let target = seed.join(template);
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(target, mise).unwrap();
    git.run(&seed, &["add", "-A"]);
    git.run(&seed, &["commit", "-q", "-m", "seed"]);
    git.run(&seed, &["push", "-q", &bare_url, "main"]);
    bare
}

#[cfg(unix)]
fn state_save_push_fixture(
    root: &Path,
    git: &GitFixture,
) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf, PathBuf) {
    let eidetic = sync_cli(root);
    let project = project_with_local_templates(root, "project");
    reinit_rust(&eidetic, &project);
    let baseline = fs::read_to_string(project.join("mise.toml")).unwrap();
    let bare = seed_mise_remote(git, root, "state-save", &baseline);
    (eidetic, project, bare)
}

#[cfg(unix)]
fn push_with_read_only_state(
    eidetic: &impl Fn(&Path, &[&str]) -> Output,
    project: &Path,
    bare: &Path,
) -> Output {
    use std::os::unix::fs::PermissionsExt;

    let state_dir = project.join(".eidetic");
    let state = state_dir.join("state.json");
    let state_before = fs::read(&state).unwrap();
    let probe = state_dir.join("state-write-probe");
    let permissions = fs::metadata(&state_dir).unwrap().permissions();
    fs::set_permissions(&state_dir, fs::Permissions::from_mode(0o500)).unwrap();
    let writable = fs::write(&probe, []);

    let result = eidetic(
        project,
        &["sync", "push", "--remote", bare.to_str().unwrap()],
    );
    fs::set_permissions(&state_dir, permissions).unwrap();
    if writable.is_ok() {
        fs::remove_file(&probe).unwrap();
    }
    assert!(
        matches!(writable, Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied),
        "fixture .eidetic is writable; run as non-root"
    );
    assert!(
        fs::read(&state).unwrap() == state_before,
        "read-only state changed"
    );
    result
}

#[cfg(unix)]
#[test]
fn test_push_exits_2_when_state_cannot_be_saved_after_publishing() {
    let git = GitFixture::new();
    let edit = "# Ordinary state-save fixture edit";
    for read_only in [true, false] {
        let temp = tempdir().unwrap();
        let (eidetic, project, bare) = state_save_push_fixture(temp.path(), &git);
        append_to(&project.join("mise.toml"), &format!("\n{edit}\n"));
        let push = if read_only {
            push_with_read_only_state(&eidetic, &project, &bare)
        } else {
            eidetic(
                &project,
                &["sync", "push", "--remote", bare.to_str().unwrap()],
            )
        };

        assert_eq!(
            push.status.code(),
            Some(if read_only { 2 } else { 0 }),
            "{}",
            outputs(&push)
        );
        assert!(
            remote_file(&git, &bare, MISE_TEMPLATE).contains(edit),
            "remote lacks the fixture edit"
        );
        let stderr = String::from_utf8_lossy(&push.stderr);
        if read_only {
            assert!(
                stderr.contains("The push finished, but the sync state could not be saved:"),
                "{stderr}"
            );
            assert!(
                stderr.contains("run eidetic sync status before the next push"),
                "{stderr}"
            );
            assert!(!stderr.to_lowercase().contains("published"), "{stderr}");
        } else {
            assert!(!stderr.contains("could not be saved"), "{stderr}");
            let state = state_json(&project);
            assert!(
                state["files"]["mise.toml"]["ancestor_content"]
                    .as_str()
                    .unwrap()
                    .contains(edit)
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn test_noop_push_leaves_read_only_state_alone() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (eidetic, project, bare) = state_save_push_fixture(temp.path(), &git);
    let remote_before = git.output(&bare, &["rev-parse", "main"]);
    let no_change = push_with_read_only_state(&eidetic, &project, &bare);
    assert_eq!(no_change.status.code(), Some(0), "{}", outputs(&no_change));
    assert!(
        String::from_utf8_lossy(&no_change.stdout)
            .contains("No changes to push to remote repository")
    );
    let stderr = String::from_utf8_lossy(&no_change.stderr);
    assert!(
        !stderr.contains("could not be saved")
            && !stderr.contains("Failed to save updated ancestor state"),
        "{stderr}"
    );
    assert_eq!(git.output(&bare, &["rev-parse", "main"]), remote_before);

    append_to(
        &project.join("mise.toml"),
        "\n# Ordinary edit to exercise state saving\n",
    );
    let changed = push_with_read_only_state(&eidetic, &project, &bare);
    assert_eq!(changed.status.code(), Some(2), "{}", outputs(&changed));
    assert!(
        String::from_utf8_lossy(&changed.stderr)
            .contains("The push finished, but the sync state could not be saved")
    );
    assert_ne!(git.output(&bare, &["rev-parse", "main"]), remote_before);
}

/// Every file under `root` (relative) whose name ends in `.conflict`.
fn conflict_sidecars(root: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .map(|entry| entry.expect("walk project"))
        .filter(|entry| {
            entry.file_type().is_file()
                && entry.file_name().to_string_lossy().ends_with(".conflict")
        })
        .map(|entry| entry.path().strip_prefix(root).unwrap().to_path_buf())
        .collect()
}

#[test]
fn test_sync_pull_conflict_exits_1_and_writes_sidecar() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();

    let fake_home = temp.path().join("fake_home");
    let fake_config = fake_home.join(".config");
    fs::create_dir_all(fake_config.join("git")).unwrap();
    let gitconfig = fake_config.join("git/config");
    fs::write(&gitconfig, FIXTURE_GITCONFIG).unwrap();
    let cache_dir = temp.path().join("cache");
    fs::create_dir_all(&cache_dir).unwrap();
    let eidetic = |project: &Path, args: &[&str]| {
        let mut cmd = eidetic_command(bin);
        cmd.current_dir(project).args(args);
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            cmd.env_remove(name);
        }
        cmd.env("HOME", &fake_home)
            .env("XDG_CONFIG_HOME", &fake_config)
            .env("GIT_CONFIG_GLOBAL", &gitconfig)
            .env("XDG_CACHE_HOME", &cache_dir)
            .stdin(Stdio::null())
            .output()
            .expect("eidetic execution")
    };

    // Project and remote agree on mise.toml; then both sides append different lines.
    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    assert!(
        project.join(".gitconfig").is_file(),
        "eidetic init creates .gitconfig"
    );
    let bare = seed_mise_remote(&git, temp.path(), "remote", &init_mise);
    let bare_url = bare.to_string_lossy().to_string();
    let local_mise = format!("{init_mise}# local edit\n");
    fs::write(project.join("mise.toml"), &local_mise).unwrap();
    let clone = temp.path().join("upstream-clone");
    git.run(
        temp.path(),
        &["clone", "-q", &bare_url, &clone.to_string_lossy()],
    );
    fs::write(
        clone.join("templates/projects/agents/mise.toml.jinja"),
        format!("{init_mise}# upstream edit\n"),
    )
    .unwrap();
    git.run(&clone, &["commit", "-q", "-am", "upstream edit"]);
    git.run(&clone, &["push", "-q", "origin", "main"]);

    let pull = eidetic(&project, &["sync", "pull", "--remote", &bare_url]);
    let stdout = String::from_utf8_lossy(&pull.stdout);
    let stderr = String::from_utf8_lossy(&pull.stderr);
    assert_eq!(
        pull.status.code(),
        Some(1),
        "a conflicted pull must exit 1. Out: {stdout}\nErr: {stderr}"
    );
    let sidecar = fs::read_to_string(project.join("mise.toml.conflict")).unwrap_or_else(|e| {
        panic!("mise.toml.conflict missing ({e}). Out: {stdout}\nErr: {stderr}")
    });
    assert!(sidecar.contains("<<<<<<< LOCAL\n"), "{sidecar}");
    assert!(sidecar.contains(">>>>>>> UPSTREAM\n"), "{sidecar}");
    assert_eq!(
        fs::read_to_string(project.join("mise.toml")).unwrap(),
        local_mise,
        "the conflicted local file must stay byte-identical"
    );
    assert!(
        format!("{stdout}{stderr}").contains("eidetic sync resolve mise.toml"),
        "pull output must point at the resolve command. Out: {stdout}\nErr: {stderr}"
    );
    // .gitconfig is unchanged locally and absent from a remote that never had it, so
    // pull keeps it (deletion needs the remote's history to show it; see
    // test_pull_deletes_only_templates_the_remote_history_deleted for D-12).
    assert!(
        project.join(".gitconfig").exists(),
        ".gitconfig must be kept. Out: {stdout}"
    );
    assert!(
        stdout.contains("Kept .gitconfig: its template is missing from this remote"),
        "Out: {stdout}"
    );
    // Negative control for that part: the conflicted file is not removed.
    assert!(!stdout.contains("Removed mise.toml"), "Out: {stdout}");
    assert!(project.join("mise.toml").is_file());
    assert_eq!(
        conflict_sidecars(&project),
        vec![PathBuf::from("mise.toml.conflict")]
    );

    let status = eidetic(&project, &["sync", "status", "--remote", &bare_url]);
    let status_out = String::from_utf8_lossy(&status.stdout);
    assert!(
        status_out.contains("mise.toml: Unresolved conflict"),
        "Out: {status_out}\nErr: {}",
        String::from_utf8_lossy(&status.stderr)
    );

    // Negative control: a project and remote with no conflicting edit pull with exit 0
    // and leave no sidecar.
    let clean = temp.path().join("clean-project");
    let clean_mise = init_rust_project(bin, &clean);
    let clean_bare = seed_mise_remote(&git, temp.path(), "clean-remote", &clean_mise);
    let clean_pull = eidetic(
        &clean,
        &["sync", "pull", "--remote", &clean_bare.to_string_lossy()],
    );
    assert_eq!(
        clean_pull.status.code(),
        Some(0),
        "Out: {}\nErr: {}",
        String::from_utf8_lossy(&clean_pull.stdout),
        String::from_utf8_lossy(&clean_pull.stderr)
    );
    assert_eq!(conflict_sidecars(&clean), Vec::<PathBuf>::new());

    // D-11: the managed gitignore template ignores sidecars and nothing they sit beside.
    let template = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/projects/generic/gitignore.repo"),
    )
    .unwrap();
    assert!(
        template.lines().any(|line| line == "*.conflict"),
        "gitignore.repo lacks a `*.conflict` line"
    );
    assert!(
        !template.contains("{{"),
        "gitignore.repo must not be templated"
    );
    let probe = temp.path().join("ignore-probe");
    git.run(temp.path(), &["init", "-q", &probe.to_string_lossy()]);
    fs::write(probe.join(".gitignore"), &template).unwrap();
    let ignored = |path: &str| {
        let out = git
            .cmd(&probe)
            .args(["check-ignore", "-q", "--no-index", path])
            .output()
            .expect("git check-ignore");
        match out.status.code() {
            Some(0) => true,
            Some(1) => false,
            other => panic!("git check-ignore {path} failed ({other:?})"),
        }
    };
    assert!(ignored(".gitconfig.conflict"));
    assert!(ignored("scripts/hooks/pre-commit.conflict"));
    assert!(
        !ignored(".gitconfig"),
        "the managed file itself must stay tracked"
    );
    assert!(!ignored("mise.toml"));
}

/// An `eidetic` runner for sync tests: fake HOME / XDG dirs under `root`, the fixture
/// gitconfig as the only global config (no system config), inherited repo-local git
/// variables removed.
fn sync_cli(root: &Path) -> impl Fn(&Path, &[&str]) -> Output {
    sync_cli_with_env(root, Vec::new())
}

/// [`sync_cli`] with `extra` variables set on every run.
fn sync_cli_with_env(
    root: &Path,
    extra: Vec<(String, String)>,
) -> impl Fn(&Path, &[&str]) -> Output {
    let command = sync_cli_command(root, extra);
    move |project, args| command(project, args).output().expect("eidetic execution")
}

fn sync_cli_command(
    root: &Path,
    extra: Vec<(String, String)>,
) -> impl Fn(&Path, &[&str]) -> Command {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let fake_home = root.join("fake_home");
    let fake_config = fake_home.join(".config");
    fs::create_dir_all(fake_config.join("git")).unwrap();
    let gitconfig = fake_config.join("git/config");
    fs::write(&gitconfig, FIXTURE_GITCONFIG).unwrap();
    let cache_dir = root.join("cache");
    fs::create_dir_all(&cache_dir).unwrap();
    move |project: &Path, args: &[&str]| {
        let mut cmd = eidetic_command(bin);
        cmd.current_dir(project).args(args);
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            cmd.env_remove(name);
        }
        cmd.env("HOME", &fake_home)
            .env("XDG_CONFIG_HOME", &fake_config)
            .env("GIT_CONFIG_GLOBAL", &gitconfig)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("XDG_CACHE_HOME", &cache_dir)
            .envs(extra.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null());
        cmd
    }
}

/// Exit code plus both streams, for assertion messages.
fn outputs(out: &Output) -> String {
    format!(
        "exit {:?}\nOut: {}\nErr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Asserts the exit code and, for exit 1, the per-file status that requires attention.
fn assert_status_exit(out: &Output, code: i32, needs: &str) {
    assert_eq!(out.status.code(), Some(code), "{}", outputs(out));
    if code == 1 {
        assert!(
            !needs.trim().is_empty(),
            "a status exit of 1 must name the status that causes it"
        );
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(needs),
            "missing status {needs}: {}",
            outputs(out)
        );
    }
}

#[cfg(unix)]
#[test]
#[should_panic(expected = "must name the status")]
fn test_assert_status_exit_requires_the_status_text() {
    use std::os::unix::process::ExitStatusExt;

    let out = Output {
        status: std::process::ExitStatus::from_raw(1 << 8),
        stdout: Vec::new(),
        stderr: Vec::new(),
    };
    assert_status_exit(&out, 1, "");
}

/// Commits `files` (path under the repo root, content) to `bare`'s main through a
/// fresh clone at `clone`.
fn commit_upstream(git: &GitFixture, bare: &Path, clone: &Path, files: &[(&str, &str)]) {
    if !clone.exists() {
        git.run(
            clone.parent().unwrap(),
            &[
                "clone",
                "-q",
                &bare.to_string_lossy(),
                &clone.to_string_lossy(),
            ],
        );
    }
    git.run(clone, &["pull", "-q", "origin", "main"]);
    for (path, content) in files {
        let target = clone.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, content).unwrap();
    }
    git.run(clone, &["add", "-A"]);
    git.run(clone, &["commit", "-q", "-m", "upstream edit"]);
    git.run(clone, &["push", "-q", "origin", "main"]);
}

/// Content of `path` on `bare`'s main branch.
fn remote_file(git: &GitFixture, bare: &Path, path: &str) -> String {
    git.output(bare, &["show", &format!("main:{path}")])
}

const MISE_TEMPLATE: &str = "templates/projects/agents/mise.toml.jinja";

#[test]
fn test_sync_resolve_end_to_end() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    // Conflicting appends to mise.toml locally and upstream.
    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    let bare = seed_mise_remote(&git, temp.path(), "remote", &init_mise);
    let bare_url = bare.to_string_lossy().to_string();
    let local_mise = format!("{init_mise}# local edit\n");
    fs::write(project.join("mise.toml"), &local_mise).unwrap();
    commit_upstream(
        &git,
        &bare,
        &temp.path().join("upstream-clone"),
        &[(MISE_TEMPLATE, &format!("{init_mise}# upstream edit\n"))],
    );

    let pull = eidetic(&project, &["sync", "pull", "--remote", &bare_url]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
    assert!(project.join("mise.toml.conflict").is_file());

    // Resolve needs no --remote: it works from the recorded upstream version.
    let resolve = eidetic(&project, &["sync", "resolve", "mise.toml"]);
    assert_eq!(resolve.status.code(), Some(0), "{}", outputs(&resolve));
    assert!(
        String::from_utf8_lossy(&resolve.stdout).contains("Resolved mise.toml"),
        "{}",
        outputs(&resolve)
    );
    assert!(
        !project.join("mise.toml.conflict").exists(),
        "resolve must remove the sidecar"
    );
    assert_eq!(
        fs::read_to_string(project.join("mise.toml")).unwrap(),
        local_mise,
        "resolve keeps the local file as is"
    );

    let status = eidetic(&project, &["sync", "status", "--remote", &bare_url]);
    assert!(
        String::from_utf8_lossy(&status.stdout).contains("mise.toml: Locally Modified"),
        "{}",
        outputs(&status)
    );

    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, MISE_TEMPLATE)),
        local_mise,
        "push publishes the resolved local content"
    );

    // Negative control: there is nothing left to resolve.
    let again = eidetic(&project, &["sync", "resolve", "mise.toml"]);
    assert_eq!(again.status.code(), Some(2), "{}", outputs(&again));
    assert!(
        String::from_utf8_lossy(&again.stderr)
            .to_lowercase()
            .contains("no open conflict"),
        "{}",
        outputs(&again)
    );
}

const GITIGNORE_TEMPLATE: &str = "templates/projects/generic/gitignore.repo";

#[test]
fn test_sync_push_skips_unresolved_conflict_exit_1() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    // Remote holds the project's init mise.toml and .gitignore.
    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    let init_gitignore = fs::read_to_string(project.join(".gitignore")).unwrap();
    let bare = seed_mise_remote(&git, temp.path(), "remote", &init_mise);
    let bare_url = bare.to_string_lossy().to_string();
    let clone = temp.path().join("upstream-clone");
    commit_upstream(
        &git,
        &bare,
        &clone,
        &[(GITIGNORE_TEMPLATE, &init_gitignore)],
    );

    // Local-only .gitignore edit; conflicting mise.toml edits on both sides.
    let local_gitignore = format!("{init_gitignore}# local ignore edit\n");
    fs::write(project.join(".gitignore"), &local_gitignore).unwrap();
    let local_mise = format!("{init_mise}# local edit\n");
    fs::write(project.join("mise.toml"), &local_mise).unwrap();
    let upstream_mise = format!("{init_mise}# upstream edit\n");
    commit_upstream(&git, &bare, &clone, &[(MISE_TEMPLATE, &upstream_mise)]);

    let pull = eidetic(&project, &["sync", "pull", "--remote", &bare_url]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));

    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    let push_text = outputs(&push);
    assert_eq!(
        push.status.code(),
        Some(1),
        "a push that skipped a conflict must exit 1. {push_text}"
    );
    assert!(
        push_text.contains(
            "mise.toml: unresolved conflict, skipped (run eidetic sync resolve mise.toml)"
        ),
        "{push_text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, GITIGNORE_TEMPLATE)),
        local_gitignore,
        "the eligible .gitignore edit is published. {push_text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, MISE_TEMPLATE)),
        upstream_mise,
        "the conflicted mise.toml is not published. {push_text}"
    );
    assert_eq!(
        fs::read_to_string(project.join("mise.toml")).unwrap(),
        local_mise,
        "push never rewrites local files"
    );

    // --force keeps its agent-rule meaning only: the conflict is still skipped.
    let forced = eidetic(
        &project,
        &["sync", "push", "--force", "--remote", &bare_url],
    );
    assert_eq!(forced.status.code(), Some(1), "{}", outputs(&forced));
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, MISE_TEMPLATE)),
        upstream_mise,
        "--force must not publish the conflicted file. {}",
        outputs(&forced)
    );

    // Negative control: once resolved, the push publishes it and exits 0.
    let resolve = eidetic(&project, &["sync", "resolve", "mise.toml"]);
    assert_eq!(resolve.status.code(), Some(0), "{}", outputs(&resolve));
    let resolved_push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    assert_eq!(
        resolved_push.status.code(),
        Some(0),
        "{}",
        outputs(&resolved_push)
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, MISE_TEMPLATE)),
        local_mise
    );
}

/// The single remote cache checkout under `<cache>/eidetic` (named `remote-*`, not the
/// `.lock` file).
#[cfg(unix)]
fn remote_cache_checkout(cache: &Path) -> PathBuf {
    let checkouts: Vec<PathBuf> = fs::read_dir(cache.join("eidetic"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with("remote-") && !name.ends_with(".lock")
        })
        .collect();
    assert_eq!(
        checkouts.len(),
        1,
        "expected one cache checkout: {checkouts:?}"
    );
    checkouts.into_iter().next().unwrap()
}

/// mise.toml's ancestor hash in the project's state.json.
#[cfg(unix)]
fn mise_ancestor(project: &Path) -> String {
    let state: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(project.join(".eidetic/state.json")).unwrap())
            .unwrap();
    state["files"]["mise.toml"]["ancestor_hash"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
#[cfg(unix)]
fn test_force_does_not_bypass_upstream_moved() {
    use std::os::unix::fs::PermissionsExt;
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    let bare = seed_mise_remote(&git, temp.path(), "remote", &init_mise);
    let bare_url = bare.to_string_lossy().to_string();
    let local_mise = format!("{init_mise}# local edit\n");
    fs::write(project.join("mise.toml"), &local_mise).unwrap();
    let ancestor_before = mise_ancestor(&project);

    let status = eidetic(&project, &["sync", "status", "--remote", &bare_url]);
    assert_status_exit(&status, 1, "mise.toml: Locally Modified");

    // Another machine publishes between Eidetic's fetch and its push: the cache's
    // post-checkout hook (run by ensure_remote_repo's `git checkout -B` after the fetch)
    // pushes an empty commit from a second clone.
    let other = temp.path().join("other-clone");
    git.run(
        temp.path(),
        &["clone", "-q", &bare_url, &other.to_string_lossy()],
    );
    let marker = temp.path().join("race-injected");
    let hook = remote_cache_checkout(&temp.path().join("cache")).join(".git/hooks/post-checkout");
    fs::write(
        &hook,
        format!(
            "#!/bin/sh\nunset $(git rev-parse --local-env-vars)\ncd '{}' && git commit -q --allow-empty -m 'concurrent publish' && git push -q origin main && touch '{}'\nexit 0\n",
            other.display(),
            marker.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();

    let raced = eidetic(
        &project,
        &["sync", "push", "--force", "--remote", &bare_url],
    );
    let raced_text = outputs(&raced);
    assert!(
        marker.exists(),
        "post-checkout hook did not fire. {raced_text}"
    );
    assert_eq!(raced.status.code(), Some(1), "{raced_text}");
    assert!(
        raced_text.contains("upstream changed, run eidetic sync pull"),
        "{raced_text}"
    );
    assert_eq!(
        git.output(&bare, &["rev-parse", "refs/heads/main"]),
        git.output(&other, &["rev-parse", "HEAD"]),
        "the remote branch must keep the other machine's commit. {raced_text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, MISE_TEMPLATE)),
        init_mise,
        "nothing may be published. {raced_text}"
    );
    assert_eq!(
        mise_ancestor(&project),
        ancestor_before,
        "an aborted push must not advance ancestor state"
    );

    // Negative control: without the race the same forced push publishes and exits 0.
    fs::remove_file(&hook).unwrap();
    let pushed = eidetic(
        &project,
        &["sync", "push", "--force", "--remote", &bare_url],
    );
    assert_eq!(pushed.status.code(), Some(0), "{}", outputs(&pushed));
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, MISE_TEMPLATE)),
        local_mise
    );
    assert_ne!(mise_ancestor(&project), ancestor_before);
}

/// A sync world for push tests: a project initialised through the world's own runner
/// (fake HOME and XDG dirs, the fixture gitconfig as the only global config, repo-local
/// git variables removed), a bare remote seeded with the project's rendered mise.toml,
/// and `# local edit` appended to the project's mise.toml.
#[cfg(unix)]
struct CliPushWorld {
    temp: tempfile::TempDir,
    git: GitFixture,
    project: PathBuf,
    bare: PathBuf,
    bare_url: String,
    /// mise.toml as init wrote it, which is also the remote template's content.
    init_mise: String,
}

/// Builds a [`CliPushWorld`]; `eidetic init` runs through the world's runner, so no command
/// the world runs reads the host's HOME, XDG directories or global git config.
#[cfg(unix)]
fn cli_push_world() -> CliPushWorld {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let project = temp.path().join("project");
    // The runner makes the project its working directory, so it must exist first.
    fs::create_dir_all(&project).unwrap();
    let init = sync_cli(temp.path())(
        &project,
        &[
            "init",
            "--path",
            &project.to_string_lossy(),
            "--type",
            "rust",
        ],
    );
    assert_eq!(
        init.status.code(),
        Some(0),
        "eidetic init: {}",
        outputs(&init)
    );
    let init_mise = fs::read_to_string(project.join("mise.toml")).unwrap();
    let bare = seed_mise_remote(&git, temp.path(), "remote", &init_mise);
    let bare_url = bare.to_string_lossy().to_string();
    fs::write(
        project.join("mise.toml"),
        format!("{init_mise}# local edit\n"),
    )
    .unwrap();
    CliPushWorld {
        temp,
        git,
        project,
        bare,
        bare_url,
        init_mise,
    }
}

#[cfg(unix)]
impl CliPushWorld {
    /// Runs `eidetic` in `dir` as [`sync_cli`] does, with the world's environment.
    fn eidetic(&self, dir: &Path, args: &[&str]) -> Output {
        sync_cli(self.temp.path())(dir, args)
    }

    /// [`CliPushWorld::eidetic`] with `extra` applied after the world's variables, as
    /// [`sync_cli_with_env`] does.
    fn eidetic_with_env(&self, dir: &Path, args: &[&str], extra: Vec<(String, String)>) -> Output {
        sync_cli_with_env(self.temp.path(), extra)(dir, args)
    }

    /// [`CliPushWorld::eidetic`] from the project with a `git` shim first on `PATH` that logs
    /// the working directory and the arguments of each git process it starts, one line
    /// each, as `<dir>\t<args>`. Returns the output and the lines this run logged.
    fn eidetic_logging_git(&self, args: &[&str]) -> (Output, Vec<String>) {
        use std::os::unix::fs::PermissionsExt;
        let host_path = std::env::var_os("PATH").expect("PATH is set");
        let real_git = std::env::split_paths(&host_path)
            .map(|dir| dir.join("git"))
            .find(|candidate| candidate.is_file())
            .expect("git on PATH");
        let shim_dir = self.temp.path().join("git-shim");
        fs::create_dir_all(&shim_dir).unwrap();
        let log = self.temp.path().join("git-args.log");
        let shim = shim_dir.join("git");
        fs::write(
            &shim,
            format!(
                "#!/bin/sh\nprintf '%s\\t%s\\n' \"$(pwd)\" \"$*\" >> '{log}'\nexec '{real}' \"$@\"\n",
                log = log.display(),
                real = real_git.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(&log, "").unwrap();
        let mut path = vec![shim_dir];
        path.extend(std::env::split_paths(&host_path));
        let out = self.eidetic_with_env(
            &self.project,
            args,
            vec![(
                "PATH".to_string(),
                std::env::join_paths(path)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            )],
        );
        let lines = fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        (out, lines)
    }

    /// The project's mise.toml with the world's local edit.
    fn local_mise(&self) -> String {
        format!("{}# local edit\n", self.init_mise)
    }

    /// `eidetic sync push --force --remote <bare>` from the project, then `extra_args`.
    fn push(&self, extra_args: &[&str]) -> Output {
        let mut args = vec![
            "sync",
            "push",
            "--force",
            "--remote",
            self.bare_url.as_str(),
        ];
        args.extend_from_slice(extra_args);
        self.eidetic(&self.project, &args)
    }

    /// Every ref of the bare remote with its object id.
    fn remote_refs(&self) -> String {
        self.git.output(
            &self.bare,
            &["for-each-ref", "--format=%(refname) %(objectname)"],
        )
    }

    /// The bare remote holds the object `oid`.
    fn remote_holds(&self, oid: &str) -> bool {
        holds_object(&self.git, &self.bare, oid)
    }

    /// Runs `sync status --remote` once so the cache checkout exists, then installs
    /// `body` as the executable hook `name` there, behind a one-shot marker
    /// (`.git/eidetic-test-hook-ran`). Returns the cache checkout.
    fn install_cache_hook(&self, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let status = self.eidetic(
            &self.project,
            &["sync", "status", "--remote", &self.bare_url],
        );
        assert_status_exit(&status, 1, "mise.toml: Locally Modified");
        let checkout = remote_cache_checkout(&self.temp.path().join("cache"));
        let hook = checkout.join(".git/hooks").join(name);
        fs::create_dir_all(hook.parent().unwrap()).unwrap();
        fs::write(
            &hook,
            format!(
                "#!/bin/sh\n[ -e .git/eidetic-test-hook-ran ] && exit 0\n: > .git/eidetic-test-hook-ran\n{body}"
            ),
        )
        .unwrap();
        fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
        checkout
    }

    /// A second project, with its own fake HOME and cache, initialised and then pulled
    /// from the world's remote. Returns the pull and the consumer's mise.toml.
    fn consumer_pull(&self) -> (Output, String) {
        let root = self.temp.path().join("consumer");
        let project = root.join("project");
        fs::create_dir_all(&project).unwrap();
        let eidetic = sync_cli(&root);
        let init = eidetic(
            &project,
            &[
                "init",
                "--path",
                &project.to_string_lossy(),
                "--type",
                "rust",
            ],
        );
        assert_eq!(
            init.status.code(),
            Some(0),
            "consumer init: {}",
            outputs(&init)
        );
        let pull = eidetic(&project, &["sync", "pull", "--remote", &self.bare_url]);
        let mise = fs::read_to_string(project.join("mise.toml")).unwrap();
        (pull, mise)
    }
}

/// The repository holds the object `oid`.
#[cfg(unix)]
fn holds_object(git: &GitFixture, repo: &Path, oid: &str) -> bool {
    git.cmd(repo)
        .args(["cat-file", "-e", oid])
        .output()
        .unwrap()
        .status
        .success()
}

/// The body of the GitHub PAT shape the CLI push tests use, joined to its prefix at
/// runtime so no token literal is committed.
const CLI_TOKEN_BODY: &str = "111122223333444455556666777788889999";

/// A GitHub PAT shape, built at runtime.
fn cli_token() -> String {
    let prefix = "ghp_";
    format!("{prefix}{CLI_TOKEN_BODY}")
}

/// A 32-character token cycling lower, upper and digit, built at runtime: high entropy
/// and no named rule's shape.
#[cfg(unix)]
fn cycling_token() -> String {
    (0u8..32)
        .map(|i| {
            let k = i / 3;
            char::from(match i % 3 {
                0 => b'a' + k,
                1 => b'A' + k,
                _ => b'0' + k,
            })
        })
        .collect()
}

/// post-commit body for the cache checkout: builds a child of Eidetic's commit whose
/// template holds `token`, and with `shadow` points `refs/tags/<id of Eidetic's commit>` at
/// it. Leaves the token blob and Eidetic's commit in `.git/eidetic-test-injected-blob` and
/// `.git/eidetic-test-validated`.
#[cfg(unix)]
fn injected_token_hook(token: &str, shadow: bool) -> String {
    let shadow_line = if shadow {
        "git update-ref \"refs/tags/$C\" \"$N\"\n"
    } else {
        ""
    };
    format!(
        r#"F='{MISE_TEMPLATE}'
C=$(git rev-parse HEAD)
IB=$(printf '%s\n' '{token}' | git hash-object -w --stdin)
export GIT_INDEX_FILE=.git/eidetic-probe-idx
git read-tree HEAD
git update-index --add --cacheinfo 100644,"$IB","$F"
T=$(git write-tree)
unset GIT_INDEX_FILE
N=$(git commit-tree "$T" -p "$C" -m injected)
printf '%s\n' "$IB" > .git/eidetic-test-injected-blob
printf '%s\n' "$C" > .git/eidetic-test-validated
{shadow_line}"#
    )
}

/// An object id the cache-checkout hook left in `.git/<name>`.
#[cfg(unix)]
fn cache_recorded_id(checkout: &Path, name: &str) -> String {
    fs::read_to_string(checkout.join(".git").join(name))
        .unwrap()
        .trim()
        .to_string()
}

/// A plain push of `<validated id>:refs/heads/control` from the cache checkout to a
/// fresh bare repository delivers the token, so the hook's shadow tag was in effect.
#[cfg(unix)]
fn assert_plain_id_push_delivers_token(world: &CliPushWorld, checkout: &Path) {
    let validated = cache_recorded_id(checkout, "eidetic-test-validated");
    let blob = cache_recorded_id(checkout, "eidetic-test-injected-blob");
    let control = tempdir().unwrap();
    world
        .git
        .run(control.path(), &["init", "--bare", "-q", "-b", "main"]);
    world.git.run(
        checkout,
        &[
            "push",
            "-q",
            "--no-follow-tags",
            &control.path().to_string_lossy(),
            &format!("{validated}:refs/heads/control"),
        ],
    );
    assert!(
        holds_object(&world.git, control.path(), &blob),
        "a plain push of the validated id did not deliver the token blob, so the shadow tag had no effect"
    );
    let file = world.git.output(
        control.path(),
        &["show", &format!("control:{MISE_TEMPLATE}")],
    );
    assert!(file.contains(CLI_TOKEN_BODY), "{file}");
}

/// The hook ran, the token blob is not on the remote, and the remote's template on
/// `refname` is the local edit.
#[cfg(unix)]
fn assert_cli_push_published_edit(world: &CliPushWorld, checkout: &Path, refname: &str) {
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran"
    );
    let blob = cache_recorded_id(checkout, "eidetic-test-injected-blob");
    assert!(
        !world.remote_holds(&blob),
        "the remote holds the token blob"
    );
    let file = world.git.output(
        &world.bare,
        &["show", &format!("{refname}:{MISE_TEMPLATE}")],
    );
    assert!(
        !file.contains(CLI_TOKEN_BODY),
        "the remote file holds the token"
    );
    assert_eq!(format!("{file}\n"), world.local_mise());
}

/// A consumer's pull exits 0, gets the published edit and no token.
#[cfg(unix)]
fn assert_consumer_pull_has_no_token(world: &CliPushWorld) {
    let (pull, mise) = world.consumer_pull();
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert!(
        !mise.contains(CLI_TOKEN_BODY),
        "the consumer's mise.toml holds the token"
    );
    assert_eq!(mise, world.local_mise(), "{}", outputs(&pull));
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_ignores_tag_named_after_the_commit() {
    let world = cli_push_world();
    let checkout =
        world.install_cache_hook("post-commit", &injected_token_hook(&cli_token(), true));
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(&[]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert!(!text.contains(CLI_TOKEN_BODY), "the output holds the token");
    assert_cli_push_published_edit(&world, &checkout, "refs/heads/main");
    assert_ne!(mise_ancestor(&world.project), ancestor_before, "{text}");
    assert_consumer_pull_has_no_token(&world);
    assert_plain_id_push_delivers_token(&world, &checkout);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_ignores_tag_named_after_the_commit() {
    let world = cli_push_world();
    let checkout =
        world.install_cache_hook("post-commit", &injected_token_hook(&cli_token(), true));
    let ancestor_before = mise_ancestor(&world.project);
    let main_before = world
        .git
        .output(&world.bare, &["rev-parse", "refs/heads/main"]);

    let push = world.push(&["--pr"]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert!(!text.contains(CLI_TOKEN_BODY), "the output holds the token");
    let sync_branches = world.git.output(
        &world.bare,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/heads/eidetic-sync-*",
        ],
    );
    assert_eq!(sync_branches.lines().count(), 1, "{sync_branches}\n{text}");
    assert_cli_push_published_edit(&world, &checkout, &sync_branches);
    assert_eq!(
        world
            .git
            .output(&world.bare, &["rev-parse", "refs/heads/main"]),
        main_before,
        "the PR push moved main. {text}"
    );
    assert_eq!(mise_ancestor(&world.project), ancestor_before, "{text}");
    assert_plain_id_push_delivers_token(&world, &checkout);
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_with_post_commit_hook_and_no_shadow_ref_publishes() {
    let world = cli_push_world();
    let checkout =
        world.install_cache_hook("post-commit", &injected_token_hook(&cli_token(), false));
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(&[]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert_cli_push_published_edit(&world, &checkout, "refs/heads/main");
    assert_ne!(mise_ancestor(&world.project), ancestor_before, "{text}");
    assert_consumer_pull_has_no_token(&world);
}

/// With no hook, a push of `line` appended to the edit exits 1 and changes no ref of the
/// remote. Returns the push output.
#[cfg(unix)]
fn assert_cli_push_refuses_line(line: &str) -> String {
    let world = cli_push_world();
    fs::write(
        world.project.join("mise.toml"),
        format!("{}{line}\n", world.local_mise()),
    )
    .unwrap();
    let refs_before = world.remote_refs();
    let push = world.push(&[]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{text}");
    assert!(text.contains("Push rejected on mise.toml"), "{text}");
    assert_eq!(
        world.remote_refs(),
        refs_before,
        "the remote changed. {text}"
    );
    text
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refuses_token_line_with_no_hook() {
    let text = assert_cli_push_refuses_line(&format!("# token = {}", cli_token()));
    assert!(
        !text.contains(CLI_TOKEN_BODY),
        "the refusal printed the token"
    );
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refuses_high_entropy_line_with_no_hook() {
    // No keyword such as `key` on the line: gitleaks' generic-api-key rule would refuse it
    // first, and this row is for the entropy rule.
    let text = assert_cli_push_refuses_line(&format!("# {}", cycling_token()));
    assert!(text.contains("high-entropy"), "{text}");
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_publishes_benign_edit_with_no_hook() {
    let world = cli_push_world();
    let main_before = world
        .git
        .output(&world.bare, &["rev-parse", "refs/heads/main"]);
    let push = world.push(&[]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert_ne!(
        world
            .git
            .output(&world.bare, &["rev-parse", "refs/heads/main"]),
        main_before,
        "the remote did not move. {text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&world.git, &world.bare, MISE_TEMPLATE)),
        world.local_mise()
    );
}

/// Hook body for the cache checkout: writes `templates/leak.txt` into a child of
/// `refs/remotes/origin/main` and moves that tracking ref to it, so the checkout's fetched
/// head is a commit the remote never held. With `reset` the checkout is also reset to it
/// (the clone path, where nothing after the hook resets the worktree). Leaves the leak
/// blob's id in `.git/eidetic-test-injected-blob`.
#[cfg(unix)]
fn moved_tracking_ref_hook(reset: bool) -> String {
    let reset_line = if reset {
        "git reset -q --hard \"$N\"\n"
    } else {
        ""
    };
    format!(
        r#"IB=$(printf 'INJECTED_BY_HOOK\n' | git hash-object -w --stdin)
printf '%s\n' "$IB" > .git/eidetic-test-injected-blob
export GIT_INDEX_FILE=.git/eidetic-probe-idx
git read-tree refs/remotes/origin/main
git update-index --add --cacheinfo 100644,"$IB",templates/leak.txt
T=$(git write-tree)
unset GIT_INDEX_FILE
N=$(git commit-tree "$T" -p refs/remotes/origin/main -m injected-base)
git update-ref refs/remotes/origin/main "$N"
{reset_line}"#
    )
}

/// A push refused because the cache checkout's fetched head is not the remote's head:
/// exit 2, the hook ran, neither templates/leak.txt nor its blob reached the remote, no
/// remote ref moved, and the project's ancestor is unchanged.
#[cfg(unix)]
fn assert_cli_push_refused_moved_base(
    world: &CliPushWorld,
    checkout: &Path,
    push: &Output,
    refs_before: &str,
    ancestor_before: &str,
) {
    let text = outputs(push);
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran. {text}"
    );
    assert_eq!(push.status.code(), Some(2), "{text}");
    assert!(
        text.contains("fetched head is not the commit the remote branch holds"),
        "refused for another reason. {text}"
    );
    let blob = cache_recorded_id(checkout, "eidetic-test-injected-blob");
    assert!(
        !world.remote_holds(&blob),
        "the remote holds the injected blob. {text}"
    );
    let tree = world
        .git
        .output(&world.bare, &["ls-tree", "-r", "--name-only", "main"]);
    assert!(
        !tree.lines().any(|path| path == "templates/leak.txt"),
        "templates/leak.txt reached the remote. {text}"
    );
    assert_eq!(
        world.remote_refs(),
        refs_before,
        "a remote ref moved. {text}"
    );
    assert_eq!(
        mise_ancestor(&world.project),
        ancestor_before,
        "a refused push must not advance ancestor state. {text}"
    );
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refuses_tracking_ref_moved_by_post_checkout_hook() {
    let world = cli_push_world();
    let checkout = world.install_cache_hook("post-checkout", &moved_tracking_ref_hook(false));
    let refs_before = world.remote_refs();
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(&[]);
    assert_cli_push_refused_moved_base(&world, &checkout, &push, &refs_before, &ancestor_before);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_refuses_tracking_ref_moved_by_post_checkout_hook() {
    let world = cli_push_world();
    let checkout = world.install_cache_hook("post-checkout", &moved_tracking_ref_hook(false));
    let refs_before = world.remote_refs();
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(&["--pr"]);
    assert_cli_push_refused_moved_base(&world, &checkout, &push, &refs_before, &ancestor_before);
    assert!(
        !world.remote_refs().contains("refs/heads/eidetic-sync-"),
        "an eidetic-sync branch reached the remote. {}",
        outputs(&push)
    );
}

/// The clone path through the CLI: a global `core.hooksPath` post-checkout hook moves the
/// tracking ref inside `git clone` and resets the worktree to it. No `sync status` runs
/// first, so the push's own ensure clones.
#[cfg(unix)]
fn assert_cli_clone_path_moved_base_refused(extra_args: &[&str]) {
    use std::os::unix::fs::PermissionsExt;
    let world = cli_push_world();
    let hooks = world.temp.path().join("global-hooks");
    fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("post-checkout");
    fs::write(
        &hook,
        format!(
            "#!/bin/sh\n[ -e .git/eidetic-test-hook-ran ] && exit 0\n: > .git/eidetic-test-hook-ran\n{}",
            moved_tracking_ref_hook(true)
        ),
    )
    .unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755)).unwrap();
    let global = world.temp.path().join("hooks-gitconfig");
    fs::write(
        &global,
        format!(
            "{FIXTURE_GITCONFIG}[core]\n\thooksPath = {}\n",
            hooks.display()
        ),
    )
    .unwrap();
    assert!(
        !world.temp.path().join("cache/eidetic").exists(),
        "a cache checkout exists before the push"
    );
    let refs_before = world.remote_refs();
    let ancestor_before = mise_ancestor(&world.project);

    let mut args = vec![
        "sync",
        "push",
        "--force",
        "--remote",
        world.bare_url.as_str(),
    ];
    args.extend_from_slice(extra_args);
    let push = world.eidetic_with_env(
        &world.project,
        &args,
        vec![(
            "GIT_CONFIG_GLOBAL".to_string(),
            global.to_string_lossy().into_owned(),
        )],
    );
    let checkout = remote_cache_checkout(&world.temp.path().join("cache"));
    assert_cli_push_refused_moved_base(&world, &checkout, &push, &refs_before, &ancestor_before);
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refuses_tracking_ref_moved_on_clone_path() {
    assert_cli_clone_path_moved_base_refused(&[]);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_refuses_tracking_ref_moved_on_clone_path() {
    assert_cli_clone_path_moved_base_refused(&["--pr"]);
}

/// `--remote ../<bare>` from the project: the head read runs from the filesystem root, so
/// it needs the path made absolute; status and push share one cache checkout.
#[test]
#[cfg(unix)]
fn test_cli_push_with_relative_remote_path_publishes() {
    let world = cli_push_world();
    let relative = format!("../{}", world.bare.file_name().unwrap().to_string_lossy());
    assert_eq!(
        world.project.join(&relative).canonicalize().unwrap(),
        world.bare.canonicalize().unwrap()
    );
    let status = world.eidetic(&world.project, &["sync", "status", "--remote", &relative]);
    assert_status_exit(&status, 1, "mise.toml: Locally Modified");
    let push = world.eidetic(
        &world.project,
        &["sync", "push", "--force", "--remote", &relative],
    );
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert_eq!(
        format!("{}\n", remote_file(&world.git, &world.bare, MISE_TEMPLATE)),
        world.local_mise(),
        "{text}"
    );
    // Exactly one cache checkout, or this panics.
    remote_cache_checkout(&world.temp.path().join("cache"));
}

/// Status and pull pay no `git ls-remote`; a push in the same world does (the control).
#[test]
#[cfg(unix)]
fn test_cli_status_and_pull_run_no_ls_remote() {
    let world = cli_push_world();
    let is_ls_remote = |line: &String| line.split_whitespace().any(|word| word == "ls-remote");
    let url = world.bare_url.as_str();

    let (status, lines) = world.eidetic_logging_git(&["sync", "status", "--remote", url]);
    assert_status_exit(&status, 1, "mise.toml: Locally Modified");
    assert!(!lines.is_empty(), "the shim logged nothing");
    assert!(!lines.iter().any(is_ls_remote), "status: {lines:#?}");

    let (pull, lines) = world.eidetic_logging_git(&["sync", "pull", "--remote", url]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert!(!lines.is_empty(), "the shim logged nothing");
    assert!(!lines.iter().any(is_ls_remote), "pull: {lines:#?}");

    let (push, lines) = world.eidetic_logging_git(&["sync", "push", "--force", "--remote", url]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert!(lines.iter().any(is_ls_remote), "push: {lines:#?}");
}

/// An empty bare repository at `<temp>/other.git` that a hook-written config points the
/// push at.
#[cfg(unix)]
fn cli_redirect_target(world: &CliPushWorld) -> PathBuf {
    let other = world.temp.path().join("other.git");
    fs::create_dir_all(&other).unwrap();
    world
        .git
        .run(&other, &["init", "-q", "--bare", "-b", "main"]);
    other
}

/// Installs a post-commit hook in the cache checkout that runs `config_line` with `O` the
/// other repository and `U` the caller's URL, and records Eidetic's commit in
/// `.git/eidetic-test-validated`. Returns the cache checkout.
#[cfg(unix)]
fn install_redirect_hook(world: &CliPushWorld, other: &Path, config_line: &str) -> PathBuf {
    world.install_cache_hook(
        "post-commit",
        &format!(
            "O='{}'\nU='{}'\n{config_line}\ngit rev-parse HEAD > .git/eidetic-test-validated\n",
            other.display(),
            world.bare_url
        ),
    )
}

/// `eidetic sync push` with a hook-written `remote.origin.pushurl`: exit 0, the edit on the
/// real remote (directly, or on an `eidetic-sync-*` branch with `--pr`), the other repository
/// with no refs. Direct mode advances the ancestor; PR mode does not.
#[cfg(unix)]
fn assert_cli_origin_pushurl_ignored(extra_args: &[&str]) {
    let world = cli_push_world();
    let other = cli_redirect_target(&world);
    let checkout = install_redirect_hook(&world, &other, "git config remote.origin.pushurl \"$O\"");
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(extra_args);
    let text = outputs(&push);
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran. {text}"
    );
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert_eq!(
        world.git.output(&other, &["for-each-ref"]),
        "",
        "the other repository received a ref. {text}"
    );
    let validated = cache_recorded_id(&checkout, "eidetic-test-validated");
    let refs = world.remote_refs();
    if extra_args.contains(&"--pr") {
        assert!(
            refs.lines()
                .any(|line| line.starts_with("refs/heads/eidetic-sync-")
                    && line.ends_with(&validated)),
            "no eidetic-sync branch at the commit on the real remote: {refs}. {text}"
        );
        assert_eq!(mise_ancestor(&world.project), ancestor_before, "{text}");
    } else {
        assert_eq!(
            format!("{}\n", remote_file(&world.git, &world.bare, MISE_TEMPLATE)),
            world.local_mise(),
            "{text}"
        );
        assert_eq!(
            world
                .git
                .output(&world.bare, &["rev-parse", "refs/heads/main"]),
            validated
        );
        assert_ne!(mise_ancestor(&world.project), ancestor_before, "{text}");
    }
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_ignores_hook_written_origin_pushurl() {
    assert_cli_origin_pushurl_ignored(&[]);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_ignores_hook_written_origin_pushurl() {
    assert_cli_origin_pushurl_ignored(&["--pr"]);
}

/// `eidetic sync push` with a hook-written `url.<other>.pushInsteadOf <url>`: exit 2 with the
/// read-back's text, no ref of the real remote moved (so no `eidetic-sync-*` branch either),
/// the other repository holds Eidetic's commit (the redirect took effect), and the ancestor
/// is unchanged.
#[cfg(unix)]
fn assert_cli_push_instead_of_refused(extra_args: &[&str]) {
    let world = cli_push_world();
    let other = cli_redirect_target(&world);
    let checkout =
        install_redirect_hook(&world, &other, "git config \"url.$O.pushInsteadOf\" \"$U\"");
    let refs_before = world.remote_refs();
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(extra_args);
    let text = outputs(&push);
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran. {text}"
    );
    assert_eq!(push.status.code(), Some(2), "{text}");
    assert!(
        text.contains("not at the validated commit"),
        "refused for another reason. {text}"
    );
    assert_eq!(
        world.remote_refs(),
        refs_before,
        "a remote ref moved. {text}"
    );
    let validated = cache_recorded_id(&checkout, "eidetic-test-validated");
    let other_refs = world
        .git
        .output(&other, &["for-each-ref", "--format=%(objectname)"]);
    assert_eq!(
        other_refs, validated,
        "the other repository does not hold Eidetic's commit. {text}"
    );
    assert_eq!(
        mise_ancestor(&world.project),
        ancestor_before,
        "a refused push must not advance ancestor state. {text}"
    );
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refuses_hook_written_push_instead_of() {
    assert_cli_push_instead_of_refused(&[]);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_refuses_hook_written_push_instead_of() {
    assert_cli_push_instead_of_refused(&["--pr"]);
}

/// A successful push, logged through the git shim after `sync status` made the cache
/// checkout: exactly two `git ls-remote` processes, each run from the filesystem root
/// with the caller's URL; the push names the URL and never the word `origin`. Control:
/// the push's `git fetch` in the same log names `origin`, so the check can see it.
#[cfg(unix)]
fn assert_cli_push_reads_the_remote_twice(extra_args: &[&str]) {
    let world = cli_push_world();
    let url = world.bare_url.as_str();
    let status = world.eidetic(&world.project, &["sync", "status", "--remote", url]);
    assert_status_exit(&status, 1, "mise.toml: Locally Modified");
    let mut args = vec!["sync", "push", "--force", "--remote", url];
    args.extend_from_slice(extra_args);

    let (push, lines) = world.eidetic_logging_git(&args);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    let logged: Vec<(&str, Vec<&str>)> = lines
        .iter()
        .map(|line| {
            let (dir, args) = line.split_once('\t').expect("<dir>\\t<args>");
            (dir, args.split_whitespace().collect())
        })
        .collect();
    let runs = |verb: &str| -> Vec<&(&str, Vec<&str>)> {
        logged
            .iter()
            .filter(|(_, words)| words.contains(&verb))
            .collect()
    };
    let reads = runs("ls-remote");
    assert_eq!(reads.len(), 2, "{lines:#?}");
    for (dir, words) in &reads {
        assert_eq!(*dir, "/", "a read ran inside a repository: {words:?}");
        assert!(words.contains(&url), "a read without the URL: {words:?}");
    }
    let pushes = runs("push");
    assert_eq!(pushes.len(), 1, "{lines:#?}");
    assert!(pushes[0].1.contains(&url), "{:?}", pushes[0].1);
    assert!(!pushes[0].1.contains(&"origin"), "{:?}", pushes[0].1);
    let fetches = runs("fetch");
    assert!(
        fetches.iter().any(|(_, words)| words.contains(&"origin")),
        "the control found no fetch naming origin: {lines:#?}"
    );
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_reads_the_remote_twice_from_outside_the_checkout() {
    assert_cli_push_reads_the_remote_twice(&[]);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_reads_the_remote_twice_from_outside_the_checkout() {
    assert_cli_push_reads_the_remote_twice(&["--pr"]);
}

/// A post-index-change hook in the cache checkout, run once by the push's ensure, that
/// sets assume-unchanged on the template, so `git status` hides Eidetic's edit.
#[cfg(unix)]
fn index_flag_hook_body() -> String {
    format!("git update-index --assume-unchanged '{MISE_TEMPLATE}'\n")
}

/// `eidetic sync push` with [`index_flag_hook_body`] installed: exit 2 with the refusal of the
/// empty-status route, no ref of the remote moved and the ancestor unchanged. The bug was
/// exit 0 ("No changes") with the ancestor advanced while nothing was published.
#[cfg(unix)]
fn assert_cli_index_flag_refused(extra_args: &[&str]) {
    let world = cli_push_world();
    let checkout = world.install_cache_hook("post-index-change", &index_flag_hook_body());
    let refs_before = world.remote_refs();
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(extra_args);
    let text = outputs(&push);
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran. {text}"
    );
    assert_eq!(push.status.code(), Some(2), "{text}");
    assert!(
        text.contains("does not hold the validated content"),
        "refused for another reason. {text}"
    );
    assert_eq!(
        world.remote_refs(),
        refs_before,
        "a remote ref moved. {text}"
    );
    assert_eq!(
        mise_ancestor(&world.project),
        ancestor_before,
        "a refused push must not advance ancestor state. {text}"
    );
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refuses_index_flag_and_keeps_state() {
    assert_cli_index_flag_refused(&[]);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_refuses_index_flag_and_keeps_state() {
    assert_cli_index_flag_refused(&["--pr"]);
}

/// Control for the index-flag rows: the same post-index-change hook with no flag lets
/// the push publish (exit 0, the edit on the remote's main, the ancestor advanced).
#[test]
#[cfg(unix)]
fn test_cli_direct_push_with_noop_index_hook_publishes() {
    let world = cli_push_world();
    let checkout = world.install_cache_hook("post-index-change", ":\n");
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(&[]);
    let text = outputs(&push);
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran. {text}"
    );
    assert_eq!(push.status.code(), Some(0), "{text}");
    assert_eq!(
        format!("{}\n", remote_file(&world.git, &world.bare, MISE_TEMPLATE)),
        world.local_mise(),
        "{text}"
    );
    assert_ne!(mise_ancestor(&world.project), ancestor_before, "{text}");
}

/// The hook text the parent-line rows put in a `parent` header, as a printf format:
/// `\033` is ESC.
#[cfg(unix)]
const CLI_HOOK_PARENT_TEXT: &str = r"HOOK_CHOSEN_TEXT_\033[31m";

/// `eidetic sync push` with a post-commit hook that points HEAD at a commit whose only
/// `parent` line, after `author`, holds [`CLI_HOOK_PARENT_TEXT`]: exit 2 with the
/// continuity refusal, the hook's text and any ESC byte absent from stdout and stderr,
/// no remote ref moved and the ancestor unchanged.
#[cfg(unix)]
fn assert_cli_refusal_prints_no_hook_bytes(extra_args: &[&str]) {
    let world = cli_push_world();
    let checkout = world.install_cache_hook(
        "post-commit",
        &format!(
            r#"T=$(git rev-parse 'HEAD^{{tree}}')
N=$(printf 'tree %s\nauthor a <a@b> 1 +0000\ncommitter a <a@b> 1 +0000\nparent {CLI_HOOK_PARENT_TEXT}\n\nchore(sync): synchronize environment refinements from local workstation\n' "$T" | git hash-object --literally -w -t commit --stdin)
git update-ref HEAD "$N"
"#
        ),
    );
    let refs_before = world.remote_refs();
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(extra_args);
    let text = outputs(&push);
    assert!(
        checkout.join(".git/eidetic-test-hook-ran").exists(),
        "the cache hook never ran. {text}"
    );
    assert_eq!(push.status.code(), Some(2), "{text:?}");
    assert!(
        text.contains("is not the fetched head"),
        "refused for another reason. {text:?}"
    );
    for (name, stream) in [("stdout", &push.stdout), ("stderr", &push.stderr)] {
        let stream_text = String::from_utf8_lossy(stream);
        assert!(
            !stream_text.contains("HOOK_CHOSEN_TEXT_"),
            "{name} holds the hook's text: {stream_text:?}"
        );
        assert!(
            !stream.contains(&0x1b),
            "{name} holds an ESC byte: {stream_text:?}"
        );
    }
    assert_eq!(
        world.remote_refs(),
        refs_before,
        "a remote ref moved. {text}"
    );
    assert_eq!(mise_ancestor(&world.project), ancestor_before, "{text}");
}

#[test]
#[cfg(unix)]
fn test_cli_direct_push_refusal_prints_no_hook_bytes() {
    assert_cli_refusal_prints_no_hook_bytes(&[]);
}

#[test]
#[cfg(unix)]
fn test_cli_pr_push_refusal_prints_no_hook_bytes() {
    assert_cli_refusal_prints_no_hook_bytes(&["--pr"]);
}

/// A `remote.origin.uploadpack` wrapper in the cache checkout moves the bare's main
/// during the push's fetch, so the remote really moved: exit 1 with the pull-first line,
/// and nothing published. The head reads run from the filesystem root with the URL, so
/// neither goes through the wrapper.
#[test]
#[cfg(unix)]
fn test_cli_direct_push_reports_upstream_moved_during_fetch() {
    use std::os::unix::fs::PermissionsExt;
    let world = cli_push_world();
    let status = world.eidetic(
        &world.project,
        &["sync", "status", "--remote", &world.bare_url],
    );
    assert_status_exit(&status, 1, "mise.toml: Locally Modified");
    let checkout = remote_cache_checkout(&world.temp.path().join("cache"));
    let tree = world.git.output(&world.bare, &["rev-parse", "main^{tree}"]);
    let moved = world.git.output(
        &world.bare,
        &[
            "commit-tree",
            &tree,
            "-p",
            "main",
            "-m",
            "concurrent publish",
        ],
    );
    let marker = checkout.join(".git/eidetic-test-hook-ran");
    let wrapper = checkout.join(".git/eidetic-test-upload-pack.sh");
    fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\nif [ ! -e '{marker}' ]; then\n: > '{marker}'\ngit --git-dir='{bare}' update-ref refs/heads/main {moved}\nfi\nexec git upload-pack \"$@\"\n",
            marker = marker.display(),
            bare = world.bare.display(),
        ),
    )
    .unwrap();
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755)).unwrap();
    world.git.run(
        &checkout,
        &[
            "config",
            "remote.origin.uploadpack",
            &wrapper.to_string_lossy(),
        ],
    );
    let ancestor_before = mise_ancestor(&world.project);

    let push = world.push(&[]);
    let text = outputs(&push);
    assert!(marker.exists(), "the upload-pack wrapper never ran. {text}");
    assert_eq!(push.status.code(), Some(1), "{text}");
    assert!(
        text.contains("upstream changed, run eidetic sync pull"),
        "{text}"
    );
    assert_eq!(
        world
            .git
            .output(&world.bare, &["rev-parse", "refs/heads/main"]),
        moved,
        "the remote's main must be the wrapper's commit, with no sync commit on it. {text}"
    );
    assert_eq!(
        mise_ancestor(&world.project),
        ancestor_before,
        "a refused push must not advance ancestor state. {text}"
    );
}

#[test]
fn test_eidetic_command_drops_host_typesafe_key() {
    let cmd = eidetic_command(env!("CARGO_BIN_EXE_eidetic"));
    let removed = cmd
        .get_envs()
        .any(|(name, value)| name == "TYPESAFE_API_KEY" && value.is_none());
    assert!(
        removed,
        "eidetic_command must env_remove TYPESAFE_API_KEY so tests never use the host key"
    );
}

/// Edits mise.toml in a fresh project whose remote keeps the template at `template`,
/// pushes, then pulls. The push must publish the edit and the pull must keep it.
fn assert_push_publishes_and_pull_keeps_edit(temp: &Path, layout: &str, template: &str) {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let git = GitFixture::new();
    let root = temp.join(layout);
    fs::create_dir_all(&root).unwrap();
    let eidetic = sync_cli(&root);

    let project = root.join("project");
    let init_mise = init_rust_project(bin, &project);
    let bare = seed_mise_remote_at(&git, &root, "remote", template, &init_mise);
    let bare_url = bare.to_string_lossy().to_string();
    let head_before = git.output(&bare, &["rev-parse", "refs/heads/main"]);
    let local_mise = format!("{init_mise}# local edit\n");
    fs::write(project.join("mise.toml"), &local_mise).unwrap();

    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    let push_text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "[{layout}] {push_text}");
    assert_ne!(
        git.output(&bare, &["rev-parse", "refs/heads/main"]),
        head_before,
        "[{layout}] push must move the remote branch. {push_text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, template)),
        local_mise,
        "[{layout}] push must publish the local edit. {push_text}"
    );

    let pull = eidetic(&project, &["sync", "pull", "--remote", &bare_url]);
    assert_eq!(pull.status.code(), Some(0), "[{layout}] {}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(project.join("mise.toml")).unwrap(),
        local_mise,
        "[{layout}] a pull after a successful push must keep the local edit. {}",
        outputs(&pull)
    );
}

#[test]
fn test_sync_push_root_layout_remote_publishes_and_pull_keeps_edit() {
    let temp = tempdir().unwrap();
    // Control: templates under `templates/` in the remote.
    assert_push_publishes_and_pull_keeps_edit(temp.path(), "templates-layout", MISE_TEMPLATE);
    // Templates at the remote's root (no `templates/` directory).
    assert_push_publishes_and_pull_keeps_edit(
        temp.path(),
        "root-layout",
        "projects/agents/mise.toml.jinja",
    );
}

#[test]
fn test_sync_refuses_a_remote_that_is_not_a_template_repo() {
    let temp = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("project");
    init_rust_project(bin, &project);
    let gitconfig = fs::read(project.join(".gitconfig")).unwrap();
    // Repositories that are not eidetic template trees: one with only a README, and one with
    // its own projects/ directory that holds no eidetic template.
    for (name, file) in [
        ("readme", "README.md"),
        ("own-projects", "projects/website/index.html"),
    ] {
        let bare = temp.path().join(format!("{name}.git"));
        let bare_url = bare.to_string_lossy().to_string();
        git.run(
            temp.path(),
            &["init", "--bare", "-q", "-b", "main", &bare_url],
        );
        let seed = temp.path().join(format!("{name}-seed"));
        git.run(
            temp.path(),
            &["init", "-q", "-b", "main", &seed.to_string_lossy()],
        );
        let path = seed.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not templates\n").unwrap();
        git.run(&seed, &["add", "-A"]);
        git.run(&seed, &["commit", "-q", "-m", "seed"]);
        git.run(&seed, &["push", "-q", &bare_url, "main"]);
        let head_before = git.output(&bare, &["rev-parse", "refs/heads/main"]);

        for action in ["status", "pull", "push"] {
            let out = eidetic(&project, &["sync", action, "--remote", &bare_url]);
            let text = outputs(&out);
            assert_eq!(out.status.code(), Some(2), "{name} {action}: {text}");
            assert!(
                text.contains("not an eidetic template repository"),
                "{name} {action}: {text}"
            );
        }
        assert_eq!(
            fs::read(project.join(".gitconfig")).unwrap(),
            gitconfig,
            "{name}"
        );
        assert_eq!(
            git.output(&bare, &["rev-parse", "refs/heads/main"]),
            head_before,
            "{name}"
        );
    }
}

#[test]
fn test_pull_deletes_only_templates_the_remote_history_deleted() {
    let temp = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    // A full template remote whose history deletes the .gitconfig template.
    let full = seed_full_template_remote(&git, temp.path(), "full");
    let full_url = full.to_string_lossy().to_string();
    let seed = temp.path().join("full-seed");
    git.run(&seed, &["rm", "-q", GITCONFIG_TEMPLATE]);
    git.run(&seed, &["commit", "-q", "-m", "delete gitconfig template"]);
    // A later commit puts the deletion beyond the cache's depth-1 clone, so confirming
    // it needs the full history.
    fs::write(seed.join("README.md"), "later change\n").unwrap();
    git.run(&seed, &["add", "README.md"]);
    git.run(&seed, &["commit", "-q", "-m", "later change"]);
    git.run(&seed, &["push", "-q", &full_url, "main"]);
    let deleted = temp.path().join("deleted");
    init_rust_project(bin, &deleted);
    // file:// makes the cache clone really shallow (git ignores --depth for a plain path).
    let full_sync_url = format!("file://{}", full.display());
    let status = outputs(&eidetic(
        &deleted,
        &["sync", "status", "--remote", &full_sync_url],
    ));
    assert!(status.contains(".gitconfig: Deleted upstream"), "{status}");
    let pull = eidetic(&deleted, &["sync", "pull", "--remote", &full_sync_url]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert!(!deleted.join(".gitconfig").exists(), "{}", outputs(&pull));

    // A remote that holds one template and never had the others.
    let thin = temp.path().join("thin.git");
    let thin_url = thin.to_string_lossy().to_string();
    git.run(
        temp.path(),
        &["init", "--bare", "-q", "-b", "main", &thin_url],
    );
    let thin_seed = temp.path().join("thin-seed");
    git.run(
        temp.path(),
        &["init", "-q", "-b", "main", &thin_seed.to_string_lossy()],
    );
    copy_repo_templates(&temp.path().join("all-templates"));
    let hook = thin_seed.join(PRE_COMMIT_TEMPLATE);
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    fs::copy(
        temp.path()
            .join("all-templates/projects/generic/hooks/pre-commit"),
        &hook,
    )
    .unwrap();
    git.run(&thin_seed, &["add", "-A"]);
    git.run(&thin_seed, &["commit", "-q", "-m", "seed"]);
    git.run(&thin_seed, &["push", "-q", &thin_url, "main"]);
    let kept = temp.path().join("kept");
    init_rust_project(bin, &kept);
    let status = outputs(&eidetic(&kept, &["sync", "status", "--remote", &thin_url]));
    assert!(!status.contains("Deleted upstream"), "{status}");
    assert!(status.contains(".gitconfig: Missing upstream"), "{status}");
    assert!(
        status.contains("scripts/hooks/pre-commit: In Sync"),
        "{status}"
    );
    let pull = eidetic(&kept, &["sync", "pull", "--remote", &thin_url]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    for rel in [
        ".gitconfig",
        "mise.toml",
        ".agents/AGENTS.md",
        "scripts/hooks/pre-push",
    ] {
        assert!(
            kept.join(rel).exists(),
            "pull deleted {rel}: {}",
            outputs(&pull)
        );
    }
}

#[test]
fn test_pull_confirms_a_deletion_made_while_resolving_a_merge() {
    let temp = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let remote = seed_full_template_remote(&git, temp.path(), "merged");
    let remote_url = remote.to_string_lossy().to_string();
    let seed = temp.path().join("merged-seed");
    let template = seed.join(GITCONFIG_TEMPLATE);
    let original = fs::read_to_string(&template).unwrap();
    // Both branches edit the template; the merge conflict is resolved by deleting it.
    git.run(&seed, &["checkout", "-q", "-b", "side"]);
    fs::write(&template, format!("{original}# side\n")).unwrap();
    git.run(&seed, &["commit", "-q", "-am", "side edit"]);
    git.run(&seed, &["checkout", "-q", "main"]);
    fs::write(&template, format!("{original}# main\n")).unwrap();
    git.run(&seed, &["commit", "-q", "-am", "main edit"]);
    let merge = git
        .cmd(&seed)
        .args(["merge", "-q", "side"])
        .output()
        .unwrap();
    assert!(!merge.status.success(), "the fixture merge must conflict");
    git.run(&seed, &["rm", "-q", GITCONFIG_TEMPLATE]);
    git.run(&seed, &["commit", "-q", "--no-edit"]);
    fs::write(seed.join("README.md"), "later change\n").unwrap();
    git.run(&seed, &["add", "README.md"]);
    git.run(&seed, &["commit", "-q", "-m", "later change"]);
    git.run(&seed, &["push", "-q", &remote_url, "main"]);

    let project = temp.path().join("project");
    init_rust_project(bin, &project);
    let sync_url = format!("file://{}", remote.display());
    let status = outputs(&eidetic(
        &project,
        &["sync", "status", "--remote", &sync_url],
    ));
    assert!(status.contains(".gitconfig: Deleted upstream"), "{status}");
    let pull = eidetic(&project, &["sync", "pull", "--remote", &sync_url]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert!(!project.join(".gitconfig").exists(), "{}", outputs(&pull));
}

#[test]
fn test_edited_file_with_template_the_remote_never_had_is_missing_upstream() {
    let temp = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    let remote = seed_mise_remote(&git, temp.path(), "thin", &init_mise);
    let remote_url = remote.to_string_lossy().to_string();
    let edited = append_to(&project.join(".gitconfig"), "# local edit\n");

    let status = outputs(&eidetic(
        &project,
        &["sync", "status", "--remote", &remote_url],
    ));
    assert!(status.contains(".gitconfig: Missing upstream"), "{status}");
    assert!(
        line_with(&status, ".gitconfig: Missing upstream").contains("push never publishes it"),
        "{status}"
    );
    let pull = eidetic(&project, &["sync", "pull", "--remote", &remote_url]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert!(
        !project.join(".gitconfig.conflict").exists(),
        "{}",
        outputs(&pull)
    );
    assert_eq!(
        fs::read_to_string(project.join(".gitconfig")).unwrap(),
        edited
    );
    // Push agrees with status: no conflict to skip, and nothing is published.
    let head_before = git.output(&remote, &["rev-parse", "refs/heads/main"]);
    let push = eidetic(&project, &["sync", "push", "--remote", &remote_url]);
    let push_text = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{push_text}");
    assert!(!push_text.contains("unresolved conflict"), "{push_text}");
    assert!(
        line_with(&push_text, ".gitconfig:").contains("push never publishes it"),
        "{push_text}"
    );
    assert_eq!(
        git.output(&remote, &["rev-parse", "refs/heads/main"]),
        head_before
    );
}

#[test]
fn test_push_names_the_shared_template_in_remote_mode() {
    let temp = tempdir().unwrap();
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("project");
    init_rust_project(bin, &project);
    // The real template tree, so mise.toml's template has logic.
    let remote = seed_full_template_remote(&git, temp.path(), "remote");
    let remote_url = remote.to_string_lossy().to_string();
    fs::remove_file(project.join("mise.toml")).unwrap();

    let push = eidetic(&project, &["sync", "push", "--remote", &remote_url]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{text}");
    // Not the cache checkout's copy, which lives under the test's temp dir.
    let skip = line_with(&text, "mise.toml: upstream template");
    assert!(skip.contains("projects/agents/mise.toml.jinja"), "{text}");
    assert!(
        !skip.contains(&temp.path().to_string_lossy().to_string()),
        "{text}"
    );

    // The edit message too: an edited mise.toml under a template with logic.
    let edited = temp.path().join("edited");
    init_rust_project(bin, &edited);
    append_to(&edited.join("mise.toml"), "# local edit\n");
    let push = eidetic(&edited, &["sync", "push", "--remote", &remote_url]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{text}");
    let skip = line_with(&text, "mise.toml: upstream template");
    assert!(skip.contains("projects/agents/mise.toml.jinja"), "{text}");
    assert!(
        !skip.contains(&temp.path().to_string_lossy().to_string()),
        "{text}"
    );
}

/// A bare remote at `<root>/<name>.git` whose main holds a copy of this repository's
/// `templates/` tree, so a fresh `eidetic init` project starts in sync with it.
fn seed_full_template_remote(git: &GitFixture, root: &Path, name: &str) -> PathBuf {
    let bare = root.join(format!("{name}.git"));
    let bare_url = bare.to_string_lossy().to_string();
    git.run(root, &["init", "--bare", "-q", "-b", "main", &bare_url]);
    let seed = root.join(format!("{name}-seed"));
    git.run(root, &["init", "-q", "-b", "main", &seed.to_string_lossy()]);
    copy_repo_templates(&seed.join("templates"));
    git.run(&seed, &["add", "-A"]);
    git.run(&seed, &["commit", "-q", "-m", "seed"]);
    git.run(&seed, &["push", "-q", &bare_url, "main"]);
    bare
}

/// Copies this repository's `templates/` tree to `dest`.
fn copy_repo_templates(dest: &Path) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    for entry in walkdir::WalkDir::new(&source) {
        let entry = entry.expect("walk templates");
        let rel = entry.path().strip_prefix(&source).unwrap();
        let target = dest.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).unwrap();
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

const GITCONFIG_TEMPLATE: &str = "templates/projects/generic/gitconfig.repo";
const NEW_WORKTREE_TEMPLATE: &str = "templates/projects/agents/scratch/new-worktree.sh";

#[test]
fn test_sync_push_skips_boundary_deletion_and_publishes_rest() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    let project = temp.path().join("project");
    init_rust_project(bin, &project);
    let bare = seed_full_template_remote(&git, temp.path(), "remote");
    let bare_url = bare.to_string_lossy().to_string();
    let scratch_template = remote_file(&git, &bare, NEW_WORKTREE_TEMPLATE);

    // A scratch script (publish boundary) deleted locally, plus an eligible edit.
    let scratch = project.join("scratch/new-worktree.sh");
    let scratch_bytes = fs::read(&scratch).unwrap();
    fs::remove_file(&scratch).unwrap();
    let local_gitconfig = format!(
        "{}# local edit\n",
        fs::read_to_string(project.join(".gitconfig")).unwrap()
    );
    fs::write(project.join(".gitconfig"), &local_gitconfig).unwrap();

    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    let push_text = outputs(&push);
    assert_eq!(
        push.status.code(),
        Some(1),
        "a push that skipped a boundary path must exit 1. {push_text}"
    );
    assert!(
        push_text.contains(
            "scratch/new-worktree.sh: deleted locally, but it is a local-only path that push never publishes; skipped"
        ),
        "{push_text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, GITCONFIG_TEMPLATE)),
        local_gitconfig,
        "the eligible .gitconfig edit is published. {push_text}"
    );
    assert_eq!(
        remote_file(&git, &bare, NEW_WORKTREE_TEMPLATE),
        scratch_template,
        "the scratch template must be untouched. {push_text}"
    );

    // Pull keeps the deletion but must not advise a push that would refuse it.
    let pull = eidetic(&project, &["sync", "pull", "--remote", &bare_url]);
    let pull_text = outputs(&pull);
    assert_eq!(pull.status.code(), Some(0), "{pull_text}");
    assert!(!scratch.exists(), "pull keeps the local deletion (D-15)");
    assert!(
        pull_text.contains("scratch/new-worktree.sh: deleted locally")
            && !pull_text.contains("scratch/new-worktree.sh: deleted locally — push to propagate"),
        "{pull_text}"
    );
    assert!(pull_text.contains("local-only path"), "{pull_text}");

    // Negative control: restoring the script clears the skip and the push exits 0.
    fs::write(&scratch, &scratch_bytes).unwrap();
    let restored = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    assert_eq!(restored.status.code(), Some(0), "{}", outputs(&restored));
}

#[test]
fn test_sync_push_refuses_to_overwrite_template_logic() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    let bare = seed_full_template_remote(&git, temp.path(), "remote");
    let bare_url = bare.to_string_lossy().to_string();
    let template_before = remote_file(&git, &bare, MISE_TEMPLATE);
    assert!(
        template_before.contains("{%"),
        "the seeded template has logic"
    );

    fs::write(
        project.join("mise.toml"),
        format!("{init_mise}[env]\nFOO = \"1\"\n"),
    )
    .unwrap();
    let local_gitconfig = format!(
        "{}# local edit\n",
        fs::read_to_string(project.join(".gitconfig")).unwrap()
    );
    fs::write(project.join(".gitconfig"), &local_gitconfig).unwrap();

    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    let push_text = outputs(&push);
    assert_eq!(
        push.status.code(),
        Some(1),
        "a push that skipped a template must exit 1. {push_text}"
    );
    assert!(
        push_text.contains("mise.toml: upstream template")
            && push_text.contains("mise.toml.jinja contains template logic"),
        "{push_text}"
    );
    assert_eq!(
        remote_file(&git, &bare, MISE_TEMPLATE),
        template_before,
        "the template must stay byte-identical. {push_text}"
    );
    // Negative control: the non-template .gitconfig edit is published.
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, GITCONFIG_TEMPLATE)),
        local_gitconfig,
        "{push_text}"
    );
}

#[test]
fn test_first_pull_keeps_custom_gitignore_preserved_by_init() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let bare = seed_full_template_remote(&git, temp.path(), "remote");
    let bare_url = bare.to_string_lossy().to_string();

    // A project that already has its own .gitignore before `eidetic init`.
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(
        project.join(".gitignore"),
        "custom_rule_one/\ncustom_rule_two.log\n",
    )
    .unwrap();
    init_rust_project(bin, &project);
    let kept = fs::read_to_string(project.join(".gitignore")).unwrap();
    assert!(kept.contains("custom_rule_one/") && kept.contains("custom_rule_two.log"));

    let status = eidetic(&project, &["sync", "status", "--remote", &bare_url]);
    let status_text = outputs(&status);
    let pull = eidetic(&project, &["sync", "pull", "--remote", &bare_url]);
    let pull_text = outputs(&pull);
    let after = fs::read_to_string(project.join(".gitignore")).unwrap();
    let sidecar = project.join(".gitignore.conflict");
    assert!(
        (after.contains("custom_rule_one/") && after.contains("custom_rule_two.log"))
            || sidecar.is_file(),
        "the first pull silently dropped the custom rules. {pull_text}\n.gitignore:\n{after}"
    );
    assert_eq!(
        after, kept,
        "pull must leave the kept .gitignore alone. {pull_text}"
    );
    // The kept file reads as a local modification, not as an ancestor the template
    // updates.
    assert!(
        status_text.contains(".gitignore: Locally Modified"),
        "{status_text}"
    );

    // Negative control: a project with no .gitignore of its own starts in sync.
    let fresh = temp.path().join("fresh");
    init_rust_project(bin, &fresh);
    let fresh_status = eidetic(&fresh, &["sync", "status", "--remote", &bare_url]);
    assert!(
        outputs(&fresh_status).contains(".gitignore: In Sync"),
        "{}",
        outputs(&fresh_status)
    );
    let fresh_pull = eidetic(&fresh, &["sync", "pull", "--remote", &bare_url]);
    assert_eq!(
        fresh_pull.status.code(),
        Some(0),
        "{}",
        outputs(&fresh_pull)
    );
    assert_eq!(
        fs::read_to_string(fresh.join(".gitignore")).unwrap(),
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(GITIGNORE_TEMPLATE)).unwrap()
    );
}

/// A project at `<root>/<name>` holding a copy of this repository's `templates/`, so
/// `eidetic` run inside it uses that copy for init and as the local sync upstream.
fn project_with_local_templates(root: &Path, name: &str) -> PathBuf {
    let project = root.join(name);
    copy_repo_templates(&project.join("templates"));
    project
}

/// A logic-free agent rules template. The shipped `agents.md.jinja` renders its
/// repository prose from `[vars]` behind guards (D-04), so push treats it as a
/// template with logic and never publishes over it. Tests of the plain agent-template
/// push path (SEC-05 approval, the TypeSafe check) install this one instead.
const PLAIN_AGENTS_TEMPLATE: &str =
    "# Agent Rules\n\n* Run `mise run check` before requesting review or opening a PR.\n";

/// [`project_with_local_templates`] with [`PLAIN_AGENTS_TEMPLATE`] as its agent rules
/// template.
fn project_with_plain_agents(root: &Path, name: &str) -> PathBuf {
    let project = project_with_local_templates(root, name);
    fs::write(project.join(AGENTS_TEMPLATE), PLAIN_AGENTS_TEMPLATE).unwrap();
    project
}

/// `eidetic init --type rust` on `project`, run from inside it; panics on failure.
fn reinit_rust(eidetic: &impl Fn(&Path, &[&str]) -> Output, project: &Path) {
    let path = project.to_string_lossy().to_string();
    let init = eidetic(project, &["init", "--path", &path, "--type", "rust"]);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
}

#[test]
fn test_sync_status_exit_code_follows_drift() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let args = &["sync", "status"];

    let clean = eidetic(&project, args);
    assert_status_exit(&clean, 0, "");
    assert!(!String::from_utf8_lossy(&clean.stderr).contains("need attention"));

    let mise = project.join("mise.toml");
    let original = fs::read(&mise).unwrap();
    append_to(&mise, "\n# Fixture local edit\n");
    let drift = eidetic(&project, args);
    assert_status_exit(&drift, 1, "mise.toml: Locally Modified");
    assert!(String::from_utf8_lossy(&drift.stderr).contains("1 managed file(s) need attention"));

    fs::write(&mise, original).unwrap();
    let restored = eidetic(&project, args);
    assert_status_exit(&restored, 0, "");
    assert!(!String::from_utf8_lossy(&restored.stderr).contains("need attention"));
}

#[test]
fn test_template_vars_render_same_for_init_and_status() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    append_to(&project.join(AGENTS_TEMPLATE), "Team: {{ vars.team }}\n");
    fs::write(project.join(".eidetic.toml"), "[vars]\nteam = \"alpha\"\n").unwrap();
    reinit_rust(&eidetic, &project);

    let agents = fs::read_to_string(project.join(".agents/AGENTS.md")).unwrap();
    assert!(
        agents.contains("Team: alpha"),
        "init must render vars.team:\n{agents}"
    );
    let status = eidetic(&project, &["sync", "status"]);
    assert_status_exit(&status, 0, "");
    assert!(
        outputs(&status).contains(".agents/AGENTS.md: In Sync"),
        "{}",
        outputs(&status)
    );

    // Negative control: changing the value is upstream drift for the rendered file.
    fs::write(project.join(".eidetic.toml"), "[vars]\nteam = \"beta\"\n").unwrap();
    let drift = eidetic(&project, &["sync", "status"]);
    assert_status_exit(&drift, 1, ".agents/AGENTS.md: Upstream Updated");
}

/// D-14..D-16: an undefined variable in a shared template stops `eidetic sync status` with
/// exit 2 and names the shared template, the line and the variable, never the line's text.
#[test]
fn test_status_render_failure_exits_2_naming_variable() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let sentinel = "eidetic_sentinel_src_line";
    let content = append_to(
        &project.join(AGENTS_TEMPLATE),
        &format!("Owner: {{{{ vars.owner }}}} {sentinel}\n"),
    );
    let line = content
        .lines()
        .position(|text| text.contains(sentinel))
        .expect("appended line")
        + 1;

    let failed = eidetic(&project, &["sync", "status"]);
    let all = outputs(&failed);
    assert_eq!(failed.status.code(), Some(2), "{all}");
    assert!(
        all.contains("cannot render shared template projects/agents/agents.md.jinja"),
        "{all}"
    );
    assert!(all.contains(&format!("line {line}")), "{all}");
    assert!(all.contains("vars.owner"), "{all}");
    assert!(
        !all.contains(sentinel),
        "template source must not be echoed: {all}"
    );

    // Negative control: once the variable is defined the template renders, and the
    // changed rendering is ordinary upstream drift.
    fs::write(project.join(".eidetic.toml"), "[vars]\nowner = \"alice\"\n").unwrap();
    let drift = eidetic(&project, &["sync", "status"]);
    assert_status_exit(&drift, 1, ".agents/AGENTS.md: Upstream Updated");
    assert!(
        !outputs(&drift).contains("cannot render"),
        "{}",
        outputs(&drift)
    );
}

#[test]
fn test_init_manifest_type_notice() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let recorded_type = |project: &Path| -> String {
        let state = fs::read_to_string(project.join(".eidetic/state.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&state).unwrap();
        json["project_type"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };

    let project = project_with_local_templates(temp.path(), "project");
    let path = project.to_string_lossy().to_string();
    let first = eidetic(&project, &["init", "--path", &path, "--type", "node"]);
    assert_eq!(first.status.code(), Some(0), "{}", outputs(&first));
    fs::write(
        project.join(".eidetic.toml"),
        "[matrix.project]\ntype = \"rust\"\n",
    )
    .unwrap();
    let rerun = eidetic(&project, &["init", "--path", &path]);
    let text = outputs(&rerun);
    assert_eq!(rerun.status.code(), Some(0), "{text}");
    assert!(
        text.contains("matrix.project.type = rust") && text.contains("recorded type node"),
        "{text}"
    );
    assert_eq!(recorded_type(&project), "node", "{text}");

    // Negative control: with no manifest type the re-run prints no notice.
    let control = project_with_local_templates(temp.path(), "control");
    let control_path = control.to_string_lossy().to_string();
    let first = eidetic(
        &control,
        &["init", "--path", &control_path, "--type", "node"],
    );
    assert_eq!(first.status.code(), Some(0), "{}", outputs(&first));
    let rerun = eidetic(&control, &["init", "--path", &control_path]);
    let text = outputs(&rerun);
    assert_eq!(rerun.status.code(), Some(0), "{text}");
    assert!(!text.contains("matrix.project.type"), "{text}");
    assert_eq!(recorded_type(&control), "node", "{text}");
}

/// A `[vars]` value renders outward only: a push never writes it into the shared
/// template store (TMPL-01 prohibition, T-04-06).
#[test]
fn test_push_never_publishes_vars_values() {
    const CONTAINER_TEMPLATE: &str = "templates/projects/generic/container/check-in-container.sh";
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());

    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(CONTAINER_TEMPLATE);
    append_to(&template, "# team: {{ vars.team }}\n");
    fs::write(
        project.join(".eidetic.toml"),
        "[vars]\nteam = \"vars_sentinel_t8\"\n",
    )
    .unwrap();
    reinit_rust(&eidetic, &project);
    let script = project.join("scripts/check-in-container.sh");
    assert!(
        fs::read_to_string(&script)
            .unwrap()
            .contains("# team: vars_sentinel_t8"),
        "init must render vars.team into the script"
    );
    let template_before = fs::read(&template).unwrap();
    append_to(&script, "# local edit\n");
    let push = eidetic(&project, &["sync", "push"]);
    let push_text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{push_text}");
    assert!(push_text.contains("contains template logic"), "{push_text}");
    assert_eq!(
        fs::read(&template).unwrap(),
        template_before,
        "the template must stay byte-identical. {push_text}"
    );
    assert!(
        !fs::read_to_string(&template)
            .unwrap()
            .contains("vars_sentinel_t8"),
        "{push_text}"
    );

    // Control (removes the variable): the same edit over a template with no vars
    // expression and no .eidetic.toml is published.
    let control = project_with_local_templates(temp.path(), "control");
    reinit_rust(&eidetic, &control);
    append_to(
        &control.join("scripts/check-in-container.sh"),
        "# local edit\n",
    );
    let control_push = eidetic(&control, &["sync", "push"]);
    assert_eq!(
        control_push.status.code(),
        Some(0),
        "{}",
        outputs(&control_push)
    );
    assert!(
        fs::read_to_string(control.join(CONTAINER_TEMPLATE))
            .unwrap()
            .ends_with("# local edit\n"),
        "{}",
        outputs(&control_push)
    );
}

#[test]
fn test_reinit_keeps_ancestor_of_unedited_gitignore() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(GITIGNORE_TEMPLATE);

    reinit_rust(&eidetic, &project);
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains(".gitignore: In Sync"), "{status}");

    // Another developer changes the shared template.
    let upstream = format!(
        "{}new_upstream_rule/\n",
        fs::read_to_string(&template).unwrap()
    );
    fs::write(&template, &upstream).unwrap();
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains(".gitignore: Upstream Updated"), "{status}");

    // Re-running init without editing .gitignore must not turn it into a local edit.
    reinit_rust(&eidetic, &project);
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        status.contains(".gitignore: Upstream Updated")
            && !status.contains(".gitignore: Locally Modified"),
        "{status}"
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(
        fs::read_to_string(&template).unwrap(),
        upstream,
        "push must not revert the upstream change. {}",
        outputs(&push)
    );
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(project.join(".gitignore")).unwrap(),
        upstream,
        "pull applies the upstream change. {}",
        outputs(&pull)
    );

    // Negative control: a real edit survives a re-init as a local modification.
    let edited = format!("{upstream}edited_rule/\n");
    fs::write(project.join(".gitignore"), &edited).unwrap();
    reinit_rust(&eidetic, &project);
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains(".gitignore: Locally Modified"), "{status}");
    assert_eq!(
        fs::read_to_string(project.join(".gitignore")).unwrap(),
        edited
    );

    // Negative control (CR-03): a custom .gitignore with no prior state reads as a
    // local modification and pull keeps it.
    let custom = project_with_local_templates(temp.path(), "custom");
    let custom_rules = "custom_rule_one/\ngraphify-out/*\n";
    fs::write(custom.join(".gitignore"), custom_rules).unwrap();
    reinit_rust(&eidetic, &custom);
    let status = outputs(&eidetic(&custom, &["sync", "status"]));
    assert!(status.contains(".gitignore: Locally Modified"), "{status}");
    let pull = eidetic(&custom, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(custom.join(".gitignore")).unwrap(),
        custom_rules,
        "{}",
        outputs(&pull)
    );
}

#[test]
fn test_init_refuses_corrupt_prior_state() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("project");
    let state = project.join(".eidetic/state.json");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(&state, "{not json").unwrap();
    let path = project.to_string_lossy().to_string();

    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    assert_eq!(init.status.code(), Some(2), "{}", outputs(&init));
    assert_eq!(fs::read_to_string(&state).unwrap(), "{not json");
    assert!(
        !project.join(".gitignore").exists() && !project.join("mise.toml").exists(),
        "init must stop before touching any file. {}",
        outputs(&init)
    );

    // Negative control: without the corrupt state the same init succeeds.
    fs::remove_file(&state).unwrap();
    reinit_rust(&eidetic, &project);
}

/// The line of `text` that mentions `needle`, or "" when none does.
fn line_with<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|line| line.contains(needle))
        .unwrap_or("")
}

#[test]
fn test_push_never_deletes_a_template_with_logic() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    fs::remove_file(project.join("mise.toml")).unwrap();
    // Negative control: a template without logic is still deleted by push (D-14).
    fs::remove_file(project.join(".gitconfig")).unwrap();

    let path = project.to_string_lossy().to_string();
    let init = outputs(&eidetic(
        &project,
        &["init", "--path", &path, "--type", "rust"],
    ));
    let init_line = line_with(&init, "mise.toml is tracked but missing");
    assert!(init_line.contains("push skips the deletion"), "{init}");
    assert!(
        line_with(&init, ".gitconfig is tracked but missing").contains("will delete"),
        "{init}"
    );
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    let mise_line = line_with(&status, "mise.toml: Deleted locally");
    assert!(
        mise_line.contains("push skips it: its template has logic"),
        "{status}"
    );
    // The template is named by its path in the shared templates, not a local copy's path.
    assert!(
        mise_line.contains("delete projects/agents/mise.toml.jinja from the shared templates")
            && !mise_line.contains(&project.to_string_lossy().to_string()),
        "{status}"
    );
    let pull = outputs(&eidetic(&project, &["sync", "pull"]));
    assert!(
        line_with(&pull, "mise.toml: deleted locally")
            .contains("push skips it: its template has logic"),
        "{pull}"
    );
    assert!(
        line_with(&status, ".gitconfig: Deleted locally")
            .contains("push deletes the shared template"),
        "{status}"
    );

    let push = eidetic(&project, &["sync", "push"]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{text}");
    let skip = line_with(&text, "mise.toml: upstream template");
    assert!(
        skip.contains("projects/agents/mise.toml.jinja")
            && !skip.contains(&project.to_string_lossy().to_string()),
        "{text}"
    );
    assert!(
        line_with(&text, "mise.toml: upstream template")
            .contains("deleting it would remove it for every project"),
        "{text}"
    );
    assert!(
        project.join(MISE_TEMPLATE).exists(),
        "push deleted a template with logic"
    );
    assert!(!project.join(GITCONFIG_TEMPLATE).exists(), "{text}");
}

#[test]
fn test_status_and_push_agree_on_edit_under_template_logic() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());

    let project = temp.path().join("project");
    let init_mise = init_rust_project(bin, &project);
    let bare = seed_full_template_remote(&git, temp.path(), "remote");
    let bare_url = bare.to_string_lossy().to_string();
    let env_block = "[env]\nFOO = \"1\"\n";
    fs::write(project.join("mise.toml"), format!("{init_mise}{env_block}")).unwrap();
    let local_gitconfig = format!(
        "{}# local edit\n",
        fs::read_to_string(project.join(".gitconfig")).unwrap()
    );
    fs::write(project.join(".gitconfig"), &local_gitconfig).unwrap();

    let status = outputs(&eidetic(
        &project,
        &["sync", "status", "--remote", &bare_url],
    ));
    let mise_line = line_with(&status, "mise.toml: Locally Modified");
    assert!(
        !mise_line.is_empty()
            && !mise_line.contains("ready to push")
            && mise_line.contains("template has logic")
            && mise_line.contains("move the change into mise.local.toml"),
        "{status}"
    );
    // Negative control: an edit under a template without logic is still pushable.
    assert!(
        status.contains(".gitconfig: Locally Modified (ready to push)"),
        "{status}"
    );

    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    let push_text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{push_text}");
    let skip_line = line_with(&push_text, "mise.toml: upstream template");
    assert!(
        skip_line.contains("for this project only, move the change into mise.local.toml")
            && skip_line.contains("for every project, edit"),
        "{push_text}"
    );
    assert_eq!(
        format!("{}\n", remote_file(&git, &bare, GITCONFIG_TEMPLATE)),
        local_gitconfig,
        "the .gitconfig edit is published. {push_text}"
    );

    // Following the hint clears the skip.
    fs::write(project.join("mise.local.toml"), env_block).unwrap();
    fs::write(project.join("mise.toml"), &init_mise).unwrap();
    let status = outputs(&eidetic(
        &project,
        &["sync", "status", "--remote", &bare_url],
    ));
    assert!(
        status.contains("mise.toml: Layered Override Active"),
        "{status}"
    );
    let push = eidetic(&project, &["sync", "push", "--remote", &bare_url]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
}

/// `.eidetic/state.json` of `project`, parsed.
fn state_json(project: &Path) -> serde_json::Value {
    let text = fs::read_to_string(project.join(".eidetic/state.json")).expect("read state.json");
    serde_json::from_str(&text).expect("parse state.json")
}

/// Appends `text` to the file at `path` and returns the new content.
fn append_to(path: &Path, text: &str) -> String {
    let content = format!("{}{text}", fs::read_to_string(path).unwrap());
    fs::write(path, &content).unwrap();
    content
}

const PRE_PUSH_TEMPLATE: &str = "templates/projects/generic/hooks/pre-push";
const COMMIT_MSG_TEMPLATE: &str = "templates/projects/generic/hooks/commit-msg";
const PRE_COMMIT_TEMPLATE: &str = "templates/projects/generic/hooks/pre-commit";
const AGENTS_TEMPLATE: &str = "templates/projects/agents/agents.md.jinja";

#[test]
fn test_reinit_leaves_tracked_gitignore_without_graphify_block() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(GITIGNORE_TEMPLATE);

    reinit_rust(&eidetic, &project);
    // Another developer drops the graphify block from the shared template.
    let upstream: String = fs::read_to_string(&template)
        .unwrap()
        .lines()
        .filter(|line| !line.contains("graphify-out"))
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write(&template, &upstream).unwrap();
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains(".gitignore: Upstream Updated"), "{status}");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(project.join(".gitignore")).unwrap(),
        upstream
    );

    // Re-running init must leave the tracked file to sync: no graphify append.
    reinit_rust(&eidetic, &project);
    assert_eq!(
        fs::read_to_string(project.join(".gitignore")).unwrap(),
        upstream,
        "re-init must not rewrite a tracked .gitignore"
    );
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        status.contains(".gitignore: In Sync") && !status.contains(".gitignore: Locally Modified"),
        "{status}"
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(
        fs::read_to_string(&template).unwrap(),
        upstream,
        "push must not re-add the graphify block upstream. {}",
        outputs(&push)
    );

    // Negative control: a fresh project starts In Sync with the template as is.
    let fresh = project_with_local_templates(temp.path(), "fresh");
    reinit_rust(&eidetic, &fresh);
    let status = outputs(&eidetic(&fresh, &["sync", "status"]));
    assert!(status.contains(".gitignore: In Sync"), "{status}");
    assert_eq!(
        fs::read_to_string(fresh.join(".gitignore")).unwrap(),
        fs::read_to_string(fresh.join(GITIGNORE_TEMPLATE)).unwrap()
    );

    // Negative control (CR-03): a custom .gitignore with no prior record still gets
    // the graphify block appended on first init and reads as a local modification.
    let custom = project_with_local_templates(temp.path(), "custom");
    fs::write(custom.join(".gitignore"), "custom_rule_one/\n").unwrap();
    reinit_rust(&eidetic, &custom);
    let kept = fs::read_to_string(custom.join(".gitignore")).unwrap();
    assert!(
        kept.starts_with("custom_rule_one/\n") && kept.contains("graphify-out/*"),
        "{kept}"
    );
    let status = outputs(&eidetic(&custom, &["sync", "status"]));
    assert!(status.contains(".gitignore: Locally Modified"), "{status}");
}

#[test]
fn test_reinit_keeps_record_of_file_whose_template_is_missing() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(PRE_PUSH_TEMPLATE);
    let hook = project.join("scripts/hooks/pre-push");

    reinit_rust(&eidetic, &project);
    let edited = append_to(&hook, "# local hook edit\n");
    let record_before = state_json(&project)["files"]["scripts/hooks/pre-push"].clone();
    assert!(record_before.is_object(), "{record_before}");

    // The template is missing while init re-runs.
    let parked = temp.path().join("parked-pre-push");
    fs::rename(&template, &parked).unwrap();
    reinit_rust(&eidetic, &project);
    fs::rename(&parked, &template).unwrap();

    assert_eq!(fs::read_to_string(&hook).unwrap(), edited);
    assert_eq!(
        state_json(&project)["files"]["scripts/hooks/pre-push"],
        record_before,
        "re-init must carry the record forward unchanged"
    );
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        status.contains("scripts/hooks/pre-push: Locally Modified"),
        "{status}"
    );
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(&hook).unwrap(),
        edited,
        "pull must not overwrite the local edit. {}",
        outputs(&pull)
    );
}

#[test]
fn test_reinit_keeps_local_edit_of_file_it_would_rewrite() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");

    reinit_rust(&eidetic, &project);
    let edited = append_to(&project.join(".gitconfig"), "# local edit\n");
    // An unedited file whose template changed upstream since the first init.
    let pre_commit = project.join("scripts/hooks/pre-commit");
    let init_pre_commit = fs::read_to_string(&pre_commit).unwrap();
    let upstream_pre_commit = append_to(&project.join(PRE_COMMIT_TEMPLATE), "# upstream edit\n");

    reinit_rust(&eidetic, &project);
    assert_eq!(
        fs::read_to_string(project.join(".gitconfig")).unwrap(),
        edited,
        "re-init must not overwrite a local edit"
    );
    assert_eq!(
        fs::read_to_string(&pre_commit).unwrap(),
        init_pre_commit,
        "re-init leaves a tracked file to sync"
    );
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        status.contains(".gitconfig: Locally Modified (ready to push)"),
        "{status}"
    );
    assert!(
        status.contains("scripts/hooks/pre-commit: Upstream Updated"),
        "{status}"
    );
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(&pre_commit).unwrap(),
        upstream_pre_commit
    );
    assert_eq!(
        fs::read_to_string(project.join(".gitconfig")).unwrap(),
        edited
    );
}

#[test]
fn test_open_conflict_survives_reinit() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");

    reinit_rust(&eidetic, &project);
    let local = append_to(&project.join(".gitignore"), "local_rule/\n");
    append_to(&project.join(GITIGNORE_TEMPLATE), "upstream_rule/\n");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
    let sidecar = project.join(".gitignore.conflict");
    let notes = append_to(&sidecar, "# my resolution notes\n");
    let conflict_before = state_json(&project)["conflicts"][".gitignore"].clone();
    assert!(conflict_before.is_object(), "{conflict_before}");

    reinit_rust(&eidetic, &project);
    assert_eq!(fs::read_to_string(&sidecar).unwrap(), notes);
    assert_eq!(
        fs::read_to_string(project.join(".gitignore")).unwrap(),
        local
    );
    assert_eq!(
        state_json(&project)["conflicts"][".gitignore"],
        conflict_before,
        "re-init must keep the open conflict"
    );

    let resolve = eidetic(&project, &["sync", "resolve", ".gitignore"]);
    assert_eq!(resolve.status.code(), Some(0), "{}", outputs(&resolve));
    assert!(!sidecar.exists(), "{}", outputs(&resolve));
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains(".gitignore: Locally Modified"), "{status}");
}

#[test]
fn test_tombstones_survive_reinit() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");

    reinit_rust(&eidetic, &project);
    // Upstream deletes two hook templates: commit-msg is unedited locally (D-12),
    // pre-push is edited locally and then kept as an unmanaged file (D-13).
    append_to(
        &project.join("scripts/hooks/pre-push"),
        "# local hook edit\n",
    );
    fs::remove_file(project.join(COMMIT_MSG_TEMPLATE)).unwrap();
    fs::remove_file(project.join(PRE_PUSH_TEMPLATE)).unwrap();
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
    let resolve = eidetic(&project, &["sync", "resolve", "scripts/hooks/pre-push"]);
    assert_eq!(resolve.status.code(), Some(0), "{}", outputs(&resolve));
    assert!(!project.join("scripts/hooks/commit-msg").exists());
    let before = state_json(&project);
    let tombstones = before["tombstones"].clone();
    assert_eq!(
        tombstones["scripts/hooks/pre-push"]["kept_unmanaged"],
        serde_json::Value::Bool(true),
        "{before}"
    );
    assert!(
        tombstones["scripts/hooks/commit-msg"].is_object(),
        "{before}"
    );
    let status_before =
        String::from_utf8_lossy(&eidetic(&project, &["sync", "status"]).stdout).into_owned();

    reinit_rust(&eidetic, &project);
    let after = state_json(&project);
    assert_eq!(after["tombstones"], tombstones, "{after}");
    assert!(
        after["files"]["scripts/hooks/pre-push"].is_null(),
        "{after}"
    );
    assert!(
        after["files"]["scripts/hooks/commit-msg"].is_null(),
        "{after}"
    );
    let status_after =
        String::from_utf8_lossy(&eidetic(&project, &["sync", "status"]).stdout).into_owned();
    assert_eq!(status_after, status_before);
}

#[test]
fn test_status_and_push_agree_on_agent_rules_under_template_logic() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let agents = Path::new(".agents/AGENTS.md");

    // Agent rules (published only with --force) under a template with logic.
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(AGENTS_TEMPLATE);
    let logic = append_to(
        &template,
        "{% if project_type %}<!-- typed -->{% endif %}\n",
    );
    reinit_rust(&eidetic, &project);
    append_to(&project.join(agents), "local agent rule\n");

    let status = outputs(&eidetic(&project, &["sync", "status"]));
    let status_line = line_with(&status, ".agents/AGENTS.md: Locally Modified");
    assert!(
        status_line.contains("template has logic")
            && status_line.contains(".agents/AGENTS.local.md")
            && !status_line.contains("--force"),
        "{status}"
    );
    for args in [&["sync", "push"][..], &["sync", "push", "--force"][..]] {
        let push = eidetic(&project, args);
        let push_text = outputs(&push);
        assert_eq!(push.status.code(), Some(1), "{args:?}: {push_text}");
        let skip_line = line_with(&push_text, ".agents/AGENTS.md:");
        assert!(
            skip_line.contains("template logic")
                && skip_line.contains(".agents/AGENTS.local.md")
                && !skip_line.contains("--force"),
            "{args:?}: {push_text}"
        );
        assert_eq!(fs::read_to_string(&template).unwrap(), logic, "{push_text}");
    }

    // Negative control: under a template without logic, --force is the remedy and it
    // publishes the edit.
    let plain = project_with_plain_agents(temp.path(), "plain");
    reinit_rust(&eidetic, &plain);
    let edited = append_to(&plain.join(agents), "local agent rule\n");
    let status = outputs(&eidetic(&plain, &["sync", "status"]));
    assert!(
        status.contains(".agents/AGENTS.md: Locally Modified (push with --force to publish)"),
        "{status}"
    );
    let push = eidetic(&plain, &["sync", "push"]);
    let push_text = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{push_text}");
    assert!(
        line_with(&push_text, ".agents/AGENTS.md:").contains("re-run with --force"),
        "{push_text}"
    );
    let push = eidetic(&plain, &["sync", "push", "--force"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(
        fs::read_to_string(plain.join(AGENTS_TEMPLATE)).unwrap(),
        edited
    );
}

#[test]
fn test_reinit_keeps_open_conflict_with_no_ancestor() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(PRE_PUSH_TEMPLATE);
    let hook = project.join("scripts/hooks/pre-push");

    // A missing required template stops init before any write (D-10), so the hook
    // can no longer end up unrecorded that way.
    let parked = temp.path().join("parked-pre-push");
    fs::rename(&template, &parked).unwrap();
    let tree = snapshot_tree(&project);
    let refused = init_rust(&eidetic, &project);
    let refused_text = outputs(&refused);
    assert_eq!(refused.status.code(), Some(2), "{refused_text}");
    assert_tree_unchanged(&project, &tree, &refused_text);
    fs::rename(&parked, &template).unwrap();

    // The hook has no record (its record is dropped from state.json); the user writes
    // their own, which differs from the template.
    reinit_rust(&eidetic, &project);
    let mut state = state_json(&project);
    state["files"]
        .as_object_mut()
        .unwrap()
        .remove("scripts/hooks/pre-push")
        .unwrap();
    fs::write(project.join(".eidetic/state.json"), state.to_string()).unwrap();
    fs::write(&hook, "#!/bin/sh\n# user hook\n").unwrap();
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
    let before = state_json(&project);
    assert!(
        before["conflicts"]["scripts/hooks/pre-push"].is_object()
            && before["files"]["scripts/hooks/pre-push"].is_null(),
        "{before}"
    );

    reinit_rust(&eidetic, &project);
    assert_eq!(
        fs::read_to_string(&hook).unwrap(),
        "#!/bin/sh\n# user hook\n",
        "re-init must not overwrite the conflicted local file"
    );
    let after = state_json(&project);
    assert_eq!(after["conflicts"], before["conflicts"], "{after}");
    assert!(
        after["files"]["scripts/hooks/pre-push"].is_null(),
        "{after}"
    );
    let resolve = eidetic(&project, &["sync", "resolve", "scripts/hooks/pre-push"]);
    assert_eq!(resolve.status.code(), Some(0), "{}", outputs(&resolve));
}

/// `eidetic init --type rust` on `project`, run from inside it; returns both streams and
/// panics unless it exits 0.
fn init_output(eidetic: &impl Fn(&Path, &[&str]) -> Output, project: &Path) -> String {
    let path = project.to_string_lossy().to_string();
    let init = eidetic(project, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(0), "{text}");
    text
}

#[test]
fn test_project_gitignore_ignores_per_machine_state() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    reinit_rust(&eidetic, &project);
    assert!(project.join(".eidetic/state.json").is_file());

    let ignored = |path: &str| {
        let out = git
            .cmd(&project)
            .args(["check-ignore", "-q", path])
            .output()
            .expect("git check-ignore");
        match out.status.code() {
            Some(0) => true,
            Some(1) => false,
            other => panic!("git check-ignore {path} failed ({other:?})"),
        }
    };
    // The ancestor ledger is per machine: committing it makes a second machine's init
    // treat every uncommitted managed file as deleted locally.
    assert!(
        ignored(".eidetic/state.json"),
        "init's .gitignore commits state.json"
    );
    // Negative controls: managed files and other `.eidetic/` content stay committable.
    assert!(
        !ignored(".gitconfig"),
        "the managed file itself must stay tracked"
    );
    assert!(!ignored(".eidetic/overrides/mise.toml"));

    // Second, independent count: what `git status` offers to commit.
    let untracked = git.output(
        &project,
        &["status", "--porcelain", "--untracked-files=all"],
    );
    assert!(!untracked.contains(".eidetic/state.json"), "{untracked}");
    assert!(untracked.contains("?? .gitconfig"), "{untracked}");
}

#[test]
fn test_reinit_warns_that_push_deletes_template_of_missing_tracked_file() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let hook = project.join("scripts/hooks/pre-push");
    reinit_rust(&eidetic, &project);

    // Negative control: a re-init with every managed file present warns about none.
    let clean = init_output(&eidetic, &project);
    assert!(!clean.contains("tracked but missing"), "{clean}");
    assert!(
        clean.contains("Configured tracked .gitconfig & chained scripts/hooks"),
        "{clean}"
    );

    fs::remove_file(&hook).unwrap();
    let init = init_output(&eidetic, &project);
    let warning = line_with(&init, "scripts/hooks/pre-push is tracked but missing");
    assert!(
        warning.contains("a plain eidetic sync push will delete its shared template"),
        "{init}"
    );
    assert!(
        !hook.exists(),
        "init must not recreate a deleted tracked file (D-15)"
    );
    assert!(
        !init.contains("Configured tracked .gitconfig & chained scripts/hooks"),
        "init claims the hooks are in place: {init}"
    );
    assert!(
        init.contains("Initialized workflow tasks (mise.toml, scratch/)"),
        "{init}"
    );

    let status = outputs(&eidetic(&project, &["sync", "status"]));
    let hint = line_with(&status, "scripts/hooks/pre-push: Deleted locally");
    assert!(
        hint.contains("push deletes the shared template"),
        "{status}"
    );

    // The warning's claim: a plain push deletes the shared template.
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert!(
        !project.join(PRE_PUSH_TEMPLATE).exists(),
        "{}",
        outputs(&push)
    );
}

#[test]
fn test_reinit_missing_file_warning_follows_push_boundary() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_plain_agents(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    for rel in [".agents/AGENTS.md", "scratch/new-worktree.sh", "mise.toml"] {
        fs::remove_file(project.join(rel)).unwrap();
    }

    let init = init_output(&eidetic, &project);
    let agents = line_with(&init, ".agents/AGENTS.md is tracked but missing");
    assert!(
        agents.contains("eidetic sync push --force will delete its shared template")
            && !agents.contains("a plain eidetic sync push will delete"),
        "{init}"
    );
    let scratch = line_with(&init, "scratch/new-worktree.sh is tracked but missing");
    assert!(
        scratch.contains("never publishes") && !scratch.contains("will delete"),
        "{init}"
    );
    // mise.toml's template has logic, which push never deletes (a plain-delete
    // template is covered by test_push_never_deletes_a_template_with_logic).
    let mise = line_with(&init, "mise.toml is tracked but missing");
    assert!(
        mise.contains("push skips the deletion") && !mise.contains("will delete"),
        "{init}"
    );
    for rel in [".agents/AGENTS.md", "scratch/new-worktree.sh", "mise.toml"] {
        assert!(!project.join(rel).exists(), "init recreated {rel}: {init}");
    }
    assert!(
        !init.contains("Initialized workflow tasks (mise.toml, scratch/)"),
        "init claims mise.toml and scratch/ are in place: {init}"
    );

    let status = outputs(&eidetic(&project, &["sync", "status"]));
    let hint = line_with(&status, ".agents/AGENTS.md: Deleted locally");
    assert!(hint.contains("deletes the shared template"), "{status}");

    // A plain push refuses the agent rules deletion and never publishes scratch/.
    let push = eidetic(&project, &["sync", "push"]);
    assert!(project.join(AGENTS_TEMPLATE).exists(), "{}", outputs(&push));
    assert!(
        project.join(NEW_WORKTREE_TEMPLATE).exists(),
        "{}",
        outputs(&push)
    );
    assert!(project.join(MISE_TEMPLATE).exists(), "{}", outputs(&push));
}

#[test]
fn test_reinit_does_not_warn_of_deletion_for_open_conflict() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);

    // pre-push: deleted locally while upstream changed it, so pull records a conflict
    // (D-15) and push skips it. commit-msg: deleted locally, upstream unchanged.
    fs::remove_file(project.join("scripts/hooks/pre-push")).unwrap();
    fs::remove_file(project.join("scripts/hooks/commit-msg")).unwrap();
    let upstream = append_to(&project.join(PRE_PUSH_TEMPLATE), "# upstream change\n");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
    let state = state_json(&project);
    assert!(
        state["conflicts"]["scripts/hooks/pre-push"].is_object(),
        "{state}"
    );

    let init = init_output(&eidetic, &project);
    assert!(
        !init.contains("scripts/hooks/pre-push is tracked but missing"),
        "push does not delete a conflicted file's template: {init}"
    );
    // Negative control: the unconflicted deletion in the same run is warned about.
    assert!(
        line_with(&init, "scripts/hooks/commit-msg is tracked but missing")
            .contains("a plain eidetic sync push will delete its shared template"),
        "{init}"
    );

    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(
        fs::read_to_string(project.join(PRE_PUSH_TEMPLATE)).unwrap(),
        upstream,
        "{}",
        outputs(&push)
    );
    assert!(
        !project.join(COMMIT_MSG_TEMPLATE).exists(),
        "{}",
        outputs(&push)
    );
}

/// Exit 0 of `git check-ignore -q <path>` in `project`: true when ignored, false when
/// not, panics on any other outcome.
fn check_ignored(git: &GitFixture, project: &Path, path: &str) -> bool {
    let out = git
        .cmd(project)
        .args(["check-ignore", "-q", path])
        .output()
        .expect("git check-ignore");
    match out.status.code() {
        Some(0) => true,
        Some(1) => false,
        other => panic!("git check-ignore {path} failed ({other:?})"),
    }
}

/// Commits the index of `project` with `message`. The hooks and commit signing that
/// `eidetic init` configures are not under test here and would make the fixture depend on
/// host tools (gitleaks) and signing keys.
fn commit_without_project_hooks(git: &GitFixture, project: &Path, message: &str) {
    git.run(
        project,
        &[
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            message,
        ],
    );
}

/// `eidetic doctor --repo <project>`; returns both streams.
fn doctor_output(eidetic: &impl Fn(&Path, &[&str]) -> Output, project: &Path) -> String {
    let path = project.to_string_lossy().to_string();
    outputs(&eidetic(project, &["doctor", "--repo", &path]))
}

/// Status (`Pass`, `Warning`, ...) of doctor's per-machine state check on `project`,
/// read from `eidetic doctor --format json`; panics if the check is absent.
fn state_check_status(eidetic: &impl Fn(&Path, &[&str]) -> Output, project: &Path) -> String {
    let path = project.to_string_lossy().to_string();
    let json = eidetic(project, &["doctor", "--repo", &path, "--format", "json"]);
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).expect("doctor json");
    let state_check = report["repo"]
        .as_array()
        .expect("repo reports")
        .iter()
        .find(|r| r["name"] == "Per-machine sync state (.eidetic/state.json)")
        .unwrap_or_else(|| panic!("no state check: {report}"));
    state_check["status"]["status"]
        .as_str()
        .unwrap_or_else(|| panic!("state check has no status: {state_check}"))
        .to_string()
}

#[test]
fn test_doctor_reports_tracked_per_machine_state_with_remedy() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    reinit_rust(&eidetic, &project);
    assert!(check_ignored(&git, &project, ".eidetic/state.json"));
    let remedy = "git rm --cached .eidetic/state.json";

    // Negative control (a): fresh init leaves state.json untracked, so no finding.
    let fresh = doctor_output(&eidetic, &project);
    assert!(fresh.contains("Per-machine sync state"), "{fresh}");
    assert!(!fresh.contains(remedy), "{fresh}");
    assert_eq!(state_check_status(&eidetic, &project), "Pass");

    // Committed despite the ignore rule (as before the template ignored it).
    git.run(&project, &["add", "-f", ".eidetic/state.json"]);
    commit_without_project_hooks(&git, &project, "chore: track state");
    let tracked = doctor_output(&eidetic, &project);
    assert!(
        tracked.contains(".eidetic/state.json is tracked by git"),
        "{tracked}"
    );
    assert!(tracked.contains(remedy), "{tracked}");
    // Same severity as doctor's other repository findings: a warning, which leaves the
    // exit code to the other checks.
    assert_eq!(state_check_status(&eidetic, &project), "Warning");

    // Negative control (b): after the remedy the finding is gone and the file stays.
    git.run(&project, &["rm", "-q", "--cached", ".eidetic/state.json"]);
    commit_without_project_hooks(&git, &project, "chore: untrack state");
    assert!(project.join(".eidetic/state.json").is_file());
    let fixed = doctor_output(&eidetic, &project);
    assert!(fixed.contains("Per-machine sync state"), "{fixed}");
    assert!(!fixed.contains(remedy), "{fixed}");
    assert_eq!(state_check_status(&eidetic, &project), "Pass");
}

#[test]
fn test_project_gitignore_ignores_state_staging_temp_files() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    reinit_rust(&eidetic, &project);

    // tempfile's NamedTempFile::new_in(".eidetic") names: ".tmp" + 6 random characters.
    let staging_temp = ".eidetic/.tmpQ1w2E3";
    let override_file = ".eidetic/overrides/mise.toml";
    assert!(check_ignored(&git, &project, staging_temp));
    // Negative control: committed `.eidetic/` content is not ignored.
    assert!(!check_ignored(&git, &project, override_file));

    // Second, independent count: what `git status` offers to commit.
    fs::write(project.join(staging_temp), "{}").unwrap();
    fs::create_dir_all(project.join(".eidetic/overrides")).unwrap();
    fs::write(project.join(override_file), "[tools]\n").unwrap();
    let untracked = git.output(
        &project,
        &["status", "--porcelain", "--untracked-files=all"],
    );
    assert!(!untracked.contains(".tmpQ1w2E3"), "{untracked}");
    assert!(
        untracked.contains("?? .eidetic/overrides/mise.toml"),
        "{untracked}"
    );
}

/// A file outside every project and template tree holding `HOST_SECRET`, standing in
/// for a host file a planted symlink points at.
#[cfg(unix)]
const HOST_SECRET: &str = "HOST_ONLY_SECRET_CONTENT\n";

#[cfg(unix)]
fn host_secret_file(root: &Path) -> PathBuf {
    let path = root.join("host_secret");
    fs::write(&path, HOST_SECRET).unwrap();
    path
}

#[cfg(unix)]
#[test]
fn test_pull_refuses_symlinked_template() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let template = project.join(GITCONFIG_TEMPLATE);

    // Negative control: a regular upstream change is pulled.
    let upstream = append_to(&template, "# upstream change\n");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(project.join(".gitconfig")).unwrap(),
        upstream
    );

    // The template becomes a symlink to a host file.
    fs::remove_file(&template).unwrap();
    symlink(host_secret_file(temp.path()), &template).unwrap();
    let pull = eidetic(&project, &["sync", "pull"]);
    let text = outputs(&pull);
    assert_eq!(pull.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
    assert_eq!(
        fs::read_to_string(project.join(".gitconfig")).unwrap(),
        upstream,
        "pull copied the symlink target into the project"
    );
}

#[cfg(unix)]
#[test]
fn test_init_refuses_symlinked_template() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(GITCONFIG_TEMPLATE);
    fs::remove_file(&template).unwrap();
    symlink(host_secret_file(temp.path()), &template).unwrap();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_ne!(init.status.code(), Some(0), "{text}");
    assert!(text.contains("symlink"), "{text}");
    let written = fs::read_to_string(project.join(".gitconfig")).unwrap_or_default();
    assert!(!written.contains("HOST_ONLY_SECRET"), "{written}");
}

#[cfg(unix)]
#[test]
fn test_init_refuses_symlinked_destination_file() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let outside = temp.path().join("CLAUDE.md");
    fs::write(&outside, "# precious shared rules\n").unwrap();
    fs::create_dir_all(project.join(".agents")).unwrap();
    let agents = project.join(".agents/AGENTS.md");
    symlink(&outside, &agents).unwrap();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
    assert_eq!(
        fs::read_to_string(&outside).unwrap(),
        "# precious shared rules\n",
        "init wrote through the symlink"
    );
    assert!(
        !project.join(".gitconfig").exists(),
        "init wrote files before refusing"
    );

    // Negative control: a regular file at the same path is written.
    fs::remove_file(&agents).unwrap();
    reinit_rust(&eidetic, &project);
    let meta = fs::symlink_metadata(&agents).unwrap();
    assert!(meta.file_type().is_file(), "{meta:?}");
    assert_ne!(fs::read_to_string(&agents).unwrap(), "");
}

#[cfg(unix)]
#[test]
fn test_init_refuses_symlinked_destination_dir() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let outside = temp.path().join("outside_scripts");
    fs::create_dir_all(&outside).unwrap();
    let scripts = project.join("scripts");
    symlink(&outside, &scripts).unwrap();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
    let leaked: Vec<_> = fs::read_dir(&outside).unwrap().collect();
    assert!(
        leaked.is_empty(),
        "init created {leaked:?} outside the project"
    );

    // Negative control: a regular directory at the same path is written into.
    fs::remove_file(&scripts).unwrap();
    reinit_rust(&eidetic, &project);
    assert!(project.join("scripts/hooks/pre-commit").is_file());
}

#[test]
fn test_reinit_without_type_keeps_recorded_type() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let path = project.to_string_lossy().to_string();
    let recorded_type = |project: &Path| -> String {
        let state = fs::read_to_string(project.join(".eidetic/state.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&state).unwrap();
        json["project_type"].as_str().unwrap().to_string()
    };

    let init = eidetic(&project, &["init", "--path", &path, "--type", "node"]);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    let node_mise = fs::read_to_string(project.join("mise.toml")).unwrap();

    let init = eidetic(&project, &["init", "--path", &path]);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    assert_eq!(recorded_type(&project), "node");
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains("mise.toml: In Sync"), "{status}");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(project.join("mise.toml")).unwrap(),
        node_mise
    );

    // Negative control: an explicit --type still changes the recorded type. The
    // change leaves the recorded mise.toml for pull, so init exits 1 (D-12 WR-02).
    let init = init_rust(&eidetic, &project);
    assert_eq!(init.status.code(), Some(1), "{}", outputs(&init));
    assert_eq!(recorded_type(&project), "rust");
}

#[test]
fn test_init_keeps_non_utf8_gitignore_rules() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let original: &[u8] = b"# caf\xe9 rules\nsecrets/\n.env\n";
    fs::write(project.join(".gitignore"), original).unwrap();

    reinit_rust(&eidetic, &project);
    let after = fs::read(project.join(".gitignore")).unwrap();
    assert!(
        after.starts_with(original),
        "existing rules lost: {}",
        String::from_utf8_lossy(&after)
    );
    assert!(
        String::from_utf8_lossy(&after).contains("graphify-out/*"),
        "{}",
        String::from_utf8_lossy(&after)
    );
}

#[cfg(unix)]
#[test]
fn test_init_refuses_unreadable_gitignore() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let gitignore = project.join(".gitignore");
    fs::write(&gitignore, "secrets/\n.env\n").unwrap();
    let before = snapshot_tree(&project);
    fs::set_permissions(&gitignore, fs::Permissions::from_mode(0o200)).unwrap();
    // Negative control: the fixture really is unreadable (not the case as root).
    let readable = fs::read(&gitignore).is_ok();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    fs::set_permissions(&gitignore, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(!readable, "fixture .gitignore is readable; run as non-root");
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains(".gitignore"), "{text}");
    assert_eq!(fs::read_to_string(&gitignore).unwrap(), "secrets/\n.env\n");
    // The refusal happens before any write (D-10).
    assert_tree_unchanged(&project, &before, &text);
}

#[cfg(unix)]
#[test]
fn test_push_refuses_symlinked_local_file() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let template = project.join(GITCONFIG_TEMPLATE);
    let before = fs::read_to_string(&template).unwrap();

    let local = project.join(".gitconfig");
    fs::remove_file(&local).unwrap();
    symlink(host_secret_file(temp.path()), &local).unwrap();
    let push = eidetic(&project, &["sync", "push"]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
    assert_eq!(
        fs::read_to_string(&template).unwrap(),
        before,
        "push published the symlink target"
    );

    // Negative control: the same edit as a regular file is published.
    fs::remove_file(&local).unwrap();
    let edited = format!("{before}# local edit\n");
    fs::write(&local, &edited).unwrap();
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(fs::read_to_string(&template).unwrap(), edited);
}

/// An `eidetic` runner whose TypeSafe check is on, with a fake key, and whose `curl` is a
/// stub that saves the request body to the returned log and fails, so nothing leaves
/// the machine.
#[cfg(unix)]
fn typesafe_stub_cli(root: &Path) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let stub_dir = root.join("stub_bin");
    fs::create_dir_all(&stub_dir).unwrap();
    let log = root.join("curl_request.json");
    let argv = root.join("curl_argv.txt");
    let curl = stub_dir.join("curl");
    fs::write(
        &curl,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\ncat > '{}'\nexit 1\n",
            argv.display(),
            log.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        stub_dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let eidetic = sync_cli_with_env(
        root,
        vec![
            ("PATH".to_string(), path),
            ("TYPESAFE_API_KEY".to_string(), "stub-key".to_string()),
        ],
    );
    (eidetic, log)
}

#[cfg(unix)]
enum StubReply {
    Json(String),
    Exit(i32),
}

/// Installs a fixture curl that records each request. Zero requests leaves the count file absent.
#[cfg(unix)]
fn typesafe_stub_reply(
    root: &Path,
    reply: StubReply,
) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf) {
    typesafe_stub_reply_with_env(root, reply, Vec::new())
}

#[cfg(unix)]
fn typesafe_stub_reply_with_env(
    root: &Path,
    reply: StubReply,
    extra: Vec<(String, String)>,
) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf) {
    configure_typesafe_stub_reply(root, reply, true, extra)
}

#[cfg(unix)]
fn typesafe_stub_reply_with_key(
    root: &Path,
    reply: StubReply,
    key_set: bool,
) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf) {
    configure_typesafe_stub_reply(root, reply, key_set, Vec::new())
}

#[cfg(unix)]
fn configure_typesafe_stub_reply(
    root: &Path,
    reply: StubReply,
    key_set: bool,
    extra: Vec<(String, String)>,
) -> (impl Fn(&Path, &[&str]) -> Output, PathBuf) {
    let (env, count) = typesafe_stub_environment(root, reply, key_set, extra);
    (sync_cli_with_env(root, env), count)
}

#[cfg(unix)]
fn typesafe_stub_environment(
    root: &Path,
    reply: StubReply,
    key_set: bool,
    extra: Vec<(String, String)>,
) -> (Vec<(String, String)>, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let stub_dir = root.join("stub_bin");
    fs::create_dir_all(&stub_dir).unwrap();
    let mut script = r#"#!/bin/sh
set -eu
root="$EIDETIC_TEST_TYPESAFE_STUB_ROOT"
printf '%s\n' request >> "$root/curl_count.txt"
printf '%s\n' "$@" > "$root/curl_argv.txt"
printf '%s' "${TYPESAFE_API_KEY+set}" > "$root/key_env.txt"
printf '%s' "${PATH+set}" > "$root/path_env.txt"
cat > "$root/curl_request.json""#
        .to_owned();
    match reply {
        StubReply::Json(body) => {
            fs::write(root.join("curl_response.json"), body).unwrap();
            script.push_str(
                "\ncat \"$root/curl_response.json\"\nprintf '\\nEIDETIC_TYPESAFE_STATUS:200\\n' >&2\n",
            );
        }
        StubReply::Exit(code) => script.push_str(&format!("\nexit {code}\n")),
    }
    let curl = stub_dir.join("curl");
    fs::write(&curl, script).unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(stub_dir).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .unwrap()
    .into_string()
    .expect("UTF-8 fixture PATH");
    let mut env = vec![
        ("PATH".to_string(), path),
        (
            "EIDETIC_TEST_TYPESAFE_STUB_ROOT".to_string(),
            root.to_str().unwrap().to_string(),
        ),
    ];
    if key_set {
        env.push(("TYPESAFE_API_KEY".to_string(), "stub-key".to_string()));
    }
    env.extend(extra);
    (env, root.join("curl_count.txt"))
}

#[cfg(unix)]
fn typesafe_choice_reply(
    choice: &str,
    confidence: f64,
    probabilities: [f64; 3],
) -> serde_json::Value {
    let [benign, exception, policy] = probabilities;
    serde_json::json!({
        "model": "fixture-model",
        "answers": { "drift_classification": {
            "type": "choice",
            "choice": choice,
            "confidence": confidence,
            "probabilities": {
                "benign_rephrase": benign,
                "project_exception": exception,
                "policy_shift": policy
            }
        }}
    })
}

#[cfg(unix)]
const TYPESAFE_FIXTURE_EDIT: &str = "A benign rewording.";

#[cfg(unix)]
fn typesafe_edited_project(root: &Path, eidetic: &impl Fn(&Path, &[&str]) -> Output) -> PathBuf {
    let project = project_with_plain_agents(root, "project");
    reinit_rust(eidetic, &project);
    append_to(
        &project.join(".agents/AGENTS.md"),
        &format!("\n{TYPESAFE_FIXTURE_EDIT}\n"),
    );
    project
}

#[cfg(unix)]
fn benign_typesafe_reply() -> StubReply {
    StubReply::Json(
        typesafe_choice_reply("benign_rephrase", 0.90, [0.9333, 0.0467, 0.02]).to_string(),
    )
}

#[cfg(unix)]
fn recorded_typesafe_text(root: &Path, field: &str) -> String {
    let request = fs::read_to_string(root.join("curl_request.json")).unwrap();
    let quoted_data = request
        .lines()
        .find_map(|line| line.strip_prefix("data-binary = "))
        .expect("fixture curl config contains request data");
    let data: String = serde_json::from_str(quoted_data).unwrap();
    let body: serde_json::Value = serde_json::from_str(&data).unwrap();
    body["state"][field].as_str().unwrap().to_string()
}

#[cfg(unix)]
#[test]
fn test_typesafe_authorisation_is_bound_to_the_evaluated_bytes() {
    let temp = tempdir().unwrap();
    let (eidetic, count) = typesafe_stub_reply(temp.path(), benign_typesafe_reply());
    let project = typesafe_edited_project(temp.path(), &eidetic);
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
    let evaluated = recorded_typesafe_text(temp.path(), "proposed_update");
    assert!(evaluated.contains(TYPESAFE_FIXTURE_EDIT));
    assert_eq!(
        fs::read(project.join(AGENTS_TEMPLATE)).unwrap(),
        evaluated.as_bytes()
    );
}

#[cfg(unix)]
#[test]
fn test_typesafe_evaluates_parameterized_rules() {
    let temp = tempdir().unwrap();
    let home = temp.path().join("fake_home");
    let xdg = home.join(".config");
    let (eidetic, count) = typesafe_stub_reply(temp.path(), benign_typesafe_reply());
    let project = project_with_plain_agents(temp.path(), "project");
    let path = project.join(AGENTS_TEMPLATE);
    append_to(
        &path,
        &format!(
            "\nExisting fixture notes live in {}/old.md.\n",
            home.display()
        ),
    );
    reinit_rust(&eidetic, &project);
    append_to(
        &project.join(".agents/AGENTS.md"),
        &format!(
            "\nNotes live in {}/notes.md and config in {}/rules.toml.\n",
            home.display(),
            xdg.display()
        ),
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
    let original = recorded_typesafe_text(temp.path(), "original_rule");
    let evaluated = recorded_typesafe_text(temp.path(), "proposed_update");
    assert!(original.contains("{{ user.home }}/old.md"));
    assert!(evaluated.contains("{{ user.home }}/notes.md"));
    assert!(evaluated.contains("{{ user.xdg_config }}/rules.toml"));
    assert!(!original.contains(home.to_str().unwrap()));
    assert!(!evaluated.contains(home.to_str().unwrap()));
    assert_eq!(fs::read(&path).unwrap(), evaluated.as_bytes());
}

#[cfg(unix)]
#[test]
fn test_typesafe_authorised_remote_crlf_bytes() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let (eidetic, count) = typesafe_stub_reply(temp.path(), benign_typesafe_reply());
    let project = project_with_plain_agents(temp.path(), "project");
    let original = fs::read_to_string(project.join(AGENTS_TEMPLATE)).unwrap();
    let crlf = original.replace("\r\n", "\n").replace('\n', "\r\n");
    let bare = seed_mise_remote_at(&git, temp.path(), "agent-crlf", AGENTS_TEMPLATE, &crlf);
    reinit_rust(&eidetic, &project);
    append_to(
        &project.join(".agents/AGENTS.md"),
        &format!("\n{TYPESAFE_FIXTURE_EDIT}\n"),
    );

    let push = eidetic(
        &project,
        &["sync", "push", "--remote", bare.to_str().unwrap()],
    );
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
    let output = run_checked(
        git.cmd(&bare),
        &["show", &format!("main:{AGENTS_TEMPLATE}")],
    );
    let evaluated = recorded_typesafe_text(temp.path(), "proposed_update");
    assert!(evaluated.contains(TYPESAFE_FIXTURE_EDIT));
    assert!(evaluated.contains("\r\n"));
    assert!(!evaluated.replace("\r\n", "").contains('\n'));
    assert_eq!(output.stdout, evaluated.as_bytes());
}

#[cfg(unix)]
#[test]
fn test_typesafe_refuses_unparameterizable_home() {
    for force in [false, true] {
        let temp = tempdir().unwrap();
        let normal = sync_cli(temp.path());
        let project = typesafe_edited_project(temp.path(), &normal);
        let path = project.join(AGENTS_TEMPLATE);
        let before = fs::read(&path).unwrap();
        let (eidetic, count) = typesafe_stub_reply_with_env(
            temp.path(),
            benign_typesafe_reply(),
            vec![("HOME".into(), "/".into())],
        );
        let mut args = vec!["sync", "push"];
        if force {
            args.push("--force");
        }
        let push = eidetic(&project, &args);
        assert!(
            !count.exists(),
            "an unparameterizable home reached TypeSafe"
        );
        assert_eq!(
            push.status.code(),
            Some(if force { 0 } else { 1 }),
            "{}",
            outputs(&push)
        );
        let stderr = String::from_utf8_lossy(&push.stderr);
        assert!(
            stderr.contains("cannot be parameterized") && stderr.contains("nothing was sent"),
            "{stderr}"
        );
        if force {
            assert!(stderr.contains("advisory only under --force"), "{stderr}");
            assert!(
                fs::read_to_string(&path)
                    .unwrap()
                    .contains(TYPESAFE_FIXTURE_EDIT)
            );
        } else {
            assert!(stderr.contains("TypeSafe check failed closed"), "{stderr}");
            assert_eq!(fs::read(&path).unwrap(), before);
        }
    }
}

#[cfg(unix)]
const TYPESAFE_OUTBOUND_EDIT: &str = "A local rule edit.";

#[cfg(unix)]
#[test]
fn test_typesafe_upstream_secret_is_never_sent() {
    for (label, upstream_hit, force, expected) in [
        ("upstream fixture marker", true, false, 1),
        ("clean template", false, false, 0),
        ("forced clean local replacement", true, true, 0),
    ] {
        let temp = tempdir().unwrap();
        let (eidetic, count) = typesafe_stub_reply(temp.path(), benign_typesafe_reply());
        let project = project_with_plain_agents(temp.path(), "project");
        let upstream = project.join(AGENTS_TEMPLATE);
        let original = fs::read_to_string(&upstream).unwrap();
        let scanner_fixture = cli_token();
        if upstream_hit {
            append_to(&upstream, &format!("\nexport TOKEN={scanner_fixture}\n"));
        }
        let upstream_before = fs::read(&upstream).unwrap();
        reinit_rust(&eidetic, &project);
        fs::write(
            project.join(".agents/AGENTS.md"),
            format!("{original}\n{TYPESAFE_OUTBOUND_EDIT}\n"),
        )
        .unwrap();
        let mut args = vec!["sync", "push"];
        if force {
            args.push("--force");
        }
        let push = eidetic(&project, &args);
        if upstream_hit {
            assert!(!count.exists(), "{label}: TypeSafe received a request");
            assert!(
                !outputs(&push).contains(&scanner_fixture),
                "{label}: fixture marker reached diagnostics"
            );
        } else {
            assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
        }
        assert_eq!(
            push.status.code(),
            Some(expected),
            "{label}: {}",
            outputs(&push)
        );
        let result = fs::read(&upstream).unwrap();
        let stderr = String::from_utf8_lossy(&push.stderr);
        if expected == 1 {
            assert_eq!(result, upstream_before);
            for reason in [
                "TypeSafe check failed closed",
                "projects/agents/agents.md.jinja",
                "GitHub Personal Access Token",
            ] {
                assert!(stderr.contains(reason), "{label}: missing {reason}");
            }
        } else {
            assert!(
                String::from_utf8_lossy(&result).contains(TYPESAFE_OUTBOUND_EDIT),
                "{label}"
            );
            if force {
                assert!(stderr.contains("advisory only under --force"));
                assert!(stderr.contains("projects/agents/agents.md.jinja"));
                assert!(!stderr.contains("failed closed"));
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_never_sends_unscanned_or_unpublishable_text() {
    #[derive(Debug, PartialEq, Eq)]
    enum Case {
        LocalEdit,
        Overridden,
        UpstreamOnly,
        MissingKey,
        LocalScannerHit,
        TemplateLogic,
    }
    for (case, expected) in [
        (Case::LocalEdit, 0),
        (Case::Overridden, 0),
        (Case::UpstreamOnly, 0),
        (Case::MissingKey, 1),
        (Case::LocalScannerHit, 1),
        (Case::TemplateLogic, 1),
    ] {
        let temp = tempdir().unwrap();
        let (eidetic, count) = typesafe_stub_reply_with_key(
            temp.path(),
            benign_typesafe_reply(),
            case != Case::MissingKey,
        );
        let project = project_with_plain_agents(temp.path(), "project");
        let upstream = project.join(AGENTS_TEMPLATE);
        let agents = project.join(".agents/AGENTS.md");
        if case == Case::TemplateLogic {
            append_to(&upstream, "\n{% if true %}x{% endif %}\n");
        }
        reinit_rust(&eidetic, &project);
        if case == Case::UpstreamOnly {
            append_to(&upstream, "\nAn upstream-only fixture edit.\n");
        } else {
            append_to(&agents, &format!("\n{TYPESAFE_OUTBOUND_EDIT}\n"));
        }
        let scanner_fixture = cli_token();
        if case == Case::LocalScannerHit {
            append_to(&agents, &format!("\nexport TOKEN={scanner_fixture}\n"));
        } else if case == Case::Overridden {
            fs::write(
                project.join(".agents/AGENTS.local.md"),
                "Local fixture override.\n",
            )
            .unwrap();
        }
        let upstream_before = fs::read(&upstream).unwrap();

        let push = eidetic(&project, &["sync", "push"]);
        if case == Case::LocalEdit {
            assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
            assert!(
                fs::read_to_string(&upstream)
                    .unwrap()
                    .contains(TYPESAFE_OUTBOUND_EDIT)
            );
        } else {
            assert!(!count.exists(), "{case:?}: TypeSafe received a request");
            assert!(
                fs::read(&upstream).unwrap() == upstream_before,
                "{case:?}: the template changed"
            );
        }
        assert!(
            !outputs(&push).contains(&scanner_fixture),
            "{case:?}: fixture marker reached diagnostics"
        );
        assert_eq!(
            push.status.code(),
            Some(expected),
            "{case:?}: {}",
            outputs(&push)
        );
        if case == Case::TemplateLogic {
            let stdout = String::from_utf8_lossy(&push.stdout);
            assert!(
                stdout.contains("TypeSafe check not needed") && stdout.contains("template logic")
            );
        }
        if case == Case::LocalScannerHit {
            let stderr = String::from_utf8_lossy(&push.stderr);
            assert!(
                stderr.contains(".agents/AGENTS.md")
                    && stderr.contains("GitHub Personal Access Token")
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_policy_shift_and_force() {
    let rows = [
        ("policy_shift", [0.025, 0.025, 0.95], false, 1, false, false),
        ("policy_shift", [0.025, 0.025, 0.95], true, 0, true, true),
        (
            "project_exception",
            [0.025, 0.95, 0.025],
            false,
            1,
            false,
            true,
        ),
    ];
    for (choice, scores, force, code, publish_agents, publish_other) in rows {
        let temp = tempdir().unwrap();
        let reply = typesafe_choice_reply(choice, 0.95, scores);
        let (eidetic, count) = typesafe_stub_reply(temp.path(), StubReply::Json(reply.to_string()));
        let project = project_with_plain_agents(temp.path(), "project");
        reinit_rust(&eidetic, &project);
        append_to(
            &project.join(".agents/AGENTS.md"),
            &format!("\n{TYPESAFE_OUTBOUND_EDIT}\n"),
        );
        append_to(&project.join(".gitconfig"), "\n# Ordinary local edit\n");
        let agents = project.join(AGENTS_TEMPLATE);
        let other = project.join(GITCONFIG_TEMPLATE);
        let original_agents = fs::read(&agents).unwrap();
        let original_other = fs::read(&other).unwrap();
        let mut args = vec!["sync", "push"];
        if force {
            args.push("--force");
        }
        let push = eidetic(&project, &args);
        assert_eq!(
            push.status.code(),
            Some(code),
            "{choice} force={force}: {}",
            outputs(&push)
        );
        assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
        let published_agents = fs::read_to_string(&agents).unwrap();
        assert_eq!(
            published_agents.contains(TYPESAFE_OUTBOUND_EDIT),
            publish_agents
        );
        if !publish_agents {
            assert_eq!(published_agents.as_bytes(), original_agents);
        }
        let published_other = fs::read_to_string(&other).unwrap();
        assert_eq!(
            published_other.contains("# Ordinary local edit"),
            publish_other
        );
        if !publish_other {
            assert_eq!(published_other.as_bytes(), original_other);
        }
        let stderr = String::from_utf8_lossy(&push.stderr);
        if force {
            assert!(
                String::from_utf8_lossy(&push.stdout)
                    .contains("Overriding policy change due to --force")
            );
        } else if choice == "policy_shift" {
            assert!(stderr.contains("[policy_shift]") && stderr.contains("--force"));
        } else {
            assert!(stderr.contains("TypeSafe check failed closed"));
        }
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_override_metadata_failure_never_reaches_transport() {
    use std::os::unix::fs::symlink;

    for invalid in [".agents/AGENTS.local.md", ".eidetic/overrides"] {
        let temp = tempdir().unwrap();
        let (eidetic, count) = typesafe_stub_reply(temp.path(), benign_typesafe_reply());
        let keyless = sync_cli(temp.path());
        let project = typesafe_edited_project(temp.path(), &eidetic);
        let fault = project.join(invalid);
        let template = project.join(AGENTS_TEMPLATE);
        let ledger = project.join(".eidetic/state.json");
        let template_before = fs::read(&template).unwrap();
        let ledger_before = fs::read(&ledger).unwrap();
        symlink(fault.file_name().unwrap(), &fault).unwrap();

        for output in [
            eidetic(&project, &["sync", "push"]),
            eidetic(&project, &["sync", "push", "--force"]),
            keyless(&project, &["sync", "push"]),
        ] {
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(
                output.status.code(),
                Some(2),
                "{invalid}: {}",
                outputs(&output)
            );
            assert!(
                stderr.contains("Could not inspect agent override"),
                "{stderr}"
            );
            assert!(stderr.contains("symbolic link"), "{stderr}");
            assert!(
                !count.exists(),
                "the ambiguous override reached the inert transport"
            );
            assert_eq!(fs::read(&template).unwrap(), template_before);
            assert_eq!(fs::read(&ledger).unwrap(), ledger_before);
        }

        fs::remove_file(fault).unwrap();
        let healthy = eidetic(&project, &["sync", "push"]);
        assert_eq!(healthy.status.code(), Some(0), "{}", outputs(&healthy));
        assert_eq!(fs::read_to_string(&count).unwrap().lines().count(), 1);
        assert!(
            fs::read_to_string(template)
                .unwrap()
                .contains(TYPESAFE_FIXTURE_EDIT)
        );
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_states_every_unevaluated_outcome() {
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Case {
        MissingKeyEdit,
        MissingKeyOtherEdit,
        LocalNonUtf8,
        UpstreamNonUtf8,
        Deletion,
        LogicDeletion,
        MissingTemplate,
        Symlink,
        UnreadableLocal,
        UnreadableUpstream,
    }
    use Case::*;
    let rows = [
        (MissingKeyEdit, false, 1),
        (MissingKeyEdit, true, 0),
        (MissingKeyOtherEdit, false, 0),
        (LocalNonUtf8, false, 1),
        (LocalNonUtf8, true, 0),
        (UpstreamNonUtf8, false, 1),
        (UpstreamNonUtf8, true, 0),
        (Deletion, false, 1),
        (Deletion, true, 0),
        (LogicDeletion, false, 1),
        (LogicDeletion, true, 1),
        (MissingTemplate, false, 1),
        (MissingTemplate, true, 0),
        (Symlink, false, 2),
        (UnreadableLocal, false, 2),
        (UnreadableUpstream, true, 2),
    ];
    for (case, force, expected) in rows {
        let temp = tempdir().unwrap();
        let key_set = !matches!(case, MissingKeyEdit | MissingKeyOtherEdit);
        let (eidetic, count) =
            typesafe_stub_reply_with_key(temp.path(), benign_typesafe_reply(), key_set);
        let project = project_with_plain_agents(temp.path(), "project");
        let agent = project.join(".agents/AGENTS.md");
        let upstream = project.join(AGENTS_TEMPLATE);

        if case == LogicDeletion {
            append_to(&upstream, "\n{% if true %}x{% endif %}\n");
        }
        reinit_rust(&eidetic, &project);
        match case {
            MissingKeyOtherEdit => {
                append_to(&project.join(".gitconfig"), "\n# Ordinary local edit\n");
            }
            Deletion | LogicDeletion => fs::remove_file(&agent).unwrap(),
            Symlink => {
                let outside = temp.path().join("fixture-notes.md");
                fs::write(&outside, "Synthetic notes outside the fixture project.\n").unwrap();
                fs::remove_file(&agent).unwrap();
                symlink(&outside, &agent).unwrap();
            }
            _ => {
                append_to(&agent, &format!("\n{TYPESAFE_OUTBOUND_EDIT}\n"));
            }
        }
        if case == LocalNonUtf8 {
            let mut bytes = fs::read(&agent).unwrap();
            bytes.extend_from_slice(&[0xff, 0xfe]);
            fs::write(&agent, bytes).unwrap();
        }
        if matches!(case, MissingTemplate | UpstreamNonUtf8) {
            let mut state = state_json(&project);
            if case == MissingTemplate {
                fs::remove_file(&upstream).unwrap();
                state["files"]
                    .as_object_mut()
                    .unwrap()
                    .remove(".agents/AGENTS.md")
                    .unwrap();
            } else {
                let mut bytes = fs::read(&upstream).unwrap();
                bytes.extend_from_slice(&[0xff, 0xfe]);
                fs::write(&upstream, &bytes).unwrap();
                // The binary template is the recorded ancestor, so the local edit is the candidate.
                let record = &mut state["files"][".agents/AGENTS.md"];
                record["ancestor_hash"] = format!("{:x}", Sha256::digest(&bytes)).into();
                record["ancestor_content"] = serde_json::Value::Null;
            }
            fs::write(
                project.join(".eidetic/state.json"),
                serde_json::to_vec(&state).unwrap(),
            )
            .unwrap();
        }
        let before = fs::read(&upstream).ok();

        let unreadable = match case {
            UnreadableLocal => Some(&agent),
            UnreadableUpstream => Some(&upstream),
            _ => None,
        };
        let probe = unreadable.map(|path| {
            let saved = fs::metadata(path).unwrap().permissions();
            fs::set_permissions(path, fs::Permissions::from_mode(0o200)).unwrap();
            (path, saved, fs::read(path).is_ok())
        });
        let mut args = vec!["sync", "push"];
        if force {
            args.push("--force");
        }
        let push = eidetic(&project, &args);
        if let Some((path, saved, readable)) = probe {
            fs::set_permissions(path, saved).unwrap();
            assert!(!readable, "fixture is readable; run as non-root");
        }

        assert_eq!(
            push.status.code(),
            Some(expected),
            "{case:?} force={force}: {}",
            outputs(&push)
        );
        assert!(
            !count.exists(),
            "{case:?} force={force}: TypeSafe received a request"
        );
        if expected != 0 || case == MissingKeyOtherEdit {
            assert_eq!(fs::read(&upstream).ok(), before, "{case:?} force={force}");
        }
        let stderr = String::from_utf8_lossy(&push.stderr);
        let stdout = String::from_utf8_lossy(&push.stdout);
        match case {
            MissingKeyEdit => {
                assert!(
                    stderr.contains("TYPESAFE_API_KEY is not set"),
                    "{case:?}: {stderr}"
                );
                if force {
                    assert!(
                        stderr.contains("published under --force without one"),
                        "{stderr}"
                    );
                    assert!(
                        fs::read_to_string(&upstream)
                            .unwrap()
                            .contains(TYPESAFE_OUTBOUND_EDIT)
                    );
                } else {
                    assert!(stderr.contains("TypeSafe check failed closed"), "{stderr}");
                }
            }
            MissingKeyOtherEdit => {
                assert!(
                    !outputs(&push).contains("TypeSafe"),
                    "an ordinary push gained a TypeSafe line"
                );
                assert!(
                    fs::read_to_string(project.join(GITCONFIG_TEMPLATE))
                        .unwrap()
                        .contains("# Ordinary local edit")
                );
            }
            LocalNonUtf8 | UpstreamNonUtf8 | MissingTemplate => {
                let expected = if case == MissingTemplate {
                    "does not exist"
                } else {
                    "is not UTF-8 text"
                };
                assert!(stderr.contains(expected), "{case:?}: {stderr}");
                if force {
                    assert!(stderr.contains("advisory only under --force"), "{stderr}");
                    assert_eq!(fs::read(&upstream).unwrap(), fs::read(&agent).unwrap());
                } else {
                    assert!(stderr.contains("TypeSafe check failed closed"), "{stderr}");
                }
            }
            Deletion if force => {
                assert!(!upstream.exists());
                assert!(
                    stderr.contains("the local deletion was published under --force"),
                    "{stderr}"
                );
            }
            Deletion => {
                assert!(upstream.exists());
                assert!(stdout.contains("a deletion is never sent"), "{stdout}");
            }
            LogicDeletion => {
                assert!(upstream.exists());
                assert!(
                    stdout.contains("template logic, which push never overwrites or deletes"),
                    "{stdout}"
                );
                assert!(!outputs(&push).contains("deletion was published"));
            }
            Symlink => {
                let output = outputs(&push);
                assert_eq!(
                    output
                        .matches("TypeSafe semantic evaluation skipped")
                        .count(),
                    1,
                    "{output}"
                );
                assert!(
                    !output.contains("could not classify")
                        && !output.contains("TypeSafe check failed closed"),
                    "{output}"
                );
            }
            UnreadableLocal | UnreadableUpstream => {
                assert!(
                    stderr.contains("TypeSafe check skipped: could not classify .agents/AGENTS.md"),
                    "{stderr}"
                );
                assert!(
                    stderr.contains("Push failed: could not compare the project with upstream"),
                    "{stderr}"
                );
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_after_push_line_is_absent_under_pr() {
    use std::os::unix::fs::PermissionsExt;

    for (label, pr, cli_remote) in [
        ("proposal from CLI remote", true, true),
        ("proposal from manifest remote", true, false),
        ("direct push from CLI remote", false, true),
    ] {
        let temp = tempdir().unwrap();
        let (eidetic, count) =
            typesafe_stub_reply_with_key(temp.path(), benign_typesafe_reply(), false);
        let gh = temp.path().join("stub_bin/gh");
        let gh_calls = temp.path().join("gh_calls.txt");
        fs::write(
            &gh,
            "#!/bin/sh\nprintf '%s %s\\n' \"$1\" \"$2\" >> \"$EIDETIC_TEST_TYPESAFE_STUB_ROOT/gh_calls.txt\"\nexit 1\n",
        )
        .unwrap();
        fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();
        let project = project_with_plain_agents(temp.path(), "project");
        reinit_rust(&eidetic, &project);
        let original = fs::read_to_string(project.join(AGENTS_TEMPLATE)).unwrap();
        let git = GitFixture::new();
        let bare = seed_mise_remote_at(
            &git,
            temp.path(),
            "agent-fixture",
            AGENTS_TEMPLATE,
            &original,
        );
        let bare_path = bare.to_str().unwrap();
        let unused = temp.path().join("unused-manifest-remote.git");
        if cli_remote {
            write_push_fixture_manifest(&project, unused.to_str().unwrap());
        } else {
            write_push_fixture_manifest(&project, bare_path);
        }
        let state = project.join(".eidetic/state.json");
        let state_before = fs::read(&state).unwrap();
        let canonical_ref = "refs/heads/main";
        let canonical_before = git.output(&bare, &["rev-parse", canonical_ref]);
        append_to(
            &project.join(".agents/AGENTS.md"),
            &format!("\n{TYPESAFE_OUTBOUND_EDIT}\n"),
        );
        let mut args = vec!["sync", "push", "--force"];
        if cli_remote {
            args.extend(["--remote", bare_path]);
        }
        if pr {
            args.push("--pr");
        }
        let push = eidetic(&project, &args);
        assert_eq!(push.status.code(), Some(0), "{label}: {}", outputs(&push));
        assert!(!count.exists(), "missing key reached a TypeSafe stub");
        assert!(!unused.exists(), "created the unused manifest remote");
        let canonical = remote_file(&git, &bare, AGENTS_TEMPLATE);
        let canonical_after = git.output(&bare, &["rev-parse", canonical_ref]);
        let heads = git.output(
            &bare,
            &["for-each-ref", "--format=%(refname)", "refs/heads"],
        );
        let stdout = String::from_utf8_lossy(&push.stdout);
        let stderr = String::from_utf8_lossy(&push.stderr);
        if pr {
            assert!(
                stdout.contains("Proposed changes pushed to branch"),
                "{stdout}"
            );
            assert!(!outputs(&push).contains("published under --force"));
            assert_eq!(canonical.trim_end(), original.trim_end());
            assert_eq!(canonical_after, canonical_before, "{label}");
            assert_eq!(fs::read(&state).unwrap(), state_before, "{label}");
            assert_eq!(fs::read_to_string(&gh_calls).unwrap(), "pr create\n");
            let proposals: Vec<_> = heads
                .lines()
                .filter(|head| *head != canonical_ref)
                .collect();
            let [proposal] = proposals.as_slice() else {
                panic!("{label}: expected one proposal ref, got {heads}");
            };
            assert!(
                proposal.starts_with("refs/heads/eidetic-sync-"),
                "{proposal}"
            );
            assert_eq!(
                git.output(&bare, &["rev-parse", &format!("{proposal}^")]),
                canonical_before,
                "{label}"
            );
            let proposed = git.output(&bare, &["show", &format!("{proposal}:{AGENTS_TEMPLATE}")]);
            assert!(proposed.contains(TYPESAFE_OUTBOUND_EDIT), "{label}");
        } else {
            assert!(canonical.contains(TYPESAFE_OUTBOUND_EDIT));
            assert_ne!(canonical_after, canonical_before);
            assert_eq!(heads, canonical_ref);
            assert!(!gh_calls.exists(), "direct push reached the proposal stub");
            assert_ne!(fs::read(&state).unwrap(), state_before);
            assert!(
                stderr.contains("published under --force without one"),
                "{stderr}"
            );
        }
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_low_confidence_fails_closed() {
    let cases = [
        ("below threshold", 0.84, [0.8933, 0.0667, 0.04], false, 1),
        ("accepted", 0.90, [0.9333, 0.0467, 0.02], false, 0),
        ("forced", 0.84, [0.8933, 0.0667, 0.04], true, 0),
    ];
    for (label, confidence, probabilities, force, expected) in cases {
        let temp = tempdir().unwrap();
        let body = typesafe_choice_reply("benign_rephrase", confidence, probabilities);
        let (eidetic, count) = typesafe_stub_reply(temp.path(), StubReply::Json(body.to_string()));
        let project = typesafe_edited_project(temp.path(), &eidetic);
        let templates = project.join(AGENTS_TEMPLATE);
        let original = fs::read(&templates).unwrap();
        append_to(&project.join(".gitignore"), "\n# Ordinary fixture edit\n");
        let mut args = vec!["sync", "push"];
        if force {
            args.push("--force");
        }
        let result = eidetic(&project, &args);
        assert_eq!(
            result.status.code(),
            Some(expected),
            "{label}: {}",
            outputs(&result)
        );
        assert_eq!(
            fs::read_to_string(&count).unwrap().lines().count(),
            1,
            "{label}"
        );
        let rendered = fs::read_to_string(&templates).unwrap();
        assert_eq!(
            rendered.contains(TYPESAFE_FIXTURE_EDIT),
            expected == 0,
            "{label}"
        );
        let stderr = String::from_utf8_lossy(&result.stderr);
        if expected == 1 {
            assert_eq!(fs::read(&templates).unwrap(), original);
            assert!(stderr.contains("TypeSafe check failed closed"), "{stderr}");
            assert!(stderr.contains("confidence 0.84 is below 0.85"), "{stderr}");
        } else if force {
            assert!(stderr.contains("advisory only under --force"), "{stderr}");
            assert!(stderr.contains("confidence 0.84 is below 0.85"), "{stderr}");
            assert!(!stderr.contains("failed closed"), "{stderr}");
        }
        assert!(
            fs::read_to_string(project.join(GITIGNORE_TEMPLATE))
                .unwrap()
                .contains("# Ordinary fixture edit"),
            "{label}"
        );
    }
}

#[cfg(unix)]
#[test]
fn test_push_typesafe_check_does_not_follow_symlinked_agents() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let (eidetic, log) = typesafe_stub_cli(temp.path());
    let project = project_with_plain_agents(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let private = temp.path().join("private_notes.md");
    fs::write(&private, "PRIVATE_PROSE_MARKER\n").unwrap();
    let agents = project.join(".agents/AGENTS.md");
    fs::remove_file(&agents).unwrap();
    symlink(&private, &agents).unwrap();

    let push = eidetic(&project, &["sync", "push"]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
    let sent = fs::read_to_string(&log).unwrap_or_default();
    assert!(!sent.contains("PRIVATE_PROSE_MARKER"), "sent: {sent}");

    // Negative control: the same text as a regular file reaches the stub.
    fs::remove_file(&agents).unwrap();
    fs::write(&agents, "PRIVATE_PROSE_MARKER\n").unwrap();
    let push = eidetic(&project, &["sync", "push"]);
    let sent = fs::read_to_string(&log).unwrap_or_default();
    assert!(sent.contains("PRIVATE_PROSE_MARKER"), "{}", outputs(&push));
}

#[cfg(unix)]
#[test]
fn test_typesafe_fail_closed_rows() {
    let json = |choice, confidence, scores| {
        StubReply::Json(typesafe_choice_reply(choice, confidence, scores).to_string())
    };
    let mut extra_key = typesafe_choice_reply("benign_rephrase", 0.90, [0.9333, 0.0467, 0.02]);
    extra_key["answers"]["drift_classification"]["probabilities"]["BODY_MARKER_3456"] = 0.into();
    let rows = [
        (
            "margin",
            json("benign_rephrase", 0.90, [0.50, 0.31, 0.19]),
            "benign_rephrase 0.5 against project_exception 0.31",
        ),
        (
            "agreement",
            json("benign_rephrase", 0.99, [0.9467, 0.0333, 0.02]),
            "disagrees with its probabilities",
        ),
        (
            "derived confidence",
            json("benign_rephrase", 0.85, [0.894, 0.066, 0.04]),
            "the probabilities give confidence",
        ),
        (
            "sum",
            json("benign_rephrase", 0.90, [0.9333, 0.73, 0.73]),
            "sum to",
        ),
        ("timeout", StubReply::Exit(28), "timed out"),
        (
            "invalid JSON",
            StubReply::Json("not json BODY_MARKER_5678".into()),
            "not a valid System One answer",
        ),
        (
            "unknown choice",
            json("BODY_MARKER_9012", 0.90, [0.9333, 0.0467, 0.02]),
            "TypeSafe returned an unknown choice",
        ),
        (
            "unexpected probability key",
            StubReply::Json(extra_key.to_string()),
            "probabilities must name exactly",
        ),
    ];
    for (case, reply, expected) in rows {
        let temp = tempdir().unwrap();
        let (eidetic, count) = typesafe_stub_reply(temp.path(), reply);
        let project = typesafe_edited_project(temp.path(), &eidetic);
        let template = project.join(AGENTS_TEMPLATE);
        let original = fs::read(&template).unwrap();

        let push = eidetic(&project, &["sync", "push"]);
        assert_eq!(push.status.code(), Some(1), "{case}: {}", outputs(&push));
        assert_eq!(fs::read(&template).unwrap(), original, "{case}");
        let curl_argv = fs::read_to_string(temp.path().join("curl_argv.txt")).unwrap();
        assert_eq!(
            curl_argv.lines().next(),
            Some("-q"),
            "{case}: curl must disable its default config"
        );
        assert_eq!(
            fs::read_to_string(&count).unwrap().lines().count(),
            1,
            "{case}"
        );
        assert!(
            fs::read(temp.path().join("key_env.txt"))
                .unwrap()
                .is_empty(),
            "{case}"
        );
        assert_eq!(
            fs::read_to_string(temp.path().join("path_env.txt")).unwrap(),
            "set",
            "{case}"
        );

        let stderr = String::from_utf8_lossy(&push.stderr);
        assert!(
            stderr.contains("TypeSafe check failed closed") && stderr.contains(expected),
            "{case}: {stderr}"
        );
        if case == "margin" {
            assert!(stderr.contains("is below 0.2"), "{stderr}");
        } else if case == "derived confidence" {
            assert!(stderr.contains("below 0.85"), "{stderr}");
        }
        let output = outputs(&push);
        assert!(
            !output.contains("BODY_MARKER_") && !output.contains("stub-key"),
            "{case}: response text or credential reached output"
        );
    }
}

#[cfg(unix)]
fn typesafe_loopback_cli(root: &Path, port: u16) -> impl Fn(&Path, &[&str]) -> Output {
    use std::os::unix::fs::PermissionsExt;
    let real_curl = which::which("curl").expect("real curl is on PATH");
    let stub_bin = root.join("loopback_bin");
    fs::create_dir(&stub_bin).unwrap();
    let shim = stub_bin.join("curl");
    // The test rewrites exactly one endpoint, disables proxies, and permits only loopback HTTP.
    fs::write(
        &shim,
        r#"#!/bin/sh
set -eu
replaced=0
for arg do
    shift
    if [ "$arg" = https://api.typesafe.ai/v1/systemone ]; then
        arg="$EIDETIC_TEST_TYPESAFE_LOOPBACK"
        replaced=$((replaced + 1))
    fi
    set -- "$@" "$arg"
done
[ "$replaced" -eq 1 ]
exec "$EIDETIC_TEST_TYPESAFE_REAL_CURL" -q --noproxy '*' --proto '=http' --http1.1 "$@"
"#,
    )
    .unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(std::iter::once(stub_bin).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .unwrap()
    .into_string()
    .expect("UTF-8 fixture PATH");
    sync_cli_with_env(
        root,
        vec![
            ("PATH".into(), path),
            ("TYPESAFE_API_KEY".into(), "stub-key".into()),
            (
                "EIDETIC_TEST_TYPESAFE_REAL_CURL".into(),
                real_curl.to_str().unwrap().into(),
            ),
            (
                "EIDETIC_TEST_TYPESAFE_LOOPBACK".into(),
                format!("http://127.0.0.1:{port}/systemone"),
            ),
        ],
    )
}

#[cfg(unix)]
fn queue_unrelated_loopback_request(listener: &std::net::TcpListener) {
    use std::io::Write;

    let mut probe = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    probe
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
}

#[cfg(unix)]
fn is_typesafe_request(
    request: &mut std::io::BufReader<std::net::TcpStream>,
    line: &mut String,
) -> bool {
    use std::io::{BufRead, Write};

    if request.read_line(line).is_ok() && line.starts_with("POST /systemone ") {
        return true;
    }
    let _ = request
        .get_mut()
        .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    false
}

#[cfg(unix)]
#[test]
fn test_typesafe_http_status_gate() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::time::Duration;

    let mut reply = typesafe_choice_reply("benign_rephrase", 0.90, [0.9333, 0.0467, 0.02]);
    reply["model"] = "BODY_MARKER_HTTP_STATUS".into();
    let body = reply.to_string();
    for (status, reason, expected) in [(200, "OK", 0), (503, "Service Unavailable", 1)] {
        let temp = tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        queue_unrelated_loopback_request(&listener);
        let eidetic = typesafe_loopback_cli(temp.path(), listener.local_addr().unwrap().port());
        let project = typesafe_edited_project(temp.path(), &eidetic);
        let template = project.join(AGENTS_TEMPLATE);
        let original = fs::read(&template).unwrap();
        let edited = fs::read(project.join(".agents/AGENTS.md")).unwrap();
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let (done, stop) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let mut requests = Vec::new();
            loop {
                let (stream, _) = match listener.accept() {
                    Ok(connection) => connection,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        if !matches!(
                            stop.recv_timeout(Duration::from_millis(10)),
                            Err(mpsc::RecvTimeoutError::Timeout)
                        ) {
                            break;
                        }
                        continue;
                    }
                    Err(error) => panic!("loopback accept failed: {error}"),
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut request = BufReader::new(stream);
                let mut line = String::new();
                if !is_typesafe_request(&mut request, &mut line) {
                    continue;
                }
                let mut length = None;
                let mut fixture_key = false;
                loop {
                    line.clear();
                    assert!(
                        request.read_line(&mut line).unwrap() > 0,
                        "incomplete fixture headers"
                    );
                    if line == "\r\n" {
                        break;
                    }
                    if let Some((name, value)) = line.split_once(':') {
                        if name.eq_ignore_ascii_case("content-length") {
                            length = Some(value.trim().parse::<usize>().unwrap());
                        }
                        if name.eq_ignore_ascii_case("authorization") {
                            fixture_key = value.trim() == "Bearer stub-key";
                        }
                    }
                }
                assert!(fixture_key, "expected synthetic credential");
                let length = length.expect("fixture Content-Length");
                assert!(length < 1024 * 1024);
                let mut payload = vec![0; length];
                request.read_exact(&mut payload).unwrap();
                requests.push(serde_json::from_slice::<serde_json::Value>(&payload).unwrap());
                request.get_mut().write_all(response.as_bytes()).unwrap();
            }
            requests
        });

        let push = eidetic(&project, &["sync", "push"]);
        done.send(()).unwrap();
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1, "HTTP {status}");
        assert_eq!(
            requests[0]["state"]["proposed_update"]
                .as_str()
                .unwrap()
                .as_bytes(),
            edited.as_slice()
        );
        assert_eq!(
            push.status.code(),
            Some(expected),
            "HTTP {status}: {}",
            outputs(&push)
        );
        assert_eq!(
            fs::read(&template).unwrap(),
            if expected == 0 { edited } else { original }
        );
        let output = outputs(&push);
        assert!(
            !output.contains("BODY_MARKER_HTTP_STATUS") && !output.contains("stub-key"),
            "HTTP {status} exposed fixture content"
        );
        if status == 503 {
            assert!(String::from_utf8_lossy(&push.stderr).contains("HTTP status 503"));
        }
    }
}

/// D-28 / WR-03: a project-only `.agents/AGENTS.md` is never sent to TypeSafe, and
/// neither a verdict nor a local secret finding in it can stop the push of other files.
/// Every row runs against the loopback fixture only; unmarked controls show the same
/// edits do reach the endpoint or stop at the Security Gate.
#[cfg(unix)]
#[test]
fn test_typesafe_skips_project_only_agent_rules() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;
    use std::time::Duration;

    /// Answers TypeSafe requests with HTTP 200 and counts POSTs to any path.
    fn serve(
        listener: TcpListener,
        body: String,
    ) -> (mpsc::Sender<()>, std::thread::JoinHandle<usize>) {
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let (done, stop) = mpsc::channel();
        let server = std::thread::spawn(move || {
            let mut connections = 0;
            loop {
                let (stream, _) = match listener.accept() {
                    Ok(connection) => connection,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        if !matches!(
                            stop.recv_timeout(Duration::from_millis(10)),
                            Err(mpsc::RecvTimeoutError::Timeout)
                        ) {
                            break;
                        }
                        continue;
                    }
                    Err(error) => panic!("loopback accept failed: {error}"),
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut request = BufReader::new(stream);
                let mut line = String::new();
                let is_typesafe = is_typesafe_request(&mut request, &mut line);
                if line.starts_with("POST ") {
                    connections += 1;
                }
                if !is_typesafe {
                    continue;
                }
                let mut length = 0;
                loop {
                    line.clear();
                    if request.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some((name, value)) = line.split_once(':')
                        && name.eq_ignore_ascii_case("content-length")
                    {
                        length = value.trim().parse::<usize>().unwrap_or(0);
                    }
                }
                let mut payload = vec![0; length.min(1024 * 1024)];
                let _ = request.read_exact(&mut payload);
                let _ = request.get_mut().write_all(response.as_bytes());
            }
            connections
        });
        (done, server)
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Row {
        Marked,
        UnmarkedControl,
        MarkedSecret,
        UnmarkedSecretControl,
        UnreadableState,
    }
    let body = typesafe_choice_reply("policy_shift", 0.95, [0.025, 0.025, 0.95]).to_string();
    // Exercise each connection separately so one miscount cannot hide another.
    for (request, expected_count) in [
        ("", 0),
        ("GET / HTTP/1.1\r\nHost: localhost\r\n\r\n", 0),
        ("HEAD / HTTP/1.1\r\nHost: localhost\r\n\r\n", 0),
        ("POST /alternate HTTP/1.1\r\nHost: localhost\r\n\r\n", 1),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut peer = std::net::TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        peer.write_all(request.as_bytes()).unwrap();
        drop(peer);
        let (done, server) = serve(listener, body.clone());
        done.send(()).unwrap();
        assert_eq!(
            server.join().unwrap(),
            expected_count,
            "request {request:?}"
        );
    }

    let scanner_fixture = cli_token();
    for row in [
        Row::Marked,
        Row::UnmarkedControl,
        Row::MarkedSecret,
        Row::UnmarkedSecretControl,
        Row::UnreadableState,
    ] {
        let temp = tempdir().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        queue_unrelated_loopback_request(&listener);
        let eidetic = typesafe_loopback_cli(temp.path(), listener.local_addr().unwrap().port());
        let project = project_with_plain_agents(temp.path(), "project");
        reinit_rust(&eidetic, &project);
        let agents = project.join(".agents/AGENTS.md");
        append_to(&agents, &format!("\n{TYPESAFE_OUTBOUND_EDIT}\n"));
        append_to(&project.join(".gitconfig"), "# Ordinary local edit\n");
        if matches!(row, Row::MarkedSecret | Row::UnmarkedSecretControl) {
            append_to(&agents, &format!("\nexport TOKEN={scanner_fixture}\n"));
        }
        if matches!(row, Row::Marked | Row::MarkedSecret) {
            let mark = eidetic(
                &project,
                &["sync", "resolve", ".agents/AGENTS.md", "--project-only"],
            );
            assert_eq!(mark.status.code(), Some(0), "{row:?}: {}", outputs(&mark));
        }
        if row == Row::UnreadableState {
            fs::write(project.join(".eidetic/state.json"), "{").unwrap();
        }
        let agents_template = project.join(AGENTS_TEMPLATE);
        let gitconfig_template = project.join(GITCONFIG_TEMPLATE);
        let agents_before = fs::read(&agents_template).unwrap();
        let gitconfig_before = fs::read(&gitconfig_template).unwrap();

        let (done, server) = serve(listener, body.clone());
        let push = eidetic(&project, &["sync", "push"]);
        done.send(()).unwrap();
        let connections = server.join().unwrap();
        let output = outputs(&push);
        let stdout = String::from_utf8_lossy(&push.stdout);
        let stderr = String::from_utf8_lossy(&push.stderr);
        let gitconfig_published = fs::read_to_string(&gitconfig_template)
            .unwrap()
            .contains("# Ordinary local edit");

        assert!(
            !output.contains(&scanner_fixture),
            "{row:?}: fixture marker reached diagnostics"
        );
        match row {
            Row::Marked | Row::MarkedSecret => {
                assert_eq!(connections, 0, "{row:?}: TypeSafe was contacted: {output}");
                assert!(
                    stdout.contains(
                        "TypeSafe check not needed: .agents/AGENTS.md is a project-only override; push never publishes it"
                    ),
                    "{row:?}: {output}"
                );
                assert!(
                    output.contains(".agents/AGENTS.md: project-only override, not published"),
                    "{row:?}: {output}"
                );
                assert!(
                    !output.contains("Security Gate: Secret detected"),
                    "{row:?}: {output}"
                );
                assert!(
                    gitconfig_published,
                    "{row:?}: the ordinary file was not published: {output}"
                );
                assert_eq!(
                    fs::read(&agents_template).unwrap(),
                    agents_before,
                    "{row:?}: {output}"
                );
                assert_eq!(push.status.code(), Some(1), "{row:?}: {output}");
            }
            Row::UnmarkedControl => {
                assert!(connections >= 1, "control never reached TypeSafe: {output}");
                assert!(stderr.contains("[policy_shift]"), "{output}");
                assert_eq!(fs::read(&gitconfig_template).unwrap(), gitconfig_before);
                assert_eq!(push.status.code(), Some(1), "{output}");
            }
            Row::UnmarkedSecretControl => {
                assert_eq!(connections, 0, "{output}");
                assert!(
                    stderr.contains(".agents/AGENTS.md")
                        && stderr.contains("GitHub Personal Access Token"),
                    "{output}"
                );
                assert_eq!(fs::read(&gitconfig_template).unwrap(), gitconfig_before);
                assert_eq!(push.status.code(), Some(1), "{output}");
            }
            Row::UnreadableState => {
                assert_eq!(connections, 0, "{row:?}: TypeSafe was contacted: {output}");
                assert_ne!(push.status.code(), Some(0), "{output}");
                assert!(
                    stderr.contains("TypeSafe check skipped: could not read .eidetic/state.json"),
                    "{output}"
                );
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn test_typesafe_key_is_not_passed_on_the_curl_command_line() {
    let temp = tempdir().unwrap();
    let (eidetic, stdin_log) = typesafe_stub_cli(temp.path());
    let argv_log = temp.path().join("curl_argv.txt");
    let project = project_with_plain_agents(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    append_to(&project.join(".agents/AGENTS.md"), "\nA local rule edit.\n");

    let push = eidetic(&project, &["sync", "push"]);
    // Negative control: the stub really ran, so an empty argv cannot pass by accident.
    let argv = fs::read_to_string(&argv_log).expect("curl stub was not invoked");
    assert!(
        argv.contains("api.typesafe.ai"),
        "argv: {argv}\n{}",
        outputs(&push)
    );
    assert!(
        !argv.contains("stub-key"),
        "API key visible in argv: {argv}"
    );
    let stdin = fs::read_to_string(&stdin_log).unwrap();
    assert!(
        stdin.contains("Authorization: Bearer stub-key"),
        "stdin: {stdin}"
    );
    assert!(stdin.contains("A local rule edit."), "stdin: {stdin}");
}

#[cfg(unix)]
#[test]
fn test_scan_failure_is_not_reported_as_a_state_file_error() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let outside = temp.path().join("outside");
    fs::write(&outside, "[core]\n").unwrap();
    fs::remove_file(project.join(".gitconfig")).unwrap();
    std::os::unix::fs::symlink(&outside, project.join(".gitconfig")).unwrap();

    for action in ["status", "pull", "push"] {
        let out = eidetic(&project, &["sync", action]);
        let text = outputs(&out);
        assert_eq!(out.status.code(), Some(2), "{action}: {text}");
        assert!(
            text.contains("could not compare the project with upstream"),
            "{action}: {text}"
        );
        assert!(text.contains("symlink"), "{action}: {text}");
        assert!(
            !text.contains("I/O error on .eidetic/state.json"),
            "{action}: {text}"
        );
        assert!(
            !text.contains("Failed to read sync state"),
            "{action}: {text}"
        );
    }
}

#[cfg(unix)]
#[test]
fn test_push_does_not_treat_dangling_symlink_as_deletion() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);

    let hook = project.join("scripts/hooks/pre-push");
    fs::remove_file(&hook).unwrap();
    symlink(temp.path().join("does-not-exist"), &hook).unwrap();
    let push = eidetic(&project, &["sync", "push"]);
    let text = outputs(&push);
    assert_eq!(push.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
    assert!(
        project.join(PRE_PUSH_TEMPLATE).exists(),
        "a dangling symlink was propagated as a deletion: {text}"
    );
}

#[cfg(unix)]
#[test]
fn test_dangling_state_symlink_fails_loudly() {
    use std::os::unix::fs::symlink;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);

    let state = project.join(".eidetic/state.json");
    fs::remove_file(&state).unwrap();
    // A missing state file still allows a comparison. Sync falls back to init's last
    // resort type (rust), so the rendered mise.toml matches the local file (04-02).
    let status = eidetic(&project, &["sync", "status"]);
    assert_status_exit(&status, 0, "");
    assert!(
        outputs(&status).contains("mise.toml: In Sync"),
        "{}",
        outputs(&status)
    );

    symlink(temp.path().join("does-not-exist"), &state).unwrap();
    let status = eidetic(&project, &["sync", "status"]);
    let text = outputs(&status);
    assert_eq!(status.status.code(), Some(2), "{text}");
    assert!(text.contains("symlink"), "{text}");
}

#[test]
fn test_first_init_on_fresh_clone_keeps_committed_edits() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");

    // Committed edits on machine A: a copied file and a rendered one.
    let gitconfig = append_to(&machine_a.join(".gitconfig"), "[alias]\n\tco = checkout\n");
    let mise = append_to(&machine_a.join("mise.toml"), "# team task\n");
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: team edits");
    let status_a = outputs(&eidetic(&machine_a, &["sync", "status"]));
    assert!(
        line_with(&status_a, ".gitconfig:").contains("Locally Modified"),
        "{status_a}"
    );

    // Machine B clones; state.json is per machine, so B has no records.
    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    assert!(!machine_b.join(".eidetic/state.json").exists());
    let init = init_output(&eidetic, &machine_b);

    assert_eq!(
        fs::read_to_string(machine_b.join(".gitconfig")).unwrap(),
        gitconfig,
        "init overwrote a committed edit: {init}"
    );
    assert_eq!(
        fs::read_to_string(machine_b.join("mise.toml")).unwrap(),
        mise,
        "init overwrote a committed edit: {init}"
    );
    assert!(init.contains("Kept committed .gitconfig"), "{init}");
    let diff = git.output(&machine_b, &["diff", "--name-only"]);
    assert!(diff.is_empty(), "init changed committed files: {diff}");

    // B sees what A sees: the edits as local modifications, the rest in sync.
    let status_b = outputs(&eidetic(&machine_b, &["sync", "status"]));
    assert!(
        line_with(&status_b, ".gitconfig:").contains("Locally Modified"),
        "{status_b}"
    );
    assert!(
        line_with(&status_b, "mise.toml:").contains("Locally Modified"),
        "{status_b}"
    );
    // Negative control: unedited committed files (copied and rendered) stay in sync.
    assert!(
        line_with(&status_b, "scripts/hooks/pre-push:").contains("In Sync"),
        "{status_b}"
    );
    assert!(
        line_with(&status_b, ".agents/AGENTS.md:").contains("In Sync"),
        "{status_b}"
    );
}

/// CR-01 (D-25, D-31): a fresh clone's first init marks no committed file that equals
/// the render, so an ordinary edit in the clone publishes. The original checkout is the
/// control, and neither run may write into this repository's own `templates/`.
#[test]
fn test_clone_init_edit_push_publishes() {
    let source_templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let source_before = snapshot_tree(&source_templates);
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");

    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    // B carries its own template store (committed in A), and has no records yet.
    assert!(
        machine_b.join("templates/projects/generic").is_dir(),
        "precondition: the clone has its own template store"
    );
    assert!(!machine_b.join(".eidetic/state.json").exists());
    let init = init_output(&eidetic, &machine_b);

    // Every kept file equals the render, so none is a project-only override.
    let state = state_json(&machine_b);
    assert!(
        state["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty()),
        "init marked files equal to the render as overrides: {state}\n{init}"
    );

    append_to(
        &machine_b.join("scripts/check-in-container.sh"),
        "# clone edit\n",
    );
    let push_b = eidetic(&machine_b, &["sync", "push"]);
    let out_b = outputs(&push_b);
    assert_eq!(push_b.status.code(), Some(0), "{out_b}");
    assert!(!out_b.contains("project-only override"), "{out_b}");
    let published_b = fs::read_to_string(machine_b.join(CONTAINER_TEMPLATE)).unwrap();
    assert!(
        published_b.ends_with("# clone edit\n"),
        "{out_b}\n{published_b}"
    );

    // Control: the same kind of edit in the original checkout publishes too.
    append_to(
        &machine_a.join("scripts/check-in-container.sh"),
        "# origin edit\n",
    );
    let push_a = eidetic(&machine_a, &["sync", "push"]);
    let out_a = outputs(&push_a);
    assert_eq!(push_a.status.code(), Some(0), "{out_a}");
    let published_a = fs::read_to_string(machine_a.join(CONTAINER_TEMPLATE)).unwrap();
    assert!(
        published_a.ends_with("# origin edit\n"),
        "{out_a}\n{published_a}"
    );

    // Neither project wrote into this repository's own templates/ (issue #16).
    assert_eq!(
        snapshot_tree(&source_templates),
        source_before,
        "a test run changed CARGO_MANIFEST_DIR/templates"
    );
}

/// D-25 positive control: a committed team edit that differs from the render is still
/// marked in a fresh clone, and push from the clone skips it while publishing an
/// ordinary edit in the same push.
#[test]
fn test_fresh_clone_marks_only_differing_committed_files() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");
    append_to(&machine_a.join(".gitconfig"), "[alias]\n\tco = checkout\n");
    git.run(&machine_a, &["add", ".gitconfig"]);
    commit_without_project_hooks(&git, &machine_a, "chore: team gitconfig");

    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    assert!(!machine_b.join(".eidetic/state.json").exists());
    let init = init_output(&eidetic, &machine_b);
    let state = state_json(&machine_b);
    assert_eq!(
        state["project_overrides"],
        serde_json::json!([".gitconfig"]),
        "only the committed file that differs from the render is an override: {init}"
    );

    let store = machine_b.join(GITCONFIG_TEMPLATE);
    let store_before = fs::read(&store).unwrap();
    append_to(&machine_b.join(".gitconfig"), "# team note\n");
    append_to(
        &machine_b.join("scripts/check-in-container.sh"),
        "# clone edit\n",
    );
    let push = eidetic(&machine_b, &["sync", "push"]);
    let out = outputs(&push);
    assert_eq!(push.status.code(), Some(1), "{out}");
    assert!(
        line_with(&out, ".gitconfig:").contains("project-only override"),
        "{out}"
    );
    assert_eq!(
        fs::read(&store).unwrap(),
        store_before,
        "push published the kept .gitconfig: {out}"
    );
    // Negative control: the ordinary edit in the same push still publishes.
    let published = fs::read_to_string(machine_b.join(CONTAINER_TEMPLATE)).unwrap();
    assert!(published.ends_with("# clone edit\n"), "{out}\n{published}");
}

/// D-26, D-31 stale-clone case: a clone whose committed file equals an older render is
/// marked at its first init. Once the team's update arrives by `git pull`, the clone's
/// `eidetic sync pull` reads the file In Sync, clears the mark and says so, and an ordinary
/// edit then publishes. The mark blocks a push before that (control).
#[test]
fn test_stale_clone_override_clears_after_pull() {
    let source_templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let source_before = snapshot_tree(&source_templates);
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let script_rel = "scripts/check-in-container.sh";
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");
    // The team publishes a newer render; A's committed script is still the older one.
    append_to(&machine_a.join(CONTAINER_TEMPLATE), "# store v2\n");
    git.run(&machine_a, &["add", "templates"]);
    commit_without_project_hooks(&git, &machine_a, "chore: store v2");

    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    assert!(!machine_b.join(".eidetic/state.json").exists());
    let init = init_output(&eidetic, &machine_b);
    assert_eq!(
        state_json(&machine_b)["project_overrides"],
        serde_json::json!([script_rel]),
        "the stale committed script differs from the current render (D-25): {init}"
    );

    // Control: while marked, push refuses to publish an edit to it.
    let store_b = machine_b.join(CONTAINER_TEMPLATE);
    append_to(&machine_b.join(script_rel), "# early\n");
    let early = eidetic(&machine_b, &["sync", "push"]);
    let early_out = outputs(&early);
    assert_eq!(early.status.code(), Some(1), "{early_out}");
    assert!(
        line_with(&early_out, "scripts/check-in-container.sh:").contains("project-only override"),
        "{early_out}"
    );
    assert!(
        !fs::read_to_string(&store_b).unwrap().contains("# early"),
        "push published a marked file: {early_out}"
    );
    git.run(&machine_b, &["checkout", "--", script_rel]);

    // A catches up with the store and commits; B fast-forwards to that commit.
    let pull_a = eidetic(&machine_a, &["sync", "pull"]);
    assert_eq!(pull_a.status.code(), Some(0), "{}", outputs(&pull_a));
    assert!(
        fs::read_to_string(machine_a.join(script_rel))
            .unwrap()
            .ends_with("# store v2\n")
    );
    git.run(&machine_a, &["add", script_rel]);
    commit_without_project_hooks(&git, &machine_a, "chore: take store v2");
    git.run(
        &machine_b,
        &["-c", "core.hooksPath=/dev/null", "pull", "-q", "--ff-only"],
    );
    assert_eq!(
        fs::read(machine_b.join(script_rel)).unwrap(),
        fs::read(&store_b).unwrap(),
        "precondition: after git pull, B's script equals B's store render"
    );

    let pull_b = eidetic(&machine_b, &["sync", "pull"]);
    let pull_out = outputs(&pull_b);
    assert_eq!(pull_b.status.code(), Some(0), "{pull_out}");
    assert!(
        pull_out.contains(
            "scripts/check-in-container.sh: matches the shared template again; no longer a project-only override"
        ),
        "{pull_out}"
    );
    let state = state_json(&machine_b);
    assert!(
        state["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty()),
        "pull left the mark on a file equal to the render: {state}\n{pull_out}"
    );

    append_to(&machine_b.join(script_rel), "# clone edit\n");
    let push = eidetic(&machine_b, &["sync", "push"]);
    let push_out = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{push_out}");
    assert!(
        fs::read_to_string(&store_b)
            .unwrap()
            .ends_with("# clone edit\n"),
        "{push_out}"
    );

    assert_eq!(
        snapshot_tree(&source_templates),
        source_before,
        "a test run changed CARGO_MANIFEST_DIR/templates"
    );
}

/// D-27, D-31, orchestrator decision 2026-12-12: a stale clone acting alone (no
/// teammate step) takes the shared template for its marked file, its own bytes saved
/// to a backup, and its next edit publishes on top of the newer template. Push names
/// that route first and labels publishing as "your version over it". Without the
/// route, push skips the file and the store is unchanged (control).
#[test]
fn test_stale_clone_takes_template_alone() {
    let source_templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let source_before = snapshot_tree(&source_templates);
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let script_rel = "scripts/check-in-container.sh";
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");
    append_to(&machine_a.join(CONTAINER_TEMPLATE), "# store v2\n");
    git.run(&machine_a, &["add", "templates"]);
    commit_without_project_hooks(&git, &machine_a, "chore: store v2");

    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    let init = init_output(&eidetic, &machine_b);
    assert_eq!(
        state_json(&machine_b)["project_overrides"],
        serde_json::json!([script_rel]),
        "{init}"
    );
    let store_b = machine_b.join(CONTAINER_TEMPLATE);
    let newer = fs::read_to_string(&store_b).unwrap();
    assert!(
        newer.contains("# store v2"),
        "precondition: B's store is the newer one"
    );

    // Control: without the route, push skips the file and names both routes, the
    // shared template first.
    append_to(&machine_b.join(script_rel), "# early\n");
    let early = eidetic(&machine_b, &["sync", "push"]);
    let early_out = outputs(&early);
    assert_eq!(early.status.code(), Some(1), "{early_out}");
    let lines: Vec<&str> = early_out.lines().collect();
    let at = lines
        .iter()
        .position(|line| {
            line.contains("scripts/check-in-container.sh: project-only override, not published")
        })
        .unwrap_or_else(|| panic!("no skip line: {early_out}"));
    assert!(
        lines.get(at + 1).is_some_and(|line| line.contains(
            "to take the shared template: eidetic sync resolve scripts/check-in-container.sh --take-template"
        )),
        "the shared-template route must come first: {early_out}"
    );
    assert!(
        lines.get(at + 2).is_some_and(|line| line.contains(
            "to publish your version over it: eidetic sync resolve scripts/check-in-container.sh --publish"
        )),
        "{early_out}"
    );
    for line in lines.iter().filter(|line| line.contains("--publish")) {
        assert!(
            line.contains("over it"),
            "unlabelled --publish route: {line}\n{early_out}"
        );
    }
    assert_eq!(fs::read_to_string(&store_b).unwrap(), newer, "{early_out}");

    // Route 1: take the shared template.
    let script = machine_b.join(script_rel);
    let before = fs::read(&script).unwrap();
    let take = eidetic(
        &machine_b,
        &["sync", "resolve", script_rel, "--take-template"],
    );
    let take_out = outputs(&take);
    assert_eq!(take.status.code(), Some(0), "{take_out}");
    let backups = backups_in(script.parent().unwrap(), "check-in-container.sh");
    assert_eq!(backups.len(), 1, "{backups:?}\n{take_out}");
    let backup_rel = backups[0].strip_prefix(&machine_b).unwrap();
    assert!(
        line_with(
            &take_out,
            "Replaced scripts/check-in-container.sh with the shared template"
        )
        .contains(&backup_rel.display().to_string()),
        "{take_out}"
    );
    assert_eq!(
        fs::read(&backups[0]).unwrap(),
        before,
        "the backup must hold the old bytes"
    );
    assert_eq!(fs::read_to_string(&script).unwrap(), newer, "{take_out}");
    assert!(
        state_json(&machine_b)["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty()),
        "{take_out}"
    );
    let status = outputs(&eidetic(&machine_b, &["sync", "status"]));
    assert!(
        line_with(&status, "scripts/check-in-container.sh:").contains("In Sync"),
        "{status}"
    );

    // The clone's next edit publishes on top of the newer template.
    append_to(&script, "# clone edit\n");
    let push = eidetic(&machine_b, &["sync", "push"]);
    let push_out = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{push_out}");
    let published = fs::read_to_string(&store_b).unwrap();
    assert_eq!(published, format!("{newer}# clone edit\n"), "{push_out}");
    assert!(!published.contains("# early"), "{push_out}");

    assert_eq!(
        snapshot_tree(&source_templates),
        source_before,
        "a test run changed CARGO_MANIFEST_DIR/templates"
    );
}

/// D-27 `--take-template` rows. Each refusal exits 2 and writes nothing: no file, no
/// backup, no state change. Row (g), an edited regular file, is the control for rows
/// (h)-(j).
#[test]
fn test_take_template_rows() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let take = |project: &Path, file: &str| {
        eidetic(project, &["sync", "resolve", file, "--take-template"])
    };
    let fresh = |name: &str| {
        let project = project_with_local_templates(temp.path(), name);
        reinit_rust(&eidetic, &project);
        project
    };
    let unmarked = |project: &Path| {
        state_json(project)["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty())
    };
    let refused = |project: &Path, file: &str, needle: &str, row: &str| {
        let before = snapshot_tree(project);
        let out = take(project, file);
        assert_eq!(out.status.code(), Some(2), "{row} {}", outputs(&out));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(needle),
            "{row} {}",
            outputs(&out)
        );
        assert_eq!(
            snapshot_tree(project),
            before,
            "{row} something was written"
        );
        assert!(any_backups(project).is_empty(), "{row}");
    };

    // (a) no .eidetic/state.json.
    let no_state = project_with_local_templates(temp.path(), "no_state");
    fs::write(no_state.join(".gitconfig"), "[a]\n").unwrap();
    refused(&no_state, ".gitconfig", "run eidetic init first", "(a)");
    assert!(!no_state.join(".eidetic/state.json").exists(), "(a)");

    // (b) an open conflict: file, sidecar and conflict record unchanged.
    let conflicted = gitconfig_conflict_project(&eidetic, temp.path(), "conflicted");
    refused(&conflicted, ".gitconfig", "has an open conflict", "(b)");
    assert!(
        state_json(&conflicted)["conflicts"]
            .get(".gitconfig")
            .is_some(),
        "(b)"
    );

    // (c) a marked file that already equals the render.
    let matching = fresh("matching");
    let mark = eidetic(
        &matching,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    assert_eq!(mark.status.code(), Some(0), "(c) {}", outputs(&mark));
    let rendered = fs::read(matching.join(".gitconfig")).unwrap();
    let out = take(&matching, ".gitconfig");
    assert_eq!(out.status.code(), Some(0), "(c) {}", outputs(&out));
    assert!(
        outputs(&out).contains(".gitconfig already matches the shared template"),
        "(c) {}",
        outputs(&out)
    );
    assert!(
        outputs(&out).contains(".gitconfig is no longer a project-only override"),
        "(c) {}",
        outputs(&out)
    );
    assert_eq!(
        fs::read(matching.join(".gitconfig")).unwrap(),
        rendered,
        "(c)"
    );
    assert!(any_backups(&matching).is_empty(), "(c)");
    assert!(unmarked(&matching), "(c)");

    // (d) a marked file deleted locally is restored.
    let deleted = fresh("deleted");
    let mark = eidetic(
        &deleted,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    assert_eq!(mark.status.code(), Some(0), "(d) {}", outputs(&mark));
    let rendered = fs::read(deleted.join(".gitconfig")).unwrap();
    fs::remove_file(deleted.join(".gitconfig")).unwrap();
    let out = take(&deleted, ".gitconfig");
    assert_eq!(out.status.code(), Some(0), "(d) {}", outputs(&out));
    assert!(
        outputs(&out).contains("Restored .gitconfig from the shared template"),
        "(d) {}",
        outputs(&out)
    );
    assert_eq!(
        fs::read(deleted.join(".gitconfig")).unwrap(),
        rendered,
        "(d)"
    );
    assert!(any_backups(&deleted).is_empty(), "(d)");
    assert!(unmarked(&deleted), "(d)");
    let status = outputs(&eidetic(&deleted, &["sync", "status"]));
    assert!(
        line_with(&status, ".gitconfig:").contains("In Sync"),
        "(d) {status}"
    );

    // (e) with --publish; (f) an unmanaged path.
    let plain = fresh("plain");
    let both = eidetic(
        &plain,
        &[
            "sync",
            "resolve",
            ".gitconfig",
            "--take-template",
            "--publish",
        ],
    );
    assert_eq!(both.status.code(), Some(2), "(e) {}", outputs(&both));
    assert!(
        String::from_utf8_lossy(&both.stderr).contains("cannot be used with"),
        "(e) {}",
        outputs(&both)
    );
    fs::write(plain.join("README.md"), "# readme\n").unwrap();
    refused(&plain, "README.md", "is not an Eidetic-managed file", "(f)");

    // (g) control: an unmarked, edited regular file is replaced, its edit in a backup.
    let rendered = fs::read(plain.join(".gitconfig")).unwrap();
    let edited = append_to(&plain.join(".gitconfig"), "# edit\n");
    let out = take(&plain, ".gitconfig");
    assert_eq!(out.status.code(), Some(0), "(g) {}", outputs(&out));
    let backups = backups_in(&plain, ".gitconfig");
    assert_eq!(backups.len(), 1, "(g) {backups:?}");
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), edited, "(g)");
    assert_eq!(fs::read(plain.join(".gitconfig")).unwrap(), rendered, "(g)");

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;

        // (h) the file is a symlink to a file outside the project.
        let linked = fresh("linked");
        let outside = temp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        let victim = outside.join("gitconfig");
        fs::write(&victim, "[outside]\n").unwrap();
        fs::remove_file(linked.join(".gitconfig")).unwrap();
        symlink(&victim, linked.join(".gitconfig")).unwrap();
        let outside_before = snapshot_tree(&outside);
        refused(&linked, ".gitconfig", "symlink", "(h)");
        assert!(
            fs::symlink_metadata(linked.join(".gitconfig"))
                .unwrap()
                .file_type()
                .is_symlink(),
            "(h)"
        );
        assert_eq!(
            snapshot_tree(&outside),
            outside_before,
            "(h) outside changed"
        );

        // (i) the parent directory is a symlink to a directory outside the project.
        let parent_linked = fresh("parent_linked");
        let outside_scripts = temp.path().join("outside_scripts");
        fs::create_dir_all(&outside_scripts).unwrap();
        let script = parent_linked.join("scripts/check-in-container.sh");
        fs::write(
            outside_scripts.join("check-in-container.sh"),
            format!("{}# outside\n", fs::read_to_string(&script).unwrap()),
        )
        .unwrap();
        fs::remove_dir_all(parent_linked.join("scripts")).unwrap();
        symlink(&outside_scripts, parent_linked.join("scripts")).unwrap();
        let outside_before = snapshot_tree(&outside_scripts);
        refused(
            &parent_linked,
            "scripts/check-in-container.sh",
            "Cannot resolve scripts/check-in-container.sh",
            "(i)",
        );
        assert_eq!(
            snapshot_tree(&outside_scripts),
            outside_before,
            "(i) outside changed"
        );
        assert!(any_backups(&outside_scripts).is_empty(), "(i)");
    }

    // (j) an unsafe path: nothing written in the project or its parent.
    let unsafe_project = fresh("unsafe_project");
    let parent_before: Vec<_> = fs::read_dir(temp.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    refused(
        &unsafe_project,
        "../x",
        "Refusing to resolve unsafe path",
        "(j)",
    );
    let parent_after: Vec<_> = fs::read_dir(temp.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(
        parent_after.len(),
        parent_before.len(),
        "(j) {parent_after:?}"
    );
    assert!(!temp.path().join("x").exists(), "(j)");

    // (k) an unreachable template store.
    let unreachable = fresh("unreachable");
    append_to(&unreachable.join(".gitconfig"), "# edit\n");
    let url = format!("file://{}", temp.path().join("missing.git").display());
    let before = snapshot_tree(&unreachable);
    let out = eidetic(
        &unreachable,
        &[
            "sync",
            "--remote",
            &url,
            "resolve",
            ".gitconfig",
            "--take-template",
        ],
    );
    assert_eq!(out.status.code(), Some(2), "(k) {}", outputs(&out));
    assert_eq!(
        snapshot_tree(&unreachable),
        before,
        "(k) something was written"
    );

    // (l) a managed path with no files record.
    let untracked = fresh("untracked");
    let state_path = untracked.join(".eidetic/state.json");
    let mut state = state_json(&untracked);
    state["files"]
        .as_object_mut()
        .unwrap()
        .remove(".gitconfig")
        .expect("fixture: .gitconfig is recorded");
    fs::write(&state_path, serde_json::to_string_pretty(&state).unwrap()).unwrap();
    append_to(&untracked.join(".gitconfig"), "# edit\n");
    refused(&untracked, ".gitconfig", "is not tracked", "(l)");
}

/// D-26: re-running init clears the mark of a recorded file once it matches the render
/// again, so an ordinary edit to it then publishes. Re-init before the file matches
/// keeps the mark (control).
#[test]
fn test_reinit_clears_override_once_file_matches() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");
    append_to(&machine_a.join(".gitconfig"), "[alias]\n\tco = checkout\n");
    git.run(&machine_a, &["add", ".gitconfig"]);
    commit_without_project_hooks(&git, &machine_a, "chore: team gitconfig");

    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    let init = init_output(&eidetic, &machine_b);
    assert_eq!(
        state_json(&machine_b)["project_overrides"],
        serde_json::json!([".gitconfig"]),
        "precondition: the differing committed .gitconfig is marked: {init}"
    );
    let cleared_line =
        ".gitconfig: matches the shared template again; no longer a project-only override";

    // Control: re-init while the file still differs keeps the mark.
    let again = init_output(&eidetic, &machine_b);
    assert!(!again.contains(cleared_line), "{again}");
    assert_eq!(
        state_json(&machine_b)["project_overrides"],
        serde_json::json!([".gitconfig"]),
        "re-init cleared the mark of a file that still differs: {again}"
    );

    // GITCONFIG_TEMPLATE has no logic, so its bytes are the render.
    let store = machine_b.join(GITCONFIG_TEMPLATE);
    fs::write(machine_b.join(".gitconfig"), fs::read(&store).unwrap()).unwrap();
    let reinit = init_output(&eidetic, &machine_b);
    assert!(reinit.contains(cleared_line), "{reinit}");
    let state = state_json(&machine_b);
    assert!(
        state["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty()),
        "re-init left the mark on a file equal to the render: {state}\n{reinit}"
    );

    append_to(&machine_b.join(".gitconfig"), "# team note\n");
    let push = eidetic(&machine_b, &["sync", "push"]);
    let out = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{out}");
    assert!(
        fs::read_to_string(&store)
            .unwrap()
            .ends_with("# team note\n"),
        "{out}"
    );
}

#[test]
fn test_first_init_in_monorepo_subdir_keeps_committed_edits() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let mono_a = temp.path().join("mono_a");
    git.run(temp.path(), &["init", "-q", &mono_a.to_string_lossy()]);
    let svc_a = project_with_local_templates(&mono_a, "svc");
    reinit_rust(&eidetic, &svc_a);
    let gitconfig = append_to(&svc_a.join(".gitconfig"), "[alias]\n\tco = checkout\n");
    git.run(&mono_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &mono_a, "chore: add svc");

    // A fresh clone has no state.json; the project has no .git of its own.
    let mono_b = temp.path().join("mono_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &mono_a.to_string_lossy(),
            &mono_b.to_string_lossy(),
        ],
    );
    let svc_b = mono_b.join("svc");
    assert!(!svc_b.join(".eidetic/state.json").exists());
    assert!(!svc_b.join(".git").exists());
    let init = init_output(&eidetic, &svc_b);

    assert_eq!(
        fs::read_to_string(svc_b.join(".gitconfig")).unwrap(),
        gitconfig,
        "init overwrote a committed edit: {init}"
    );
    assert!(init.contains("Kept committed .gitconfig"), "{init}");
    let diff = git.output(&mono_b, &["diff", "--name-only"]);
    assert!(diff.is_empty(), "init changed committed files: {diff}");
}

#[test]
fn test_fresh_clone_does_not_resurrect_template_deleted_upstream() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let machine_a = project_with_local_templates(temp.path(), "machine_a");
    git.run(temp.path(), &["init", "-q", &machine_a.to_string_lossy()]);
    reinit_rust(&eidetic, &machine_a);
    git.run(&machine_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &machine_a, "chore: init");

    // Machine B clones (no state.json); upstream has since deleted two templates.
    // .gitconfig is unedited; pre-push gets an uncommitted edit before init.
    let machine_b = temp.path().join("machine_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &machine_a.to_string_lossy(),
            &machine_b.to_string_lossy(),
        ],
    );
    let gitconfig_template = machine_b.join(GITCONFIG_TEMPLATE);
    let pre_push_template = machine_b.join(PRE_PUSH_TEMPLATE);
    fs::remove_file(&gitconfig_template).unwrap();
    fs::remove_file(&pre_push_template).unwrap();
    let gitconfig = fs::read_to_string(machine_b.join(".gitconfig")).unwrap();
    let pre_push = append_to(&machine_b.join("scripts/hooks/pre-push"), "# local only\n");
    let init = init_output(&eidetic, &machine_b);
    assert!(init.contains("no shared template"), "{init}");

    // Neither deleted nor published: sync leaves both alone.
    let status = outputs(&eidetic(&machine_b, &["sync", "status"]));
    for rel in [".gitconfig:", "scripts/hooks/pre-push:"] {
        assert!(line_with(&status, rel).contains("Unmanaged"), "{status}");
    }
    let pull = eidetic(&machine_b, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(machine_b.join(".gitconfig")).unwrap(),
        gitconfig
    );
    assert_eq!(
        fs::read_to_string(machine_b.join("scripts/hooks/pre-push")).unwrap(),
        pre_push,
        "pull deleted an uncommitted edit"
    );
    let push = eidetic(&machine_b, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert!(
        !gitconfig_template.exists(),
        "push resurrected a deleted template"
    );
    assert!(
        !pre_push_template.exists(),
        "push resurrected a deleted template"
    );
    // Negative control: a committed file whose template still exists stays in sync.
    assert!(
        line_with(&status, "scripts/hooks/pre-commit:").contains("In Sync"),
        "{status}"
    );
}

#[test]
fn test_init_keeps_committed_gitignore_when_template_is_absent() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    fs::remove_file(project.join(GITIGNORE_TEMPLATE)).unwrap();
    fs::write(project.join(".gitignore"), "secrets/\n").unwrap();
    git.run(&project, &["add", ".gitignore"]);
    commit_without_project_hooks(&git, &project, "chore: own gitignore");

    reinit_rust(&eidetic, &project);
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        line_with(&status, ".gitignore:").contains("Unmanaged"),
        "{status}"
    );
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(project.join(".gitignore")).unwrap(),
        "secrets/\n"
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert!(
        !project.join(GITIGNORE_TEMPLATE).exists(),
        "push published a template that never existed"
    );
}

#[test]
fn test_init_keeps_uncommitted_gitignore_when_template_is_absent() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::remove_file(project.join(GITIGNORE_TEMPLATE)).unwrap();
    fs::write(project.join(".gitignore"), "secrets/\n").unwrap();

    reinit_rust(&eidetic, &project);
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        !line_with(&status, ".gitignore:").contains("Deleted upstream"),
        "{status}"
    );
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    let kept = fs::read_to_string(project.join(".gitignore")).unwrap();
    assert!(kept.starts_with("secrets/\n"), "{kept}");
    // Push must not create the shared template from the kept file (D-13).
    let push = eidetic(&project, &["sync", "push"]);
    assert!(
        !project.join(GITIGNORE_TEMPLATE).exists(),
        "push created the shared template from a kept .gitignore: {}",
        outputs(&push)
    );
    assert_eq!(push.status.code(), Some(1), "{}", outputs(&push));
    assert!(
        outputs(&push).contains(KEPT_OVERRIDE_LINE),
        "{}",
        outputs(&push)
    );
}

/// What push prints for the kept `.gitignore` it never publishes (D-13).
const KEPT_OVERRIDE_LINE: &str = ".gitignore: project-only override, not published";

#[test]
fn test_push_skips_init_kept_override() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::write(project.join(".gitignore"), "custom_rule_one/\n").unwrap();
    reinit_rust(&eidetic, &project);
    let template = project.join(GITIGNORE_TEMPLATE);
    let before = fs::read(&template).unwrap();
    append_to(
        &project.join("scripts/check-in-container.sh"),
        "# ordinary edit\n",
    );

    let push = eidetic(&project, &["sync", "push"]);
    let out = outputs(&push);
    // Negative control: an ordinary local edit in the same push still publishes.
    let published = fs::read_to_string(project.join(CONTAINER_TEMPLATE)).unwrap();
    assert!(
        published.ends_with("# ordinary edit\n"),
        "{out}\n{published}"
    );
    assert_eq!(
        fs::read(&template).unwrap(),
        before,
        "push published the kept .gitignore as the shared template: {out}"
    );
    assert_eq!(push.status.code(), Some(1), "{out}");
    assert!(out.contains(KEPT_OVERRIDE_LINE), "{out}");
}

/// `.gitconfig` with an open conflict in a fresh local-templates project: both sides
/// append a different line. Returns the project.
fn gitconfig_conflict_project(
    eidetic: &impl Fn(&Path, &[&str]) -> Output,
    root: &Path,
    name: &str,
) -> PathBuf {
    let project = project_with_local_templates(root, name);
    reinit_rust(eidetic, &project);
    append_to(&project.join(".gitconfig"), "# local side\n");
    append_to(&project.join(GITCONFIG_TEMPLATE), "# upstream side\n");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(1), "{}", outputs(&pull));
    assert!(
        project.join(".gitconfig.conflict").is_file(),
        "fixture: pull wrote the sidecar: {}",
        outputs(&pull)
    );
    project
}

/// D-27 edge rows for the mark flags: mutually exclusive, refused without state.json,
/// idempotent, a no-op unmark, and the hint for an unedited file that pull or re-init
/// then clears.
#[test]
fn test_resolve_project_only_edge_rows() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());

    // (a) both flags together.
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let both = eidetic(
        &project,
        &[
            "sync",
            "resolve",
            ".gitconfig",
            "--project-only",
            "--publish",
        ],
    );
    assert_eq!(both.status.code(), Some(2), "(a) {}", outputs(&both));
    assert!(
        String::from_utf8_lossy(&both.stderr).contains("cannot be used with"),
        "(a) {}",
        outputs(&both)
    );

    // (b) no .eidetic/state.json.
    let bare = temp.path().join("bare");
    fs::create_dir_all(&bare).unwrap();
    fs::write(bare.join(".gitconfig"), "[a]\n").unwrap();
    let no_state = eidetic(&bare, &["sync", "resolve", ".gitconfig", "--project-only"]);
    assert_eq!(
        no_state.status.code(),
        Some(2),
        "(b) {}",
        outputs(&no_state)
    );
    assert!(
        String::from_utf8_lossy(&no_state.stderr).contains("run eidetic init first"),
        "(b) {}",
        outputs(&no_state)
    );
    assert!(
        !bare.join(".eidetic/state.json").exists(),
        "(b) state.json created"
    );

    // (c) marking twice.
    append_to(&project.join(".gitconfig"), "# local note\n");
    let first = eidetic(
        &project,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    assert_eq!(first.status.code(), Some(0), "(c) {}", outputs(&first));
    let state_path = project.join(".eidetic/state.json");
    let before = fs::read(&state_path).unwrap();
    let again = eidetic(
        &project,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    assert_eq!(again.status.code(), Some(0), "(c) {}", outputs(&again));
    assert!(
        outputs(&again).contains("already a project-only override"),
        "(c) {}",
        outputs(&again)
    );
    assert_eq!(
        fs::read(&state_path).unwrap(),
        before,
        "(c) state.json rewritten"
    );

    // (d) --publish on an unmarked file.
    let unmarked = eidetic(&project, &["sync", "resolve", "mise.toml", "--publish"]);
    assert_eq!(
        unmarked.status.code(),
        Some(0),
        "(d) {}",
        outputs(&unmarked)
    );
    assert!(
        outputs(&unmarked).contains("not a project-only override; nothing to change"),
        "(d) {}",
        outputs(&unmarked)
    );
    assert_eq!(
        fs::read(&state_path).unwrap(),
        before,
        "(d) state.json rewritten"
    );

    // (e) an unedited file: the hint, then pull clears the mark; in a second project
    // re-init clears it instead.
    let hint = "has no local change, so the next eidetic sync pull clears this mark, and so does a re-run of eidetic init while the file matches the shared template";
    let marked_by_hand = |project: &Path| {
        let mark = eidetic(project, &["sync", "resolve", "mise.toml", "--project-only"]);
        assert_eq!(mark.status.code(), Some(0), "(e) {}", outputs(&mark));
        assert!(outputs(&mark).contains(hint), "(e) {}", outputs(&mark));
        assert_eq!(
            state_json(project)["project_overrides"],
            serde_json::json!(["mise.toml"]),
            "(e)"
        );
    };
    let unmarked = |project: &Path| {
        state_json(project)["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty())
    };
    let by_pull = project_with_local_templates(temp.path(), "by_pull");
    reinit_rust(&eidetic, &by_pull);
    marked_by_hand(&by_pull);
    let pull = eidetic(&by_pull, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "(e) {}", outputs(&pull));
    assert!(
        unmarked(&by_pull),
        "(e) pull kept the mark: {}",
        outputs(&pull)
    );
    let by_init = project_with_local_templates(temp.path(), "by_init");
    reinit_rust(&eidetic, &by_init);
    marked_by_hand(&by_init);
    reinit_rust(&eidetic, &by_init);
    assert!(unmarked(&by_init), "(e) re-init kept the mark");
}

/// D-27: the mark flags never touch an open conflict and say it is still open; plain
/// resolve of a marked file keeps it project-only instead of promising publication.
#[test]
fn test_resolve_keeps_conflict_with_mark_flags() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = gitconfig_conflict_project(&eidetic, temp.path(), "project");

    let mark = eidetic(
        &project,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    let mark_out = outputs(&mark);
    assert_eq!(mark.status.code(), Some(0), "{mark_out}");
    assert!(
        mark_out.contains(
            ".gitconfig still has an open conflict; run eidetic sync resolve .gitconfig to resolve it"
        ),
        "{mark_out}"
    );
    assert!(project.join(".gitconfig.conflict").is_file(), "{mark_out}");
    assert!(
        state_json(&project)["conflicts"]
            .get(".gitconfig")
            .is_some(),
        "the mark flag cleared the conflict: {}",
        state_json(&project)
    );

    let resolve = eidetic(&project, &["sync", "resolve", ".gitconfig"]);
    let resolve_out = outputs(&resolve);
    assert_eq!(resolve.status.code(), Some(0), "{resolve_out}");
    let line = line_with(&resolve_out, "Resolved .gitconfig");
    assert!(
        line.contains("it stays a project-only override, so push never publishes it"),
        "{resolve_out}"
    );
    assert!(
        !line.contains("local content will be published on the next push"),
        "{resolve_out}"
    );

    // Control: the same conflict without a mark still promises publication.
    let control = gitconfig_conflict_project(&eidetic, temp.path(), "control");
    let resolve = eidetic(&control, &["sync", "resolve", ".gitconfig"]);
    assert_eq!(resolve.status.code(), Some(0), "{}", outputs(&resolve));
    assert!(
        line_with(&outputs(&resolve), "Resolved .gitconfig")
            .contains("local content will be published on the next push"),
        "{}",
        outputs(&resolve)
    );
}

/// D-27: `eidetic sync resolve <file> --project-only` marks a tracked managed file by hand,
/// so push skips it and leaves the shared template alone; `--publish` removes the mark,
/// so the next push publishes the same edit.
#[test]
fn test_resolve_marks_and_unmarks_project_only() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    assert!(
        state_json(&project)["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty()),
        "precondition: a fresh init marks nothing: {}",
        state_json(&project)
    );
    let template = project.join(GITCONFIG_TEMPLATE);
    let before = fs::read(&template).unwrap();
    append_to(&project.join(".gitconfig"), "# local note\n");

    let mark = eidetic(
        &project,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    let mark_out = outputs(&mark);
    assert_eq!(mark.status.code(), Some(0), "{mark_out}");
    assert!(
        mark_out.contains("Marked .gitconfig as a project-only override"),
        "{mark_out}"
    );
    assert_eq!(
        state_json(&project)["project_overrides"],
        serde_json::json!([".gitconfig"]),
        "{mark_out}"
    );

    let skipped = eidetic(&project, &["sync", "push"]);
    let skipped_out = outputs(&skipped);
    assert_eq!(skipped.status.code(), Some(1), "{skipped_out}");
    assert!(
        skipped_out.contains(".gitconfig: project-only override, not published"),
        "{skipped_out}"
    );
    assert_eq!(
        fs::read(&template).unwrap(),
        before,
        "push published a file marked by hand: {skipped_out}"
    );

    let unmark = eidetic(&project, &["sync", "resolve", ".gitconfig", "--publish"]);
    let unmark_out = outputs(&unmark);
    assert_eq!(unmark.status.code(), Some(0), "{unmark_out}");
    assert!(
        unmark_out.contains(".gitconfig is publishable again"),
        "{unmark_out}"
    );
    assert!(
        state_json(&project)["project_overrides"]
            .as_array()
            .is_none_or(|keys| keys.is_empty()),
        "--publish left the mark: {}",
        state_json(&project)
    );

    let push = eidetic(&project, &["sync", "push"]);
    let push_out = outputs(&push);
    assert_eq!(push.status.code(), Some(0), "{push_out}");
    assert!(
        fs::read_to_string(&template)
            .unwrap()
            .ends_with("# local note\n"),
        "{push_out}"
    );
}

/// The `n` lines of `text` after the first line that mentions `needle`.
fn lines_after<'a>(text: &'a str, needle: &str, n: usize) -> Vec<&'a str> {
    text.lines()
        .skip_while(|line| !line.contains(needle))
        .skip(1)
        .take(n)
        .collect()
}

/// D-28 / T-04-46: no line that offers `--publish` may present it without saying it
/// writes over the shared template.
fn assert_publish_route_labelled(out: &str) {
    for line in out.lines().filter(|line| line.contains("--publish")) {
        assert!(
            line.contains("over it") || line.contains("as well"),
            "--publish offered without its label: {line}\n{out}"
        );
    }
}

/// D-28 / WR-02: status never says "ready to push" or "push to propagate" for a file
/// push skips. A marked file reads as a project-only override, followed by both routes,
/// the shared template first; an unmarked file keeps its hint; the exit code stays 1.
#[test]
fn test_status_never_says_ready_to_push_for_override() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    append_to(&project.join(".gitconfig"), "# local note\n");

    let control = eidetic(&project, &["sync", "status"]);
    let control_out = outputs(&control);
    assert_eq!(control.status.code(), Some(1), "{control_out}");
    assert!(
        line_with(&control_out, ".gitconfig").contains("ready to push"),
        "control: an unmarked edit must keep its hint: {control_out}"
    );
    assert_publish_route_labelled(&control_out);

    let mark = eidetic(
        &project,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    assert_eq!(mark.status.code(), Some(0), "{}", outputs(&mark));

    let marked = eidetic(&project, &["sync", "status"]);
    let marked_out = outputs(&marked);
    assert_eq!(marked.status.code(), Some(1), "{marked_out}");
    let line = line_with(&marked_out, ".gitconfig:");
    assert!(
        line.contains("Locally Modified (project-only override, not published)"),
        "{marked_out}"
    );
    assert!(!line.contains("ready to push"), "{marked_out}");
    let routes = lines_after(&marked_out, ".gitconfig: Locally Modified", 2);
    assert_eq!(routes.len(), 2, "{marked_out}");
    assert!(
        routes[0].contains(
            "to take the shared template: eidetic sync resolve .gitconfig --take-template"
        ),
        "{marked_out}"
    );
    assert!(
        routes[1]
            .contains("to publish your version over it: eidetic sync resolve .gitconfig --publish"),
        "{marked_out}"
    );
    assert_publish_route_labelled(&marked_out);

    fs::remove_file(project.join(".gitconfig")).unwrap();
    let deleted = eidetic(&project, &["sync", "status"]);
    let deleted_out = outputs(&deleted);
    assert_eq!(deleted.status.code(), Some(1), "{deleted_out}");
    let line = line_with(&deleted_out, ".gitconfig:");
    assert!(
        line.contains("Deleted locally (project-only override, deletion not published)"),
        "{deleted_out}"
    );
    assert!(!line.contains("push to propagate"), "{deleted_out}");
    let routes = lines_after(&deleted_out, ".gitconfig: Deleted locally", 2);
    assert_eq!(routes.len(), 2, "{deleted_out}");
    assert!(
        routes[0].contains(
            "to restore it from the shared template: eidetic sync resolve .gitconfig --take-template"
        ),
        "{deleted_out}"
    );
    assert!(
        routes[1].contains(
            "to delete the shared template as well: eidetic sync resolve .gitconfig --publish"
        ),
        "{deleted_out}"
    );
    assert_publish_route_labelled(&deleted_out);
}

/// D-28: pull's advice for a locally deleted marked file names the override and the
/// shared-template route first, never "push to propagate"; an unmarked deletion keeps
/// its advice.
#[test]
fn test_pull_advice_honours_override() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());

    let control_project = project_with_local_templates(temp.path(), "control");
    reinit_rust(&eidetic, &control_project);
    fs::remove_file(control_project.join(".gitconfig")).unwrap();
    let control = eidetic(&control_project, &["sync", "pull"]);
    let control_out = outputs(&control);
    assert!(
        line_with(&control_out, ".gitconfig").contains("push to propagate"),
        "control: an unmarked deletion keeps its advice: {control_out}"
    );

    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    append_to(&project.join(".gitconfig"), "# local note\n");
    let mark = eidetic(
        &project,
        &["sync", "resolve", ".gitconfig", "--project-only"],
    );
    assert_eq!(mark.status.code(), Some(0), "{}", outputs(&mark));
    fs::remove_file(project.join(".gitconfig")).unwrap();

    let pull = eidetic(&project, &["sync", "pull"]);
    let pull_out = outputs(&pull);
    assert_eq!(
        pull.status.code(),
        control.status.code(),
        "a marked deletion must exit as an unmarked one does: {pull_out}"
    );
    assert_eq!(pull.status.code(), Some(0), "{pull_out}");
    let line = line_with(&pull_out, ".gitconfig:");
    assert!(
        line.contains("project-only override, deletion not published"),
        "{pull_out}"
    );
    assert!(!line.contains("push to propagate"), "{pull_out}");
    let routes = lines_after(&pull_out, ".gitconfig:", 2);
    assert_eq!(routes.len(), 2, "{pull_out}");
    assert!(routes[0].contains("--take-template"), "{pull_out}");
    assert_publish_route_labelled(&pull_out);
}

#[test]
fn test_pull_merges_into_kept_override() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::write(project.join(".gitignore"), "custom_rule_one/\n").unwrap();
    reinit_rust(&eidetic, &project);
    assert!(
        state_json(&project)["project_overrides"]
            .as_array()
            .is_some_and(|keys| keys.iter().any(|k| k == ".gitignore")),
        "precondition: init recorded the kept .gitignore as an override: {}",
        state_json(&project)
    );
    let template = project.join(GITIGNORE_TEMPLATE);
    let new_template = append_to(&template, "upstream_rule_two/\n");

    let pull = eidetic(&project, &["sync", "pull"]);
    let out = outputs(&pull);
    let local = fs::read_to_string(project.join(".gitignore")).unwrap();
    assert_ne!(
        local, new_template,
        "pull replaced the kept override with the new template: {out}"
    );
    assert!(
        local.contains("custom_rule_one/"),
        "pull lost the kept rule: {out}\n{local}"
    );
    let sidecar = project.join(".gitignore.conflict");
    assert!(
        local.contains("upstream_rule_two/") || sidecar.exists(),
        "pull neither merged the upstream line nor wrote a conflict sidecar: {out}\n{local}"
    );
    // The override marker survives the pull, so a later push still skips the file.
    assert!(
        state_json(&project)["project_overrides"]
            .as_array()
            .is_some_and(|keys| keys.iter().any(|k| k == ".gitignore")),
        "pull dropped the override marker: {}",
        state_json(&project)
    );
}

const CONTAINER_TEMPLATE: &str = "templates/projects/generic/container/check-in-container.sh";

#[test]
fn test_init_leaves_uncommitted_file_without_template_unmanaged() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::remove_file(project.join(CONTAINER_TEMPLATE)).unwrap();
    let script = project.join("scripts/check-in-container.sh");
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, "#!/bin/sh\necho mine\n").unwrap();

    reinit_rust(&eidetic, &project);
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    let line = line_with(&status, "check-in-container.sh:");
    assert!(line.contains("Unmanaged"), "{status}");
    // The template never existed, so status must not claim it was deleted upstream.
    assert!(line.contains("no shared template"), "{status}");
    assert!(!line.contains("deleted upstream"), "{status}");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert_eq!(
        fs::read_to_string(&script).unwrap(),
        "#!/bin/sh\necho mine\n",
        "pull deleted or replaced a file the user created"
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert!(
        !project.join(CONTAINER_TEMPLATE).exists(),
        "push published a template that never existed"
    );
}

#[test]
fn test_init_writes_template_over_uncommitted_file_when_template_exists() {
    // Negative control for the unmanaged case above: with a template, init writes it.
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let script = project.join("scripts/check-in-container.sh");
    fs::create_dir_all(script.parent().unwrap()).unwrap();
    fs::write(&script, "#!/bin/sh\necho mine\n").unwrap();

    reinit_rust(&eidetic, &project);
    assert_eq!(
        fs::read(&script).unwrap(),
        fs::read(project.join(CONTAINER_TEMPLATE)).unwrap()
    );
    // The replaced script is kept as a timestamped backup beside it (D-08).
    let backups = backups_in(&project.join("scripts"), "check-in-container.sh");
    assert_eq!(backups.len(), 1, "{backups:?}");
    assert_eq!(
        fs::read_to_string(&backups[0]).unwrap(),
        "#!/bin/sh\necho mine\n"
    );
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        line_with(&status, "check-in-container.sh:").contains("In Sync"),
        "{status}"
    );
}

/// Panics naming every path under `root` that was added, removed or changed since
/// `before` (a [`snapshot_tree`]), with `context` (the command's output).
fn assert_tree_unchanged(
    root: &Path,
    before: &std::collections::BTreeMap<PathBuf, Option<Vec<u8>>>,
    context: &str,
) {
    let after = snapshot_tree(root);
    let mut changed: Vec<String> = Vec::new();
    for (path, bytes) in &after {
        match before.get(path) {
            None => changed.push(format!("added {}", path.display())),
            Some(old) if old != bytes => changed.push(format!("changed {}", path.display())),
            Some(_) => {}
        }
    }
    for path in before.keys().filter(|path| !after.contains_key(*path)) {
        changed.push(format!("removed {}", path.display()));
    }
    assert!(changed.is_empty(), "tree changed: {changed:?}\n{context}");
}

/// Whether `stamp` is a UTC `YYYYMMDDTHHMMSSZ` backup stamp.
fn is_backup_stamp(stamp: &str) -> bool {
    let bytes = stamp.as_bytes();
    bytes.len() == 16
        && bytes[..8].iter().all(u8::is_ascii_digit)
        && bytes[8] == b'T'
        && bytes[9..15].iter().all(u8::is_ascii_digit)
        && bytes[15] == b'Z'
}

/// The files in `dir` named `<name>.eidetic-<YYYYMMDDTHHMMSSZ>.bak` (no collision suffix).
fn backups_in(dir: &Path, name: &str) -> Vec<PathBuf> {
    let prefix = format!("{name}.eidetic-");
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_prefix(&prefix))
                .and_then(|n| n.strip_suffix(".bak"))
                .is_some_and(is_backup_stamp)
        })
        .collect();
    found.sort();
    found
}

/// Every file under `root` whose name matches `*.eidetic-*.bak`.
fn any_backups(root: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(root)
        .into_iter()
        .map(|entry| entry.unwrap().into_path())
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.contains(".eidetic-") && n.ends_with(".bak"))
        })
        .collect()
}

/// Re-init over an uncommitted, unrecorded file that differs from the template keeps a
/// timestamped copy of it and says where (TMPL-02, D-08); identical content gets none.
#[test]
fn test_init_backs_up_modified_unrecorded_file() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let mise = project.join("mise.toml");
    fs::write(&mise, "custom\n").unwrap();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(0), "{text}");
    let rendered = fs::read(&mise).unwrap();
    assert_ne!(rendered, b"custom\n", "{text}");
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        line_with(&status, "mise.toml:").contains("In Sync"),
        "init must write the template render: {status}"
    );
    let backups = backups_in(&project, "mise.toml");
    assert_eq!(backups.len(), 1, "{backups:?}\n{text}");
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), "custom\n");
    let backup_name = backups[0]
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();
    assert!(
        line_with(&text, "Backed up mise.toml").contains(&backup_name),
        "the output must name the backup: {text}"
    );
    let gitignore = fs::read_to_string(project.join(".gitignore")).unwrap();
    assert!(
        gitignore.lines().any(|line| line == "*.eidetic-*.bak"),
        "{gitignore}"
    );

    // Negative control: content identical to what init writes gets no backup.
    let identical = project_with_local_templates(temp.path(), "identical");
    fs::write(identical.join("mise.toml"), &rendered).unwrap();
    let identical_path = identical.to_string_lossy().to_string();
    let control = eidetic(
        &identical,
        &["init", "--path", &identical_path, "--type", "rust"],
    );
    let control_text = outputs(&control);
    assert_eq!(control.status.code(), Some(0), "{control_text}");
    assert_eq!(fs::read(identical.join("mise.toml")).unwrap(), rendered);
    assert!(
        any_backups(&identical).is_empty(),
        "{:?}\n{control_text}",
        any_backups(&identical)
    );
    assert!(!control_text.contains("Backed up"), "{control_text}");
}

/// `eidetic init --type rust` on `project`, run from inside it.
fn init_rust(eidetic: &impl Fn(&Path, &[&str]) -> Output, project: &Path) -> Output {
    let path = project.to_string_lossy().to_string();
    eidetic(project, &["init", "--path", &path, "--type", "rust"])
}

/// Every init refusal happens before the first write (D-10): a missing required
/// template, a render failure and a failed backup each exit 2 and leave the project
/// byte-identical, with no directory created and no backup left behind.
#[test]
fn test_init_preflight_failure_writes_nothing() {
    let repo_templates = Path::new(env!("CARGO_MANIFEST_DIR"));

    // (a) A required archetype asset is missing.
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::write(project.join("sentinel.txt"), "fixture sentinel\n").unwrap();
    fs::remove_file(project.join(PRE_PUSH_TEMPLATE)).unwrap();
    let before = snapshot_tree(&project);
    let init = init_rust(&eidetic, &project);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("projects/generic/hooks/pre-push"), "{text}");
    assert_tree_unchanged(&project, &before, &text);
    // Negative control: with the template restored the same project inits.
    fs::copy(
        repo_templates.join(PRE_PUSH_TEMPLATE),
        project.join(PRE_PUSH_TEMPLATE),
    )
    .unwrap();
    let control = init_rust(&eidetic, &project);
    assert_eq!(control.status.code(), Some(0), "{}", outputs(&control));

    // (b) A template fails to render.
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::write(project.join("sentinel.txt"), "fixture sentinel\n").unwrap();
    append_to(&project.join(AGENTS_TEMPLATE), "{{ vars.nope }}");
    let before = snapshot_tree(&project);
    let init = init_rust(&eidetic, &project);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("projects/agents/agents.md.jinja"), "{text}");
    assert!(text.contains("vars.nope"), "{text}");
    assert_tree_unchanged(&project, &before, &text);
    fs::copy(
        repo_templates.join(AGENTS_TEMPLATE),
        project.join(AGENTS_TEMPLATE),
    )
    .unwrap();
    let control = init_rust(&eidetic, &project);
    assert_eq!(control.status.code(), Some(0), "{}", outputs(&control));

    // (c) A backup cannot be created: the backups made earlier in the run are removed.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempdir().unwrap();
        let eidetic = sync_cli(temp.path());
        let project = project_with_local_templates(temp.path(), "project");
        fs::write(project.join("sentinel.txt"), "fixture sentinel\n").unwrap();
        fs::write(project.join("mise.toml"), "custom\n").unwrap();
        let agents = project.join(".agents");
        fs::create_dir_all(&agents).unwrap();
        fs::write(agents.join("AGENTS.md"), "mine\n").unwrap();
        let before = snapshot_tree(&project);
        fs::set_permissions(&agents, fs::Permissions::from_mode(0o555)).unwrap();
        // Fixture control: the directory really refuses new files (not the case as root).
        let probe = agents.join("fixture-probe");
        let writable = fs::write(&probe, "probe").is_ok();
        let _ = fs::remove_file(&probe);

        let init = init_rust(&eidetic, &project);
        fs::set_permissions(&agents, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!writable, "fixture .agents/ is writable; run as non-root");
        let text = outputs(&init);
        assert_eq!(init.status.code(), Some(2), "{text}");
        assert!(text.contains(".agents/AGENTS.md"), "{text}");
        for absent in ["scripts", "scratch", ".gitconfig"] {
            assert!(!project.join(absent).exists(), "{absent} exists: {text}");
        }
        assert!(
            any_backups(&project).is_empty(),
            "{:?}\n{text}",
            any_backups(&project)
        );
        assert_tree_unchanged(&project, &before, &text);

        // Negative control: with .agents/ writable the same project inits and backs up.
        let control = init_rust(&eidetic, &project);
        let control_text = outputs(&control);
        assert_eq!(control.status.code(), Some(0), "{control_text}");
        let backups = backups_in(&agents, "AGENTS.md");
        assert_eq!(backups.len(), 1, "{backups:?}\n{control_text}");
        assert_eq!(fs::read_to_string(&backups[0]).unwrap(), "mine\n");
    }
}

/// There is no `--force` flag for init (D-11): backups replace it.
#[test]
fn test_init_has_no_force_flag() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    let path = project.to_string_lossy().to_string();
    let forced = eidetic(&project, &["init", "--path", &path, "--force"]);
    let text = outputs(&forced);
    assert_eq!(forced.status.code(), Some(2), "{text}");
    assert!(text.contains("--force"), "{text}");
    assert!(
        fs::read_dir(&project).unwrap().next().is_none(),
        "a rejected flag must not write: {text}"
    );
    // Negative control: the same command without the flag runs.
    let plain = eidetic(&project, &["init", "--path", &path]);
    assert_eq!(plain.status.code(), Some(0), "{}", outputs(&plain));
}

/// Re-init never writes or backs up a recorded file (D-07): pull refreshes it.
#[test]
fn test_reinit_recorded_file_gets_no_backup() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let mise = project.join("mise.toml");
    let edited = append_to(&mise, "# fixture local edit\n");

    let init = init_rust(&eidetic, &project);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(0), "{text}");
    assert_eq!(fs::read_to_string(&mise).unwrap(), edited, "{text}");
    assert!(
        any_backups(&project).is_empty(),
        "{:?}\n{text}",
        any_backups(&project)
    );

    // Negative control (removes the record): without state.json the same edit is
    // unrecorded, so init replaces it and keeps a backup.
    fs::remove_file(project.join(".eidetic/state.json")).unwrap();
    let unrecorded = init_rust(&eidetic, &project);
    let unrecorded_text = outputs(&unrecorded);
    assert_eq!(unrecorded.status.code(), Some(0), "{unrecorded_text}");
    let backups = backups_in(&project, "mise.toml");
    assert_eq!(backups.len(), 1, "{backups:?}\n{unrecorded_text}");
    assert_eq!(fs::read_to_string(&backups[0]).unwrap(), edited);
}

/// Re-init registers only the hooks it wrote in this run (D-12 WR-03): an uncommitted
/// edit to a committed, recorded hook never reaches the git index.
#[test]
fn test_reinit_does_not_stage_hook_edit() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    reinit_rust(&eidetic, &project);
    // Control: the first init wrote the hooks, so it still registers them executable.
    let entry = git.output(
        &project,
        &["ls-files", "-s", "--", "scripts/hooks/pre-push"],
    );
    assert!(
        entry.starts_with("100755 "),
        "pre-push index entry: {entry}"
    );
    git.run(&project, &["add", "-A"]);
    commit_without_project_hooks(&git, &project, "chore: baseline");
    let hook = project.join("scripts/hooks/pre-push");
    let edited = append_to(&hook, "# wip\n");

    let init = init_rust(&eidetic, &project);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(0), "{text}");
    let staged = git.output(&project, &["diff", "--cached", "--name-only"]);
    assert!(staged.is_empty(), "re-init staged: {staged}\n{text}");
    assert_eq!(fs::read_to_string(&hook).unwrap(), edited, "{text}");
    assert!(edited.ends_with("# wip\n"));
}

/// An explicit `--type` that changes the recorded type names the recorded files whose
/// render changes, points at pull and exits 1 (D-12 WR-02). Init still never writes a
/// recorded file (D-07); the pull applies the new type.
#[test]
fn test_reinit_type_change_exits_1() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let path = project.to_string_lossy().to_string();
    let recorded_type = || -> String {
        let state = fs::read_to_string(project.join(".eidetic/state.json")).unwrap();
        let json: serde_json::Value = serde_json::from_str(&state).unwrap();
        json["project_type"].as_str().unwrap().to_string()
    };
    reinit_rust(&eidetic, &project);
    let mise = project.join("mise.toml");
    let rust_mise = fs::read_to_string(&mise).unwrap();

    // Negative control (removes the type change): the same --type exits 0, no hint.
    let same = init_rust(&eidetic, &project);
    let same_text = outputs(&same);
    assert_eq!(same.status.code(), Some(0), "{same_text}");
    assert!(!same_text.contains("eidetic sync pull"), "{same_text}");
    assert!(!same_text.contains("Project type changed"), "{same_text}");

    let changed = eidetic(&project, &["init", "--path", &path, "--type", "node"]);
    let text = outputs(&changed);
    assert_eq!(changed.status.code(), Some(1), "{text}");
    let hint = text
        .lines()
        .find(|line| line.contains("Project type changed from rust to node"))
        .unwrap_or_else(|| panic!("no type change line: {text}"));
    assert!(hint.contains("mise.toml"), "{hint}");
    assert!(hint.contains("run `eidetic sync pull` to apply"), "{hint}");
    assert_eq!(fs::read_to_string(&mise).unwrap(), rust_mise, "{text}");
    assert_eq!(recorded_type(), "node");

    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    let pulled = fs::read_to_string(&mise).unwrap();
    assert!(pulled.contains("node = \"24\""), "{pulled}");
}

/// Re-init restores the executable bit of a managed hook that lost it, changing the
/// mode only: not the content and not the git index (D-12 IN-01).
#[cfg(unix)]
#[test]
fn test_reinit_restores_hook_exec_bit() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    reinit_rust(&eidetic, &project);
    git.run(&project, &["add", "-A"]);
    commit_without_project_hooks(&git, &project, "chore: baseline");
    let hook = project.join("scripts/hooks/pre-push");
    let bytes = fs::read(&hook).unwrap();
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o644)).unwrap();
    let mise = project.join("mise.toml");
    fs::set_permissions(&mise, fs::Permissions::from_mode(0o600)).unwrap();

    let init = init_rust(&eidetic, &project);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(0), "{text}");
    assert_eq!(mode(&hook), 0o755, "{text}");
    assert_eq!(fs::read(&hook).unwrap(), bytes, "{text}");
    let staged = git.output(&project, &["diff", "--cached", "--name-only"]);
    assert!(staged.is_empty(), "re-init staged: {staged}\n{text}");
    // Control: only hooks get the bit; a restricted managed file keeps its mode.
    assert_eq!(mode(&mise), 0o600, "{text}");
}

#[cfg(unix)]
#[test]
fn test_init_refuses_unreadable_committed_file_without_template() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    fs::remove_file(project.join(GITCONFIG_TEMPLATE)).unwrap();
    let gitconfig = project.join(".gitconfig");
    fs::write(&gitconfig, "[alias]\n\tco = checkout\n").unwrap();
    git.run(&project, &["add", ".gitconfig"]);
    // No detached auto-maintenance after the commit: its transient lock under
    // .git/objects would race the tree snapshot below.
    git.run(
        &project,
        &["config", "--local", "maintenance.auto", "false"],
    );
    git.run(&project, &["config", "--local", "gc.auto", "0"]);
    commit_without_project_hooks(&git, &project, "chore: own gitconfig");
    let before = snapshot_tree(&project);
    fs::set_permissions(&gitconfig, fs::Permissions::from_mode(0o200)).unwrap();
    // Negative control: the fixture really is unreadable (not the case as root).
    let readable = fs::read(&gitconfig).is_ok();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    fs::set_permissions(&gitconfig, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(!readable, "fixture .gitconfig is readable; run as non-root");
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("Cannot read committed .gitconfig"), "{text}");
    assert!(
        !project.join(".eidetic/state.json").exists(),
        "init recorded state without the file's unmanaged marker"
    );
    // The refusal happens before any write (D-10).
    assert_tree_unchanged(&project, &before, &text);
}

#[test]
fn test_init_ignores_unusable_git_dir_above_project() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let outer = temp.path().join("outer");
    fs::create_dir_all(outer.join(".git")).unwrap();
    let project = project_with_local_templates(&outer, "svc");

    let init = init_output(&eidetic, &project);
    assert!(
        init.contains("not treating the project as a git checkout"),
        "{init}"
    );
    assert!(project.join(".eidetic/state.json").exists(), "{init}");
}

#[cfg(unix)]
#[test]
fn test_init_exits_2_when_a_git_step_fails() {
    let init = |eidetic: &dyn Fn(&Path, &[&str]) -> Output, project: &Path| {
        eidetic(
            project,
            &[
                "init",
                "--path",
                project.to_str().unwrap(),
                "--type",
                "rust",
            ],
        )
    };
    let git = GitFixture::new();
    for (lock, label, include_present) in [
        ("config.lock", "git config include.path", false),
        ("config.lock", "git config core.hooksPath", true),
        ("index.lock", "git update-index --chmod=+x", false),
    ] {
        let temp = tempdir().unwrap();
        let eidetic = sync_cli(temp.path());
        let project = project_with_local_templates(temp.path(), "project");
        git.run(&project, &["init", "-q"]);
        assert!(project.join(".git").is_dir());
        if include_present {
            git.run(
                &project,
                &[
                    "config",
                    "--local",
                    "--add",
                    "include.path",
                    "../.gitconfig",
                ],
            );
        }
        let lock_path = project.join(".git").join(lock);
        fs::write(&lock_path, []).unwrap();

        let locked = init(&eidetic, &project);
        assert!(lock_path.is_file(), "init removed the fixture lock");
        fs::remove_file(&lock_path).unwrap();
        assert_eq!(
            locked.status.code(),
            Some(2),
            "{label}: {}",
            outputs(&locked)
        );
        let stderr = String::from_utf8_lossy(&locked.stderr);
        assert!(
            stderr.contains("Initialization failed") && stderr.contains(label),
            "{stderr}"
        );
        assert!(
            stderr.contains("exited with") && stderr.contains("lock"),
            "{stderr}"
        );

        let fixed = init(&eidetic, &project);
        assert_eq!(fixed.status.code(), Some(0), "{label}: {}", outputs(&fixed));
        assert_eq!(
            git.output(
                &project,
                &["config", "--local", "--get-all", "include.path"]
            )
            .trim(),
            "../.gitconfig"
        );
        assert_eq!(
            git.output(&project, &["config", "--local", "--get", "core.hooksPath"])
                .trim(),
            "scripts/hooks"
        );
        let hooks = git.output(
            &project,
            &["ls-files", "--stage", "--", "scripts/hooks/pre-push"],
        );
        assert_eq!(hooks.split_whitespace().next(), Some("100755"));
    }

    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(&project, &["init", "-q"]);
    assert!(project.join(".git").is_dir());
    for include in ["other1.cfg", "other2.cfg"] {
        git.run(
            &project,
            &["config", "--local", "--add", "include.path", include],
        );
    }
    // A missing required template stops init before any git step or write (D-10).
    let worktree_template = project.join(NEW_WORKTREE_TEMPLATE);
    let parked = temp.path().join("parked-new-worktree.sh");
    fs::rename(&worktree_template, &parked).unwrap();
    let tree = snapshot_tree(&project);
    let refused = init(&eidetic, &project);
    let refused_text = outputs(&refused);
    assert_eq!(refused.status.code(), Some(2), "{refused_text}");
    assert!(
        refused_text.contains("projects/agents/scratch/new-worktree.sh"),
        "{refused_text}"
    );
    assert_tree_unchanged(&project, &tree, &refused_text);
    fs::rename(&parked, &worktree_template).unwrap();

    for pass in ["first init", "re-init"] {
        let out = init(&eidetic, &project);
        assert_eq!(out.status.code(), Some(0), "{pass}: {}", outputs(&out));
        assert!(!String::from_utf8_lossy(&out.stderr).contains("Initialization failed"));
        assert!(project.join("scratch/new-worktree.sh").exists());
        let includes = git.output(
            &project,
            &["config", "--local", "--get-all", "include.path"],
        );
        assert_eq!(
            includes.lines().collect::<Vec<_>>(),
            ["other1.cfg", "other2.cfg", "../.gitconfig"]
        );
    }
    let hook = project.join("scripts/hooks/pre-push");
    let mode = git.output(
        &project,
        &["ls-files", "--stage", "--", "scripts/hooks/pre-push"],
    );
    assert_eq!(mode.split_whitespace().next(), Some("100755"));
    fs::remove_file(&hook).unwrap();

    let out = init(&eidetic, &project);
    assert_eq!(out.status.code(), Some(0), "{}", outputs(&out));
    assert!(!hook.exists());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("git update-index"));
}

#[cfg(unix)]
#[test]
fn test_init_fails_when_state_cannot_be_saved() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let eidetic_dir = project.join(".eidetic");
    fs::create_dir_all(&eidetic_dir).unwrap();
    fs::set_permissions(&eidetic_dir, fs::Permissions::from_mode(0o500)).unwrap();
    // Negative control: the fixture really is unwritable (not the case as root).
    let writable = fs::write(eidetic_dir.join("probe"), "").is_ok();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    fs::set_permissions(&eidetic_dir, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!writable, "fixture .eidetic is writable; run as non-root");
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(
        text.contains("cannot persist .eidetic/state.json"),
        "{text}"
    );
}

#[cfg(unix)]
#[test]
fn test_init_exits_2_when_it_cannot_read_or_compare() {
    use std::os::unix::fs::PermissionsExt;

    let init = |eidetic: &dyn Fn(&Path, &[&str]) -> Output, project: &Path| {
        eidetic(
            project,
            &[
                "init",
                "--path",
                project.to_str().unwrap(),
                "--type",
                "rust",
            ],
        )
    };
    let (read_failed, recorded_state) = {
        let temp = tempdir().unwrap();
        let eidetic = sync_cli(temp.path());
        let project = project_with_local_templates(temp.path(), "project");
        let mise = project.join("mise.toml");
        let fixture = "# Initial write-only fixture\n";
        fs::write(&mise, fixture).unwrap();
        let tree = snapshot_tree(&project);
        let permissions = fs::metadata(&mise).unwrap().permissions();
        fs::set_permissions(&mise, fs::Permissions::from_mode(0o200)).unwrap();
        let probe = fs::read(&mise);
        let failed = init(&eidetic, &project);
        fs::set_permissions(&mise, permissions).unwrap();

        assert!(
            matches!(probe, Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied),
            "fixture mise.toml is readable; run as non-root"
        );
        // The read is part of the pre-flight, so nothing was written (D-10).
        assert_eq!(fs::read_to_string(&mise).unwrap(), fixture);
        assert_tree_unchanged(&project, &tree, &outputs(&failed));
        let recorded_state = project.join(".eidetic/state.json").exists();
        let restored = init(&eidetic, &project);
        assert_eq!(restored.status.code(), Some(0), "{}", outputs(&restored));
        assert!(state_json(&project)["files"]["mise.toml"]["ancestor_hash"].is_string());
        (failed, recorded_state)
    };
    let compare_failed = {
        let temp = tempdir().unwrap();
        let eidetic = sync_cli(temp.path());
        let project = project_with_local_templates(temp.path(), "project");
        reinit_rust(&eidetic, &project);
        let mise = project.join("mise.toml");
        fs::remove_file(&mise).unwrap();
        let template = project.join(MISE_TEMPLATE);
        let permissions = fs::metadata(&template).unwrap().permissions();
        fs::set_permissions(&template, fs::Permissions::from_mode(0o000)).unwrap();
        let probe = fs::read(&template);
        let failed = init(&eidetic, &project);
        fs::set_permissions(&template, permissions).unwrap();

        assert!(
            matches!(probe, Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied),
            "fixture template is readable; run as non-root"
        );
        let restored = init(&eidetic, &project);
        assert_eq!(restored.status.code(), Some(0), "{}", outputs(&restored));
        assert!(!mise.exists(), "init recreated a tracked deletion");
        failed
    };
    assert_eq!(
        [read_failed.status.code(), compare_failed.status.code()],
        [Some(2), Some(2)],
        "record read: {}\nmissing comparison: {}",
        outputs(&read_failed),
        outputs(&compare_failed)
    );
    let stderr = String::from_utf8_lossy(&read_failed.stderr);
    assert!(
        stderr.contains("Initialization failed: cannot read mise.toml"),
        "{stderr}"
    );
    assert!(!recorded_state);
    let stderr = String::from_utf8_lossy(&compare_failed.stderr);
    assert!(
        stderr.contains(
            "Initialization failed: could not compare missing files with their templates"
        ),
        "{stderr}"
    );
}

#[test]
fn test_init_records_the_detected_type_for_generic() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::write(project.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "generic"]);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(status.contains("mise.toml: In Sync"), "{status}");
    let state = fs::read_to_string(project.join(".eidetic/state.json")).unwrap();
    assert!(state.contains("\"project_type\": \"rust\""), "{state}");
}

#[test]
fn test_init_fails_when_parent_repo_index_is_unreadable() {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let mono_a = temp.path().join("mono_a");
    git.run(temp.path(), &["init", "-q", &mono_a.to_string_lossy()]);
    let svc_a = project_with_local_templates(&mono_a, "svc");
    reinit_rust(&eidetic, &svc_a);
    let gitconfig = append_to(&svc_a.join(".gitconfig"), "[alias]\n\tco = checkout\n");
    git.run(&mono_a, &["add", "-A"]);
    commit_without_project_hooks(&git, &mono_a, "chore: add svc");
    let mono_b = temp.path().join("mono_b");
    git.run(
        temp.path(),
        &[
            "clone",
            "-q",
            &mono_a.to_string_lossy(),
            &mono_b.to_string_lossy(),
        ],
    );
    // git still recognises the repository, but cannot read its index.
    fs::write(mono_b.join(".git/index"), "garbage").unwrap();
    let svc_b = mono_b.join("svc");

    let path = svc_b.to_string_lossy().to_string();
    let init = eidetic(&svc_b, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("git ls-files failed"), "{text}");
    assert_eq!(
        fs::read_to_string(svc_b.join(".gitconfig")).unwrap(),
        gitconfig,
        "init overwrote a committed edit: {text}"
    );
}

#[test]
fn test_sync_ignores_a_project_templates_dir_that_is_not_eidetic() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = temp.path().join("web");
    fs::create_dir_all(&project).unwrap();
    let path = project.to_string_lossy().to_string();
    let init = eidetic(temp.path(), &["init", "--path", &path, "--type", "rust"]);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    // A web project's own templates/ (Django, Flask, Helm) is not an eidetic template tree.
    fs::create_dir_all(project.join("templates")).unwrap();
    fs::write(project.join("templates/index.html"), "<html></html>\n").unwrap();

    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(!status.contains("Deleted upstream"), "{status}");
    assert!(status.contains(".gitconfig: In Sync"), "{status}");
    let pull = eidetic(&project, &["sync", "pull"]);
    assert_eq!(pull.status.code(), Some(0), "{}", outputs(&pull));
    assert!(
        project.join(".gitconfig").exists(),
        "pull deleted managed files"
    );
}

#[test]
fn test_init_rejects_an_unknown_type() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let path = project.to_string_lossy().to_string();

    let typo = eidetic(&project, &["init", "--path", &path, "--type", "rsut"]);
    let text = outputs(&typo);
    assert_eq!(typo.status.code(), Some(2), "{text}");
    assert!(text.contains("invalid value"), "{text}");
    assert!(!project.join(".eidetic/state.json").exists(), "{text}");
    // Negative control: a supported type is accepted.
    let node = eidetic(&project, &["init", "--path", &path, "--type", "node"]);
    assert_eq!(node.status.code(), Some(0), "{}", outputs(&node));
}

#[test]
fn test_init_can_skip_mempalace_and_graphify() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    for (flags, created) in [
        (vec!["--mempalace=false", "--graphify=false"], false),
        (vec![], true),
    ] {
        let project = project_with_local_templates(temp.path(), &format!("p{created}"));
        let path = project.to_string_lossy().to_string();
        let mut args = vec!["init", "--path", &path, "--type", "rust"];
        args.extend(flags.iter().copied());
        let init = eidetic(&project, &args);
        assert_eq!(init.status.code(), Some(0), "{args:?}: {}", outputs(&init));
        assert_eq!(
            project.join(".planning/.mempalace-stage").exists(),
            created,
            "{args:?}"
        );
        assert_eq!(project.join("graphify-out").exists(), created, "{args:?}");
    }
    // A bare flag still means true.
    let project = project_with_local_templates(temp.path(), "bare");
    let path = project.to_string_lossy().to_string();
    let init = eidetic(
        &project,
        &[
            "init",
            "--path",
            &path,
            "--type",
            "rust",
            "--mempalace",
            "--graphify",
        ],
    );
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    assert!(project.join(".planning/.mempalace-stage").exists());
}

#[test]
fn test_init_fails_on_unusable_git_dir_in_project() {
    // Negative control for the case above: the project's own .git must work.
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "svc");
    fs::create_dir_all(project.join(".git")).unwrap();

    let path = project.to_string_lossy().to_string();
    let init = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    let text = outputs(&init);
    assert_eq!(init.status.code(), Some(2), "{text}");
    assert!(text.contains("git ls-files failed"), "{text}");
}

#[test]
fn test_reinit_missing_file_warning_follows_upstream() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);

    // pre-push: deleted locally, changed upstream. commit-msg: deleted on both sides.
    // pre-commit: deleted locally only.
    for hook in ["pre-push", "commit-msg", "pre-commit"] {
        fs::remove_file(project.join("scripts/hooks").join(hook)).unwrap();
    }
    let upstream = append_to(&project.join(PRE_PUSH_TEMPLATE), "# upstream change\n");
    fs::remove_file(project.join(COMMIT_MSG_TEMPLATE)).unwrap();

    let init = init_output(&eidetic, &project);
    let conflicted = line_with(&init, "scripts/hooks/pre-push is tracked but missing");
    assert!(
        conflicted.contains("skips it as a conflict") && !conflicted.contains("will delete"),
        "{init}"
    );
    let both = line_with(&init, "scripts/hooks/commit-msg is tracked but missing");
    assert!(
        both.contains("deletes nothing") && !both.contains("will delete"),
        "{init}"
    );
    assert!(
        !init.contains("projects/generic/hooks/commit-msg"),
        "the remedy names a template that no longer exists: {init}"
    );
    // Negative control: a plain local deletion still warns that push deletes.
    assert!(
        line_with(&init, "scripts/hooks/pre-commit is tracked but missing")
            .contains("a plain eidetic sync push will delete its shared template"),
        "{init}"
    );

    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(
        fs::read_to_string(project.join(PRE_PUSH_TEMPLATE)).unwrap(),
        upstream,
        "{}",
        outputs(&push)
    );
    assert!(
        !project.join(PRE_COMMIT_TEMPLATE).exists(),
        "{}",
        outputs(&push)
    );

    // The both-deleted remedy: pull first, then restore; the next pull keeps the copy
    // and push never republishes it.
    let both = line_with(&init, "To keep it in this project only");
    assert!(
        both.contains("git restore scripts/hooks/commit-msg"),
        "{init}"
    );
    eidetic(&project, &["sync", "pull"]);
    let commit_msg = project.join("scripts/hooks/commit-msg");
    fs::write(&commit_msg, "#!/bin/sh\n").unwrap();
    let pull = eidetic(&project, &["sync", "pull"]);
    assert!(
        commit_msg.exists(),
        "pull deleted the restored copy: {}",
        outputs(&pull)
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert!(
        !project.join(COMMIT_MSG_TEMPLATE).exists(),
        "{}",
        outputs(&push)
    );
}

/// `eidetic init --path <project> --type rust` run from `cwd` (whose `templates/` it uses).
fn init_from(eidetic: &impl Fn(&Path, &[&str]) -> Output, cwd: &Path, project: &Path) -> Output {
    let path = project.to_string_lossy().to_string();
    eidetic(cwd, &["init", "--path", &path, "--type", "rust"])
}

/// The `fake_home` that [`sync_cli`] on `root` exports as HOME.
fn fake_home(root: &Path) -> String {
    root.join("fake_home").to_string_lossy().to_string()
}

const HOME_INCLUDE_PLACEHOLDER: &str = "[include]\n\tpath = {{ user.home }}/.gitconfig.local\n";

#[test]
fn test_push_then_init_substitutes_home_on_new_project() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let fake = fake_home(temp.path());
    let project_a = project_with_local_templates(temp.path(), "project_a");
    reinit_rust(&eidetic, &project_a);
    append_to(
        &project_a.join(".gitconfig"),
        &format!("[include]\n\tpath = {fake}/.gitconfig.local\n"),
    );
    let push = eidetic(&project_a, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    let template = fs::read_to_string(project_a.join(GITCONFIG_TEMPLATE)).unwrap();
    assert!(
        template.contains("{{ user.home }}/.gitconfig.local"),
        "{template}"
    );
    assert!(!template.contains(&fake), "{template}");

    // Init on another project materializes the parameterized template with this
    // machine's home.
    let project_b = temp.path().join("project_b");
    let init = init_from(&eidetic, &project_a, &project_b);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    let gitconfig_b = fs::read_to_string(project_b.join(".gitconfig")).unwrap();
    assert!(
        gitconfig_b.contains(&format!("{fake}/.gitconfig.local")),
        "{gitconfig_b}"
    );
    assert!(!gitconfig_b.contains("{{"), "{gitconfig_b}");

    // Negative control: a machine with another home gets its own home, not the pusher's.
    let temp2 = tempdir().unwrap();
    let eidetic2 = sync_cli(temp2.path());
    let fake2 = fake_home(temp2.path());
    let project_c = temp2.path().join("project_c");
    let init = init_from(&eidetic2, &project_a, &project_c);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    let gitconfig_c = fs::read_to_string(project_c.join(".gitconfig")).unwrap();
    assert!(
        gitconfig_c.contains(&format!("{fake2}/.gitconfig.local")),
        "{gitconfig_c}"
    );
    assert!(!gitconfig_c.contains(&fake), "{gitconfig_c}");
}

const EMAIL_PLACEHOLDER: &str = "[user]\n\temail = {{ git_email }}\n";

#[test]
fn test_push_skips_edit_over_static_template_with_logic() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project_a = project_with_local_templates(temp.path(), "project_a");
    let template = project_a.join(GITCONFIG_TEMPLATE);
    append_to(&template, EMAIL_PLACEHOLDER);
    let template_before = fs::read(&template).unwrap();
    reinit_rust(&eidetic, &project_a);
    let gitconfig = project_a.join(".gitconfig");
    let rendered = fs::read_to_string(&gitconfig).unwrap();
    assert!(
        rendered.contains("email = tester@example.com"),
        "precondition: init renders the fixture email: {rendered}"
    );
    append_to(&gitconfig, "[eidetic]\n\tx = 1\n");

    // Status reports the skip before push makes it.
    let status = outputs(&eidetic(&project_a, &["sync", "status"]));
    let status_line = line_with(&status, ".gitconfig:");
    assert!(status_line.contains("Locally Modified"), "{status}");
    assert!(status_line.contains("its template has logic"), "{status}");

    // Push skips the edit, exits 1 and leaves the placeholder in the shared template.
    let push = eidetic(&project_a, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(1), "{}", outputs(&push));
    let stderr = String::from_utf8_lossy(&push.stderr);
    assert!(
        line_with(&stderr, "contains template logic").contains(".gitconfig"),
        "{}",
        outputs(&push)
    );
    assert_eq!(
        fs::read(&template).unwrap(),
        template_before,
        "{}",
        outputs(&push)
    );

    // A consumer machine's init substitutes its own email, not the pusher's.
    let temp2 = tempdir().unwrap();
    let consumer_config = temp2.path().join("consumer-gitconfig");
    let consumer_text = FIXTURE_GITCONFIG.replace("tester@example.com", "consumer@example.com");
    fs::write(&consumer_config, &consumer_text).unwrap();
    let eidetic2 = sync_cli_with_env(
        temp2.path(),
        vec![(
            "GIT_CONFIG_GLOBAL".to_string(),
            consumer_config.to_string_lossy().to_string(),
        )],
    );
    let project_c = temp2.path().join("project_c");
    let init = init_from(&eidetic2, &project_a, &project_c);
    assert_eq!(init.status.code(), Some(0), "{}", outputs(&init));
    let gitconfig_c = fs::read_to_string(project_c.join(".gitconfig")).unwrap();
    assert!(
        gitconfig_c.contains("email = consumer@example.com"),
        "{gitconfig_c}"
    );
    assert!(!gitconfig_c.contains("tester@example.com"), "{gitconfig_c}");
}

#[test]
fn test_push_publishes_edit_over_placeholder_only_static_template() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    let template = project.join(GITCONFIG_TEMPLATE);
    append_to(&template, HOME_INCLUDE_PLACEHOLDER);
    reinit_rust(&eidetic, &project);
    append_to(&project.join(".gitconfig"), "[eidetic]\n\tx = 1\n");

    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        line_with(&status, ".gitconfig:").contains("ready to push"),
        "{status}"
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    let published = fs::read_to_string(&template).unwrap();
    assert!(
        published.contains("path = {{ user.home }}/.gitconfig.local"),
        "{published}"
    );
    assert!(published.ends_with("[eidetic]\n\tx = 1\n"), "{published}");
    assert!(!published.contains(&fake_home(temp.path())), "{published}");
}

/// A [`sync_cli`] runner on `root` whose HOME and XDG_CONFIG_HOME end in `/`.
fn trailing_separator_cli(root: &Path) -> impl Fn(&Path, &[&str]) -> Output {
    let fake = fake_home(root);
    sync_cli_with_env(
        root,
        vec![
            ("HOME".to_string(), format!("{fake}/")),
            ("XDG_CONFIG_HOME".to_string(), format!("{fake}/.config/")),
        ],
    )
}

/// Initializes a `name` project with `eidetic`, appends `lines` to its `.gitconfig`,
/// pushes, and returns the published GITCONFIG_TEMPLATE.
fn push_gitconfig_lines(
    eidetic: &impl Fn(&Path, &[&str]) -> Output,
    root: &Path,
    name: &str,
    lines: &str,
) -> String {
    let project = project_with_local_templates(root, name);
    reinit_rust(eidetic, &project);
    append_to(&project.join(".gitconfig"), lines);
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{name}: {}", outputs(&push));
    fs::read_to_string(project.join(GITCONFIG_TEMPLATE)).unwrap()
}

#[test]
fn test_cli_push_parameterizes_trailing_separator_home() {
    let temp = tempdir().unwrap();
    let fake = fake_home(temp.path());
    let lines = format!("[eidetic]\n\ta = ({fake})\n\tb = {fake}/x\n\tc = {fake}/.config/app\n");

    let slash = push_gitconfig_lines(
        &trailing_separator_cli(temp.path()),
        temp.path(),
        "slash",
        &lines,
    );
    assert!(
        slash.ends_with(
            "[eidetic]\n\ta = ({{ user.home }})\n\tb = {{ user.home }}/x\n\tc = {{ user.xdg_config }}/app\n"
        ),
        "{slash}"
    );
    assert!(!slash.contains(&format!("({fake})")), "{slash}");
    assert!(!slash.contains(&format!("{fake}/")), "{slash}");

    // Control: the same edit pushed with the plain HOME publishes the same bytes.
    let plain = push_gitconfig_lines(&sync_cli(temp.path()), temp.path(), "plain", &lines);
    assert_eq!(slash, plain);
}

#[test]
fn test_trailing_separator_home_renders_and_reads_in_sync() {
    let temp = tempdir().unwrap();
    let fake = fake_home(temp.path());
    let slash_eidetic = trailing_separator_cli(temp.path());
    let plain_eidetic = sync_cli(temp.path());
    let placeholders =
        format!("{HOME_INCLUDE_PLACEHOLDER}[eidetic]\n\tcfg = {{{{ user.xdg_config }}}}/app\n");
    let slash = project_with_local_templates(temp.path(), "slash");
    let plain = project_with_local_templates(temp.path(), "plain");
    append_to(&slash.join(GITCONFIG_TEMPLATE), &placeholders);
    append_to(&plain.join(GITCONFIG_TEMPLATE), &placeholders);
    reinit_rust(&slash_eidetic, &slash);
    reinit_rust(&plain_eidetic, &plain);

    let slash_gitconfig = fs::read_to_string(slash.join(".gitconfig")).unwrap();
    assert!(
        slash_gitconfig.contains(&format!("{fake}/.gitconfig.local")),
        "{slash_gitconfig}"
    );
    assert!(
        slash_gitconfig.contains(&format!("{fake}/.config/app")),
        "{slash_gitconfig}"
    );
    assert!(
        !slash_gitconfig.contains(&format!("{fake}//")),
        "{slash_gitconfig}"
    );
    assert!(
        !slash_gitconfig.contains(&format!("{fake}/.config//")),
        "{slash_gitconfig}"
    );
    // Control: the plain HOME renders the same bytes.
    assert_eq!(
        slash_gitconfig,
        fs::read_to_string(plain.join(".gitconfig")).unwrap()
    );

    // A pushed edit publishes placeholders with single separators and reads In Sync.
    append_to(
        &slash.join(".gitconfig"),
        &format!("\tnote = {fake}/notes\n"),
    );
    let push = slash_eidetic(&slash, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    let template = fs::read_to_string(slash.join(GITCONFIG_TEMPLATE)).unwrap();
    assert!(
        template.contains("path = {{ user.home }}/.gitconfig.local"),
        "{template}"
    );
    assert!(
        template.contains("cfg = {{ user.xdg_config }}/app"),
        "{template}"
    );
    assert!(
        template.contains("note = {{ user.home }}/notes"),
        "{template}"
    );
    assert!(!template.contains("}}//"), "{template}");
    let status = outputs(&slash_eidetic(&slash, &["sync", "status"]));
    assert!(
        line_with(&status, ".gitconfig:").contains("In Sync"),
        "{status}"
    );
}

#[test]
fn test_push_refuses_unrenderable_parameterized_hook() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let fake = fake_home(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let template_before = fs::read(project.join(COMMIT_MSG_TEMPLATE)).unwrap();

    // `${#FIRST_LINE}` opens a Jinja comment once push inserts `{{ user.home }}`.
    append_to(
        &project.join("scripts/hooks/commit-msg"),
        &format!("# notes: {fake}/notes\n"),
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(1), "{}", outputs(&push));
    let stderr = String::from_utf8_lossy(&push.stderr);
    assert!(
        stderr.contains("scripts/hooks/commit-msg"),
        "{}",
        outputs(&push)
    );
    assert!(stderr.contains("Push rejected"), "{}", outputs(&push));
    assert!(stderr.contains("syntax error"), "{}", outputs(&push));
    assert_eq!(
        fs::read(project.join(COMMIT_MSG_TEMPLATE)).unwrap(),
        template_before,
        "{}",
        outputs(&push)
    );

    // Control: a line without a home path is not rendered and is published.
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    append_to(
        &project.join("scripts/hooks/commit-msg"),
        "# notes: shared\n",
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    let template = fs::read_to_string(project.join(COMMIT_MSG_TEMPLATE)).unwrap();
    assert!(template.ends_with("# notes: shared\n"), "{template}");
}

#[test]
fn test_push_refusal_never_echoes_template_text() {
    let sentinel = "eidetic_sentinel_label";
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let template_before = fs::read(project.join(GITCONFIG_TEMPLATE)).unwrap();

    append_to(
        &project.join(".gitconfig"),
        &format!("[eidetic]\n\tx = {{{{ 1 | {sentinel} }}}}\n"),
    );
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(1), "{}", outputs(&push));
    let stdout = String::from_utf8_lossy(&push.stdout);
    let stderr = String::from_utf8_lossy(&push.stderr);
    assert!(stderr.contains(".gitconfig"), "{}", outputs(&push));
    assert!(stderr.contains("Push rejected"), "{}", outputs(&push));
    assert!(stderr.contains("unknown filter"), "{}", outputs(&push));
    assert!(!stdout.contains(sentinel), "{}", outputs(&push));
    assert!(!stderr.contains(sentinel), "{}", outputs(&push));
    assert_eq!(
        fs::read(project.join(GITCONFIG_TEMPLATE)).unwrap(),
        template_before,
        "{}",
        outputs(&push)
    );

    // Control: a plain line is published.
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    append_to(&project.join(".gitconfig"), "[eidetic]\n\tx = plain\n");
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
}

#[test]
fn test_init_renders_placeholders_in_static_templates_in_sync() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let fake = fake_home(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    append_to(&project.join(GITCONFIG_TEMPLATE), HOME_INCLUDE_PLACEHOLDER);

    reinit_rust(&eidetic, &project);
    let gitconfig = fs::read_to_string(project.join(".gitconfig")).unwrap();
    assert!(
        gitconfig.contains(&format!("{fake}/.gitconfig.local")),
        "{gitconfig}"
    );
    assert!(!gitconfig.contains("{{"), "{gitconfig}");
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    assert!(
        line_with(&status, ".gitconfig:").contains("In Sync"),
        "{status}"
    );
}

#[test]
fn test_init_copies_templates_without_placeholders_byte_identical() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    // Not UTF-8, yet holding `{{` bytes: never rendered, as scan and pull never do.
    let mut container = vec![0xFF, 0xFE];
    container.extend_from_slice(b"{{ user.home }}\n");
    fs::write(project.join(CONTAINER_TEMPLATE), &container).unwrap();
    let hook_template = fs::read(project.join(COMMIT_MSG_TEMPLATE)).unwrap();
    let hook_text = String::from_utf8(hook_template.clone()).unwrap();
    assert!(
        hook_text.contains("${#FIRST_LINE}") && !hook_text.contains("{{"),
        "fixture precondition: the hook has shell syntax and no placeholder"
    );

    reinit_rust(&eidetic, &project);
    assert_eq!(
        fs::read(project.join("scripts/hooks/commit-msg")).unwrap(),
        hook_template
    );
    assert_eq!(
        fs::read(project.join("scripts/check-in-container.sh")).unwrap(),
        container
    );
}

#[test]
fn test_init_refuses_unrenderable_template() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    append_to(
        &project.join(GITCONFIG_TEMPLATE),
        "[ci]\n\ttoken = ${{ secrets.TOKEN }}\n",
    );

    let init = init_from(&eidetic, &project, &project);
    assert_eq!(init.status.code(), Some(2), "{}", outputs(&init));
    let stderr = String::from_utf8_lossy(&init.stderr);
    assert!(
        stderr.contains("cannot render shared template projects/generic/gitconfig.repo"),
        "{stderr}"
    );
    assert!(
        !stderr.contains(&project.join("templates").display().to_string()),
        "the local template root must not appear: {stderr}"
    );
    assert!(!project.join(".gitconfig").exists(), "{}", outputs(&init));
}

/// A git project whose GITCONFIG_TEMPLATE carries the home placeholder and whose
/// committed `.gitconfig` is that template rendered for this machine plus `extra`;
/// returns the `.gitconfig:` status line after the first init.
fn kept_gitconfig_status_after_init(extra: &str) -> String {
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let fake = fake_home(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    git.run(temp.path(), &["init", "-q", &project.to_string_lossy()]);
    let template = append_to(&project.join(GITCONFIG_TEMPLATE), HOME_INCLUDE_PLACEHOLDER);
    let rendered = template.replace("{{ user.home }}", &fake);
    assert_ne!(
        rendered, template,
        "fixture precondition: placeholder present"
    );
    fs::write(project.join(".gitconfig"), format!("{rendered}{extra}")).unwrap();
    git.run(&project, &["add", ".gitconfig"]);
    commit_without_project_hooks(&git, &project, "chore: committed gitconfig");

    let init = init_output(&eidetic, &project);
    assert!(init.contains("Kept committed .gitconfig"), "{init}");
    let status = outputs(&eidetic(&project, &["sync", "status"]));
    line_with(&status, ".gitconfig:").to_string()
}

#[test]
fn test_init_kept_committed_file_records_rendered_ancestor() {
    let line = kept_gitconfig_status_after_init("[alias]\n\tco = checkout\n");
    assert!(line.contains("Locally Modified"), "{line}");
}

#[test]
fn test_init_kept_committed_file_equal_to_rendered_template_is_in_sync() {
    let line = kept_gitconfig_status_after_init("");
    assert!(line.contains("In Sync"), "{line}");
}

/// The recovery line init prints after `.gitconfig`, tracked by a first init, is
/// deleted; `template_suffix` is appended to GITCONFIG_TEMPLATE before that init.
fn missing_gitconfig_recovery_hint(template_suffix: &str) -> String {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    append_to(&project.join(GITCONFIG_TEMPLATE), template_suffix);
    reinit_rust(&eidetic, &project);
    fs::remove_file(project.join(".gitconfig")).unwrap();

    let init = init_output(&eidetic, &project);
    let hint = line_with(&init, "To keep it, restore it");
    assert!(hint.contains("git restore .gitconfig"), "{init}");
    hint.to_string()
}

#[test]
fn test_missing_tracked_file_hint_for_rendered_static_template() {
    let hint = missing_gitconfig_recovery_hint(HOME_INCLUDE_PLACEHOLDER);
    assert!(
        hint.contains("init does not re-render its template"),
        "{hint}"
    );
    assert!(!hint.contains("or copy"), "{hint}");
}

#[test]
fn test_missing_tracked_file_hint_offers_copy_for_plain_template() {
    let hint = missing_gitconfig_recovery_hint("");
    assert!(hint.contains("or copy"), "{hint}");
    assert!(!hint.contains("re-render"), "{hint}");
}

const FIXTURE_LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const FIXTURE_UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const FIXTURE_DIGITS: &str = "0123456789";

/// Seeded fixture characters for secret-shaped values: each character is one
/// uniform `proptest::sample::select` draw over an explicit alphabet, on proptest's
/// fixed deterministic seed. The binary's `SeededChars` is `#[cfg(test)]` inside a
/// binary-only crate, so this crate keeps its own copy of the same draw.
struct FixtureChars {
    runner: proptest::test_runner::TestRunner,
}

impl FixtureChars {
    fn new() -> Self {
        Self {
            runner: proptest::test_runner::TestRunner::deterministic(),
        }
    }

    /// `len` characters, each drawn uniformly from the characters of `alphabet`.
    fn draw(&mut self, alphabet: &str, len: usize) -> String {
        use proptest::strategy::{Strategy, ValueTree};
        let strategy = proptest::sample::select(alphabet.chars().collect::<Vec<char>>());
        (0..len)
            .map(|_| {
                strategy
                    .new_tree(&mut self.runner)
                    .expect("select over a non-empty alphabet never rejects")
                    .current()
            })
            .collect()
    }
}

/// One gitleaks-only fixture: the expected rule id, the line appended to
/// `.gitconfig`, and the secret text that must never be printed.
struct GitleaksFixture {
    rule: &'static str,
    line: String,
    secret: String,
}

/// One runtime-built positive for each gitleaks category that none of the Eidetic named
/// rules covers, so a refusal naming the rule id can only come from the gitleaks
/// rules. Every value is assembled from separate parts plus seeded characters.
fn gitleaks_only_fixtures(chars: &mut FixtureChars) -> Vec<GitleaksFixture> {
    let alnum = format!("{FIXTURE_LOWER}{FIXTURE_UPPER}{FIXTURE_DIGITS}");
    let word = format!("{alnum}_-");
    let lower_digits = format!("{FIXTURE_LOWER}{FIXTURE_DIGITS}");
    let bare = |rule, secret: String| GitleaksFixture {
        rule,
        line: format!("# ref {secret}\n"),
        secret,
    };
    let slack = format!(
        "{}-{}-{}-{}",
        "xoxb",
        chars.draw(FIXTURE_DIGITS, 12),
        chars.draw(FIXTURE_DIGITS, 13),
        chars.draw(&alnum, 24)
    );
    let stripe = format!("{}{}{}", "sk", "_live_", chars.draw(&alnum, 24));
    let gcp = format!("{}{}{}", "AI", "za", chars.draw(&word, 35));
    let npm = format!("{}{}{}", "npm", "_", chars.draw(&lower_digits, 36));
    let pypi = format!("{}{}{}", "pypi-", "AgEIcHlwaS5vcmc", chars.draw(&word, 60));
    let anthropic = format!("{}{}{}{}", "sk-ant-", "api03-", chars.draw(&word, 93), "AA");
    let vault = format!("{}{}{}", "hvb", ".", chars.draw(&word, 140));
    let jwt_header = chars.draw(&alnum, 20);
    let jwt_payload = chars.draw(&alnum, 30);
    let jwt = format!("ey{jwt_header}.ey{jwt_payload}.{}", chars.draw(&word, 32));
    let datadog = chars.draw(&lower_digits, 40);
    let curl_password = format!("Q{}", chars.draw(&alnum, 16));
    let curl_credential = format!("{}:{curl_password}", "deploy");
    vec![
        bare("slack-bot-token", slack),
        bare("stripe-access-token", stripe),
        bare("gcp-api-key", gcp),
        bare("npm-access-token", npm),
        bare("pypi-upload-token", pypi),
        bare("anthropic-api-key", anthropic),
        bare("vault-batch-token", vault),
        GitleaksFixture {
            rule: "datadog-access-token",
            line: format!("{} = {datadog}\n", "datadog"),
            secret: datadog,
        },
        GitleaksFixture {
            rule: "curl-auth-user",
            line: format!("# {} -u {curl_credential} example.invalid\n", "curl"),
            secret: curl_password,
        },
        bare("jwt", jwt),
    ]
}

#[test]
fn test_push_refuses_gitleaks_categories_without_printing_value() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let template = project.join(GITCONFIG_TEMPLATE);
    let local = project.join(".gitconfig");
    let template_before = fs::read(&template).unwrap();
    let local_before = fs::read(&local).unwrap();
    assert_eq!(
        local_before.last(),
        Some(&b'\n'),
        "the fixture appends a line"
    );
    let appended_line = 1 + local_before.iter().filter(|&&b| b == b'\n').count();

    let mut chars = FixtureChars::new();
    let fixtures = gitleaks_only_fixtures(&mut chars);
    assert_eq!(fixtures.len(), 10);
    let with_line = |line: &str| [local_before.as_slice(), line.as_bytes()].concat();

    for fixture in &fixtures {
        fs::write(&local, with_line(&fixture.line)).unwrap();
        let push = eidetic(&project, &["sync", "push"]);
        let stdout = String::from_utf8_lossy(&push.stdout);
        let stderr = String::from_utf8_lossy(&push.stderr);
        let rule = fixture.rule;
        // Failure messages carry the rule id and the streams with the value redacted.
        let redacted = || {
            format!(
                "exit {:?}\nOut: {}\nErr: {}",
                push.status.code(),
                stdout.replace(&fixture.secret, "<redacted>"),
                stderr.replace(&fixture.secret, "<redacted>")
            )
        };
        assert_eq!(push.status.code(), Some(1), "{rule}: {}", redacted());
        assert!(stderr.contains(".gitconfig"), "{rule}: {}", redacted());
        assert!(
            stderr.contains(&format!("{rule} at line {appended_line}")),
            "{rule}: {}",
            redacted()
        );
        assert!(
            !stdout.contains(&fixture.secret) && !stderr.contains(&fixture.secret),
            "{rule}: the refusal printed the value"
        );
        assert_eq!(
            fs::read(&template).unwrap(),
            template_before,
            "{rule}: push changed the shared template"
        );
        fs::write(&local, &local_before).unwrap();
    }

    // No flag bypasses the scan.
    let slack = &fixtures[0];
    assert_eq!(slack.rule, "slack-bot-token");
    fs::write(&local, with_line(&slack.line)).unwrap();
    let forced = eidetic(&project, &["sync", "push", "--force"]);
    let forced_streams = [&forced.stdout, &forced.stderr]
        .map(|stream| String::from_utf8_lossy(stream).replace(&slack.secret, "<redacted>"));
    assert_eq!(forced.status.code(), Some(1), "{forced_streams:?}");
    assert!(
        forced_streams[1].contains("slack-bot-token"),
        "{forced_streams:?}"
    );
    assert_eq!(
        fs::read(&template).unwrap(),
        template_before,
        "push --force published a gitleaks-only token"
    );

    // Negative control: the same prefix with too few digits fails the rule and pushes.
    let benign = format!("# ref {}-{}\n", "xoxb", chars.draw(FIXTURE_DIGITS, 3));
    fs::write(&local, with_line(&benign)).unwrap();
    let push = eidetic(&project, &["sync", "push"]);
    assert_eq!(push.status.code(), Some(0), "{}", outputs(&push));
    assert!(
        String::from_utf8_lossy(&fs::read(&template).unwrap()).contains(benign.trim_end()),
        "the benign twin was not published. {}",
        outputs(&push)
    );
}

#[test]
fn test_manifest_unknown_key_exits_2() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);

    fs::write(project.join(".eidetic.toml"), "[sync]\nautopr = true\n").unwrap();
    let invalid = eidetic(&project, &["sync", "status"]);
    let text = outputs(&invalid);
    assert_eq!(invalid.status.code(), Some(2), "{text}");
    assert!(text.contains(".eidetic.toml:2:"), "{text}");
    assert!(text.contains("unknown field `autopr`"), "{text}");

    // Negative control: the correctly spelled key is accepted.
    fs::write(project.join(".eidetic.toml"), "[sync]\nauto_pr = false\n").unwrap();
    let valid = eidetic(&project, &["sync", "status"]);
    assert_eq!(valid.status.code(), Some(0), "{}", outputs(&valid));
}

/// `[sync] central_repo = <url>` as TOML text.
fn sync_remote_toml(url: &str) -> String {
    format!(
        "[sync]\ncentral_repo = {}\n",
        toml::Value::String(url.into())
    )
}

#[test]
fn test_manifest_precedence_cli_project_global() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let missing = |name: &str| format!("file://{}", temp.path().join(name).display());

    // Global layer only: its remote is the one status contacts.
    let global = temp.path().join("fake_home/.config/eidetic/config.toml");
    fs::create_dir_all(global.parent().unwrap()).unwrap();
    fs::write(&global, sync_remote_toml(&missing("global-remote.git"))).unwrap();
    let from_global = eidetic(&project, &["sync", "status"]);
    let text = outputs(&from_global);
    assert_eq!(from_global.status.code(), Some(2), "{text}");
    assert!(text.contains("global-remote.git"), "{text}");

    // The project layer overrides the global one.
    fs::write(
        project.join(".eidetic.toml"),
        sync_remote_toml(&missing("project-remote.git")),
    )
    .unwrap();
    let from_project = eidetic(&project, &["sync", "status"]);
    let text = outputs(&from_project);
    assert_eq!(from_project.status.code(), Some(2), "{text}");
    assert!(text.contains("project-remote.git"), "{text}");
    assert!(!text.contains("global-remote.git"), "{text}");

    // CLI flags override both.
    let cli_remote = missing("cli-remote.git");
    let from_cli = eidetic(&project, &["sync", "status", "--remote", &cli_remote]);
    let text = outputs(&from_cli);
    assert_eq!(from_cli.status.code(), Some(2), "{text}");
    assert!(text.contains("cli-remote.git"), "{text}");
    assert!(!text.contains("project-remote.git"), "{text}");
    assert!(!text.contains("global-remote.git"), "{text}");
}

#[test]
fn test_manifest_sync_only_section_takes_effect() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let url = format!("file://{}", temp.path().join("only-sync.git").display());
    fs::write(project.join(".eidetic.toml"), sync_remote_toml(&url)).unwrap();

    let status = eidetic(&project, &["sync", "status"]);
    let text = outputs(&status);
    assert_eq!(status.status.code(), Some(2), "{text}");
    assert!(text.contains("only-sync.git"), "{text}");
}

#[test]
fn test_manifest_invalid_fails_every_sync_action() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    reinit_rust(&eidetic, &project);
    let state = project.join(".eidetic/state.json");
    let before = fs::read(&state).unwrap();

    fs::write(project.join(".eidetic.toml"), "[sync\n").unwrap();
    for args in [
        &["sync", "status"][..],
        &["sync", "pull"][..],
        &["sync", "push"][..],
        &["sync", "resolve", ".gitignore"][..],
    ] {
        let out = eidetic(&project, args);
        let text = outputs(&out);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {text}");
        assert!(text.contains(".eidetic.toml:1:"), "{args:?}: {text}");
    }
    assert_eq!(
        fs::read(&state).unwrap(),
        before,
        "an invalid config changed state"
    );
}

#[test]
fn test_manifest_invalid_init_writes_nothing() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let init = |project: &Path| {
        let path = project.to_string_lossy().to_string();
        eidetic(project, &["init", "--path", &path, "--type", "rust"])
    };

    // An invalid project layer: exit 2 before any write.
    let project = temp.path().join("bad-project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".eidetic.toml"), "[sync\n").unwrap();
    let before = snapshot_tree(&project);
    let out = init(&project);
    let text = outputs(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains("Initialization failed"), "{text}");
    assert!(text.contains(".eidetic.toml:1:"), "{text}");
    assert_eq!(
        snapshot_tree(&project),
        before,
        "init wrote into the project"
    );

    // An invalid global layer: the same, naming the global file.
    let global = temp.path().join("fake_home/.config/eidetic/config.toml");
    fs::create_dir_all(global.parent().unwrap()).unwrap();
    fs::write(&global, "[sync\n").unwrap();
    let project = temp.path().join("bad-global");
    fs::create_dir_all(&project).unwrap();
    let before = snapshot_tree(&project);
    let out = init(&project);
    let text = outputs(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains("eidetic/config.toml"), "{text}");
    assert_eq!(
        snapshot_tree(&project),
        before,
        "init wrote into the project"
    );
    fs::remove_file(&global).unwrap();

    // Negative control: a valid project layer initializes.
    let project = temp.path().join("good-project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".eidetic.toml"), "[sync]\nauto_pr = false\n").unwrap();
    let out = init(&project);
    assert_eq!(out.status.code(), Some(0), "{}", outputs(&out));
}

/// IN-04 (D-24): with `sync.central_repo` set, init reads its templates from the same
/// remote cache sync uses, so a managed file the local template root lacks but the
/// remote has is not kept unmanaged, and the first status reads In Sync. Row B is the
/// control: without `central_repo`, init uses the incomplete local root.
#[test]
fn test_init_uses_central_repo_template_root() {
    const BOUNDARY: &str = "scratch/check-publish-boundary.sh";
    let temp = tempdir().unwrap();
    let git = GitFixture::new();
    let eidetic = sync_cli(temp.path());
    let bare = seed_full_template_remote(&git, temp.path(), "remote");
    let agents_templates = Path::new("templates/projects/agents");
    let template = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(agents_templates)
            .join(BOUNDARY),
    )
    .unwrap();
    // Local templates without the boundary script, and a pre-existing, edited copy of it.
    let incomplete_project = |name: &str| {
        let project = project_with_local_templates(temp.path(), name);
        fs::remove_file(project.join(agents_templates).join(BOUNDARY)).unwrap();
        fs::create_dir_all(project.join("scratch")).unwrap();
        let mut local = template.clone();
        local.extend_from_slice(b"# local edit\n");
        fs::write(project.join(BOUNDARY), local).unwrap();
        project
    };

    // Row A: central_repo set, so init and sync read the remote's templates.
    let project = incomplete_project("with-remote");
    let url = format!("file://{}", bare.display());
    fs::write(project.join(".eidetic.toml"), sync_remote_toml(&url)).unwrap();
    let init = init_output(&eidetic, &project);
    let status = eidetic(&project, &["sync", "status"]);
    let text = outputs(&status);
    assert_eq!(
        status.status.code(),
        Some(0),
        "init: {init}\nstatus: {text}"
    );
    assert!(
        line_with(&text, "scratch/check-publish-boundary.sh:").contains("In Sync"),
        "{text}"
    );
    assert!(!init.contains("no shared template"), "{init}");

    // Row B (control): no central_repo, so init uses the incomplete local root.
    let project = incomplete_project("local-only");
    let init = init_output(&eidetic, &project);
    assert!(
        init.contains("no shared template, so sync leaves it unmanaged"),
        "{init}"
    );
}

/// D-24, D-10: a `central_repo` that cannot be fetched stops init in the pre-flight
/// with exit 2, naming the remote with its userinfo redacted, and leaves the project
/// byte-identical. Negative control: without the `.eidetic.toml`, the same project inits.
#[test]
fn test_init_central_repo_fetch_failure_writes_nothing() {
    let temp = tempdir().unwrap();
    let eidetic = sync_cli(temp.path());
    let project = project_with_local_templates(temp.path(), "project");
    fs::write(project.join("sentinel.txt"), "keep me\n").unwrap();
    let path = project.to_string_lossy().to_string();
    let missing = temp.path().join("missing.git");
    for url in [
        format!("file://{}", missing.display()),
        format!(
            "file://eidetic-user:redact-me@localhost{}",
            missing.display()
        ),
    ] {
        fs::write(project.join(".eidetic.toml"), sync_remote_toml(&url)).unwrap();
        let before = snapshot_tree(&project);
        let out = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
        let text = outputs(&out);
        assert_eq!(out.status.code(), Some(2), "{url}: {text}");
        assert!(text.contains("Initialization failed"), "{url}: {text}");
        assert!(text.contains("missing.git"), "{url}: {text}");
        assert!(!text.contains("redact-me"), "{url}: {text}");
        assert_eq!(
            snapshot_tree(&project),
            before,
            "{url}: init wrote into the project"
        );
    }

    // Negative control: the same project with local templates and no central_repo.
    fs::remove_file(project.join(".eidetic.toml")).unwrap();
    let out = eidetic(&project, &["init", "--path", &path, "--type", "rust"]);
    assert_eq!(out.status.code(), Some(0), "{}", outputs(&out));
}

#[test]
fn test_eidetic_command_isolates_global_config() {
    let bin = env!("CARGO_BIN_EXE_eidetic");
    let default_home = eidetic_default_config_home();
    let cmd = eidetic_command(bin);
    let value = cmd
        .get_envs()
        .find(|(name, _)| *name == "XDG_CONFIG_HOME")
        .and_then(|(_, value)| value);
    assert_eq!(
        value,
        Some(default_home.as_os_str()),
        "eidetic_command must default XDG_CONFIG_HOME away from the host config"
    );
    assert!(default_home.is_absolute(), "{}", default_home.display());
    assert!(default_home.starts_with(std::env::temp_dir()));

    // A config at the HOME-derived location, where the host's ~/.config/eidetic sits.
    let temp = tempdir().unwrap();
    let root = temp.path();
    let fake_home = root.join("fake_home");
    let fake_config = fake_home.join(".config");
    let planted = fake_config.join("eidetic/config.toml");
    fs::create_dir_all(planted.parent().unwrap()).unwrap();
    fs::write(&planted, "[sync]\nplanted_guard = true\n").unwrap();
    let gitconfig = root.join("gitconfig");
    fs::write(&gitconfig, FIXTURE_GITCONFIG).unwrap();
    let cache = root.join("cache");
    fs::create_dir_all(&cache).unwrap();
    let run = |name: &str, adjust: &dyn Fn(&mut Command)| -> Output {
        let project = project_with_local_templates(root, name);
        let path = project.to_string_lossy().to_string();
        let mut cmd = eidetic_command(bin);
        cmd.current_dir(&project)
            .args(["init", "--path", &path, "--type", "rust"]);
        for name in FIXTURE_GIT_LOCAL_ENV_VARS {
            cmd.env_remove(name);
        }
        cmd.env("HOME", &fake_home)
            .env("GIT_CONFIG_GLOBAL", &gitconfig)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("XDG_CACHE_HOME", &cache)
            .stdin(Stdio::null());
        adjust(&mut cmd);
        cmd.output().expect("eidetic execution")
    };

    // Shielded: the eidetic_command default hides the planted file.
    let shielded = run("p1", &|_| {});
    let text = outputs(&shielded);
    assert_eq!(shielded.status.code(), Some(0), "{text}");
    assert!(!text.contains("config.toml:"), "{text}");
    assert!(!default_home.exists(), "{}", default_home.display());

    // Control: routed through the test's own XDG_CONFIG_HOME, the file applies.
    let routed = run("p2", &|cmd| {
        cmd.env("XDG_CONFIG_HOME", &fake_config);
    });
    let text = outputs(&routed);
    assert_eq!(routed.status.code(), Some(2), "{text}");
    assert!(text.contains("eidetic/config.toml:2:"), "{text}");

    // Failing control: without the default, the HOME-derived file is read.
    let unshielded = run("p3", &|cmd| {
        cmd.env_remove("XDG_CONFIG_HOME");
    });
    let text = outputs(&unshielded);
    assert_eq!(unshielded.status.code(), Some(2), "{text}");
    assert!(text.contains("eidetic/config.toml"), "{text}");
}

fn profiles_edit_command(root: &Path, operation: &str, profile: &str, revision: &str) -> Command {
    profiles_edit_request(root, [operation, profile, revision, "compiler", "next"])
}

fn profiles_edit_request(
    root: &Path,
    [operation, profile, revision, key, successor]: [&str; 5],
) -> Command {
    let mut command = diff_command(root);
    command.env("TMPDIR", root).args([
        "profiles",
        "edit",
        "--input",
        "intent.json",
        "--operation",
        operation,
        "--key",
        key,
        "--profile",
        profile,
        "--revision",
        revision,
        "--new-revision",
        successor,
    ]);
    command
}

#[test]
fn test_profiles_edit_cli_copy() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let mut help = diff_command(root);
    help.args(["profiles", "--help"]);
    let help = bounded_fixture_output(help);
    assert!(help.status.success(), "{}", outputs(&help));
    assert!(
        String::from_utf8_lossy(&help.stdout)
            .lines()
            .any(|line| { line.split_whitespace().next() == Some("edit") }),
        "profiles help must advertise edit"
    );

    let declaration = json!({"profiles":[
        preview_revision("base", "r1", Value::Null, json!([
            {"key":"compiler","op":"set","value":"clang"}
        ])),
        preview_revision("source", "r1", preview_ref("base","r1"), json!([])),
        preview_revision("dest", "r1", preview_ref("base","r1"), json!([
            {"key":"keep","op":"omit"},
            {"key":"compiler","op":"set","value":"gcc"}
        ]))
    ],"targets":[
        {"target_id":"machine","kind":"other","assignment":preview_ref("dest","r1"),
         "history":[{"record_id":"older","revision":preview_ref("base","r1")}]}
    ]});
    let run = |format: &str| {
        let inventory = diff_inventory(root);
        let output = bounded_fixture_output({
            let mut command = profiles_edit_command(root, "copy", "dest", "r1");
            command.args(["--from", "revision:source/r1", "--format", format]);
            command
        });
        assert!(
            diff_inventory(root) == inventory,
            "copy wrote to the fixture"
        );
        output
    };
    write_preview_fixture(root, &declaration);
    let report = preview_json(run("json"));
    assert_eq!(report["schema_revision"], 1);
    assert_eq!(report["source"]["revision"], preview_ref("source", "r1"));
    assert_eq!(report["source"]["origin"], preview_ref("base", "r1"));
    assert_eq!(report["destination"], preview_ref("dest", "r1"));
    assert_eq!(report["successor"], preview_ref("dest", "next"));
    assert_eq!(report["parent"], preview_ref("base", "r1"));
    assert_eq!(report["before"]["effective"]["value"], "gcc");
    assert_eq!(
        report["before"]["effective"]["origin"],
        preview_ref("dest", "r1")
    );
    assert_eq!(report["after"]["effective"]["value"], "clang");
    assert_eq!(
        report["after"]["effective"]["origin"],
        preview_ref("dest", "next")
    );
    assert_eq!(report["after"]["local"]["op"], "set");
    assert_eq!(
        report["assignments"],
        json!([
            {"target_id":"machine","assignment":preview_ref("dest","r1")}
        ])
    );
    let text = run("text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    for detail in [
        "source/r1",
        "base/r1",
        "dest/r1",
        "dest/next",
        "gcc",
        "clang",
        "machine",
    ] {
        assert!(text.contains(detail), "{text}");
    }

    let mut duplicate = declaration.clone();
    duplicate["profiles"][2]["revision_id"] = json!("next");
    duplicate["targets"] = json!([]);
    write_preview_fixture(root, &duplicate);
    assert_profiles_error(run("json"), "profiles.revision-exists");
    duplicate["profiles"][1] = duplicate["profiles"][0].clone();
    write_preview_fixture(root, &duplicate);
    assert_profiles_error(run("json"), "profiles.duplicate-revision");

    fs::write(root.join("intent.json"), br#"{"profiles":[[]]}"#).unwrap();
    assert_profiles_error(run("json"), "profiles.invalid-input");

    let mut unselectable = declaration.clone();
    unselectable["profiles"][0]["entries"][0] = json!({"key":"compiler","op":"omit"});
    write_preview_fixture(root, &unselectable);
    assert_profiles_error(run("json"), "profiles.edit.unselectable");
    unselectable["profiles"][0]["entries"] = json!([]);
    write_preview_fixture(root, &unselectable);
    assert_profiles_error(run("json"), "profiles.edit.unselectable");

    let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
    for path in [
        "/profiles/0/entries/0/value",
        "/profiles/2/entries/0/key",
        "/targets/0/history/0/record_id",
    ] {
        let mut unsafe_declaration = declaration.clone();
        *unsafe_declaration.pointer_mut(path).unwrap() = json!(marker);
        write_preview_fixture(root, &unsafe_declaration);
        let output = run("json");
        assert!(!String::from_utf8_lossy(&output.stderr).contains(&marker));
        assert_profiles_error(output, "profiles.unsafe-input");
    }
    let mut unsafe_label = declaration.clone();
    unsafe_label["targets"][0]["label"] = json!(marker);
    write_preview_fixture(root, &unsafe_label);
    let output = run("json");
    assert!(!String::from_utf8_lossy(&output.stderr).contains(&marker));
    assert_profiles_error(output, "profiles.unsafe-input");
}

#[test]
fn test_profiles_edit_cli_review_token() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let declaration = json!({"profiles":[
        preview_revision("source", "r1", Value::Null, json!([
            {"key":"compiler","op":"set","value":"clang"}
        ])),
        preview_revision("dest", "r1", Value::Null, json!([
            {"key":"unrelated","op":"set","value":"keep"}
        ]))
    ], "targets":[
        {"target_id":"machine","kind":"other","assignment":preview_ref("dest","r1"),
         "history":[{"record_id":"older","revision":preview_ref("source","r1")}]}
    ]});
    let preview = |format: &str| {
        let inventory = diff_inventory(root);
        let mut command = profiles_edit_command(root, "copy", "dest", "r1");
        command.args(["--from", "revision:source/r1", "--format", format]);
        let output = bounded_fixture_output(command);
        assert!(output.status.success(), "{}", outputs(&output));
        assert_eq!(diff_inventory(root), inventory);
        output
    };
    write_preview_fixture(root, &declaration);
    let first = preview_json(preview("json"));
    let token = first["review_token"]
        .as_str()
        .filter(|token| !token.is_empty())
        .expect("successful copy preview must contain a nonempty review token");
    assert!(
        String::from_utf8(preview("text").stdout)
            .unwrap()
            .contains(token)
    );
    for (path, value) in [
        ("/profiles/1/entries/0/value", "changed"),
        ("/targets/0/history/0/record_id", "earlier"),
    ] {
        let mut changed = declaration.clone();
        *changed.pointer_mut(path).unwrap() = json!(value);
        write_preview_fixture(root, &changed);
        let changed = preview_json(preview("json"));
        assert!(changed["review_token"].is_string());
        assert_ne!(changed["review_token"], token, "{path}");
        write_preview_fixture(root, &declaration);
        assert_eq!(preview_json(preview("json"))["review_token"], token);
    }
}

fn profiles_edit_help(root: &Path) -> String {
    let mut command = diff_command(root);
    command.args(["profiles", "edit", "--help"]);
    let help = bounded_fixture_output(command);
    assert!(help.status.success(), "{}", outputs(&help));
    String::from_utf8(help.stdout).unwrap()
}

#[test]
fn test_profiles_edit_cli_save_reopen() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let help = profiles_edit_help(root);
    assert!(
        help.contains("--save") && help.contains("--confirm"),
        "profiles edit help must advertise both --save and --confirm"
    );
    let declaration = publication_declaration();
    write_preview_fixture(root, &declaration);
    let original = fs::read(root.join("intent.json")).unwrap();
    let state = root.join("state/eidetic/history");
    fs::create_dir_all(&state).unwrap();
    fs::write(state.join("sentinel"), b"capture bytes").unwrap();
    let history = diff_inventory(&state);
    let resolve = |file: &Path, profile, revision| {
        preview_json(bounded_fixture_output({
            let mut command = profiles_resolve(root, file, profile, revision);
            command.args(["--format", "json"]);
            command
        }))
    };

    for (operation, profile, source, value, origin, state) in [
        (
            "copy",
            "base",
            Some("revision:copy/r1"),
            "clang",
            "next",
            "set",
        ),
        (
            "promote",
            "base",
            Some("revision:leaf/r1"),
            "gcc",
            "next",
            "set",
        ),
        ("revert", "leaf", None, "rustc", "r1", "set"),
        ("omit", "leaf", None, "", "next", "omitted"),
    ] {
        let command = |format| {
            let mut command = profiles_edit_command(root, operation, profile, "r1");
            command.args(["--format", format]);
            if let Some(source) = source {
                command.args(["--from", source]);
            }
            command
        };
        let inventory = diff_inventory(root);
        let reviewed = preview_json(bounded_fixture_output(command("json")));
        assert_eq!(diff_inventory(root), inventory);
        if profile == "base" {
            let descendants = reviewed["impact"]["descendants"].as_array().unwrap();
            let conflict = descendants
                .iter()
                .find(|descendant| descendant["revision"] == preview_ref("conflict", "r1"))
                .unwrap();
            assert_eq!(conflict["disposition"], "conflict");
            assert!(conflict["candidate"].is_null());
        }
        let token = reviewed["review_token"].as_str().unwrap();
        let output_file = format!("{operation}.json");
        let format = if operation == "copy" { "text" } else { "json" };
        let output = bounded_fixture_output({
            let mut command = command(format);
            command.args(["--save", &output_file, "--confirm", token]);
            command
        });
        if format == "text" {
            assert!(output.status.success(), "{}", outputs(&output));
            let text = String::from_utf8(output.stdout).unwrap();
            assert!(text.contains("Saved new declaration") && text.contains(token));
            assert!(text.contains("after staging, immediately before installation"));
        } else {
            let confirmed = preview_json(output);
            assert_eq!(confirmed["status"], "published");
            assert_eq!(confirmed["review_token"], token);
            assert_eq!(confirmed["recheck"], "after-staging-before-installation");
            assert_eq!(confirmed["impact"], reviewed["impact"]);
        }

        let installed = root.join(&output_file);
        let saved: Value = serde_json::from_slice(&fs::read(&installed).unwrap()).unwrap();
        let profiles = saved["profiles"].as_array().unwrap();
        let previous = declaration["profiles"].as_array().unwrap();
        assert_eq!(profiles.len(), previous.len() + 1);
        assert_eq!(&profiles[..previous.len()], previous);
        assert_eq!(saved["targets"], declaration["targets"]);
        assert_eq!(fs::read(root.join("intent.json")).unwrap(), original);
        for old in previous {
            let profile = old["profile_id"].as_str().unwrap();
            let revision = old["revision_id"].as_str().unwrap();
            assert_eq!(
                resolve(&installed, profile, revision),
                resolve(&root.join("intent.json"), profile, revision)
            );
        }
        let actual = resolve(&installed, profile, "next");
        let entries = actual["entries"].as_array().unwrap();
        let entry = |key| entries.iter().find(|entry| entry["key"] == key).unwrap();
        assert_eq!(entry("unrelated")["value"], "keep");
        assert_eq!(entry("compiler")["state"], state);
        assert_eq!(
            entry("compiler")["origin"],
            preview_ref(
                if operation == "revert" {
                    "base"
                } else {
                    profile
                },
                origin,
            )
        );
        if state == "set" {
            assert_eq!(entry("compiler")["value"], json!(value));
        }
        let diff = preview_json(bounded_fixture_output({
            let mut command = diff_command(root);
            command.args([
                "diff",
                &format!("revision:{profile}/r1"),
                &format!("revision:{profile}/next"),
                "--input",
                &output_file,
                "--setting",
                "compiler",
                "--format",
                "json",
            ]);
            command
        }));
        let rows = diff["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["key"], "compiler");
    }
    assert_eq!(diff_inventory(&state), history);
}

fn publication_declaration() -> serde_json::Value {
    use serde_json::{Value, json};
    let setting = |value| json!({"key":"compiler","op":"set","value":value});
    let keep = json!({"key":"unrelated","op":"set","value":"keep"});
    let base = preview_ref("base", "r1");
    let leaf = preview_ref("leaf", "r1");
    let mut declaration = json!({"profiles":[
        preview_revision("base", "r1", Value::Null, json!([setting("rustc"), keep])),
        preview_revision("base", "r0", Value::Null, json!([setting("older"), keep])),
        preview_revision("leaf", "r1", base.clone(), json!([setting("gcc"), keep])),
        preview_revision("copy", "r1", Value::Null, json!([setting("clang"), keep])),
        preview_revision("conflict", "r1", base.clone(), json!([setting("conflicting")]))
    ],"targets":[
        {"target_id":"machine","kind":"vm","label":"safe-name","assignment":leaf,
         "history":[{"record_id":"older","revision":base},{"record_id":"first","revision":leaf}]},
        {"target_id":"copy","kind":"other","assignment":preview_ref("copy","r1"),"history":[]}
    ]});
    for profile in declaration["profiles"].as_array_mut().unwrap() {
        if profile["parent"].is_null() {
            profile.as_object_mut().unwrap().remove("parent");
        }
    }
    declaration
}

#[test]
fn test_profiles_edit_cli_stale() {
    use serde_json::json;

    let fixture = diff_fixture();
    let root = fixture.path();
    let declaration = publication_declaration();
    write_preview_fixture(root, &declaration);
    let baseline = ["copy", "base", "r1", "compiler", "next"];
    let source = "revision:leaf/r1";
    let command = |fields, from, extra: &[&str]| {
        let mut command = profiles_edit_request(root, fields);
        command
            .args(["--from", from, "--format", "json"])
            .args(extra);
        command
    };
    let reviewed = preview_json(bounded_fixture_output(command(baseline, source, &[])));
    let token = reviewed["review_token"].as_str().unwrap();
    let save = ["--save", "new.json", "--confirm", token];
    let inventory = diff_inventory(root);
    for (index, value) in [
        (0, "promote"),
        (1, "copy"),
        (2, "r0"),
        (3, "unrelated"),
        (4, "later"),
    ] {
        let mut changed = baseline;
        changed[index] = value;
        assert_profiles_error(
            bounded_fixture_output(command(changed, source, &save)),
            "profiles.edit.stale-review",
        );
    }
    assert_profiles_error(
        bounded_fixture_output(command(baseline, "revision:copy/r1", &save)),
        "profiles.edit.stale-review",
    );
    for extra in [&save[..2], &save[2..]] {
        assert_profiles_error(
            bounded_fixture_output(command(baseline, source, extra)),
            "profiles.edit.invalid-arguments",
        );
    }
    assert_profiles_error(
        bounded_fixture_output(command(
            baseline,
            source,
            &["--save", "new.json", "--confirm", "invalid"],
        )),
        "profiles.edit.invalid-confirmation",
    );
    assert_eq!(diff_inventory(root), inventory);

    for (path, value) in [
        ("/profiles/0/entries/1/value", json!("other")),
        ("/profiles/0/entries/0/value", json!("other")),
        ("/profiles/2/parent", preview_ref("base", "r0")),
        ("/profiles/4/entries/0/value", json!("changed-conflict")),
        ("/targets/0/history/0/record_id", json!("old")),
    ] {
        let mut changed = declaration.clone();
        *changed.pointer_mut(path).unwrap() = value;
        write_preview_fixture(root, &changed);
        let before_failure = diff_inventory(root);
        assert_profiles_error(
            bounded_fixture_output(command(baseline, source, &save)),
            "profiles.edit.stale-review",
        );
        assert_eq!(diff_inventory(root), before_failure);
        write_preview_fixture(root, &declaration);
    }
    let mut duplicate = declaration.clone();
    duplicate["profiles"][1]["revision_id"] = json!("next");
    write_preview_fixture(root, &duplicate);
    assert_profiles_error(
        bounded_fixture_output(command(baseline, source, &save)),
        "profiles.revision-exists",
    );

    let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
    let mut unsafe_declaration = declaration.clone();
    unsafe_declaration["targets"][0]["label"] = json!(marker);
    write_preview_fixture(root, &unsafe_declaration);
    assert!(
        String::from_utf8(fs::read(root.join("intent.json")).unwrap())
            .unwrap()
            .contains(&marker)
    );
    for format in ["json", "text"] {
        let mut preview = profiles_edit_command(root, "copy", "base", "r1");
        preview.args(["--from", source, "--format", format]);
        let mut confirmed = profiles_edit_command(root, "copy", "base", "r1");
        confirmed
            .args(["--from", source, "--format", format])
            .args(save);
        for output in [
            bounded_fixture_output(preview),
            bounded_fixture_output(confirmed),
        ] {
            assert!(!outputs(&output).contains(&marker));
            assert_profiles_error(output, "profiles.unsafe-input");
            assert!(!root.join("new.json").exists());
        }
    }
    write_preview_fixture(root, &declaration);
    assert_eq!(diff_inventory(root), inventory);
    assert_eq!(
        preview_json(bounded_fixture_output(command(baseline, source, &[])))["review_token"],
        token
    );
    let restored = preview_json(bounded_fixture_output(command(baseline, source, &save)));
    assert_eq!(restored["status"], "published");
    assert!(
        !fs::read_to_string(root.join("new.json"))
            .unwrap()
            .contains(&marker)
    );

    #[cfg(target_os = "linux")]
    {
        let base = preview_ref("base", "r1");
        let mapping = json!({"schema_revision":1,"dependencies":[
            {"from":{"revision":base,"key":"compiler"},
             "to":{"revision":base,"key":"unrelated"}}
        ]});
        let input = root.join("mapping.json");
        let args = ["--mapping", "mapping.json"];
        fs::write(&input, mapping.to_string()).unwrap();
        let reviewed = preview_json(bounded_fixture_output(command(baseline, source, &args)));
        let token = reviewed["review_token"].as_str().unwrap();
        let save = [
            "--mapping",
            "mapping.json",
            "--save",
            "mapped.json",
            "--confirm",
            token,
        ];
        fs::write(&input, r#"{"schema_revision":1}"#).unwrap();
        assert_profiles_error(
            bounded_fixture_output(command(baseline, source, &save)),
            "profiles.edit.stale-review",
        );
        assert!(!root.join("mapped.json").exists());
        fs::write(&input, mapping.to_string()).unwrap();
        assert_eq!(
            preview_json(bounded_fixture_output(command(baseline, source, &save)))["status"],
            "published"
        );
    }
}

#[test]
fn test_profiles_edit_cli_publication() {
    let fixture = diff_fixture();
    let root = fixture.path();
    write_preview_fixture(root, &publication_declaration());
    let inventory = diff_inventory(root);
    let edit = |operation| {
        let mut command = profiles_edit_command(root, operation, "base", "r1");
        command.args(["--format", "json"]);
        if operation == "copy" {
            command.args(["--from", "revision:copy/r1"]);
        }
        command
    };
    let copy = preview_json(bounded_fixture_output(edit("copy")));
    let omit = preview_json(bounded_fixture_output(edit("omit")));
    let save = |operation, token, path| {
        let mut command = edit(operation);
        command.args(["--save", path, "--confirm", token]);
        command
    };
    let copy_token = copy["review_token"].as_str().unwrap();
    let omit_token = omit["review_token"].as_str().unwrap();
    let start = std::sync::Barrier::new(2);
    let (left, right) = std::thread::scope(|scope| {
        let left = save("copy", copy_token, "winner.json");
        let right = save("omit", omit_token, "winner.json");
        let run = |command| {
            start.wait();
            bounded_fixture_output(command)
        };
        // Prepare both commands before releasing the threads.
        let first = scope.spawn(move || run(left));
        let second = scope.spawn(move || run(right));
        (first.join().unwrap(), second.join().unwrap())
    });
    let (winner, loser, expected) = if left.status.success() {
        (left, right, &copy)
    } else {
        (right, left, &omit)
    };
    assert_profiles_error(loser, "profiles.edit.destination-occupied");
    assert_eq!(
        preview_json(winner)["review_token"],
        expected["review_token"]
    );
    let output = root.join("winner.json");
    let report = preview_json(bounded_fixture_output({
        let mut command = profiles_resolve(root, &output, "base", "next");
        command.args(["--format", "json"]);
        command
    }));
    let entry = report["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["key"] == "compiler")
        .unwrap();
    assert_eq!(entry["state"], expected["after"]["effective"]["state"]);
    assert_eq!(entry["value"], expected["after"]["effective"]["value"]);
    let mut after = diff_inventory(root);
    after.retain(|(path, _)| path != &output);
    assert_eq!(after, inventory);

    #[cfg(target_os = "linux")]
    {
        let full = fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let result = save("copy", copy_token, "installed.json")
            .stdout(full)
            .output()
            .unwrap();
        assert_profiles_error(result, "profiles.edit.published-output-error");
        assert!(root.join("installed.json").is_file());
        assert_profiles_error(
            bounded_fixture_output(save("copy", copy_token, "installed.json")),
            "profiles.edit.destination-occupied",
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn test_profiles_edit_cli_observation() {
    use serde_json::{Value, json};

    let fixture = scan_root();
    let root = fixture.path();
    let directory = format!("rustup/toolchains/{DIFF_TOOLCHAIN}/bin");
    scan_fake(
        root,
        &directory,
        "rustc",
        &scan_print("rustc 1.90.0 (0000000 2026-01-01)"),
    );
    let help = profiles_edit_help(root);
    assert!(
        help.contains("--mapping") && help.contains("baseline:NAME") && help.contains("id:ID"),
        "profiles edit help must advertise explicit mapping and stored observation selectors"
    );

    let pin = preview_ref("base", "r1");
    let mut declaration = history_pin_declaration("base", "r1");
    declaration["profiles"][0]["entries"] = json!([
        {"key":"compiler","op":"set","value":"1.24.0"},
        {"key":"runtime","op":"set","value":"enabled"}
    ]);
    write_preview_fixture(root, &declaration);
    let capture = save_diff_runtime(root, "workstation");
    let selector = capture["saved"]["reference"].as_str().unwrap();
    let baseline = history_baseline(root, "reviewed", selector);
    assert!(baseline.status.success(), "{}", outputs(&baseline));
    // The inventory captures files and directories. The scan fixture also
    // creates a home/bin symlink that points to a directory.
    fs::remove_file(root.join("private-marker-home/bin")).unwrap();
    let target = json!({"kind":"declared","target_id":"workstation",
        "profile_id":"base","revision_id":"r1"});
    let field = json!({"capture_id":capture["saved"]["id"],"target":target,
        "revision":pin,"key":"compiler","observed":diff_runtime_identity(DIFF_TOOLCHAIN)});
    let edge = json!({"from":{"revision":pin,"key":"compiler"},
        "to":{"revision":pin,"key":"runtime"}});
    let mapping = json!({"schema_revision":1,"fields":[field],"dependencies":[edge]});
    let run = |source, mapping: &Value, format| {
        fs::write(root.join("mapping.json"), mapping.to_string()).unwrap();
        let inventory = diff_inventory(root);
        let mut command = profiles_edit_command(root, "copy", "base", "r1");
        command.args([
            "--from",
            source,
            "--mapping",
            "mapping.json",
            "--format",
            format,
        ]);
        let output = bounded_fixture_output(command);
        assert!(
            diff_inventory(root) == inventory,
            "observed preview changed the fixture"
        );
        output
    };
    let mut missing = profiles_edit_command(root, "copy", "base", "r1");
    missing.args(["--from", selector, "--format", "json"]);
    assert_profiles_error(
        bounded_fixture_output(missing),
        "profiles.edit.mapping-required",
    );
    let report = preview_json(run(selector, &mapping, "json"));
    assert_eq!(
        preview_json(run("baseline:reviewed", &mapping, "json")),
        report
    );
    assert_eq!(report["source"]["capture_id"], capture["saved"]["id"]);
    assert_eq!(report["source"]["value"], "1.90.0");
    assert_eq!(report["before"]["effective"]["origin"], pin);
    assert_eq!(
        report["after"]["effective"]["origin"],
        preview_ref("base", "next")
    );
    assert_eq!(report["dependencies"]["state"], "known");
    let text = run(selector, &mapping, "text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains(&format!(
        "Capture: {selector} at target workstation (supplied-mapping)"
    )));
    assert!(text.contains("requires base/r1 runtime: set enabled (origin base/r1)"));

    let mut changed = mapping.clone();
    changed["dependencies"] = json!([]);
    let unknown = preview_json(run(selector, &changed, "json"));
    assert_eq!(unknown["dependencies"]["state"], "unknown");
    assert_eq!(unknown["source"], report["source"]);
    assert_eq!(unknown["after"], report["after"]);

    let mut wrong_slot = field.clone();
    wrong_slot["observed"]["slot"] = json!("wrong");
    for fields in [json!([]), json!([wrong_slot]), json!([field, field])] {
        let mut changed = mapping.clone();
        changed["fields"] = fields;
        let output = run(selector, &changed, "json");
        assert!(!output.status.success(), "{}", outputs(&output));
        assert!(output.stdout.is_empty());
    }

    let install_version = |version: &str| {
        scan_file(
            root,
            &format!("homebrew/Cellar/example-tool/{version}/INSTALL_RECEIPT.json"),
            r#"{"installed_on_request":true,"source":{"tap":"example/tap"}}"#,
        );
    };
    let capture_brew = || -> Value {
        serde_json::from_str(&scan_stdout(
            root,
            &[
                "--include",
                "homebrew",
                "--save",
                "--profile-input",
                root.join("intent.json").to_str().unwrap(),
                "--target",
                "workstation",
                "--format",
                "json",
            ],
        ))
        .unwrap()
    };
    let brew_mapping = |capture: &Value| {
        let mut mapping = mapping.clone();
        mapping["fields"][0]["capture_id"] = capture["saved"]["id"].clone();
        mapping["fields"][0]["observed"] = json!({
            "target":"this-machine","collector":"homebrew","scope":"system","class":"development-tools",
            "name":"example-tool","slot":null,"field":"versions",
        });
        mapping
    };
    install_version("1.2.0");
    let single = capture_brew();
    let adopted = preview_json(run(
        single["saved"]["reference"].as_str().unwrap(),
        &brew_mapping(&single),
        "json",
    ));
    assert_eq!(adopted["source"]["value"], "1.2.0");
    install_version("1.3.0");
    let multiple = capture_brew();
    assert_profiles_error(
        run(
            multiple["saved"]["reference"].as_str().unwrap(),
            &brew_mapping(&multiple),
            "json",
        ),
        "profiles.edit.unselectable",
    );

    fs::write(root.join("mapping.json"), mapping.to_string()).unwrap();
    let token = report["review_token"].as_str().unwrap();
    let review_save = |selector| {
        let mut command = profiles_edit_command(root, "copy", "base", "r1");
        command.args([
            "--from",
            selector,
            "--mapping",
            "mapping.json",
            "--format",
            "json",
            "--save",
            "observed.json",
            "--confirm",
            token,
        ]);
        bounded_fixture_output(command)
    };
    let newer = save_diff_runtime(root, "workstation");
    let newer_reference = newer["saved"]["reference"].as_str().unwrap();
    assert_ne!(newer_reference, selector);
    assert_profiles_error(review_save(newer_reference), "profiles.edit.unselectable");
    assert!(!root.join("observed.json").exists());
    let inventory = diff_inventory(&root.join("state/eidetic/history"));
    let saved = preview_json(review_save("baseline:reviewed"));
    assert_eq!(saved["source"]["capture_id"], capture["saved"]["id"]);
    assert_eq!(saved["status"], "published");
    assert_eq!(
        diff_inventory(&root.join("state/eidetic/history")),
        inventory
    );
    let resolved = preview_json(bounded_fixture_output({
        let mut command = profiles_resolve(root, &root.join("observed.json"), "base", "next");
        command.args(["--format", "json"]);
        command
    }));
    assert_eq!(resolved["entries"][0]["value"], "1.90.0");
}

#[test]
fn test_profiles_edit_cli_revert_omit() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let help = profiles_edit_help(root);
    assert!(
        help.contains("revert") && help.contains("omit"),
        "profiles edit help must advertise revert and omit"
    );

    let base = preview_ref("base", "r1");
    let child = preview_ref("child", "r1");
    let successor = preview_ref("child", "next");
    let declaration = json!({"profiles":[
        preview_revision("base", "r1", Value::Null, json!([
            {"key":"compiler","op":"set","value":"clang"}
        ])),
        preview_revision("child", "r1", base.clone(), json!([
            {"key":"unrelated","op":"set","value":"keep"},
            {"key":"compiler","op":"set","value":"gcc"}
        ]))
    ],"targets":[
        {"target_id":"machine","kind":"vm","assignment":child}
    ]});
    write_preview_fixture(root, &declaration);
    let run = |operation, profile, format, extra: &[&str]| {
        let inventory = diff_inventory(root);
        let mut command = profiles_edit_command(root, operation, profile, "r1");
        command.args(["--format", format]).args(extra);
        let output = bounded_fixture_output(command);
        assert!(
            diff_inventory(root) == inventory,
            "local edit wrote to the fixture"
        );
        output
    };
    let reverted = preview_json(run("revert", "child", "json", &[]));
    let omitted = preview_json(run("omit", "child", "json", &[]));
    assert_eq!(reverted["before"], omitted["before"]);
    assert_eq!(
        reverted["after"],
        json!({
            "local":null,
            "effective":{"state":"set","value":"clang","origin":base}
        })
    );
    assert_eq!(
        omitted["after"],
        json!({
            "local":{"key":"compiler","op":"omit"},
            "effective":{"state":"omitted","origin":successor}
        })
    );
    assert_eq!(reverted["assignments"][0]["assignment"], child);
    assert_eq!(omitted["assignments"], reverted["assignments"]);
    assert_eq!(reverted["source"], Value::Null);
    let standalone = preview_json(run("revert", "base", "json", &[]));
    assert_eq!(
        standalone["after"],
        json!({"local":null,"effective":{"state":"absent"}})
    );
    for (operation, detail) in [
        (
            "revert",
            "local absent | effective set clang (origin base/r1)",
        ),
        ("omit", "local omit | effective omitted (origin child/next)"),
    ] {
        let output = run(operation, "child", "text", &[]);
        assert!(output.status.success(), "{}", outputs(&output));
        assert!(String::from_utf8(output.stdout).unwrap().contains(detail));
        assert_profiles_error(
            run(operation, "child", "json", &["--from", "revision:base/r1"]),
            "profiles.edit.unexpected-source",
        );
    }

    let mut changed = declaration;
    changed["profiles"][1]["entries"][1] = json!({"key":"compiler","op":"omit"});
    write_preview_fixture(root, &changed);
    let reverted_tombstone = preview_json(run("revert", "child", "json", &[]));
    assert_eq!(
        reverted_tombstone["before"]["effective"]["state"],
        "omitted"
    );
    assert_eq!(reverted_tombstone["after"], reverted["after"]);

    changed["profiles"][1]["entries"]
        .as_array_mut()
        .unwrap()
        .pop();
    write_preview_fixture(root, &changed);
    assert_profiles_error(
        run("revert", "child", "json", &[]),
        "profiles.edit.no-local-entry",
    );
    assert_eq!(
        preview_json(run("omit", "child", "json", &[]))["after"],
        omitted["after"]
    );
    assert_profiles_error(
        run("omit", "unknown", "json", &[]),
        "profiles.unknown-revision",
    );
    assert_profiles_error(
        run("omit", "child", "json", &["--key", "compiler"]),
        "profiles.edit.invalid-arguments",
    );

    changed["profiles"][0]["parent"] = child;
    write_preview_fixture(root, &changed);
    assert_profiles_error(run("omit", "child", "json", &[]), "profiles.cycle");
}

#[test]
fn test_profiles_edit_cli_promote() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let help = profiles_edit_help(root);
    assert!(
        help.contains("promote"),
        "profiles edit help must advertise promote"
    );

    let ancestor = preview_ref("shared", "r1");
    let other = preview_ref("shared", "r0");
    let middle = preview_ref("middle", "r1");
    let source = preview_ref("leaf", "r1");
    let copy = preview_ref("copy", "r1");
    let declaration = json!({"profiles":[
        preview_revision("leaf", "r1", middle, json!([{"key":"compiler","op":"set","value":"clang"}])),
        preview_revision("shared", "r0", Value::Null, json!([{"key":"compiler","op":"set","value":"gcc0"}])),
        preview_revision("shared", "r1", Value::Null, json!([{"key":"compiler","op":"set","value":"gcc1"}])),
        preview_revision("middle", "r1", ancestor.clone(), json!([])),
        preview_revision("copy", "r1", Value::Null, json!([{"key":"compiler","op":"set","value":"other"}])),
        preview_revision("sibling", "r1", ancestor.clone(), json!([]))
    ],"targets":[
        {"target_id":"source","kind":"vm","assignment":source},
        {"target_id":"copy","kind":"vm","assignment":copy}
    ]});
    write_preview_fixture(root, &declaration);
    fs::create_dir_all(root.join("state/eidetic/history")).unwrap();
    fs::write(
        root.join("state/eidetic/history/retained"),
        b"fixture history",
    )
    .unwrap();

    let run = |profile, revision, extra: &[&str]| {
        let inventory = diff_inventory(root);
        let mut command = profiles_edit_command(root, "promote", profile, revision);
        command.args(extra);
        let output = bounded_fixture_output(command);
        assert!(
            diff_inventory(root) == inventory,
            "promotion wrote to the fixture"
        );
        output
    };
    let json_args = ["--from", "revision:leaf/r1", "--format", "json"];
    let report = preview_json(run("shared", "r1", &json_args));
    assert_eq!(report["destination"], ancestor);
    assert_eq!(
        report["source"],
        json!({"revision":source,"origin":source,"value":"clang"})
    );
    assert_eq!(report["before"]["effective"]["value"], "gcc1");
    assert_eq!(
        report["after"]["effective"],
        json!({
            "state":"set","value":"clang","origin":preview_ref("shared","next")
        })
    );
    assert_eq!(
        report["assignments"],
        json!([
            {"target_id":"source","assignment":source},{"target_id":"copy","assignment":copy}
        ])
    );
    let text = run("shared", "r1", &["--from", "revision:leaf/r1"]);
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    for detail in [
        "leaf/r1",
        "shared/r1",
        "shared/next",
        "copy/r1",
        "clang",
        "gcc1",
    ] {
        assert!(text.contains(detail), "{text}");
    }

    for (profile, revision) in [
        ("shared", "r0"),
        ("leaf", "r1"),
        ("sibling", "r1"),
        ("copy", "r1"),
    ] {
        assert_profiles_error(
            run(profile, revision, &json_args),
            "profiles.edit.not-ancestor",
        );
    }
    assert_profiles_error(run("shared", "r1", &[]), "profiles.edit.source-required");
    assert_profiles_error(
        run("shared", "r1", &["--from", "target:private-marker"]),
        "profiles.edit.invalid-source",
    );
    assert_profiles_error(
        run("shared", "r1", &["--from", "revision:leaf/r1/other"]),
        "profiles.invalid-input",
    );

    let mut changed = declaration;
    changed["profiles"][3]["parent"] = other.clone();
    write_preview_fixture(root, &changed);
    assert_profiles_error(
        run("shared", "r1", &json_args),
        "profiles.edit.not-ancestor",
    );
    assert_eq!(
        preview_json(run("shared", "r0", &json_args))["destination"],
        other
    );

    changed["profiles"][3]["parent"] = preview_ref("shared", "missing");
    write_preview_fixture(root, &changed);
    assert_profiles_error(run("shared", "r1", &json_args), "profiles.unknown-revision");
}

#[test]
fn test_profiles_edit_cli_issue36_promote_requires_local_set() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let request = |extra: &[&str]| {
        let mut command = profiles_edit_command(root, "promote", "root", "r1");
        command
            .args(["--from", "revision:leaf/r1", "--format", "json"])
            .args(extra);
        bounded_fixture_output(command)
    };
    let set = |value| json!({"key":"compiler","op":"set","value":value});
    let declaration = |root_entries: Value, middle: Value, leaf: Value| {
        json!({"profiles":[
            preview_revision("root","r1",Value::Null,root_entries),
            preview_revision("middle","r1",preview_ref("root","r1"),middle),
            preview_revision("leaf","r1",preview_ref("middle","r1"),leaf),
        ]})
    };
    let baseline = json!([set("gcc")]);
    let middle = json!([set("clang")]);
    write_preview_fixture(
        root,
        &declaration(baseline.clone(), middle.clone(), json!([set("clang")])),
    );
    let preview = preview_json(request(&[]));
    assert_eq!(preview["source"]["origin"], preview_ref("leaf", "r1"));
    let token = preview["review_token"].as_str().unwrap();
    let saved = root.join("promoted.json");
    let save = ["--save", "promoted.json", "--confirm", token];
    for (base, parent, leaf) in [
        (baseline.clone(), middle.clone(), json!([])),
        (
            baseline.clone(),
            middle.clone(),
            json!([{"key":"compiler","op":"omit"}]),
        ),
        (json!([]), json!([]), json!([])),
    ] {
        write_preview_fixture(root, &declaration(base, parent, leaf));
        assert_profiles_error(request(&[]), "profiles.edit.unselectable");
        assert_profiles_error(request(&save), "profiles.edit.unselectable");
        assert!(!saved.exists());
    }
    write_preview_fixture(root, &declaration(baseline, middle, json!([set("clang")])));
    assert_eq!(preview_json(request(&save))["status"], "published");
    assert!(saved.is_file());
}

#[test]
fn test_profiles_edit_cli_linked_impact() {
    use serde_json::{Value, json};

    let fixture = diff_fixture();
    let root = fixture.path();
    let shared = preview_ref("shared", "r1");
    let middle = preview_ref("middle", "r1");
    let conflict = preview_ref("conflict", "r1");
    let copy = preview_ref("copy", "r1");
    let setup = |value| json!([{"key":"compiler","op":"set","value":value}]);
    let mut declaration = json!({"profiles":[
        preview_revision("shared", "r1", Value::Null, setup("gcc")),
        preview_revision("middle", "r1", shared.clone(), json!([])),
        preview_revision("conflict", "r1", shared.clone(), setup("pcc")),
        preview_revision("blocked", "r1", conflict.clone(), json!([])),
        preview_revision("source", "r1", middle.clone(), setup("clang")),
        preview_revision("grandchild", "r1", middle.clone(), setup("pcc")),
        preview_revision("copy", "r1", Value::Null, setup("gcc"))
    ],"targets":[
        {"target_id":"direct","kind":"vm","assignment":shared},
        {"target_id":"local","kind":"vm","assignment":conflict},
        {"target_id":"blocked","kind":"vm","assignment":preview_ref("blocked","r1")},
        {"target_id":"grandchild","kind":"vm","assignment":preview_ref("grandchild","r1")},
        {"target_id":"independent","kind":"vm","assignment":copy}
    ]});
    let run = |declaration: &Value, format| {
        write_preview_fixture(root, declaration);
        let inventory = diff_inventory(root);
        let mut command = profiles_edit_command(root, "promote", "shared", "r1");
        command.args(["--from", "revision:source/r1", "--format", format]);
        let output = bounded_fixture_output(command);
        assert!(
            diff_inventory(root) == inventory,
            "impact preview changed the fixture"
        );
        output
    };
    let report = preview_json(run(&declaration, "json"));
    assert!(
        report["impact"].is_object(),
        "edit JSON must expose hypothetical linked impact separately from unchanged assignments"
    );
    let targets = |report: &Value, id| {
        report["impact"]["targets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|target| target["target_id"] == id)
            .cloned()
    };
    assert_eq!(targets(&report, "direct").unwrap()["assignment"], shared);
    assert_eq!(
        targets(&report, "local").unwrap()["disposition"],
        "conflict"
    );
    assert_eq!(
        targets(&report, "blocked").unwrap()["disposition"],
        "blocked"
    );
    let grandchild = targets(&report, "grandchild").unwrap();
    assert_eq!(grandchild["disposition"], "conflict");
    assert_eq!(
        grandchild["path"],
        json!([shared, middle, preview_ref("grandchild", "r1")])
    );
    assert!(grandchild["candidate"].is_null());
    assert!(targets(&report, "independent").is_none());
    assert!(
        report["assignments"]
            .as_array()
            .unwrap()
            .iter()
            .any(|target| target["target_id"] == "independent" && target["assignment"] == copy)
    );
    let text = run(&declaration, "text");
    assert!(text.status.success(), "{}", outputs(&text));
    let text = String::from_utf8(text.stdout).unwrap();
    for label in [
        "Unchanged assignments",
        "Hypothetical",
        "conflict",
        "blocked",
    ] {
        assert!(text.contains(label), "missing {label}");
    }

    declaration["profiles"][5]["entries"] = json!([]);
    let inherited = preview_json(run(&declaration, "json"));
    let grandchild = targets(&inherited, "grandchild").unwrap();
    assert_eq!(grandchild["disposition"], "inherit_proposed");
    assert_eq!(
        grandchild["candidate"],
        json!({
            "state":"set","value":"clang","origin":preview_ref("shared","next")
        })
    );
    assert_eq!(inherited["assignments"], report["assignments"]);

    let mut parent = middle;
    for index in 0..145 {
        let profile = format!("deep-{index}");
        declaration["profiles"]
            .as_array_mut()
            .unwrap()
            .push(preview_revision(&profile, "r1", parent, json!([])));
        parent = preview_ref(&profile, "r1");
    }
    assert_profiles_error(run(&declaration, "json"), "profiles.preview-too-large");
}
