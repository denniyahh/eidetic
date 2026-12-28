pub mod ssh;

use serde::Serialize;
use std::path::{Path, PathBuf};
use which::which;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", content = "message")]
pub enum CheckStatus {
    Pass,
    /// An informational finding that never affects the exit code.
    Info(String),
    Warning(String),
    Fail(String),
    Critical(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditReport {
    pub category: String,
    pub name: String,
    pub status: CheckStatus,
}

impl AuditReport {
    pub fn is_fail(&self) -> bool {
        matches!(self.status, CheckStatus::Fail(_) | CheckStatus::Critical(_))
    }

    pub fn is_critical(&self) -> bool {
        matches!(self.status, CheckStatus::Critical(_))
    }

    pub fn is_warning(&self) -> bool {
        matches!(self.status, CheckStatus::Warning(_))
    }
}

fn tool_status(tool: &str, required: bool, present: bool) -> CheckStatus {
    if present {
        CheckStatus::Pass
    } else if required {
        CheckStatus::Fail(format!("Required tool '{tool}' is missing on PATH"))
    } else {
        CheckStatus::Info(format!("Optional tool '{tool}' not found"))
    }
}

pub struct Auditor {
    #[allow(dead_code)]
    user_home: PathBuf,
    xdg_config: PathBuf,
}

impl Default for Auditor {
    fn default() -> Self {
        Self::new()
    }
}

impl Auditor {
    pub fn new() -> Self {
        let base_dirs = directories::BaseDirs::new();
        let user_home = base_dirs
            .as_ref()
            .map(|b| b.home_dir().to_path_buf())
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string()))
            });
        let xdg_config = base_dirs
            .as_ref()
            .map(|b| b.config_dir().to_path_buf())
            .unwrap_or_else(|| user_home.join(".config"));

        Self {
            user_home,
            xdg_config,
        }
    }

    /// Runs all host-level environment checks
    pub fn audit_host(&self) -> Vec<AuditReport> {
        let mut reports = Vec::new();

        // 1. Toolchain availability
        let required_tools = vec![
            ("git", true),
            ("cargo", false),
            ("zig", false),
            ("gitleaks", false),
            ("mise", false),
            ("podman", false),
        ];

        for (tool, required) in required_tools {
            reports.push(AuditReport {
                category: "Host Toolchains".to_string(),
                name: format!("CLI tool: {tool}"),
                status: tool_status(tool, required, which(tool).is_ok()),
            });
        }

        // 2. SSH allowed_signers
        let selection = configured_signers_file().map(|configured| match configured {
            Some(path) => (path, "Git-configured"),
            None => (self.xdg_config.join("git/allowed_signers"), "XDG baseline"),
        });
        let signers_status = match selection {
            Ok((path, source)) => {
                reports.push(AuditReport {
                    category: "Git & SSH Security".to_string(),
                    name: format!("Allowed SSH Signers path ({source}): {}", path.display()),
                    status: CheckStatus::Pass,
                });
                audit_signers_file(&path)
            }
            Err(error) => CheckStatus::Critical(error),
        };
        reports.push(AuditReport {
            category: "Git & SSH Security".to_string(),
            name: "Allowed SSH Signers file".to_string(),
            status: signers_status,
        });

        // 3. Effective global Git signing format
        reports.push(AuditReport {
            category: "Git & SSH Security".to_string(),
            name: "Global Git SSH Signing Format".to_string(),
            status: match global_git_config("gpg.format", &[]) {
                Ok(Some(value)) if value == b"ssh" => CheckStatus::Pass,
                Ok(_) => CheckStatus::Critical(
                    "Global git gpg.format is not configured to 'ssh'".to_string(),
                ),
                Err(message) => CheckStatus::Critical(message),
            },
        });

        // 4. Effective global Git commit signing
        reports.push(AuditReport {
            category: "Git & SSH Security".to_string(),
            name: "Global Git Commit Signing".to_string(),
            status: match global_git_config("commit.gpgsign", &["--type=bool"]) {
                Ok(Some(value)) if value == b"true" => CheckStatus::Pass,
                Ok(Some(value)) if value == b"false" => CheckStatus::Critical(
                    "Global git commit.gpgsign is not enabled ('true')".to_string(),
                ),
                Ok(None) => {
                    CheckStatus::Critical("Global git commit.gpgsign is not configured".to_string())
                }
                Ok(Some(_)) => CheckStatus::Critical(
                    "Git config commit.gpgsign did not return a valid boolean".to_string(),
                ),
                Err(message) => CheckStatus::Critical(message),
            },
        });

        // 5. Canonical agent rules mesh (~/.config/agents/AGENTS.md)
        let agents_md = self.xdg_config.join("agents/AGENTS.md");
        reports.push(AuditReport {
            category: "AI Agent Governance".to_string(),
            name: "Canonical AGENTS.md".to_string(),
            status: if agents_md.exists() {
                CheckStatus::Pass
            } else {
                CheckStatus::Warning(format!("Missing canonical {}", agents_md.display()))
            },
        });

        reports
    }

    /// Runs all project-level repository checks
    pub fn audit_repo(&self, repo_path: &Path) -> Vec<AuditReport> {
        let mut reports = Vec::new();

        let paths = match RepoPaths::detect(repo_path) {
            Ok(paths) => paths,
            Err(error) => {
                reports.push(AuditReport {
                    category: "Repository Baseline".to_string(),
                    name: "Git Repository".to_string(),
                    status: CheckStatus::Fail(format!(
                        "{} is not a git repository ({error})",
                        repo_path.display()
                    )),
                });
                return reports;
            }
        };
        let toplevel = &paths.toplevel;

        // 1. Check tracked .gitconfig include
        reports.push(AuditReport {
            category: "Repository Baseline".to_string(),
            name: "Tracked .gitconfig Include".to_string(),
            status: include_check_status(&paths),
        });

        // 2. Check core.hooksPath configuration
        reports.push(AuditReport {
            category: "Git Hooks".to_string(),
            name: "Repository core.hooksPath".to_string(),
            status: hooks_path_status(toplevel),
        });

        // 3. Check hooks suite & index execution modes
        let hooks_dir = toplevel.join("scripts/hooks");
        for hook in &["commit-msg", "pre-commit", "pre-push"] {
            let hook_file = hooks_dir.join(hook);
            let disk = hook_disk_status(hook, &hook_file);
            let index = hook_index_modes(toplevel, hook);
            let status = hook_mode_status(hook, disk, &index);
            reports.push(AuditReport {
                category: "Git Hooks".to_string(),
                name: format!("Hook: {hook}"),
                status,
            });
        }

        // 4. Per-machine sync state must not be committed
        reports.push(AuditReport {
            category: "Repository Baseline".to_string(),
            name: format!("Per-machine sync state ({SYNC_STATE_PATH})"),
            status: sync_state_tracking_status(toplevel),
        });

        reports
    }
}

/// Reads hook metadata once and reports whether Unix execute permissions are present.
fn hook_disk_status(hook: &str, hook_file: &Path) -> Result<Option<bool>, CheckStatus> {
    let metadata = match std::fs::metadata(hook_file) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(CheckStatus::Warning(format!(
                "Missing hook: scripts/hooks/{hook}"
            )));
        }
        Err(error) => {
            return Err(CheckStatus::Fail(format!(
                "Could not read scripts/hooks/{hook}: {error}"
            )));
        }
    };
    if !metadata.is_file() {
        return Err(CheckStatus::Warning(format!(
            "Hook 'scripts/hooks/{hook}' is not a regular file"
        )));
    }
    if metadata.len() == 0 {
        return Err(CheckStatus::Warning(format!(
            "Hook 'scripts/hooks/{hook}' is empty (0 bytes)"
        )));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Ok(Some(metadata.permissions().mode() & 0o111 != 0))
    }
    #[cfg(not(unix))]
    Ok(None)
}

#[derive(Debug, PartialEq, Eq)]
struct HookIndexEntry {
    mode: String,
    stage: u8,
}

/// Reads the Git index mode and stage for each entry for the managed hook.
fn hook_index_modes(toplevel: &Path, hook: &str) -> Result<Vec<HookIndexEntry>, String> {
    const LABEL: &str = "git ls-files --stage";
    let path = format!("scripts/hooks/{hook}");
    let mut cmd = std::process::Command::new("git");
    cmd.current_dir(toplevel)
        .args(["ls-files", "--stage", "-z", "--", &path]);
    let out = crate::process::run_bounded(cmd, LABEL, crate::process::LOCAL_TIMEOUT)?;
    if !out.status.success() {
        return Err(format!(
            "{LABEL} exited with {:?}: {}",
            out.status.code(),
            crate::process::stderr_excerpt(&out)
        ));
    }
    parse_hook_index_records(&out.stdout, &path)
}

fn parse_hook_index_records(out: &[u8], path: &str) -> Result<Vec<HookIndexEntry>, String> {
    if out.is_empty() {
        return Ok(Vec::new());
    }

    let malformed = || format!("git ls-files --stage returned malformed index records for {path}");
    let expected = path.as_bytes();
    let records = out.strip_suffix(&[0]).ok_or_else(malformed)?;
    let mut seen = [false; 4];
    let mut entries = Vec::new();
    for record in records.split(|&byte| byte == 0) {
        let tab = record
            .iter()
            .position(|&byte| byte == b'\t')
            .ok_or_else(malformed)?;
        let header = std::str::from_utf8(&record[..tab]).map_err(|_| malformed())?;
        let mut fields = header.split(' ');
        let (Some(mode), Some(oid), Some([stage @ b'0'..=b'3']), None) = (
            fields.next(),
            fields.next(),
            fields.next().map(str::as_bytes),
            fields.next(),
        ) else {
            return Err(malformed());
        };
        if mode.len() != 6
            || !mode.bytes().all(|byte| matches!(byte, b'0'..=b'7'))
            || !matches!(oid.len(), 40 | 64)
            || !oid.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return Err(malformed());
        }

        let indexed_path = &record[tab + 1..];
        if indexed_path != expected {
            // The literal pathspec also selects files below a hook-named directory.
            // Their headers still have to be valid, but their stages do not belong to the hook.
            let descendant = indexed_path
                .strip_prefix(expected)
                .and_then(|suffix| suffix.strip_prefix(b"/"));
            if descendant.is_some_and(|suffix| {
                suffix
                    .split(|&byte| byte == b'/')
                    .all(|part| !matches!(part, b"" | b"." | b".."))
            }) {
                continue;
            }
            return Err(malformed());
        }

        let stage = *stage - b'0';
        if std::mem::replace(&mut seen[usize::from(stage)], true) {
            return Err(malformed());
        }
        entries.push(HookIndexEntry {
            mode: mode.to_owned(),
            stage,
        });
    }
    if seen[0] && entries.len() != 1 {
        return Err(malformed());
    }
    Ok(entries)
}

/// Combines both permission findings or reports an index read error or merge conflict.
fn hook_mode_status(
    hook: &str,
    disk: Result<Option<bool>, CheckStatus>,
    index: &Result<Vec<HookIndexEntry>, String>,
) -> CheckStatus {
    use CheckStatus::{Fail, Pass, Warning};
    let disk = match disk {
        Err(status) => status,
        Ok(Some(false)) => Warning(format!(
            "Hook 'scripts/hooks/{hook}' is not executable on disk (run 'chmod +x scripts/hooks/{hook}')"
        )),
        Ok(_) => Pass,
    };
    let index = match index {
        Err(error) => Fail(format!(
            "Could not read the git index mode of scripts/hooks/{hook}: {error}"
        )),
        Ok(entries) => match entries.as_slice() {
            [] => Pass,
            [entry] if entry.stage != 0 => Warning(format!(
                "Hook 'scripts/hooks/{hook}' has index stage {} (unresolved merge)",
                entry.stage
            )),
            [entry] => match entry.mode.as_str() {
                "100755" => Pass,
                "100644" => Warning(format!(
                    "Hook 'scripts/hooks/{hook}' is tracked with non-executable mode 100644 in git index (run 'git update-index --chmod=+x scripts/hooks/{hook}')"
                )),
                mode => Warning(format!(
                    "Hook 'scripts/hooks/{hook}' has unrecognized git index mode '{mode}'"
                )),
            },
            entries => Warning(format!(
                "Hook 'scripts/hooks/{hook}' has {} index entries (unresolved merge)",
                entries.len()
            )),
        },
    };
    match (disk, index) {
        (Pass, status) | (status, Pass) => status,
        (Fail(disk), Fail(index) | Warning(index)) | (Warning(disk), Fail(index)) => {
            Fail(format!("{disk}; {index}"))
        }
        (Warning(disk), Warning(index)) => Warning(format!("{disk}; {index}")),
        // The disk probe currently returns only Pass, Warning or Fail.
        (disk, _) => disk,
    }
}

/// Project-relative path of Eidetic's per-machine sync ancestor state.
const SYNC_STATE_PATH: &str = crate::names::STATE_FILE;

#[derive(Debug)]
struct RepoPaths {
    toplevel: PathBuf,
    git_dir: PathBuf,
    common_dir: PathBuf,
}

impl RepoPaths {
    /// Discovers the worktree and both Git administration paths in one call.
    fn detect(path: &Path) -> Result<Self, String> {
        const LABEL: &str = "git rev-parse";
        let mut cmd = std::process::Command::new("git");
        cmd.current_dir(path).args([
            "rev-parse",
            "--path-format=absolute",
            "--show-toplevel",
            "--git-dir",
            "--git-common-dir",
        ]);
        let out = crate::process::run_bounded(cmd, LABEL, crate::process::LOCAL_TIMEOUT)?;
        if !out.status.success() {
            return Err(format!(
                "{LABEL} exited with {:?}: {}",
                out.status.code(),
                crate::process::stderr_excerpt(&out)
            ));
        }
        let mut lines = out
            .stdout
            .strip_suffix(b"\n")
            .unwrap_or(&out.stdout)
            .split(|byte| *byte == b'\n');
        let (Some(toplevel), Some(git_dir), Some(common_dir), None) = (
            lines.next().and_then(path_from_git),
            lines.next().and_then(path_from_git),
            lines.next().and_then(path_from_git),
            lines.next(),
        ) else {
            return Err(format!("{LABEL} did not return three repository paths"));
        };
        let paths = Self {
            toplevel,
            git_dir,
            common_dir,
        };
        if [&paths.toplevel, &paths.git_dir, &paths.common_dir]
            .iter()
            .any(|path| !path.is_absolute())
        {
            return Err(format!("{LABEL} returned a relative repository path"));
        }
        Ok(paths)
    }
}

/// Converts a path from Git without replacing filename bytes on Unix.
fn path_from_git(bytes: &[u8]) -> Option<PathBuf> {
    if bytes.is_empty() || bytes.contains(&0) {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        Some(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
    }
    #[cfg(not(unix))]
    std::str::from_utf8(bytes).ok().map(PathBuf::from)
}

const MISSING_ROOT_INCLUDE: &str = "Repository .git/config does not include root .gitconfig (missing 'include.path = ../.gitconfig')";

/// Reads a config value, preserving the bytes Git emitted for a successful query.
fn git_config_value(dir: &Path, args: &[&str], label: &str) -> Result<Option<Vec<u8>>, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.current_dir(dir).args(args);
    let out = crate::process::run_bounded(cmd, label, crate::process::LOCAL_TIMEOUT)?;
    match out.status.code() {
        Some(0) => Ok(Some(out.stdout)),
        Some(1) if out.stdout.is_empty() && out.stderr.is_empty() => Ok(None),
        code => Err(format!(
            "{label} exited with {code:?}: {}",
            crate::process::stderr_excerpt(&out)
        )),
    }
}

/// Parses NUL-delimited origin and value pairs, retaining the file-backed paths.
fn parse_show_origin_z(out: &[u8]) -> Vec<(PathBuf, PathBuf)> {
    let mut fields = out.split(|byte| *byte == 0);
    std::iter::from_fn(|| Some((fields.next()?, fields.next()?)))
        .filter_map(|(origin, value)| {
            let origin = path_from_git(origin.strip_prefix(b"file:")?)?;
            Some((origin, path_from_git(value)?))
        })
        .collect()
}

/// Resolves a relative include against the directory of its defining config file.
fn resolve_include(toplevel: &Path, origin: &Path, value: &Path) -> PathBuf {
    if value.is_absolute() {
        return value.to_path_buf();
    }
    let origin = toplevel.join(origin);
    origin.parent().unwrap_or(toplevel).join(value)
}

/// Reports whether any existing include targets an expected config file.
fn include_status(targets: &[PathBuf], expected: &[PathBuf]) -> CheckStatus {
    if targets.is_empty() {
        return CheckStatus::Warning(MISSING_ROOT_INCLUDE.to_string());
    }
    let expected: Vec<_> = expected
        .iter()
        .filter_map(|path| std::fs::canonicalize(path).ok())
        .filter(|path| path.is_file())
        .collect();
    let mut descriptions = Vec::new();
    for target in targets {
        match std::fs::canonicalize(target) {
            Ok(path) if expected.contains(&path) => return CheckStatus::Pass,
            Ok(path) => descriptions.push(path.display().to_string()),
            Err(_) => descriptions.push(format!("{} (missing)", target.display())),
        }
    }
    CheckStatus::Warning(format!(
        "Repository .git/config does not include root .gitconfig: include.path resolves to {}",
        descriptions.join(", ")
    ))
}

fn include_targets(toplevel: &Path, scope: &str, label: &str) -> Result<Vec<PathBuf>, String> {
    let out = git_config_value(
        toplevel,
        &[
            "config",
            scope,
            "--show-origin",
            "-z",
            "--type=path",
            "--get-all",
            "include.path",
        ],
        label,
    )?;
    Ok(parse_show_origin_z(out.as_deref().unwrap_or(b""))
        .into_iter()
        .map(|(origin, value)| resolve_include(toplevel, &origin, &value))
        .collect())
}

fn include_check_status(paths: &RepoPaths) -> CheckStatus {
    let toplevel = &paths.toplevel;
    let gitconfig = toplevel.join(".gitconfig");
    if !gitconfig.is_file() {
        return CheckStatus::Warning("Missing root .gitconfig template".to_string());
    }
    if std::fs::metadata(&gitconfig).map(|m| m.len()).unwrap_or(0) == 0 {
        return CheckStatus::Warning("Root .gitconfig template is empty (0 bytes)".to_string());
    }
    let mut targets = match include_targets(toplevel, "--local", "git config --local include.path")
    {
        Ok(targets) => targets,
        Err(error) => {
            return CheckStatus::Fail(format!("Could not read include.path: {error}"));
        }
    };
    let use_worktree_config = match git_config_value(
        toplevel,
        &[
            "config",
            "--local",
            "--type=bool",
            "--get",
            "extensions.worktreeConfig",
        ],
        "git config extensions.worktreeConfig",
    ) {
        Ok(value) => value.is_some_and(|value| String::from_utf8_lossy(&value).trim() == "true"),
        Err(error) => {
            return CheckStatus::Fail(format!("Could not read extensions.worktreeConfig: {error}"));
        }
    };
    if use_worktree_config {
        match include_targets(toplevel, "--worktree", "git config --worktree include.path") {
            Ok(worktree_targets) => targets.extend(worktree_targets),
            Err(error) => {
                return CheckStatus::Fail(format!("Could not read include.path: {error}"));
            }
        }
    }

    let mut expected = vec![gitconfig];
    if paths.git_dir != paths.common_dir
        && paths.common_dir.ends_with(".git")
        && let Some(main_worktree) = paths.common_dir.parent()
    {
        expected.push(main_worktree.join(".gitconfig"));
    }
    include_status(&targets, &expected)
}

fn hooks_path_status(dir: &Path) -> CheckStatus {
    let value = match git_config_value(
        dir,
        &[
            "config",
            "--includes",
            "--null",
            "--type=path",
            "--get",
            "core.hooksPath",
        ],
        "git config core.hooksPath",
    ) {
        Ok(Some(value)) => value,
        Ok(None) => {
            return CheckStatus::Warning(
                "Repository core.hooksPath is unset (should be 'scripts/hooks')".to_string(),
            );
        }
        Err(error) => {
            return CheckStatus::Fail(format!("Could not read core.hooksPath: {error}"));
        }
    };
    let Some(value) = value.strip_suffix(&[0]) else {
        return CheckStatus::Fail(
            "Could not read core.hooksPath: Git did not return a NUL-terminated path".to_string(),
        );
    };
    if value.is_empty() {
        return CheckStatus::Warning(
            "Repository core.hooksPath is empty (should be 'scripts/hooks')".to_string(),
        );
    }
    let Some(configured) = path_from_git(value) else {
        return CheckStatus::Fail(
            "Could not read core.hooksPath: Git did not return a valid path".to_string(),
        );
    };

    // Git runs these client-side hooks from the root of a non-bare worktree.
    let selected = dir.join(&configured);
    let intended = dir.join("scripts/hooks");
    if selected == intended
        || std::fs::canonicalize(&selected)
            .ok()
            .zip(std::fs::canonicalize(&intended).ok())
            .is_some_and(|(selected, intended)| selected == intended)
    {
        return CheckStatus::Pass;
    }
    CheckStatus::Warning(format!(
        "Repository core.hooksPath is set to '{}', expected 'scripts/hooks'",
        crate::process::redact_userinfo(&configured.to_string_lossy())
    ))
}

/// Warns when the sync state is tracked by git although the project's ignore rules
/// ignore it: the committed copy makes init on another machine treat every uncommitted
/// managed file as deleted locally. The state's old name is checked too, and so are
/// ignore rules that cover only the old name of the state or of the backups. The warning
/// names the remedy. A failed Git query fails the check.
fn sync_state_tracking_status(repo_path: &Path) -> CheckStatus {
    let legacy = crate::names::LEGACY_STATE_FILE;
    let mut ignored_names = [false; 2];
    for (path, ignored_name) in [SYNC_STATE_PATH, legacy]
        .into_iter()
        .zip(&mut ignored_names)
    {
        let tracked = git_exit_flag(
            repo_path,
            &["ls-files", "--error-unmatch", "--", path],
            "git ls-files --error-unmatch",
        );
        // `--no-index`: without it check-ignore reports every tracked path as not ignored.
        let ignored = git_exit_flag(
            repo_path,
            &["check-ignore", "-q", "--no-index", "--", path],
            "git check-ignore",
        );
        match (tracked, ignored) {
            (Ok(true), Ok(true)) => {
                return CheckStatus::Warning(format!(
                    "{path} is tracked by git but is per-machine sync state that .gitignore ignores; another machine's init would treat uncommitted managed files as deleted (run 'git rm --cached {path}', then commit)"
                ));
            }
            (Err(e), _) | (_, Err(e)) => {
                return CheckStatus::Fail(format!(
                    "Could not check whether {path} is tracked and ignored: {e}"
                ));
            }
            (_, Ok(ignored)) => *ignored_name = ignored,
        }
    }
    let ignored = |path| {
        git_exit_flag(
            repo_path,
            &["check-ignore", "-q", "--no-index", "--", path],
            "git check-ignore",
        )
    };
    let ignored_backups = match (
        ignored(crate::names::BACKUP_EXAMPLE),
        ignored(crate::names::LEGACY_BACKUP_EXAMPLE),
    ) {
        (Ok(current), Ok(old)) => [current, old],
        (Err(e), _) | (_, Err(e)) => {
            return CheckStatus::Fail(format!("Could not check whether backups are ignored: {e}"));
        }
    };
    let missing: Vec<_> = [
        (ignored_names, SYNC_STATE_PATH),
        (ignored_backups, "*.eidetic-*.bak"),
    ]
    .into_iter()
    .filter_map(|(names, new)| (names == [false, true]).then_some(new))
    .collect();
    if missing.is_empty() {
        return CheckStatus::Pass;
    }
    CheckStatus::Warning(format!(
        ".gitignore covers the names from before the rename, but not {} (run 'eidetic sync pull' to update .gitignore, or add what is missing)",
        missing.join(" and ")
    ))
}

/// Runs `git <args>` in `repo_path` through the bounded runner and maps exit 0 to
/// `true` and exit 1 to `false`. Any other outcome is an error naming `label`.
fn git_exit_flag(repo_path: &Path, args: &[&str], label: &str) -> Result<bool, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.current_dir(repo_path).args(args);
    let out = crate::process::run_bounded(cmd, label, crate::process::LOCAL_TIMEOUT)?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        code => Err(format!(
            "{label} exited with {code:?}: {}",
            crate::process::stderr_excerpt(&out)
        )),
    }
}

/// Read one effective global value without exposing config contents in errors.
fn global_git_config(key: &str, options: &[&str]) -> Result<Option<Vec<u8>>, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.args(["config", "--global", "--includes", "--null"])
        .args(options)
        .args(["--get", key]);
    let read_failure = || format!("Failed to read Git config {key}");
    let mut result =
        crate::process::run_bounded(cmd, "read global Git config", crate::process::LOCAL_TIMEOUT)
            .map_err(|_| read_failure())?;

    if result.status.code() == Some(1) && result.stdout.is_empty() && result.stderr.is_empty() {
        return Ok(None);
    }
    if !result.status.success() {
        return Err(read_failure());
    }
    if result.stdout.pop() != Some(0) || result.stdout.contains(&0) {
        return Err(format!(
            "Git config {key} did not return one NUL-terminated value"
        ));
    }
    Ok(Some(result.stdout))
}

fn configured_signers_file() -> Result<Option<PathBuf>, String> {
    const KEY: &str = "gpg.ssh.allowedSignersFile";
    let Some(path) = global_git_config(KEY, &["--type=path"])? else {
        return Ok(None);
    };
    if path.is_empty() {
        return Err(format!("Git config {KEY} did not return a valid path"));
    }
    #[cfg(unix)]
    let path = {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::OsStr::from_bytes(&path)
    };
    #[cfg(not(unix))]
    let path = std::str::from_utf8(&path)
        .map_err(|_| format!("Git config {KEY} did not return a UTF-8 path"))?;
    Ok(Some(PathBuf::from(path)))
}

fn audit_signers_file(path: &Path) -> CheckStatus {
    let content = match std::fs::read(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return CheckStatus::Critical(format!("Missing {}", path.display()));
        }
        Err(error) => {
            return CheckStatus::Critical(format!("Failed to read {}: {error}", path.display()));
        }
    };
    let audit = ssh::audit_allowed_signers(&content);
    if !audit.issues.is_empty() {
        let issues = audit
            .issues
            .iter()
            .map(|issue| format!("line {}: {}", issue.line, issue.error))
            .collect::<Vec<_>>()
            .join("; ");
        CheckStatus::Critical(format!(
            "Allowed signers file '{}' has malformed key lines: {issues}",
            path.display()
        ))
    } else if audit.valid_keys == 0 {
        CheckStatus::Critical(format!(
            "Allowed signers file '{}' contains no authorized key fingerprints",
            path.display()
        ))
    } else {
        CheckStatus::Pass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_hook_mode_status_rows() {
        use CheckStatus::{Fail, Pass, Warning};
        let disk = "Hook 'scripts/hooks/pre-push' is not executable on disk (run 'chmod +x scripts/hooks/pre-push')";
        let index = "Hook 'scripts/hooks/pre-push' is tracked with non-executable mode 100644 in git index (run 'git update-index --chmod=+x scripts/hooks/pre-push')";
        let unknown = "Hook 'scripts/hooks/pre-push' has unrecognized git index mode '120000'";
        let merged = "Hook 'scripts/hooks/pre-push' has 2 index entries (unresolved merge)";
        let unresolved = "Hook 'scripts/hooks/pre-push' has index stage 2 (unresolved merge)";
        let fail =
            "Could not read the git index mode of scripts/hooks/pre-push: fixture index failure";
        let entry = |mode: &str, stage| HookIndexEntry {
            mode: mode.into(),
            stage,
        };
        let cases = [
            (
                Ok(vec![entry("100755", 0)]),
                [Pass, Warning(disk.into()), Pass],
            ),
            (
                Ok(vec![entry("100644", 0)]),
                [
                    Warning(index.into()),
                    Warning(format!("{disk}; {index}")),
                    Warning(index.into()),
                ],
            ),
            (Ok(Vec::new()), [Pass, Warning(disk.into()), Pass]),
            (
                Ok(vec![entry("120000", 0)]),
                [
                    Warning(unknown.into()),
                    Warning(format!("{disk}; {unknown}")),
                    Warning(unknown.into()),
                ],
            ),
            (
                Ok(vec![entry("100755", 2), entry("100644", 3)]),
                [
                    Warning(merged.into()),
                    Warning(format!("{disk}; {merged}")),
                    Warning(merged.into()),
                ],
            ),
            (
                Ok(vec![entry("100755", 2)]),
                [
                    Warning(unresolved.into()),
                    Warning(format!("{disk}; {unresolved}")),
                    Warning(unresolved.into()),
                ],
            ),
            (
                Err("fixture index failure".into()),
                [
                    Fail(fail.into()),
                    Fail(format!("{disk}; {fail}")),
                    Fail(fail.into()),
                ],
            ),
        ];
        for (modes, expectations) in cases {
            for (disk, expected) in [Some(true), Some(false), None]
                .into_iter()
                .zip(expectations)
            {
                assert_eq!(
                    hook_mode_status("pre-push", Ok(disk), &modes),
                    expected,
                    "disk={disk:?}, index={modes:?}"
                );
            }
        }
        for mode in ["160000", "100600"] {
            assert_eq!(
                hook_mode_status("pre-push", Ok(Some(true)), &Ok(vec![entry(mode, 0)])),
                Warning(format!(
                    "Hook 'scripts/hooks/pre-push' has unrecognized git index mode '{mode}'"
                ))
            );
        }

        let disk_failure = || Err(Fail("fixture disk failure".into()));
        assert_eq!(
            hook_mode_status(
                "pre-push",
                disk_failure(),
                &Err("fixture index failure".into())
            ),
            Fail(format!("fixture disk failure; {fail}"))
        );
        assert_eq!(
            hook_mode_status("pre-push", disk_failure(), &Ok(vec![entry("100644", 0)])),
            Fail(format!("fixture disk failure; {index}"))
        );
    }

    #[test]
    fn test_hook_disk_status_rows() {
        let root = tempdir().unwrap();
        let hook = root.path().join("pre-push");
        assert_eq!(
            hook_disk_status("pre-push", &hook),
            Err(CheckStatus::Warning(
                "Missing hook: scripts/hooks/pre-push".into()
            ))
        );
        let scripts = root.path().join("scripts");
        std::fs::create_dir(&scripts).unwrap();
        std::fs::write(scripts.join("hooks"), "fixture is a file").unwrap();
        let status = hook_disk_status("pre-push", &scripts.join("hooks/pre-push"));
        let Err(CheckStatus::Fail(message)) = status else {
            panic!("metadata failure should fail the hook check, got {status:?}");
        };
        assert!(
            message.contains("Could not read scripts/hooks/pre-push"),
            "{message}"
        );

        std::fs::create_dir(&hook).unwrap();
        assert_eq!(
            hook_disk_status("pre-push", &hook),
            Err(CheckStatus::Warning(
                "Hook 'scripts/hooks/pre-push' is not a regular file".into()
            ))
        );
        std::fs::remove_dir(&hook).unwrap();
        std::fs::write(&hook, []).unwrap();
        assert_eq!(
            hook_disk_status("pre-push", &hook),
            Err(CheckStatus::Warning(
                "Hook 'scripts/hooks/pre-push' is empty (0 bytes)".into()
            ))
        );

        std::fs::write(&hook, "synthetic hook file").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for (mode, executable) in [(0o744, true), (0o644, false)] {
                std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(mode)).unwrap();
                assert_eq!(hook_disk_status("pre-push", &hook), Ok(Some(executable)));
            }
        }
        #[cfg(not(unix))]
        assert_eq!(hook_disk_status("pre-push", &hook), Ok(None));
    }

    #[test]
    fn test_hook_index_modes_rows() {
        let repo = git_test_repo();
        std::fs::write(repo.path().join("fixture-global.gitconfig"), []).unwrap();
        let hooks = repo.path().join("scripts/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("pre-commit"), "synthetic hook file").unwrap();
        let path = "scripts/hooks/pre-commit";
        assert!(
            fixture_git(repo.path(), &["add", "--", path])
                .status
                .success()
        );
        for (flag, expected) in [("--chmod=+x", "100755"), ("--chmod=-x", "100644")] {
            assert!(
                fixture_git(repo.path(), &["update-index", flag, "--", path])
                    .status
                    .success()
            );
            assert_eq!(
                hook_index_modes(repo.path(), "pre-commit"),
                Ok(vec![HookIndexEntry {
                    mode: expected.into(),
                    stage: 0
                }])
            );
        }
        assert_eq!(hook_index_modes(repo.path(), "pre-push"), Ok(Vec::new()));
        std::fs::write(repo.path().join(".git/index"), "invalid fixture index").unwrap();
        assert!(hook_index_modes(repo.path(), "pre-commit").is_err());
    }

    #[test]
    fn test_hook_index_records_preserve_stages_and_reject_invalid_output() {
        let path = "scripts/hooks/pre-commit";
        let sha1 = "1".repeat(40);
        let sha256 = "a".repeat(64);
        let row = |mode: &str, oid: &str, stage: &str| format!("{mode} {oid} {stage}\t{path}\0");
        assert_eq!(parse_hook_index_records(b"", path), Ok(Vec::new()));
        for (oid, mode, stage) in [(&sha1, "100755", 0), (&sha256, "100644", 3)] {
            let data = row(mode, oid, &stage.to_string());
            assert_eq!(
                parse_hook_index_records(data.as_bytes(), path),
                Ok(vec![HookIndexEntry {
                    mode: mode.into(),
                    stage
                }])
            );
        }
        let resolved = row("100755", &sha1, "0");
        let unresolved = row("100755", &sha1, "2");
        let descendant = |row: &str, suffix: &str| row.replace(path, &format!("{path}/{suffix}"));
        let nested = descendant(&unresolved, "fixtures/readme.txt");
        let leaf = descendant(&resolved, "readme.txt");
        assert_eq!(
            parse_hook_index_records(format!("{nested}{leaf}").as_bytes(), path),
            Ok(Vec::new())
        );
        assert_eq!(
            parse_hook_index_records(format!("{nested}{resolved}{leaf}").as_bytes(), path),
            Ok(vec![HookIndexEntry {
                mode: "100755".into(),
                stage: 0
            }])
        );
        let mut non_utf8 = resolved.trim_end_matches('\0').as_bytes().to_vec();
        non_utf8.extend_from_slice(b"/fixture-\xff\0");
        assert_eq!(parse_hook_index_records(&non_utf8, path), Ok(Vec::new()));
        let partial = resolved.trim_end_matches('\0').to_owned();
        let malformed = [
            partial,
            format!("{resolved}\0"),
            format!("{unresolved}{unresolved}"),
            format!("{resolved}{unresolved}"),
            resolved.replace(path, "scripts/hooks/pre-push"),
            resolved.replace('\t', " "),
            row("1007550", &sha1, "0"),
            row("10075a", &sha1, "0"),
            row("100755", &sha1[1..], "0"),
            row("100755", &format!("g{}", &sha1[1..]), "0"),
            row("100755", &sha1, "4"),
            row("100755", &sha1, "02"),
            row("100755", &sha1, "0 extra"),
            descendant(&row("100755", &sha1, "4"), "fixture"),
            descendant(&row("10075a", &sha1, "0"), "fixture"),
            nested.trim_end_matches('\0').to_owned(),
            descendant(&resolved, ""),
            descendant(&resolved, "nested//fixture"),
            descendant(&resolved, "./fixture"),
            descendant(&resolved, "../fixture"),
            resolved.replace(path, &format!("{path}-other/fixture")),
        ];
        for record in malformed {
            assert_eq!(
                parse_hook_index_records(record.as_bytes(), path),
                Err(format!(
                    "git ls-files --stage returned malformed index records for {path}"
                ))
            );
        }
        assert!(parse_hook_index_records(b"\xff\tname\0", "name").is_err());
    }

    #[test]
    fn test_hook_metadata_error_is_fail_in_audit_repo() {
        let repo = git_test_repo();
        std::fs::create_dir(repo.path().join("scripts")).unwrap();
        std::fs::write(repo.path().join("scripts/hooks"), "fixture is a file").unwrap();
        let reports = Auditor::new().audit_repo(repo.path());
        let hooks: Vec<_> = reports
            .iter()
            .filter(|report| report.name.starts_with("Hook: "))
            .collect();
        assert_eq!(hooks.len(), 3);
        for report in hooks {
            let CheckStatus::Fail(message) = &report.status else {
                panic!("expected {} to Fail, got {:?}", report.name, report.status);
            };
            let hook = report.name.strip_prefix("Hook: ").unwrap();
            assert!(
                message.contains(&format!("Could not read scripts/hooks/{hook}")),
                "{message}"
            );
        }
    }

    #[test]
    fn test_hook_reports_keep_fixed_order() {
        let repo = git_test_repo();
        let hooks = repo.path().join("scripts/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::write(hooks.join("pre-commit"), "synthetic hook file").unwrap();
        let reports = Auditor::new().audit_repo(repo.path());
        let names: Vec<_> = reports
            .iter()
            .map(|report| report.name.as_str())
            .filter(|name| name.starts_with("Hook: "))
            .collect();
        assert_eq!(
            names,
            ["Hook: commit-msg", "Hook: pre-commit", "Hook: pre-push"]
        );
    }

    #[test]
    fn test_git_config_value_maps_exit_codes() {
        let repo = git_test_repo();
        let local = &["config", "--local", "--get", "fixture.value"];
        assert_eq!(
            git_config_value(repo.path(), local, "fixture config"),
            Ok(None)
        );
        let set = fixture_git(
            repo.path(),
            &["config", "--local", "fixture.value", "value"],
        );
        assert!(set.status.success());
        assert_eq!(
            git_config_value(repo.path(), local, "fixture config"),
            Ok(Some(b"value\n".to_vec()))
        );
        let invalid = gitfile_dir();
        let error = git_config_value(invalid.path(), local, "fixture config").unwrap_err();
        assert!(
            error.contains("fixture config") && error.contains("128"),
            "{error}"
        );

        for (name, contents) in [("left", "one\n"), ("right", "two\n")] {
            std::fs::write(repo.path().join(name), contents).unwrap();
        }
        for (left, streams) in [("left", (true, false)), ("missing", (false, true))] {
            let args = ["diff", "--no-index", "--", left, "right"];
            let out = fixture_git(repo.path(), &args);
            assert_eq!(out.status.code(), Some(1));
            assert_eq!((!out.stdout.is_empty(), !out.stderr.is_empty()), streams);
            let result = git_config_value(repo.path(), &args, "fixture config");
            assert!(
                result.is_err_and(|error| error.contains("fixture config exited with Some(1)")),
                "exit 1 with output must report a failed query"
            );
        }
    }

    #[test]
    fn test_include_check_fails_when_config_cannot_be_read() {
        let invalid = gitfile_dir();
        std::fs::write(
            invalid.path().join(".gitconfig"),
            "[fixture]\n\tactive = true\n",
        )
        .unwrap();
        let paths = RepoPaths {
            toplevel: invalid.path().to_path_buf(),
            git_dir: invalid.path().join(".git"),
            common_dir: invalid.path().join(".git"),
        };
        let status = include_check_status(&paths);
        let CheckStatus::Fail(message) = status else {
            panic!("config read failure should be Fail, got {status:?}");
        };
        assert!(message.contains("Could not read include.path"), "{message}");
        assert!(message.contains("128"), "{message}");

        let repo = git_test_repo();
        std::fs::write(
            repo.path().join(".gitconfig"),
            "[fixture]\n\tactive = true\n",
        )
        .unwrap();
        let set = fixture_git(
            repo.path(),
            &["config", "--local", "include.path", "../.gitconfig"],
        );
        assert!(set.status.success());
        let paths = RepoPaths::detect(repo.path()).unwrap();
        assert_eq!(include_check_status(&paths), CheckStatus::Pass);
    }

    #[test]
    fn test_include_check_reads_config_from_enabled_worktree_scope() {
        let repo = git_test_repo();
        std::fs::write(
            repo.path().join(".gitconfig"),
            "[fixture]\n\tactive = true\n",
        )
        .unwrap();
        let paths = RepoPaths::detect(repo.path()).unwrap();
        assert_eq!(
            include_check_status(&paths),
            CheckStatus::Warning(MISSING_ROOT_INCLUDE.into())
        );

        for args in [
            ["config", "--local", "extensions.worktreeConfig", "true"],
            ["config", "--worktree", "include.path", "../.gitconfig"],
        ] {
            let out = fixture_git(repo.path(), &args);
            assert!(
                out.status.success(),
                "{}",
                crate::process::stderr_excerpt(&out)
            );
        }
        assert_eq!(include_check_status(&paths), CheckStatus::Pass);
    }

    #[test]
    fn test_include_check_accepts_main_config_from_a_linked_worktree() {
        let repo = git_test_repo();
        let config = "[fixture]\n\tactive = true\n";
        std::fs::write(repo.path().join(".gitconfig"), config).unwrap();
        let include = fixture_git(
            repo.path(),
            &["config", "--local", "include.path", "../.gitconfig"],
        );
        assert!(
            include.status.success(),
            "{}",
            crate::process::stderr_excerpt(&include)
        );
        let commit = fixture_git(
            repo.path(),
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.com",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "--allow-empty",
                "-m",
                "fixture",
            ],
        );
        assert!(
            commit.status.success(),
            "{}",
            crate::process::stderr_excerpt(&commit)
        );
        let add = fixture_git(repo.path(), &["worktree", "add", "--detach", "linked"]);
        assert!(
            add.status.success(),
            "{}",
            crate::process::stderr_excerpt(&add)
        );
        let linked = repo.path().join("linked");
        std::fs::write(linked.join(".gitconfig"), config).unwrap();
        let paths = RepoPaths::detect(&linked).unwrap();
        assert_ne!(paths.git_dir, paths.common_dir);
        assert_eq!(include_check_status(&paths), CheckStatus::Pass);

        std::fs::remove_file(repo.path().join(".gitconfig")).unwrap();
        assert!(matches!(
            include_check_status(&paths),
            CheckStatus::Warning(_)
        ));
    }

    #[test]
    fn test_hooks_path_check_fails_when_config_cannot_be_read() {
        let repo = git_test_repo();
        let status = hooks_path_status(&repo.path().join("missing"));
        let CheckStatus::Fail(message) = status else {
            panic!("hooksPath read failure should be Fail, got {status:?}");
        };
        assert!(
            message.contains("Could not read core.hooksPath"),
            "{message}"
        );
        let set = fixture_git(
            repo.path(),
            &["config", "--local", "core.hooksPath", "scripts/hooks"],
        );
        assert!(set.status.success());
        assert_eq!(hooks_path_status(repo.path()), CheckStatus::Pass);
    }

    #[test]
    fn test_sync_state_check_fails_when_git_fails() {
        let invalid = gitfile_dir();
        let status = sync_state_tracking_status(invalid.path());
        let CheckStatus::Fail(message) = status else {
            panic!("sync state read failure should be Fail, got {status:?}");
        };
        assert!(
            message.contains("Could not check whether .eidetic/state.json is tracked and ignored")
        );
        assert!(message.contains("128"), "{message}");
        let repo = git_test_repo();
        assert_eq!(sync_state_tracking_status(repo.path()), CheckStatus::Pass);
    }

    #[test]
    fn test_sync_state_check_warns_when_a_tracked_state_file_is_ignored() {
        let repo = git_test_repo();
        std::fs::create_dir(repo.path().join(".eidetic")).unwrap();
        std::fs::write(repo.path().join(SYNC_STATE_PATH), "{}\n").unwrap();
        let out = fixture_git(repo.path(), &["add", "--", SYNC_STATE_PATH]);
        assert!(
            out.status.success(),
            "{}",
            crate::process::stderr_excerpt(&out)
        );
        assert_eq!(sync_state_tracking_status(repo.path()), CheckStatus::Pass);

        std::fs::write(repo.path().join(".gitignore"), ".eidetic/state.json\n").unwrap();
        let status = sync_state_tracking_status(repo.path());
        assert!(
            matches!(status, CheckStatus::Warning(message) if message.contains("tracked by git") && message.contains(SYNC_STATE_PATH)),
            "expected the warning to identify the tracked sync state"
        );
    }

    #[test]
    fn test_sync_state_check_covers_the_old_name() {
        let legacy = crate::names::LEGACY_STATE_FILE;
        let repo = git_test_repo();
        let ignore = |rules: String| {
            std::fs::write(repo.path().join(".gitignore"), rules).unwrap();
            sync_state_tracking_status(repo.path())
        };
        let status = ignore(format!("{legacy}\n"));
        assert!(
            matches!(&status, CheckStatus::Warning(m) if m.contains("but not .eidetic/state.json")),
            "{status:?}"
        );
        assert_eq!(
            ignore(format!("{legacy}\n{SYNC_STATE_PATH}\n")),
            CheckStatus::Pass
        );
        // The rule for backups under their old name, alone and with the new one.
        let old_backups = crate::names::LEGACY_BACKUP_EXAMPLE
            .replace("x.", "*.")
            .replace("-0", "-*");
        let status = ignore(format!("{legacy}\n{old_backups}\n"));
        assert!(
            matches!(&status, CheckStatus::Warning(m)
                if m.contains("but not .eidetic/state.json and *.eidetic-*.bak")),
            "{status:?}"
        );
        let status = ignore(format!("{old_backups}\n"));
        assert!(
            matches!(&status, CheckStatus::Warning(m) if m.contains("but not *.eidetic-*.bak")),
            "{status:?}"
        );
        assert_eq!(
            ignore(format!(
                "{legacy}\n{SYNC_STATE_PATH}\n{old_backups}\n*.eidetic-*.bak\n"
            )),
            CheckStatus::Pass
        );

        std::fs::create_dir_all(repo.path().join(legacy).parent().unwrap()).unwrap();
        std::fs::write(repo.path().join(legacy), "{}\n").unwrap();
        let out = fixture_git(repo.path(), &["add", "-f", "--", legacy]);
        assert!(out.status.success());
        let status = sync_state_tracking_status(repo.path());
        assert!(
            matches!(&status, CheckStatus::Warning(m) if m.contains(&format!("git rm --cached {legacy}"))),
            "{status:?}"
        );
    }

    #[test]
    fn test_parse_show_origin_z() {
        let pairs = parse_show_origin_z(
            b"file:.git/config\0../.gitconfig\0file:/abs/inc.cfg\0x\0command line:\0ignored\0file:odd\0",
        );
        assert_eq!(
            pairs,
            [
                (PathBuf::from(".git/config"), PathBuf::from("../.gitconfig")),
                (PathBuf::from("/abs/inc.cfg"), PathBuf::from("x")),
            ]
        );
        assert!(parse_show_origin_z(b"").is_empty());
        assert!(parse_show_origin_z(b"command line:\0ignored\0").is_empty());

        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let pairs = parse_show_origin_z(b"file:.git/config\0../config_\xff\0");
            assert_eq!(pairs[0].1.as_os_str().as_bytes(), b"../config_\xff");
        }
    }

    #[test]
    fn test_resolve_include() {
        let temp = tempdir().unwrap();
        let top = temp.path().join("t");
        let main = temp.path().join("m");
        let relative = Path::new("../.gitconfig");
        let absolute = top.join(".gitconfig");
        let origin = Path::new(".git/config");
        assert_eq!(
            resolve_include(&top, origin, relative),
            top.join(".git/../.gitconfig")
        );
        assert_eq!(
            resolve_include(&top, &main.join(".git/config"), relative),
            main.join(".git/../.gitconfig")
        );
        assert_eq!(resolve_include(&top, origin, &absolute), absolute);
    }

    #[test]
    fn test_include_status_rows() {
        let temp = tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir(root.join(".git")).unwrap();
        let expected = root.join(".gitconfig");
        let main = root.join("main.gitconfig");
        let other = root.join("other.gitconfig");
        let missing = root.join("missing.gitconfig");
        for file in [&expected, &main, &other] {
            std::fs::write(file, "[fixture]\n\tactive = true\n").unwrap();
        }
        let accepted = [expected.clone(), main.clone()];
        for path in [&expected, &main, &root.join(".git/../.gitconfig")] {
            assert_eq!(
                include_status(std::slice::from_ref(path), &accepted),
                CheckStatus::Pass
            );
        }
        assert_eq!(
            include_status(&[other.clone(), expected], &accepted),
            CheckStatus::Pass
        );
        for (path, ending) in [
            (root.join(".git/.gitconfig"), ".gitconfig (missing)"),
            (missing, "missing.gitconfig (missing)"),
            (other, "other.gitconfig"),
        ] {
            let CheckStatus::Warning(message) = include_status(&[path], &accepted) else {
                panic!("unexpected success for {ending}");
            };
            assert!(message.ends_with(ending), "{message}");
        }
        assert_eq!(
            include_status(&[], &accepted),
            CheckStatus::Warning("Repository .git/config does not include root .gitconfig (missing 'include.path = ../.gitconfig')".to_string())
        );
    }

    fn fixture_git(dir: &Path, args: &[&str]) -> crate::process::RunOutput {
        let mut cmd = std::process::Command::new("git");
        cmd.current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", dir.join("fixture-global.gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args);
        crate::process::run_bounded(cmd, "fixture git", crate::process::LOCAL_TIMEOUT).unwrap()
    }

    fn git_test_repo() -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        let result = fixture_git(dir.path(), &["init", "-q"]);
        assert!(
            result.status.success(),
            "{}",
            crate::process::stderr_excerpt(&result)
        );
        dir
    }

    fn gitfile_dir() -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        std::fs::write(
            dir.path().join(".git"),
            format!("gitdir: {}\n", dir.path().join("missing").display()),
        )
        .unwrap();
        dir
    }

    #[test]
    fn test_repo_paths_from_rev_parse() {
        let repo = git_test_repo();
        let nested = repo.path().join("nested");
        std::fs::create_dir(&nested).unwrap();
        let paths = RepoPaths::detect(&nested).expect("git discovers the enclosing repository");
        assert_eq!(
            std::fs::canonicalize(paths.toplevel).unwrap(),
            std::fs::canonicalize(repo.path()).unwrap()
        );
        assert!(paths.git_dir.is_absolute());
        assert_eq!(paths.git_dir, paths.common_dir);
        assert!(RepoPaths::detect(&repo.path().join("missing")).is_err());
        assert!(RepoPaths::detect(gitfile_dir().path()).is_err());
    }

    #[test]
    fn test_gitfile_dir_is_not_a_repository() {
        let invalid = gitfile_dir();
        let result = fixture_git(invalid.path(), &["rev-parse", "--git-dir"]);
        assert_eq!(result.status.code(), Some(128));
        let real = git_test_repo();
        let result = fixture_git(real.path(), &["rev-parse", "--git-dir"]);
        assert!(result.status.success());
    }

    #[test]
    fn test_tool_status_rows() {
        let rows = [
            (
                "zig",
                false,
                false,
                CheckStatus::Info("Optional tool 'zig' not found".into()),
            ),
            ("zig", false, true, CheckStatus::Pass),
            (
                "git",
                true,
                false,
                CheckStatus::Fail("Required tool 'git' is missing on PATH".into()),
            ),
            ("git", true, true, CheckStatus::Pass),
        ];
        for (name, required, present, expected) in rows {
            assert_eq!(
                tool_status(name, required, present),
                expected,
                "{name} present={present}"
            );
        }
    }

    #[test]
    fn test_audit_critical_classification() {
        let report = AuditReport {
            category: "Git & SSH Security".to_string(),
            name: "Allowed SSH Signers file".to_string(),
            status: CheckStatus::Critical("Missing allowed_signers".to_string()),
        };
        assert!(report.is_fail());
        assert!(report.is_critical());
        assert!(!report.is_warning());
    }

    #[test]
    fn test_audit_host_missing_allowed_signers_is_critical() {
        let temp = tempdir().unwrap();
        let path = temp.path().join("allowed_signers");
        assert_eq!(
            audit_signers_file(&path),
            CheckStatus::Critical(format!("Missing {}", path.display()))
        );
        std::fs::create_dir(&path).unwrap();
        let CheckStatus::Critical(message) = audit_signers_file(&path) else {
            panic!("an unreadable signer path must be Critical");
        };
        assert!(message.contains("Failed to read"));
    }

    #[test]
    fn test_audit_host_malformed_signer_is_critical_without_key_bytes() {
        use base64ct::{Base64, Encoding};

        let temp = tempdir().unwrap();
        let path = temp.path().join("allowed_signers");
        let mut blob = b"\0\0\0\x0bssh-ed25519\0\0\0\x20".to_vec();
        blob.extend_from_slice(&[7; 32]);
        let body = Base64::encode_string(&blob[..blob.len() - 4]);
        std::fs::write(&path, format!("a@x ssh-ed25519 {body}")).unwrap();
        let CheckStatus::Critical(message) = audit_signers_file(&path) else {
            panic!("a truncated signer must be Critical");
        };
        assert!(message.contains(path.to_str().unwrap()));
        assert!(message.contains("line 1"));
        assert!(!message.contains(&body));

        std::fs::write(
            &path,
            format!("a@x ssh-ed25519 {}", Base64::encode_string(&blob)),
        )
        .unwrap();
        assert_eq!(audit_signers_file(&path), CheckStatus::Pass);
    }
}
