//! The command is `eidetic`. These tests keep its old name, `ude`, out of the help and out of
//! the repository except where it is documented, and check that a project set up under the
//! old names still works.

use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The old name as a word. An underscore or a digit ends a word here, so that identifiers
/// such as the old environment variables are found too.
fn old_name() -> Regex {
    Regex::new(r"(?i)(^|[^a-z])ude([^a-z]|$)").unwrap()
}

/// Files that may use the old name anywhere: the compatibility code, its tests and the
/// record of work done under that name.
const ANYWHERE: [&str; 4] = [
    "src/names.rs",
    "tests/naming.rs",
    "tests/naming_properties.rs",
    "docs/REMEDIATION_PLAN.md",
];

/// Text with the old name that one file may contain.
const ALLOWED: [(&str, &[&str]); 7] = [
    (".gitignore", &[".ude/overrides/", ".ude/cache/"]),
    ("README.md", &["(UDE)", "was called `ude`"]),
    ("docs/PRD-v0.1.md", &["was called `ude`"]),
    (
        "docs/SPECIFICATION.md",
        &[
            "was called `ude`",
            "no `ude` command alias",
            ".ude.toml",
            "~/.config/ude/config.toml",
            ".ude/state.json",
            ".ude/overrides/",
            "ude/templates",
            "ude:allow-entropy",
            "UDE_CONTAINER_IMAGE",
            ".ude-<stamp>.bak",
            "~/.cache/ude",
            ".ude/cache/local-push/",
            "`ude-sync-*`",
            "run `ude` and `eidetic`",
            "and `ude` does not find",
        ],
    ),
    (
        "src/sanitizer/entropy.rs",
        &["was called `ude`", "ude:allow-entropy", "ude:allow_entropy"],
    ),
    (
        "templates/projects/generic/container/check-in-container.sh",
        &["UDE_CONTAINER_IMAGE"],
    ),
    (
        "templates/projects/generic/gitignore.repo",
        &[
            "renamed from ude",
            "*.ude-*.bak",
            ".ude/state.json",
            ".ude/.tmp*",
        ],
    ),
];

#[test]
fn old_name_appears_only_where_documented() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let listed = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z"])
        .output()
        .expect("git ls-files");
    assert!(listed.status.success());
    let listed = String::from_utf8(listed.stdout).unwrap();
    let old = old_name();
    let mut found = Vec::new();
    let mut checked = 0;
    for path in listed.split('\0').filter(|path| !path.is_empty()) {
        // Personal planning and agent files exist only on workspace branches.
        if ANYWHERE.contains(&path) || path.starts_with(".planning/") || path == "AGENTS.md" {
            continue;
        }
        if old.is_match(path) {
            found.push(format!("{path}: file name"));
        }
        let Ok(text) = fs::read_to_string(root.join(path)) else {
            continue;
        };
        checked += 1;
        let allowed = ALLOWED
            .iter()
            .find(|(file, _)| *file == path)
            .map_or(&[][..], |(_, allowed)| allowed);
        for (index, line) in text.lines().enumerate() {
            let rest = allowed
                .iter()
                .fold(line.to_string(), |line, allowed| line.replace(allowed, " "));
            if old.is_match(&rest) {
                found.push(format!("{path}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(checked > 50, "only {checked} files were checked");
    assert!(
        found.is_empty(),
        "the command is called eidetic; the old name is left in:\n{}",
        found.join("\n")
    );
}

#[test]
fn every_exception_is_still_needed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (file, allowed) in ALLOWED {
        let text = fs::read_to_string(root.join(file)).unwrap();
        for allowed in allowed {
            assert!(
                text.contains(allowed),
                "{file} no longer contains {allowed}"
            );
        }
    }
}

#[test]
fn old_name_pattern_finds_the_forms_it_must() {
    for line in [
        "run ude sync",
        "UDE_X",
        "first_ude_dir",
        ".ude/",
        "ude2",
        "UDE's",
    ] {
        assert!(old_name().is_match(line), "{line}");
    }
    for line in ["include", "exclude", "claude", "prelude_x", "EXCLUDE_X"] {
        assert!(!old_name().is_match(line), "{line}");
    }
}

/// An isolated home, config directory and project.
struct World {
    root: tempfile::TempDir,
}

impl World {
    /// A world whose project was initialized with the current names.
    fn initialized() -> Self {
        let world = Self {
            root: tempfile::tempdir().unwrap(),
        };
        fs::create_dir(world.project()).unwrap();
        let init = world.run(&["init", "--type", "rust"]);
        assert!(init.status.success(), "{}", text(&init));
        world
    }

    fn project(&self) -> PathBuf {
        self.root.path().join("project")
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.project().join(rel)
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.path(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn command(&self, program: &str) -> Command {
        let root = self.root.path();
        let mut command = Command::new(program);
        command
            .current_dir(self.project())
            .env_remove("TYPESAFE_API_KEY")
            .env("HOME", root.join("home"))
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_CACHE_HOME", root.join("cache"))
            .env("XDG_DATA_HOME", root.join("data"))
            .env("GIT_CONFIG_GLOBAL", root.join("no-gitconfig"))
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir());
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(env!("CARGO_BIN_EXE_eidetic"))
            .args(args)
            .output()
            .unwrap()
    }
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The help of the command `path` names and of everything below it.
fn check_help(path: &[String], visited: &mut usize) {
    let output = Command::new(env!("CARGO_BIN_EXE_eidetic"))
        .args(path)
        .arg("--help")
        .output()
        .unwrap();
    let help = text(&output);
    assert!(output.status.success(), "{path:?}: {help}");
    assert!(!old_name().is_match(&help), "{path:?}: {help}");
    assert!(help.contains("Usage: eidetic"), "{path:?}: {help}");
    *visited += 1;
    let commands = help
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| line.strip_prefix("  ")?.split(' ').next())
        .filter(|name| !name.is_empty() && *name != "help");
    for name in commands {
        check_help(&[path, &[name.to_string()]].concat(), visited);
    }
}

#[test]
fn help_never_shows_the_old_name() {
    let mut visited = 0;
    check_help(&[], &mut visited);
    assert!(visited > 10, "only {visited} commands were found");
}

/// Renames the state directory as `ude` left it, which is without an ignore file.
fn move_state_to_the_old_name(world: &World) {
    fs::remove_file(world.path(".eidetic/.gitignore")).unwrap();
    fs::rename(world.path(".eidetic"), world.path(".ude")).unwrap();
}

#[test]
fn project_with_the_old_names_keeps_its_state_and_configuration() {
    let world = World::initialized();
    // One edit, so that status has something to report from the recorded state.
    world.write("scripts/hooks/pre-push", "#!/bin/sh\nexit 0\n");
    let state = fs::read(world.path(".eidetic/state.json")).unwrap();
    let expected = world.run(&["sync", "status"]);
    assert_eq!(expected.status.code(), Some(1), "{}", text(&expected));

    move_state_to_the_old_name(&world);
    let status = world.run(&["sync", "status"]);
    assert_eq!(status.status.code(), Some(1));
    assert_eq!(text(&status), text(&expected));
    assert_eq!(fs::read(world.path(".ude/state.json")).unwrap(), state);

    // The old configuration file is read: this one excludes the edited file.
    world.write(".ude.toml", "[sync]\nexclude = [\"scripts/**\"]\n");
    let status = world.run(&["sync", "status"]);
    assert_eq!(status.status.code(), Some(0), "{}", text(&status));

    // A command that saves the state moves it.
    fs::remove_file(world.path(".ude.toml")).unwrap();
    let init = world.run(&["init"]);
    assert!(init.status.success(), "{}", text(&init));
    assert!(text(&init).contains("Moved .ude/state.json to .eidetic/state.json"));
    assert!(!world.path(".ude").exists());
    assert_eq!(
        text(&world.run(&["sync", "status"])),
        text(&expected),
        "the moved state must report the same edit"
    );
}

/// Takes the project back to a setup from before the rename: the old state directory, and
/// ignore rules that name only the old files, in a Git repository.
fn use_old_setup(world: &World) {
    let rules = fs::read_to_string(world.path(".gitignore")).unwrap();
    let old: Vec<_> = rules
        .lines()
        .filter(|rule| !rule.contains("eidetic"))
        .collect();
    assert!(old.contains(&".ude/state.json") && old.contains(&"*.ude-*.bak"));
    world.write(".gitignore", &format!("{}\n", old.join("\n")));
    move_state_to_the_old_name(world);
    let init = world.command("git").args(["init", "-q"]).output().unwrap();
    assert!(init.status.success(), "{}", text(&init));
}

/// What `git add -A` would add below `.eidetic/`.
fn unignored_state(world: &World) -> String {
    let listed = world
        .command("git")
        .args([
            "ls-files",
            "--others",
            "--exclude-standard",
            "--",
            ".eidetic",
        ])
        .output()
        .unwrap();
    assert!(listed.status.success(), "{}", text(&listed));
    text(&listed)
}

#[test]
fn state_stays_ignored_under_ignore_rules_from_before_the_rename() {
    let world = World::initialized();
    use_old_setup(&world);
    world.write("mise.toml", "# local\n");
    // The control: Git does list a file here that nothing ignores.
    world.write(".eidetic/other", "");
    let taken = world.run(&["sync", "resolve", "mise.toml", "--take-template"]);
    assert!(taken.status.success(), "{}", text(&taken));
    assert!(world.path(".eidetic/state.json").exists());
    assert_eq!(unignored_state(&world), ".eidetic/other\n");
    // The backup lies beside the file, so the user has to add its rule.
    assert!(text(&taken).contains("*.eidetic-*.bak"), "{}", text(&taken));
    let doctor = text(&world.run(&["doctor"]));
    assert!(doctor.contains("but not *.eidetic-*.bak"), "{doctor}");

    // A new clone has the old rules and no state to move.
    fs::remove_dir_all(world.path(".eidetic")).unwrap();
    let init = world.run(&["init", "--type", "rust"]);
    assert!(init.status.success(), "{}", text(&init));
    assert!(world.path(".eidetic/state.json").exists());
    assert_eq!(unignored_state(&world), "");
}

#[test]
fn conflicting_state_stops_sync_before_it_opens_the_template_store() {
    let world = World::initialized();
    world.write(".ude/state.json", "{}");
    // A template store of the project's own, where a local push takes its lock.
    fs::create_dir_all(world.path("templates/projects/generic")).unwrap();
    for action in [
        &["push"][..],
        &["push", "--remote", "file:///nonexistent"],
        &["status", "--remote", "file:///nonexistent"],
        &["pull", "--remote", "file:///nonexistent"],
        &["resolve", "mise.toml", "--take-template"],
    ] {
        let output = world.run(&[&["sync"], action].concat());
        assert_eq!(
            output.status.code(),
            Some(2),
            "{action:?}: {}",
            text(&output)
        );
        assert!(
            text(&output).contains("both exist and differ"),
            "{action:?}: {}",
            text(&output)
        );
        assert!(!world.path("templates/.eidetic").exists(), "{action:?}");
        assert!(!world.root.path().join("cache").exists(), "{action:?}");
    }
}

#[test]
fn old_names_are_read_when_they_are_the_only_ones() {
    // The global configuration: this one excludes the edited file.
    let world = World::initialized();
    world.write("scripts/hooks/pre-push", "#!/bin/sh\nexit 0\n");
    assert_eq!(world.run(&["sync", "status"]).status.code(), Some(1));
    let global = world.root.path().join("config/ude/config.toml");
    fs::create_dir_all(global.parent().unwrap()).unwrap();
    fs::write(&global, "[sync]\nexclude = [\"scripts/**\"]\n").unwrap();
    let status = world.run(&["sync", "status"]);
    assert_eq!(status.status.code(), Some(0), "{}", text(&status));

    // The project type recorded in the state. Without it the type is detected as rust.
    fs::remove_dir_all(world.path(".eidetic")).unwrap();
    fs::remove_file(world.path("mise.toml")).unwrap();
    let init = world.run(&["init", "--type", "node"]);
    assert!(init.status.success(), "{}", text(&init));
    move_state_to_the_old_name(&world);
    let status = world.run(&["sync", "status"]);
    assert_eq!(status.status.code(), Some(0), "{}", text(&status));
}

#[cfg(unix)]
#[test]
fn unreadable_old_state_is_not_reported_as_missing() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::initialized();
    move_state_to_the_old_name(&world);
    let directory = world.path(".ude");
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).unwrap();
    // Root can read it anyway.
    let hidden = fs::read(directory.join("state.json")).is_err();
    let marked = world.run(&["sync", "resolve", "mise.toml", "--project-only"]);
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
    if hidden {
        assert_eq!(marked.status.code(), Some(2), "{}", text(&marked));
        assert!(!text(&marked).contains("init first"), "{}", text(&marked));
        assert!(
            text(&marked).contains(".ude/state.json"),
            "{}",
            text(&marked)
        );
    }
}

#[test]
fn messages_name_the_configuration_file_in_use() {
    let world = World::initialized();
    for name in [".eidetic.toml", ".ude.toml"] {
        world.write(name, "[sync]\nauto_pr = true\n");
        let push = text(&world.run(&["sync", "push"]));
        assert!(
            push.contains(&format!("sync.central_repo in {name}")),
            "{push}"
        );
        fs::remove_file(world.path(name)).unwrap();
    }
}

#[test]
fn override_under_either_name_counts() {
    for directory in [".eidetic/overrides", ".ude/overrides"] {
        // Agent rules have their own check, which also withholds them from a push.
        for file in ["mise.toml", ".agents/AGENTS.md"] {
            let world = World::initialized();
            assert!(world.path(file).exists(), "{file}");
            world.write(file, "# local\n");
            assert_eq!(world.run(&["sync", "status"]).status.code(), Some(1));
            world.write(&format!("{directory}/{file}"), "# local\n");
            let status = world.run(&["sync", "status"]);
            assert_eq!(
                status.status.code(),
                Some(0),
                "{directory}/{file}: {}",
                text(&status)
            );
        }
    }
}

#[test]
fn files_that_differ_under_both_names_stop_the_command() {
    let world = World::initialized();
    let config = world.root.path().join("config");
    for (new, old) in [
        (world.path(".eidetic.toml"), world.path(".ude.toml")),
        (
            config.join("eidetic/config.toml"),
            config.join("ude/config.toml"),
        ),
    ] {
        for path in [&new, &old] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "[sync]\nauto_pr = false\n").unwrap();
        }
        let same = world.run(&["sync", "status"]);
        assert_eq!(same.status.code(), Some(0), "{}", text(&same));

        fs::write(&old, "[sync]\nauto_pr = true\n").unwrap();
        let differ = world.run(&["sync", "status"]);
        assert_eq!(differ.status.code(), Some(2), "{}", text(&differ));
        assert!(text(&differ).contains("both exist and differ"));
        fs::remove_file(&old).unwrap();
    }

    let state = fs::read(world.path(".eidetic/state.json")).unwrap();
    world.write(".ude/state.json", "{}");
    for args in [&["init"][..], &["sync", "status"], &["sync", "pull"]] {
        let output = world.run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {}", text(&output));
        assert!(text(&output).contains("both exist and differ"), "{args:?}");
    }
    assert_eq!(fs::read(world.path(".eidetic/state.json")).unwrap(), state);
    assert_eq!(fs::read(world.path(".ude/state.json")).unwrap(), b"{}");
}

#[cfg(unix)]
#[test]
fn container_image_variable_is_read_under_either_name() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::initialized();
    let podman = world.root.path().join("bin/podman");
    fs::create_dir(podman.parent().unwrap()).unwrap();
    fs::write(&podman, "#!/bin/sh\necho \"$@\"\n").unwrap();
    fs::set_permissions(&podman, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        podman.parent().unwrap().display(),
        std::env::var("PATH").unwrap()
    );
    for (new, old, image) in [
        (None, None, Some("rust:")),
        (None, Some("old-image"), Some("old-image")),
        (Some("new-image"), None, Some("new-image")),
        (Some(""), Some("old-image"), Some("old-image")),
        (Some("one-image"), Some("one-image"), Some("one-image")),
        (Some("new-image"), Some("old-image"), None),
    ] {
        let mut command = world.command("bash");
        command
            .arg("scripts/check-in-container.sh")
            .env("PATH", &path)
            .env_remove("EIDETIC_CONTAINER_IMAGE")
            .env_remove("UDE_CONTAINER_IMAGE");
        if let Some(new) = new {
            command.env("EIDETIC_CONTAINER_IMAGE", new);
        }
        if let Some(old) = old {
            command.env("UDE_CONTAINER_IMAGE", old);
        }
        let output = command.output().unwrap();
        assert_eq!(
            output.status.success(),
            image.is_some(),
            "{}",
            text(&output)
        );
        assert!(
            text(&output).contains(image.unwrap_or("differ; unset one")),
            "{}",
            text(&output)
        );
    }
}
