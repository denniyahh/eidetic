use super::SyncEngine;
use crate::names;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Record of a file's state at the last successful synchronization or initialization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileStateRecord {
    pub ancestor_hash: String,
    pub last_synced_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ancestor_content: Option<String>,
}

/// Marker for a managed path whose file was deleted while Eidetic tracked it.
///
/// It replaces the path's files record, so a later local re-creation is not mistaken
/// for a new file to publish (SYNC-01). Tombstones have no TTL (D-01).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tombstone {
    /// Fingerprint of the last tracked version (the ancestor at deletion time).
    pub deleted_hash: String,
    /// Seconds since the Unix epoch when the tombstone was written.
    pub deleted_at: Option<String>,
    /// Whether the user chose to keep a local copy as an unmanaged file.
    pub kept_unmanaged: bool,
}

/// An unresolved conflict on a managed path (D-08, D-09).
///
/// Records the upstream version the conflict was detected against, which is what
/// `eidetic sync resolve` resolves against. Kept in its own map (not in the files record)
/// so a conflict on a path with no ancestor record can be recorded too.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConflictRecord {
    /// Upstream fingerprint at detection time; `None` when upstream deleted the file.
    pub upstream_hash: Option<String>,
    /// LF-normalized upstream text at detection time (`None` when deleted or binary).
    pub upstream_content: Option<String>,
    /// Seconds since the Unix epoch when the conflict was (last) detected.
    pub detected_at: Option<String>,
}

/// Project synchronization state persisted in `.eidetic/state.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectState {
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_type: Option<String>,
    pub files: BTreeMap<String, FileStateRecord>,
    /// Paths deleted while tracked, keyed like `files`. A path never has both.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub tombstones: BTreeMap<String, Tombstone>,
    /// Open conflicts, keyed like `files`. Cleared by resolve or convergence.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub conflicts: BTreeMap<String, ConflictRecord>,
    /// Files init kept over the shared template, keyed like `files`: project-only
    /// overrides push never publishes and pull still merges into (D-13).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub project_overrides: BTreeSet<String>,
}

/// Newest `.eidetic/state.json` schema version this build reads and writes.
///
/// Version 3 adds `project_overrides`, the files init kept over the shared template
/// that push never publishes (D-13). The version bump makes an eidetic built before it
/// refuse the file ("written by a newer eidetic") instead of loading it, dropping the
/// override markers and saving it without them. Version 2 records ancestors as
/// [`SyncEngine::fingerprint`] plus LF-normalized content; a version 2 file loads
/// unchanged with no overrides. Version 1 and version 2 files are migrated in memory
/// on load (D-07); the next save writes version 3.
pub const CURRENT_STATE_VERSION: u32 = 3;

/// Schema whose ancestor hashes are raw-byte SHA-256 ([`SyncEngine::compute_hash`])
/// and whose ancestor content is stored verbatim.
const RAW_HASH_STATE_VERSION: u32 = 1;

/// Fingerprint schema without `project_overrides`; its records load unchanged.
const FINGERPRINT_STATE_VERSION: u32 = 2;

/// Location of the state ledger relative to the project root.
pub(crate) const STATE_FILE_REL: &str = names::STATE_FILE;

/// Mode for a newly created `state.json` (an existing file keeps its own mode).
#[cfg(unix)]
const STATE_FILE_MODE: u32 = 0o644;

/// A serialized state written to a temp file in `.eidetic/`, not yet visible as `state.json`.
///
/// [`StagedState::commit`] renames it over `state.json`; dropping it without a commit
/// deletes the temp file and leaves the existing `state.json` untouched.
pub struct StagedState {
    temp: tempfile::NamedTempFile,
    project_dir: PathBuf,
    target: PathBuf,
}

impl StagedState {
    /// Re-validates `.eidetic/state.json` against symlinks and escapes, then atomically
    /// replaces it with the staged content. A state file under its old name is moved to
    /// the new name first, so no moment leaves two that differ.
    pub fn commit(self) -> Result<(), String> {
        super::validate_safe_write_target(&self.project_dir, Path::new(STATE_FILE_REL))?;
        let legacy = super::validate_safe_write_target(
            &self.project_dir,
            Path::new(names::LEGACY_STATE_FILE),
        )?;
        if names::adopt(&self.target, &legacy)? {
            eprintln!(
                "  Moved {} to {STATE_FILE_REL}; add *.eidetic-*.bak to .gitignore if it is missing",
                names::LEGACY_STATE_FILE
            );
        }
        self.temp.persist(&self.target).map_err(|e| {
            format!(
                "Failed to replace state file {}: {}",
                self.target.display(),
                e.error
            )
        })?;
        Ok(())
    }
}

/// Reads the state from `selected`, or from `current` when another command has moved it there
/// since it was selected: a moved state must not read as a missing one.
pub(crate) fn read_or_moved(selected: &Path, current: &Path) -> std::io::Result<String> {
    match fs::read_to_string(selected) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && selected != current => {
            fs::read_to_string(current)
        }
        read => read,
    }
}

/// Creates `.eidetic/.gitignore` when there is none, so that Git leaves out the state, which
/// holds file contents, even when the project's own rules know only its old name.
fn ignore_state_in(eidetic_dir: &Path) -> Result<(), String> {
    let path = eidetic_dir.join(".gitignore");
    if names::present(&path) {
        return Ok(());
    }
    let failed = |e: std::io::Error| format!("Failed to write {}: {e}", path.display());
    // Renamed into place when complete: a later save would trust a partly written file.
    let mut temp = tempfile::NamedTempFile::new_in(eidetic_dir).map_err(failed)?;
    temp.write_all(b"/.gitignore\n/state.json\n/.tmp*\n")
        .map_err(failed)?;
    // A temp file is private, and Git under another user must be able to read the rules.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp.as_file()
            .set_permissions(fs::Permissions::from_mode(STATE_FILE_MODE))
            .map_err(failed)?;
    }
    temp.persist(&path).map_err(|e| failed(e.error))?;
    Ok(())
}

impl Default for ProjectState {
    fn default() -> Self {
        Self {
            version: CURRENT_STATE_VERSION,
            project_type: None,
            files: BTreeMap::new(),
            tombstones: BTreeMap::new(),
            conflicts: BTreeMap::new(),
            project_overrides: BTreeSet::new(),
        }
    }
}

impl ProjectState {
    /// Loads the project state from `<project_dir>/.eidetic/state.json`, or from its old
    /// name when only that exists ([`names::resolve`]).
    ///
    /// A missing file yields the default empty state (first sync of a fresh project).
    /// An unreadable or corrupt file, version 0, or a version newer than
    /// [`CURRENT_STATE_VERSION`] is an error: the file is never reset or rewritten here.
    /// A version 1 or version 2 file is migrated in memory; the next save persists the
    /// result.
    pub fn load_from_dir(project_dir: &Path) -> Result<Self, String> {
        let state_path = Self::path_in_use(project_dir)?;
        let content = match read_or_moved(&state_path, &project_dir.join(STATE_FILE_REL)) {
            Ok(content) => content,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => {
                return Err(format!(
                    "Failed to read state file {}: {e}",
                    state_path.display()
                ));
            }
        };
        let state = serde_json::from_str::<ProjectState>(&content).map_err(|e| {
            format!(
                "State file {} is corrupt ({e}); refusing to reset it. Fix or remove the file, then re-run.",
                state_path.display()
            )
        })?;
        match state.version {
            0 => Err(format!(
                "State file {} has unsupported version 0",
                state_path.display()
            )),
            v if v > CURRENT_STATE_VERSION => Err(format!(
                "State file {} has version {v}, written by a newer eidetic (this build supports up to {CURRENT_STATE_VERSION}); upgrade eidetic",
                state_path.display()
            )),
            RAW_HASH_STATE_VERSION => Ok(state.migrated_from_raw_hashes(project_dir)),
            FINGERPRINT_STATE_VERSION => Ok(Self {
                version: CURRENT_STATE_VERSION,
                ..state
            }),
            _ => Ok(state),
        }
    }

    /// The state file to read: the new name, or the old one when only that exists. An
    /// error when both exist and differ, or when either is or lies below a symlink, which
    /// must not read as a missing file (a fresh, empty state).
    pub fn path_in_use(project_dir: &Path) -> Result<PathBuf, String> {
        let current = project_dir.join(STATE_FILE_REL);
        let legacy = project_dir.join(names::LEGACY_STATE_FILE);
        crate::sync::refuse_symlink_under(project_dir, &current)?;
        crate::sync::refuse_symlink_under(project_dir, &legacy)?;
        names::resolve(&current, &legacy)
    }

    /// Converts a version 1 state to fingerprint semantics (D-07).
    ///
    /// A record with content is re-hashed from it and its content LF-normalized. A
    /// record without content adopts the fingerprint of the local file only when the
    /// file's raw hash equals the recorded one, so nothing genuinely modified reads as
    /// in sync. Keys that are not safe project-relative paths are never read.
    fn migrated_from_raw_hashes(mut self, project_dir: &Path) -> Self {
        for (key, record) in &mut self.files {
            match record.ancestor_content.take() {
                Some(text) => {
                    record.ancestor_hash = SyncEngine::fingerprint(text.as_bytes());
                    record.ancestor_content = Some(SyncEngine::normalize_eol(&text));
                }
                None => {
                    if let Ok(path) = super::validate_safe_write_target(project_dir, Path::new(key))
                        && let Ok(bytes) = fs::read(path)
                        && SyncEngine::compute_hash(&bytes) == record.ancestor_hash
                    {
                        record.ancestor_hash = SyncEngine::fingerprint(&bytes);
                    }
                }
            }
        }
        self.version = CURRENT_STATE_VERSION;
        self
    }

    /// Atomically saves the project state to `<project_dir>/.eidetic/state.json`
    /// ([`Self::stage_to_dir`] followed by [`StagedState::commit`]).
    pub fn save_to_dir(&self, project_dir: &Path) -> Result<(), String> {
        self.stage_to_dir(project_dir)?.commit()
    }

    /// Writes the serialized state to a temp file in `<project_dir>/.eidetic/` without
    /// touching `state.json`. Refuses a symlinked or escaping `.eidetic` / `state.json`
    /// before creating anything. Creates `.eidetic/.gitignore` when there is none, which stays
    /// when the staged state is dropped. The temp file gets the existing `state.json` mode,
    /// or [`STATE_FILE_MODE`] when there is none.
    pub fn stage_to_dir(&self, project_dir: &Path) -> Result<StagedState, String> {
        let target = super::validate_safe_write_target(project_dir, Path::new(STATE_FILE_REL))?;
        let legacy =
            super::validate_safe_write_target(project_dir, Path::new(names::LEGACY_STATE_FILE))?;
        let existing = names::resolve(&target, &legacy)?;
        let eidetic_dir = project_dir.join(".eidetic");
        fs::create_dir_all(&eidetic_dir)
            .map_err(|e| format!("Failed to create .eidetic directory: {e}"))?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize state: {e}"))?;
        let write_err =
            |e: std::io::Error| format!("Failed to stage state file {}: {e}", target.display());
        ignore_state_in(&eidetic_dir)?;
        let mut temp = tempfile::NamedTempFile::new_in(&eidetic_dir).map_err(write_err)?;
        temp.write_all(json.as_bytes()).map_err(write_err)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // The state can move to its new name after `existing` was chosen.
            let metadata = match fs::symlink_metadata(&existing) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => fs::symlink_metadata(&target),
                metadata => metadata,
            };
            let mode = match metadata {
                Ok(meta) => meta.permissions().mode() & 0o7777,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => STATE_FILE_MODE,
                Err(e) => return Err(write_err(e)),
            };
            temp.as_file()
                .set_permissions(fs::Permissions::from_mode(mode))
                .map_err(write_err)?;
        }
        Ok(StagedState {
            temp,
            project_dir: project_dir.to_path_buf(),
            target,
        })
    }

    /// Retrieves the ancestor hash for a given relative path.
    pub fn get_ancestor_hash(&self, rel_path: &Path) -> Option<&str> {
        let key = rel_path.to_string_lossy().to_string();
        self.files.get(&key).map(|r| r.ancestor_hash.as_str())
    }

    /// Retrieves the ancestor content for a given relative path if preserved.
    pub fn get_ancestor_content(&self, rel_path: &Path) -> Option<&str> {
        let key = rel_path.to_string_lossy().to_string();
        self.files
            .get(&key)
            .and_then(|r| r.ancestor_content.as_deref())
    }

    /// Records or updates the ancestor state of a managed file and clears the path's
    /// tombstone, so a files record and a tombstone never coexist (invariant I1).
    pub fn record_file(
        &mut self,
        rel_path: &Path,
        ancestor_hash: String,
        ancestor_content: Option<String>,
    ) {
        self.clear_tombstone(rel_path);
        self.files.insert(
            state_key(rel_path),
            FileStateRecord {
                ancestor_hash,
                last_synced_at: now_timestamp(),
                ancestor_content,
            },
        );
    }

    /// Writes a tombstone for `rel_path` whose last tracked fingerprint was
    /// `deleted_hash`. The caller removes the files record (see [`Self::remove_file`]).
    pub fn record_tombstone(
        &mut self,
        rel_path: &Path,
        deleted_hash: String,
        kept_unmanaged: bool,
    ) {
        self.tombstones.insert(
            state_key(rel_path),
            Tombstone {
                deleted_hash,
                deleted_at: now_timestamp(),
                kept_unmanaged,
            },
        );
    }

    /// The tombstone of `rel_path`, if the path was deleted while tracked.
    pub fn tombstone(&self, rel_path: &Path) -> Option<&Tombstone> {
        self.tombstones.get(&state_key(rel_path))
    }

    /// Removes the tombstone of `rel_path`, if any.
    pub fn clear_tombstone(&mut self, rel_path: &Path) {
        self.tombstones.remove(&state_key(rel_path));
    }

    /// Records an open conflict on `rel_path` detected against the given upstream
    /// version (`None` / `None` when upstream deleted the file), replacing any earlier
    /// record for the path. The files record and tombstone are left untouched.
    pub fn record_conflict(
        &mut self,
        rel_path: &Path,
        upstream_hash: Option<String>,
        upstream_content: Option<String>,
    ) {
        self.conflicts.insert(
            state_key(rel_path),
            ConflictRecord {
                upstream_hash,
                upstream_content,
                detected_at: now_timestamp(),
            },
        );
    }

    /// The open conflict on `rel_path`, if any.
    pub fn conflict(&self, rel_path: &Path) -> Option<&ConflictRecord> {
        self.conflicts.get(&state_key(rel_path))
    }

    /// Removes the open conflict on `rel_path`, if any.
    pub fn clear_conflict(&mut self, rel_path: &Path) {
        self.conflicts.remove(&state_key(rel_path));
    }

    /// Whether `rel_path` has any record: an ancestor, a tombstone or an open conflict.
    pub fn has_record(&self, rel_path: &Path) -> bool {
        let key = state_key(rel_path);
        self.files.contains_key(&key)
            || self.tombstones.contains_key(&key)
            || self.conflicts.contains_key(&key)
    }

    /// Marks `rel_path` as a project-only override: a file that differs from the shared
    /// render and is this project's own, which push never publishes (D-13). Init sets it
    /// for a kept file that differs (D-25); it can also be set by hand. Independent of
    /// the other records.
    pub fn mark_project_override(&mut self, rel_path: &Path) {
        self.project_overrides.insert(state_key(rel_path));
    }

    /// Removes the project-only mark of `rel_path` and returns whether there was one. A
    /// mark lasts only while the file differs from the shared render (D-26).
    pub fn clear_project_override(&mut self, rel_path: &Path) -> bool {
        self.project_overrides.remove(&state_key(rel_path))
    }

    /// Whether `rel_path` is a project-only override (D-13).
    pub fn is_project_override(&self, rel_path: &Path) -> bool {
        self.project_overrides.contains(&state_key(rel_path))
    }

    /// Removes a file record and its project-only mark from tracked state: ending
    /// tracking of a file ends its mark (D-26).
    pub fn remove_file(&mut self, rel_path: &Path) {
        let key = state_key(rel_path);
        self.files.remove(&key);
        self.project_overrides.remove(&key);
    }
}

/// Key of `rel_path` in the `files`, `tombstones` and `conflicts` maps and the
/// `project_overrides` set.
fn state_key(rel_path: &Path) -> String {
    rel_path.to_string_lossy().to_string()
}

/// Seconds since the Unix epoch as a string, or `None` if the clock is before it.
fn now_timestamp() -> Option<String> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_project_state_persistence_roundtrip() {
        let dir = tempdir().unwrap();
        let mut state = ProjectState::default();
        state.record_file(
            Path::new(".gitconfig"),
            "abc123hash".to_string(),
            Some("[core]\n".to_string()),
        );
        state.record_file(Path::new("mise.toml"), "def456hash".to_string(), None);

        state.save_to_dir(dir.path()).unwrap();

        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.version, CURRENT_STATE_VERSION);
        assert_eq!(
            loaded.get_ancestor_hash(Path::new(".gitconfig")),
            Some("abc123hash")
        );
        assert_eq!(
            loaded.get_ancestor_content(Path::new(".gitconfig")),
            Some("[core]\n")
        );
        assert_eq!(
            loaded.get_ancestor_hash(Path::new("mise.toml")),
            Some("def456hash")
        );
        assert_eq!(loaded.get_ancestor_content(Path::new("mise.toml")), None);
        assert_eq!(loaded.get_ancestor_hash(Path::new("nonexistent")), None);
    }

    #[test]
    fn test_project_overrides_roundtrip() {
        let dir = tempdir().unwrap();
        let mut state = ProjectState::default();
        state.record_file(Path::new("mise.toml"), "def456hash".to_string(), None);
        // An empty override set is not serialized: the file is unchanged byte for byte.
        let plain = serde_json::to_string_pretty(&state).unwrap();
        assert!(!plain.contains("project_overrides"), "{plain}");
        state.save_to_dir(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(dir.path().join(STATE_FILE_REL)).unwrap(),
            plain
        );

        state.mark_project_override(Path::new(".gitignore"));
        state.save_to_dir(dir.path()).unwrap();
        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert!(loaded.is_project_override(Path::new(".gitignore")));
        // Negative control: an unmarked path is not an override.
        assert!(!loaded.is_project_override(Path::new("mise.toml")));
        assert_eq!(loaded, state);
    }

    /// D-26, WR-01: ending tracking of a file ends its project-only mark.
    #[test]
    fn test_remove_file_drops_override() {
        let rel = Path::new(".gitconfig");
        let mut state = ProjectState::default();
        state.record_file(rel, "abc123hash".to_string(), None);
        state.mark_project_override(rel);
        state.remove_file(rel);
        assert!(!state.is_project_override(rel), "remove_file kept the mark");

        // Control: removing a different path leaves an unrelated mark in place.
        let mut state = ProjectState::default();
        state.mark_project_override(Path::new(".gitignore"));
        state.remove_file(rel);
        assert!(state.is_project_override(Path::new(".gitignore")));
    }

    #[test]
    fn test_project_state_load_nonexistent_returns_default() {
        let dir = tempdir().unwrap();
        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.version, CURRENT_STATE_VERSION);
        assert!(loaded.files.is_empty());
    }

    /// Writes `content` as `<dir>/.eidetic/state.json` and returns its path.
    fn write_state_file(dir: &Path, content: &[u8]) -> std::path::PathBuf {
        let eidetic_dir = dir.join(".eidetic");
        fs::create_dir_all(&eidetic_dir).unwrap();
        let path = eidetic_dir.join("state.json");
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn test_load_corrupt_state_errors() {
        let dir = tempdir().unwrap();
        let garbage = b"{not json";
        let path = write_state_file(dir.path(), garbage);

        let err = ProjectState::load_from_dir(dir.path())
            .expect_err("a corrupt state.json must not load as empty state");
        assert!(err.contains("corrupt"), "error was: {err}");
        assert!(err.contains("state.json"), "error was: {err}");
        assert_eq!(fs::read(&path).unwrap(), garbage, "state.json was modified");
    }

    #[test]
    fn test_load_unreadable_state_errors() {
        let dir = tempdir().unwrap();
        // A directory in place of the file: the read fails with something other than NotFound.
        fs::create_dir_all(dir.path().join(".eidetic/state.json")).unwrap();

        let err = ProjectState::load_from_dir(dir.path())
            .expect_err("an unreadable state.json must not load as empty state");
        assert!(
            err.contains("Failed to read state file"),
            "error was: {err}"
        );
    }

    #[test]
    fn test_load_future_version_errors() {
        let dir = tempdir().unwrap();
        for version in [CURRENT_STATE_VERSION + 1, 99] {
            let content = format!(r#"{{"version": {version}, "files": {{}}}}"#);
            let path = write_state_file(dir.path(), content.as_bytes());
            let err = ProjectState::load_from_dir(dir.path())
                .expect_err("a state.json from a newer eidetic must be refused");
            assert!(err.contains("newer"), "version {version}: {err}");
            assert!(
                err.contains(&version.to_string()),
                "version {version}: {err}"
            );
            assert_eq!(fs::read(&path).unwrap(), content.as_bytes());
        }

        write_state_file(dir.path(), br#"{"version": 0, "files": {}}"#);
        let err = ProjectState::load_from_dir(dir.path()).expect_err("version 0 must be refused");
        assert!(err.contains("unsupported"), "version 0: {err}");

        // Negative control: the current version loads.
        let current = format!(r#"{{"version": {CURRENT_STATE_VERSION}, "files": {{}}}}"#);
        write_state_file(dir.path(), current.as_bytes());
        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.version, CURRENT_STATE_VERSION);
    }

    #[test]
    fn test_state_v2_loads_as_v3() {
        let dir = tempdir().unwrap();
        let v2 = serde_json::json!({
            "version": 2,
            "project_type": "rust",
            "files": {
                ".gitconfig": {
                    "ancestor_hash": "fp-gitconfig",
                    "last_synced_at": "1700000000",
                    "ancestor_content": "a\n"
                }
            },
            "tombstones": {
                "scripts/hooks/commit-msg": {
                    "deleted_hash": "fp-commit-msg",
                    "deleted_at": "1700000001",
                    "kept_unmanaged": false
                }
            },
            "conflicts": {
                "mise.toml": {
                    "upstream_hash": "fp-up",
                    "upstream_content": "u\n",
                    "detected_at": "1700000002"
                }
            }
        });
        let path = write_state_file(dir.path(), v2.to_string().as_bytes());
        let before = fs::read(&path).unwrap();

        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(
            loaded.version, 3,
            "a version 2 file migrates to version 3 on load"
        );
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "a load rewrote state.json"
        );
        assert_eq!(loaded.project_type.as_deref(), Some("rust"));
        assert_eq!(
            loaded.files.get(".gitconfig"),
            Some(&FileStateRecord {
                ancestor_hash: "fp-gitconfig".to_string(),
                last_synced_at: Some("1700000000".to_string()),
                ancestor_content: Some("a\n".to_string()),
            }),
            "a version 2 files record must load unchanged"
        );
        assert_eq!(
            loaded.tombstones.get("scripts/hooks/commit-msg"),
            Some(&Tombstone {
                deleted_hash: "fp-commit-msg".to_string(),
                deleted_at: Some("1700000001".to_string()),
                kept_unmanaged: false,
            })
        );
        assert_eq!(
            loaded.conflicts.get("mise.toml"),
            Some(&ConflictRecord {
                upstream_hash: Some("fp-up".to_string()),
                upstream_content: Some("u\n".to_string()),
                detected_at: Some("1700000002".to_string()),
            })
        );
        assert!(loaded.project_overrides.is_empty());

        loaded.save_to_dir(dir.path()).unwrap();
        let saved: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(
            saved["version"], 3,
            "the next save writes version 3: {saved}"
        );
        // Negative control: the saved version 3 file loads back as itself.
        let reloaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(reloaded, loaded);
    }

    /// Writes a version 1 state.json holding `(key, ancestor_hash, ancestor_content)` records.
    fn write_v1_state(dir: &Path, records: &[(&str, &str, Option<&str>)]) -> PathBuf {
        let mut files = serde_json::Map::new();
        for (key, hash, content) in records {
            let mut record = serde_json::json!({ "ancestor_hash": hash, "last_synced_at": null });
            if let Some(content) = content {
                record["ancestor_content"] = (*content).into();
            }
            files.insert((*key).to_string(), record);
        }
        let state = serde_json::json!({ "version": 1, "files": files });
        write_state_file(dir, state.to_string().as_bytes())
    }

    #[test]
    fn test_migrate_v1_content_record() {
        let dir = tempdir().unwrap();
        let crlf = "a\r\nb\r\n";
        let old_hash = SyncEngine::compute_hash(crlf.as_bytes());
        let path = write_v1_state(dir.path(), &[(".gitconfig", &old_hash, Some(crlf))]);
        let before = fs::read(&path).unwrap();

        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        let rel = Path::new(".gitconfig");
        assert_eq!(
            loaded.get_ancestor_hash(rel),
            Some(SyncEngine::fingerprint(b"a\nb\n").as_str()),
            "a content record is re-hashed from its stored content"
        );
        assert_eq!(loaded.get_ancestor_content(rel), Some("a\nb\n"));
        assert_eq!(loaded.version, 3);
        assert_eq!(
            fs::read(&path).unwrap(),
            before,
            "a load rewrote state.json"
        );
    }

    #[test]
    fn test_migrate_v1_hash_only_record() {
        let dir = tempdir().unwrap();
        let local = b"a\r\nb\r\n";
        fs::write(dir.path().join(".gitconfig"), local).unwrap();
        let old_hash = SyncEngine::compute_hash(local);
        assert_ne!(old_hash, SyncEngine::fingerprint(local), "precondition");
        write_v1_state(dir.path(), &[(".gitconfig", &old_hash, None)]);

        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        let rel = Path::new(".gitconfig");
        assert_eq!(
            loaded.get_ancestor_hash(rel),
            Some(SyncEngine::fingerprint(local).as_str()),
            "a hash-only record matching the local file adopts its fingerprint"
        );
        assert_eq!(loaded.get_ancestor_content(rel), None);
        assert_eq!(loaded.version, 3);
    }

    #[test]
    fn test_migrate_v1_mismatch_unchanged() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join(".gitconfig"), b"a\r\nb\r\n").unwrap();
        let old_hash = SyncEngine::compute_hash(b"a\r\nedited\r\n");
        write_v1_state(dir.path(), &[(".gitconfig", &old_hash, None)]);

        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(
            loaded.get_ancestor_hash(Path::new(".gitconfig")),
            Some(old_hash.as_str()),
            "a record that does not match the local file must keep its old hash"
        );
        assert_eq!(loaded.version, 3);
    }

    #[test]
    fn test_migrate_v1_unsafe_key_ignored() {
        let root = tempdir().unwrap();
        let project = root.path().join("project");
        fs::create_dir(&project).unwrap();
        // Outside files whose raw hash matches their records: adopting them would mean
        // the migration read outside the project.
        let outside = b"outside\r\n";
        fs::write(root.path().join("outside.txt"), outside).unwrap();
        let outside_hash = SyncEngine::compute_hash(outside);
        let absolute_key = root
            .path()
            .join("outside.txt")
            .to_string_lossy()
            .to_string();
        // Positive control in the same state: a safe key matching its local file migrates.
        let local = b"local\r\n";
        fs::write(project.join("mise.toml"), local).unwrap();
        let local_hash = SyncEngine::compute_hash(local);
        write_v1_state(
            &project,
            &[
                ("../outside.txt", &outside_hash, None),
                (&absolute_key, &outside_hash, None),
                ("mise.toml", &local_hash, None),
            ],
        );

        let loaded = ProjectState::load_from_dir(&project).unwrap();
        assert_eq!(loaded.version, 3);
        for key in ["../outside.txt", absolute_key.as_str()] {
            assert_eq!(
                loaded.get_ancestor_hash(Path::new(key)),
                Some(outside_hash.as_str()),
                "unsafe key {key} must be left unchanged"
            );
        }
        assert_eq!(
            loaded.get_ancestor_hash(Path::new("mise.toml")),
            Some(SyncEngine::fingerprint(local).as_str())
        );
    }

    #[test]
    fn test_conflict_record_roundtrip() {
        let dir = tempdir().unwrap();
        let rel = Path::new(".gitconfig");
        let mut state = ProjectState::default();
        state.record_file(rel, "ancestor".to_string(), Some("a\n".to_string()));
        state.record_conflict(rel, Some("up".to_string()), Some("u\n".to_string()));
        state.record_conflict(Path::new("mise.toml"), None, None);
        state.save_to_dir(dir.path()).unwrap();

        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        let record = loaded.conflict(rel).expect("conflict record persisted");
        assert_eq!(record.upstream_hash.as_deref(), Some("up"));
        assert_eq!(record.upstream_content.as_deref(), Some("u\n"));
        assert!(record.detected_at.is_some());
        let deleted = loaded.conflict(Path::new("mise.toml")).expect("record");
        assert_eq!(
            (&deleted.upstream_hash, &deleted.upstream_content),
            (&None, &None)
        );
        assert_eq!(
            loaded.get_ancestor_hash(rel),
            Some("ancestor"),
            "recording a conflict must not touch the files record"
        );

        let mut cleared = loaded.clone();
        cleared.clear_conflict(rel);
        cleared.clear_conflict(Path::new("mise.toml"));
        assert_eq!(cleared.conflict(rel), None);
        cleared.save_to_dir(dir.path()).unwrap();
        let json = fs::read_to_string(dir.path().join(STATE_FILE_REL)).unwrap();
        assert!(
            !json.contains("conflicts"),
            "an empty map must not be serialized: {json}"
        );
        // Negative control: a state with an open conflict serializes the map.
        loaded.save_to_dir(dir.path()).unwrap();
        let json = fs::read_to_string(dir.path().join(STATE_FILE_REL)).unwrap();
        assert!(json.contains("\"conflicts\""), "{json}");
        // A state file without the key (written before this field existed) loads empty.
        write_state_file(dir.path(), br#"{"version": 2, "files": {}}"#);
        assert!(
            ProjectState::load_from_dir(dir.path())
                .unwrap()
                .conflicts
                .is_empty()
        );
    }

    /// A state with one recorded file whose hash is `hash`.
    fn state_with(hash: &str) -> ProjectState {
        let mut state = ProjectState::default();
        state.record_file(Path::new("mise.toml"), hash.to_string(), None);
        state
    }

    /// Names in `dir` that start with `.tmp` (NamedTempFile's prefix).
    fn tmp_entries(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.starts_with(".tmp"))
            .collect()
    }

    #[test]
    fn test_state_save_atomic() {
        let dir = tempdir().unwrap();
        state_with("old").save_to_dir(dir.path()).unwrap();
        let state_path = dir.path().join(".eidetic/state.json");
        let before = fs::read(&state_path).unwrap();

        // Staged but never committed (a crash before commit): the old file is untouched.
        let staged = state_with("new").stage_to_dir(dir.path()).unwrap();
        drop(staged);
        assert_eq!(
            fs::read(&state_path).unwrap(),
            before,
            "an uncommitted staged state replaced state.json"
        );
        assert!(
            tmp_entries(&dir.path().join(".eidetic")).is_empty(),
            "a dropped staged state left a temp file"
        );

        // Negative control: committing replaces the file with the new state.
        state_with("new")
            .stage_to_dir(dir.path())
            .unwrap()
            .commit()
            .unwrap();
        let loaded = ProjectState::load_from_dir(dir.path()).unwrap();
        assert_eq!(
            loaded.get_ancestor_hash(Path::new("mise.toml")),
            Some("new")
        );
        assert!(tmp_entries(&dir.path().join(".eidetic")).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn test_state_save_mode() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempdir().unwrap();
        let state_path = dir.path().join(".eidetic/state.json");
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;

        state_with("a").save_to_dir(dir.path()).unwrap();
        assert_ne!(
            mode(&state_path),
            0o600,
            "new state.json kept the tempfile mode"
        );
        assert_eq!(mode(&state_path), 0o644);

        fs::set_permissions(&state_path, fs::Permissions::from_mode(0o640)).unwrap();
        state_with("b").save_to_dir(dir.path()).unwrap();
        assert_eq!(
            mode(&state_path),
            0o640,
            "existing state.json mode not kept"
        );
    }

    /// Writes `state` under the old name and returns the old and new paths.
    fn legacy_state(project: &Path, state: &ProjectState) -> (PathBuf, PathBuf) {
        let legacy = project.join(names::LEGACY_STATE_FILE);
        fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        fs::write(&legacy, serde_json::to_string_pretty(state).unwrap()).unwrap();
        (legacy, project.join(STATE_FILE_REL))
    }

    #[test]
    fn test_state_under_the_old_name_loads_and_moves_on_save() {
        let project = tempdir().unwrap();
        let old = state_with("old");
        let (legacy, current) = legacy_state(project.path(), &old);
        assert_eq!(ProjectState::load_from_dir(project.path()).unwrap(), old);
        assert!(legacy.exists(), "a load must not move the file");

        // A stage that is dropped leaves the old file as it was.
        drop(state_with("new").stage_to_dir(project.path()).unwrap());
        assert!(legacy.exists() && !current.exists());

        state_with("new").save_to_dir(project.path()).unwrap();
        assert!(!legacy.exists() && !legacy.parent().unwrap().exists());
        let loaded = ProjectState::load_from_dir(project.path()).unwrap();
        assert_eq!(loaded, state_with("new"));
    }

    #[cfg(unix)]
    #[test]
    fn test_state_move_keeps_the_mode_and_other_old_files() {
        use std::os::unix::fs::PermissionsExt;
        let project = tempdir().unwrap();
        let (legacy, current) = legacy_state(project.path(), &state_with("old"));
        fs::set_permissions(&legacy, fs::Permissions::from_mode(0o600)).unwrap();
        let kept = legacy.with_file_name("overrides");
        fs::create_dir(&kept).unwrap();
        state_with("new").save_to_dir(project.path()).unwrap();
        let mode = fs::metadata(&current).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        assert!(kept.is_dir() && !legacy.exists());
    }

    #[test]
    fn test_state_moved_while_it_is_read_is_not_a_missing_one() {
        let project = tempdir().unwrap();
        legacy_state(project.path(), &state_with("old"));
        let current = project.path().join(STATE_FILE_REL);
        let selected = ProjectState::path_in_use(project.path()).unwrap();
        assert_ne!(selected, current);
        // Another command saves between the choice of the path and the read.
        state_with("new").save_to_dir(project.path()).unwrap();
        assert!(fs::read_to_string(&selected).is_err());
        assert_eq!(
            read_or_moved(&selected, &current).unwrap(),
            fs::read_to_string(&current).unwrap()
        );
        // Without a file under either name the state is missing.
        fs::remove_file(&current).unwrap();
        let missing = read_or_moved(&selected, &current).unwrap_err();
        assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    fn test_saving_keeps_an_ignore_file_that_exists() {
        let project = tempdir().unwrap();
        let ignore = project.path().join(".eidetic/.gitignore");
        state_with("new").save_to_dir(project.path()).unwrap();
        assert!(fs::read_to_string(&ignore).unwrap().contains("/state.json"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // Readable by Git under another user, whatever the umask is.
            let mode = fs::metadata(&ignore).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, STATE_FILE_MODE);
        }
        fs::write(&ignore, "mine\n").unwrap();
        state_with("new").save_to_dir(project.path()).unwrap();
        assert_eq!(fs::read_to_string(&ignore).unwrap(), "mine\n");
    }

    #[test]
    fn test_state_under_both_names_must_match() {
        let project = tempdir().unwrap();
        let (legacy, current) = legacy_state(project.path(), &state_with("old"));
        fs::create_dir_all(current.parent().unwrap()).unwrap();
        fs::write(&current, "{}").unwrap();
        let before = fs::read(&legacy).unwrap();
        for error in [
            ProjectState::load_from_dir(project.path()).unwrap_err(),
            state_with("new").save_to_dir(project.path()).unwrap_err(),
        ] {
            assert!(error.contains("both exist and differ"), "{error}");
        }
        assert_eq!(fs::read(&legacy).unwrap(), before);
        assert_eq!(fs::read(&current).unwrap(), b"{}");

        // Identical copies are not a conflict, and a save leaves only the new name.
        fs::write(&current, &before).unwrap();
        assert_eq!(
            ProjectState::load_from_dir(project.path()).unwrap(),
            state_with("old")
        );
        state_with("new").save_to_dir(project.path()).unwrap();
        assert!(!legacy.exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_state_refuses_a_symlinked_old_directory() {
        let project = tempdir().unwrap();
        let outside = tempdir().unwrap();
        let (legacy, _) = legacy_state(outside.path(), &state_with("old"));
        let link = project.path().join(names::LEGACY_STATE_FILE);
        std::os::unix::fs::symlink(legacy.parent().unwrap(), link.parent().unwrap()).unwrap();
        assert!(ProjectState::load_from_dir(project.path()).is_err());
        assert!(state_with("new").save_to_dir(project.path()).is_err());
        assert!(legacy.exists());
    }

    #[cfg(unix)]
    #[test]
    fn test_state_save_refuses_symlinked_eidetic_dir() {
        use std::os::unix::fs::symlink;

        // Case A, stage time: `.eidetic` is a symlink to a directory outside the project.
        let project = tempdir().unwrap();
        let outside = tempdir().unwrap();
        symlink(outside.path(), project.path().join(".eidetic")).unwrap();

        let err = state_with("a")
            .save_to_dir(project.path())
            .expect_err("save_to_dir wrote through a symlinked .eidetic");
        assert!(
            err.contains(".eidetic"),
            "error does not name the path: {err}"
        );
        let err = state_with("a")
            .stage_to_dir(project.path())
            .err()
            .expect("stage_to_dir accepted a symlinked .eidetic");
        assert!(
            err.contains(".eidetic"),
            "error does not name the path: {err}"
        );
        assert!(!outside.path().join("state.json").exists());
        assert!(tmp_entries(outside.path()).is_empty());

        // Case B, commit time: state.json becomes a symlink after staging.
        let project = tempdir().unwrap();
        let outside = tempdir().unwrap();
        state_with("old").save_to_dir(project.path()).unwrap();
        let victim = outside.path().join("victim.json");
        fs::write(&victim, b"outside").unwrap();
        let staged = state_with("new").stage_to_dir(project.path()).unwrap();
        let state_path = project.path().join(".eidetic/state.json");
        fs::remove_file(&state_path).unwrap();
        symlink(&victim, &state_path).unwrap();

        let err = staged
            .commit()
            .expect_err("commit replaced a symlinked state.json");
        assert!(
            err.contains("state.json"),
            "error does not name the symlink: {err}"
        );
        assert!(
            fs::symlink_metadata(&state_path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read(&victim).unwrap(), b"outside");

        // Negative control: a regular `.eidetic` saves and holds the new state.
        let project = tempdir().unwrap();
        state_with("new").save_to_dir(project.path()).unwrap();
        let loaded = ProjectState::load_from_dir(project.path()).unwrap();
        assert_eq!(
            loaded.get_ancestor_hash(Path::new("mise.toml")),
            Some("new")
        );
    }
}
