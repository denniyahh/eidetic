//! Stage-then-commit transaction for multi-file writes (SYNC-02, D-05).
//!
//! Every file is first written to a temp file in its target's own directory and
//! validated. Only after all staging succeeded are the temps renamed over their
//! targets. No fsync and no on-disk journal (D-01): a failure during the rename phase
//! can leave a partial update, and the error says how many files were replaced.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Mode for a new hook or script file.
pub const EXECUTABLE_MODE: u32 = 0o755;

/// Mode for a new file that is not a hook or script (fixed, not umask-derived).
pub const REGULAR_MODE: u32 = 0o644;

/// Owner execute bit: an existing hook or script always keeps at least this.
const OWNER_EXEC: u32 = 0o100;

/// Read bits of the owner, group and other classes.
const READ_BITS: u32 = 0o444;

/// Shift that turns a class's read bit into the same class's execute bit.
const READ_TO_EXEC_SHIFT: u32 = 2;

/// Permission and special bits taken over from an existing target.
#[cfg(unix)]
const MODE_BITS: u32 = 0o7777;

/// Whether `rel` is a hook or script path that must stay executable.
fn is_executable_path(rel: &Path) -> bool {
    rel.starts_with("scripts/hooks")
        || rel.starts_with("scratch")
        || rel == Path::new("scripts/check-in-container.sh")
}

/// Mode bits of `target` when it exists as a regular file (a symlink is never followed).
fn existing_file_mode(target: &Path) -> Option<u32> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::symlink_metadata(target)
            .ok()
            .filter(|meta| meta.is_file())
            .map(|meta| meta.permissions().mode() & MODE_BITS)
    }
    #[cfg(not(unix))]
    {
        let _ = target;
        None
    }
}

/// Mode for staging `rel` over `target`.
///
/// An existing file keeps its mode, so a file the user restricted (0o600) stays
/// restricted. An existing hook or script additionally gets an execute bit for every
/// class that can read it plus the owner (0o644 becomes 0o755, 0o700 stays 0o700), so
/// it is never left non-executable and its access is never widened. A new file gets
/// [`EXECUTABLE_MODE`] for a hook or script path and [`REGULAR_MODE`] otherwise.
pub fn file_mode_for(rel: &Path, target: &Path) -> u32 {
    let executable = is_executable_path(rel);
    match existing_file_mode(target) {
        Some(existing) if executable => {
            existing | ((existing & READ_BITS) >> READ_TO_EXEC_SHIFT) | OWNER_EXEC
        }
        Some(existing) => existing,
        None if executable => EXECUTABLE_MODE,
        None => REGULAR_MODE,
    }
}

/// One staged file: its project-relative path, temp file, and any agent precondition.
struct StagedWrite {
    rel: PathBuf,
    temp: tempfile::NamedTempFile,
    guard: Option<super::AgentWriteGuard>,
}

pub(super) struct AppliedWrites {
    pub applied: Vec<PathBuf>,
    pub skipped: Vec<PathBuf>,
}

/// A set of staged file writes under one root, applied together by [`Self::commit`].
///
/// Dropping the transaction without a successful commit deletes every staged temp
/// file and removes the directories staging created (when they are empty), so a
/// staging failure leaves the tree as it was.
pub struct StagedTransaction {
    root: PathBuf,
    writes: Vec<StagedWrite>,
    deletes: Vec<PathBuf>,
    created_dirs: Vec<PathBuf>,
}

impl StagedTransaction {
    /// Starts an empty transaction whose paths are relative to `root`.
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            writes: Vec::new(),
            deletes: Vec::new(),
            created_dirs: Vec::new(),
        }
    }

    /// Stages `bytes` for `rel` with permission bits `mode` (Unix only) without
    /// touching the target. Refuses unsafe paths, symlinked targets or parents, and
    /// targets that are directories. Missing parent directories are created and
    /// recorded so an abort can remove them.
    pub fn stage_write(&mut self, rel: &Path, bytes: &[u8], mode: u32) -> Result<(), String> {
        self.stage_write_with_guard(rel, bytes, mode, None)
    }

    pub(super) fn stage_guarded_write(
        &mut self,
        rel: &Path,
        bytes: &[u8],
        mode: u32,
        guard: super::AgentWriteGuard,
    ) -> Result<(), String> {
        if !guard.matches_staged_bytes(bytes) {
            return Err("Agent-rule stage bytes differ from TypeSafe approval".into());
        }
        self.stage_write_with_guard(rel, bytes, mode, Some(guard))
    }

    fn stage_write_with_guard(
        &mut self,
        rel: &Path,
        bytes: &[u8],
        mode: u32,
        guard: Option<super::AgentWriteGuard>,
    ) -> Result<(), String> {
        let target = super::validate_safe_write_target(&self.root, rel)?;
        if fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_dir()) {
            return Err(format!("Target path is a directory: {}", target.display()));
        }
        let parent = target
            .parent()
            .ok_or_else(|| format!("Target path has no parent: {}", target.display()))?
            .to_path_buf();
        self.create_missing_dirs(&parent)?;
        let stage_err = |e: std::io::Error| format!("Failed to stage {}: {e}", rel.display());
        let mut temp = tempfile::NamedTempFile::new_in(&parent).map_err(stage_err)?;
        temp.write_all(bytes).map_err(stage_err)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            temp.as_file()
                .set_permissions(fs::Permissions::from_mode(mode))
                .map_err(stage_err)?;
        }
        #[cfg(not(unix))]
        let _ = mode;
        self.writes.push(StagedWrite {
            rel: rel.to_path_buf(),
            temp,
            guard,
        });
        Ok(())
    }

    /// Stages the deletion of `rel` without touching it. Refuses unsafe paths, symlinked
    /// parents, and anything that is not a regular file (directories, symlinks, missing
    /// paths). [`Self::commit`] removes staged deletions after all staged writes.
    pub fn stage_delete(&mut self, rel: &Path) -> Result<(), String> {
        let target = super::validate_safe_write_target(&self.root, rel)?;
        let meta = fs::symlink_metadata(&target)
            .map_err(|e| format!("Failed to stage deletion of {}: {e}", rel.display()))?;
        if !meta.is_file() {
            return Err(format!(
                "Refusing to delete {}: not a regular file",
                target.display()
            ));
        }
        self.deletes.push(rel.to_path_buf());
        Ok(())
    }

    /// Creates `dir` and any missing ancestors one level at a time, recording each
    /// directory it created. A path that cannot be inspected is treated as missing;
    /// creating it then reports the real error (for example ENOTDIR under a file).
    fn create_missing_dirs(&mut self, dir: &Path) -> Result<(), String> {
        let mut missing = Vec::new();
        let mut current = Some(dir);
        while let Some(path) = current {
            if fs::symlink_metadata(path).is_ok() {
                break;
            }
            missing.push(path);
            current = path.parent();
        }
        for path in missing.into_iter().rev() {
            fs::create_dir(path)
                .map_err(|e| format!("Failed to create directory {}: {e}", path.display()))?;
            self.created_dirs.push(path.to_path_buf());
        }
        Ok(())
    }

    /// Renames every staged temp over its target, in staging order, re-validating each
    /// target immediately before its rename, then removes every staged deletion the
    /// same way (a deletion target that is already gone counts as removed). Returns the
    /// applied (written) relative paths.
    ///
    /// On an error the temps not yet renamed are deleted; files already renamed or
    /// removed stay so (D-01) and the error names how many writes there were.
    pub fn commit(self) -> Result<Vec<PathBuf>, String> {
        self.commit_for_push().map(|writes| writes.applied)
    }

    pub(super) fn commit_for_push(mut self) -> Result<AppliedWrites, String> {
        let writes = std::mem::take(&mut self.writes);
        let total = writes.len();
        let mut applied = Vec::with_capacity(total);
        let mut skipped = Vec::new();
        for StagedWrite { rel, temp, guard } in writes {
            let replaced = applied.len();
            let target = checked_replacement_target(&self.root, &rel, guard.as_ref()).map_err(|reason| {
                format!(
                    "Refusing to replace {}: {reason} ({replaced} of {total} files were already replaced)",
                    rel.display()
                )
            })?;
            let Some(target) = target else {
                skipped.push(rel);
                continue;
            };
            temp.persist(&target).map_err(|e| {
                format!(
                    "Failed to replace {}: {} ({replaced} of {total} files were already replaced)",
                    rel.display(),
                    e.error
                )
            })?;
            applied.push(rel);
        }
        let total = applied.len();
        for rel in std::mem::take(&mut self.deletes) {
            let target = super::validate_safe_write_target(&self.root, &rel).map_err(|reason| {
                format!(
                    "Refusing to delete {}: {reason} (all {total} writes were applied)",
                    rel.display()
                )
            })?;
            match fs::remove_file(&target) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(format!(
                        "Failed to delete {}: {e} (all {total} writes were applied)",
                        rel.display()
                    ));
                }
            }
        }
        self.created_dirs.clear();
        Ok(AppliedWrites { applied, skipped })
    }
}

fn checked_replacement_target(
    root: &Path,
    rel: &Path,
    guard: Option<&super::AgentWriteGuard>,
) -> Result<Option<PathBuf>, String> {
    let target = super::validate_safe_write_target(root, rel)?;
    // This observation precedes our replacement. An external writer can still
    // change a file between the observation and the rename.
    if let Some(guard) = guard
        && !guard.still_applies(root, &target)?
    {
        return Ok(None);
    }
    Ok(Some(target))
}

#[cfg(test)]
#[test]
fn test_checked_agent_write_keeps_stale_target() {
    let rel = Path::new("fixture-rule.txt");
    let approved = b"Approved fixture original.\n";
    let changed = b"Different fixture original.\n";
    let candidate = b"Approved fixture edit.\n";
    let super::AgentRules::Authorised(approval) =
        super::AgentRules::authorise(approved, candidate, candidate)
    else {
        unreachable!()
    };
    for (original, local, override_path, permitted) in [
        (
            Some(approved.as_slice()),
            Some(candidate.as_slice()),
            None,
            true,
        ),
        (
            Some(changed.as_slice()),
            Some(candidate.as_slice()),
            None,
            false,
        ),
        (None, Some(candidate.as_slice()), None, false),
        (
            Some(approved.as_slice()),
            Some(b"Approved fixture edit.\r\n".as_slice()),
            None,
            false,
        ),
        (Some(approved.as_slice()), None, None, false),
        (
            Some(approved.as_slice()),
            Some(candidate.as_slice()),
            Some(".agents/AGENTS.local.md"),
            false,
        ),
        (
            Some(approved.as_slice()),
            Some(candidate.as_slice()),
            Some(".eidetic/overrides/.agents/AGENTS.md"),
            false,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let target = root.path().join(rel);
        if let Some(original) = original {
            fs::write(&target, original).unwrap();
        }
        let local_path = project.path().join(super::AGENT_RULE_PATH);
        fs::create_dir_all(local_path.parent().unwrap()).unwrap();
        if let Some(local) = local {
            fs::write(&local_path, local).unwrap();
        }
        if let Some(override_path) = override_path {
            let path = project.path().join(override_path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"Inert fixture override.\n").unwrap();
        }
        let guard = super::AgentWriteGuard {
            local_root: project.path().to_path_buf(),
            approval: approval.clone(),
        };
        let decision = checked_replacement_target(root.path(), rel, Some(&guard)).unwrap();
        assert_eq!(
            decision.is_some(),
            permitted,
            "{original:?} {local:?} {override_path:?}"
        );
        assert_eq!(fs::read(&target).ok().as_deref(), original);
    }
}

impl Drop for StagedTransaction {
    /// Deletes staged temps first, then removes the directories this transaction
    /// created, deepest first. A directory that still holds a file stays.
    fn drop(&mut self) {
        self.writes.clear();
        for dir in self.created_dirs.iter().rev() {
            let _ = fs::remove_dir(dir);
        }
    }
}
