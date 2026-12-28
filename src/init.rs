//! Two-phase `eidetic init` (TMPL-02; D-07, D-08, D-10): [`plan_init`] does every read,
//! render and refusal with no write, then [`apply_init_plan`] makes the backups, creates
//! the directories and stages every managed write through one [`StagedTransaction`].
//! A failure before the commit leaves the project as it was.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::sync::staging::{StagedTransaction, file_mode_for};
use crate::{sync, template};

/// The managed paths init sets up, in the order it plans, backs up and stages them.
pub const MANAGED_RELS: [&str; 11] = [
    ".gitconfig",
    ".gitignore",
    "scripts/hooks/commit-msg",
    "scripts/hooks/pre-commit",
    "scripts/hooks/pre-push",
    "scripts/check-in-container.sh",
    "scratch/check-publish-boundary.sh",
    "scratch/new-worktree.sh",
    "scratch/sync-personal-env.sh",
    "mise.toml",
    ".agents/AGENTS.md",
];

/// The directory of the managed git hooks.
const HOOKS_DIR: &str = "scripts/hooks";

/// Directories init creates even when it writes nothing into them.
const SCAFFOLD_DIRS: [&str; 4] = ["scripts/hooks", "scratch", ".agents", "scripts"];

/// The MemPalace stage file init renders with `--mempalace`.
const MEMPALACE_STAGE: &str = ".planning/.mempalace-stage/mempalace.yaml";

/// Its template below the template root.
const MEMPALACE_TEMPLATE: &str = "projects/agents/mempalace.yaml.jinja";

/// The Graphify root marker init writes with `--graphify`.
const GRAPHIFY_ROOT: &str = "graphify-out/.graphify_root";

/// Marker of the Graphify block in a kept `.gitignore`.
const GRAPHIFY_MARKER: &[u8] = b"graphify-out/*";

/// The block init appends to a kept `.gitignore` that lacks [`GRAPHIFY_MARKER`].
const GRAPHIFY_BLOCK: &str = "\n# Generated knowledge graphs / reports (allowlist pattern)\ngraphify-out/*\n!graphify-out/graph.json\n!graphify-out/manifest.json\n";

/// Seconds in a UTC day.
const SECS_PER_DAY: u64 = 86_400;

/// Highest collision suffix tried for backups that share one stamp (`-1` .. `-99`).
const MAX_BACKUP_SUFFIX: u32 = 99;

/// Mode of a backup whose original is not a readable regular file.
#[cfg(unix)]
const DEFAULT_BACKUP_MODE: u32 = 0o600;

/// The proleptic Gregorian (year, month, day) of `days` since 1970-01-01, by Howard
/// Hinnant's `civil_from_days` (no time crate in the tree; RESEARCH Don't Hand-Roll).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// `unix_secs` as a UTC `YYYYMMDDTHHMMSSZ` stamp for backup names (D-08).
pub fn utc_backup_stamp(unix_secs: u64) -> String {
    let (year, month, day) = civil_from_days(unix_secs / SECS_PER_DAY);
    let secs = unix_secs % SECS_PER_DAY;
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        secs / 3_600,
        secs % 3_600 / 60,
        secs % 60
    )
}

/// Permission bits for a backup of `original`: the original's own, so a restricted file
/// stays restricted.
#[cfg(unix)]
fn backup_mode(original: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    fs::symlink_metadata(original)
        .ok()
        .filter(|meta| meta.is_file())
        .map_or(DEFAULT_BACKUP_MODE, |meta| {
            meta.permissions().mode() & 0o777
        })
}

/// Copies `bytes` (the current content of `rel` under `project`) to a new backup
/// `<rel>.eidetic-<stamp>.bak` beside it and returns the backup's project-relative path.
///
/// An existing backup is never overwritten: the file is created with `create_new`, and
/// when the name is taken the next of `-1` .. `-99` is tried. A symlinked target or
/// parent is refused. The backup gets the original file's permission bits.
pub fn create_backup(
    project: &Path,
    rel: &Path,
    bytes: &[u8],
    stamp: &str,
) -> Result<PathBuf, String> {
    let name = rel
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("Cannot back up {}: no file name", rel.display()))?;
    #[cfg(unix)]
    let mode = backup_mode(&project.join(rel));
    for suffix in 0..=MAX_BACKUP_SUFFIX {
        let file_name = if suffix == 0 {
            format!("{name}.eidetic-{stamp}.bak")
        } else {
            format!("{name}.eidetic-{stamp}-{suffix}.bak")
        };
        let backup_rel = rel.with_file_name(file_name);
        let target = project.join(&backup_rel);
        crate::sync::refuse_symlink_under(project, &target)
            .map_err(|e| format!("Cannot back up {}: {e}", rel.display()))?;
        let failed = |e: std::io::Error| {
            format!(
                "Cannot back up {} to {}: {e}",
                rel.display(),
                backup_rel.display()
            )
        };
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(DEFAULT_BACKUP_MODE);
        }
        let mut out = match options.open(&target) {
            Ok(out) => out,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(failed(e)),
        };
        let written = out.write_all(bytes);
        #[cfg(unix)]
        let written = written.and_then(|()| {
            use std::os::unix::fs::PermissionsExt;
            out.set_permissions(fs::Permissions::from_mode(mode))
        });
        if let Err(e) = written {
            drop(out);
            let _ = fs::remove_file(&target);
            return Err(failed(e));
        }
        return Ok(backup_rel);
    }
    Err(format!(
        "Cannot back up {}: {MAX_BACKUP_SUFFIX} backups with stamp {stamp} already exist",
        rel.display()
    ))
}

/// What init does with one path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitAction {
    /// A managed file with a state record: sync owns it, init neither writes nor backs
    /// it up (D-07).
    Skip,
    /// A managed file git tracks and state does not: kept as committed.
    KeepCommitted,
    /// A pre-existing, uncommitted `.gitignore`: kept, never backed up (D-08). `append`
    /// holds its full new content when the Graphify block is appended.
    KeepGitignore { append: Option<Vec<u8>> },
    /// Write `bytes`: the target is absent, or already holds exactly these bytes.
    Write { bytes: Vec<u8> },
    /// Copy `original` (the current content) to a backup, then write `bytes` (D-08).
    BackupThenWrite { original: Vec<u8>, bytes: Vec<u8> },
    /// An existing file with no template: the user's own, recorded unmanaged.
    KeepUnmanaged,
    /// Create the directory.
    CreateDir,
}

/// A state record init saves for a managed path with no prior record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitRecord {
    /// The ancestor init wrote or would have written.
    Ancestor {
        hash: String,
        content: Option<String>,
    },
    /// A kept tombstone (`kept_unmanaged`) with the file's current fingerprint.
    Unmanaged { hash: String },
}

/// What init reports after it applied a plan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InitReport {
    /// Committed managed files init kept, in managed-path order.
    pub kept_committed: Vec<PathBuf>,
    /// The kept committed files with no template (left unmanaged).
    pub unmanaged_kept: Vec<PathBuf>,
    /// Existing uncommitted files with no template (left unmanaged).
    pub unmanaged_local: Vec<PathBuf>,
    /// Tracked files that are missing, with what sync sees for each (D-15).
    pub missing: Vec<(PathBuf, Option<sync::SyncStatus>)>,
    /// Recorded files whose project-only mark this init cleared because their bytes
    /// match the render again (D-26), in managed-path order.
    pub cleared_overrides: Vec<PathBuf>,
}

/// An explicit `--type` that differs from the recorded type (D-12 WR-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeChange {
    /// The recorded type.
    pub from: String,
    /// The type this init renders and records.
    pub to: String,
    /// Recorded managed files whose template renders differently for the two types, in
    /// managed-path order. Init does not write them (D-07); `eidetic sync pull` applies them.
    pub files: Vec<PathBuf>,
}

/// Every action, record and report line of one init, computed with no write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitPlan {
    /// Actions in order: scaffold directories, managed paths, then the optional files.
    pub actions: Vec<(PathBuf, InitAction)>,
    /// The prior state with the rendered project type, before [`Self::records`].
    pub state: sync::ProjectState,
    /// State records to add, in managed-path order.
    pub records: Vec<(PathBuf, InitRecord)>,
    /// The stamp every backup of this run carries.
    pub backup_stamp: String,
    pub report: InitReport,
    /// Set when an explicit `--type` changes the recorded type.
    pub type_change: Option<TypeChange>,
    /// Managed hooks this plan does not write that exist as regular files without the
    /// owner execute bit; apply restores their mode only (D-12 IN-01).
    pub restore_exec: Vec<PathBuf>,
}

impl InitPlan {
    /// The managed paths this plan backs up before writing, in order.
    pub fn backups(&self) -> impl Iterator<Item = &Path> {
        self.actions.iter().filter_map(|(rel, action)| {
            matches!(action, InitAction::BackupThenWrite { .. }).then_some(rel.as_path())
        })
    }

    /// File names of the hooks below [`HOOKS_DIR`] this plan writes. A recorded, kept
    /// or skipped hook is never listed (D-12 WR-03).
    pub fn written_hooks(&self) -> Vec<&str> {
        self.actions
            .iter()
            .filter(|(rel, action)| {
                rel.parent() == Some(Path::new(HOOKS_DIR))
                    && matches!(
                        action,
                        InitAction::Write { .. } | InitAction::BackupThenWrite { .. }
                    )
            })
            .filter_map(|(rel, _)| rel.file_name()?.to_str())
            .collect()
    }

    /// The state init saves: [`Self::state`] with [`Self::records`] applied.
    fn final_state(&self) -> sync::ProjectState {
        let mut state = self.state.clone();
        for (rel, record) in &self.records {
            match record {
                InitRecord::Ancestor { hash, content } => {
                    state.record_file(rel, hash.clone(), content.clone());
                }
                InitRecord::Unmanaged { hash } => state.record_tombstone(rel, hash.clone(), true),
            }
        }
        state
    }
}

/// What the Init arm has already resolved before planning.
pub struct InitInputs<'a> {
    pub project: &'a Path,
    pub prior_state: &'a sync::ProjectState,
    pub ctx: &'a template::TemplateContext,
    pub renderer: &'a template::TemplateRenderer,
    pub template_root: &'a Path,
    pub mempalace: bool,
    pub graphify: bool,
    /// One stamp per run, from [`utc_backup_stamp`].
    pub backup_stamp: &'a str,
    /// The `--type` given on the command line, if any.
    pub explicit_type: Option<&'a str>,
}

/// What [`apply_init_plan`] did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApplyReport {
    /// (managed path, its backup), both project-relative, in the order made.
    pub backups: Vec<(PathBuf, PathBuf)>,
}

fn ancestor_record(bytes: &[u8]) -> InitRecord {
    InitRecord::Ancestor {
        hash: sync::SyncEngine::fingerprint(bytes),
        content: std::str::from_utf8(bytes)
            .ok()
            .map(sync::SyncEngine::normalize_eol),
    }
}

/// Whether a file init keeps is this project's own rather than the shared template:
/// it has no template, or its bytes differ from what init would have written (D-25).
/// The comparison uses [`sync::SyncEngine::fingerprint`], the CRLF-insensitive hash
/// scan compares: status reads a CRLF-only difference as In Sync, so such a file has
/// not been kept over the template and is no override.
fn kept_differs(kept: &[u8], template: Option<&[u8]>) -> bool {
    template.is_none_or(|template| {
        sync::SyncEngine::fingerprint(kept) != sync::SyncEngine::fingerprint(template)
    })
}

fn unmanaged_record(bytes: &[u8]) -> InitRecord {
    InitRecord::Unmanaged {
        hash: sync::SyncEngine::fingerprint(bytes),
    }
}

/// Whether `path` is a regular file (not a symlink) without the owner execute bit.
#[cfg(unix)]
fn lacks_owner_exec(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::symlink_metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o100 == 0)
}

/// No execute bits to restore off Unix.
#[cfg(not(unix))]
fn lacks_owner_exec(_path: &Path) -> bool {
    false
}

/// `<rel>.eidetic-<stamp>.bak`, the first backup name tried for `rel`.
fn first_backup_rel(rel: &Path, stamp: &str) -> PathBuf {
    let name = rel.file_name().unwrap_or_default().to_string_lossy();
    rel.with_file_name(format!("{name}.eidetic-{stamp}.bak"))
}

/// The error for a file init must write whose template does not exist (D-10).
fn missing_template(root: &Path, template: &Path, rel: &Path) -> String {
    format!(
        "missing required template {} for {}",
        crate::shared_template_path(root, template).display(),
        rel.display()
    )
}

/// Plans init with no write (D-10): the committed-file check, the symlink checks over
/// every path init may create or write (backup targets included), every template
/// read and render for a file init writes or keeps, the reads of kept files, the
/// existing `.gitignore` and files it would replace, and the missing-tracked scan.
///
/// A managed path is skipped when recorded (D-07), kept when committed or when it is
/// an existing `.gitignore`, kept unmanaged when it exists with no template, written
/// when absent or identical, and backed up then written when it differs (D-08). A
/// file init must write whose template is missing is an error. A kept file (committed,
/// or the existing `.gitignore`) is marked a project-only override only when it
/// differs from the render or has no template (D-25): a fresh clone's committed files
/// that equal the render stay publishable.
pub fn plan_init(inputs: &InitInputs) -> Result<InitPlan, String> {
    let InitInputs {
        project,
        prior_state,
        ctx,
        renderer,
        template_root: root,
        ..
    } = *inputs;
    let rels: Vec<PathBuf> = MANAGED_RELS.iter().map(PathBuf::from).collect();
    // A managed file with no record that git already tracks is kept as committed (a
    // fresh clone has no state.json, which is per machine). A project directory that
    // does not exist yet holds nothing git could track.
    let committed = if fs::symlink_metadata(project).is_ok() {
        crate::committed_paths(project, &rels)?
    } else {
        std::collections::HashSet::new()
    };
    let kept_committed: Vec<&PathBuf> = rels
        .iter()
        .filter(|rel| {
            !prior_state.has_record(rel)
                && committed.contains(*rel)
                && fs::symlink_metadata(project.join(rel)).is_ok()
        })
        .collect();

    // Init writes only inside the project: a symlinked destination, or a symlinked
    // directory on the way to one, would be written through. A one-time check, not
    // race-safe; staging re-checks each target before its rename.
    let mut targets: Vec<PathBuf> = SCAFFOLD_DIRS.iter().map(PathBuf::from).collect();
    for rel in rels
        .iter()
        .filter(|rel| !prior_state.has_record(rel) && !kept_committed.contains(rel))
    {
        targets.push(rel.clone());
        targets.push(first_backup_rel(rel, inputs.backup_stamp));
    }
    if inputs.mempalace {
        targets.push(PathBuf::from(MEMPALACE_STAGE));
    }
    if inputs.graphify {
        targets.push(PathBuf::from(GRAPHIFY_ROOT));
    }
    for rel in &targets {
        sync::refuse_symlink_under(project, &project.join(rel))?;
    }

    let mut actions: Vec<(PathBuf, InitAction)> = SCAFFOLD_DIRS
        .iter()
        .map(|dir| (PathBuf::from(dir), InitAction::CreateDir))
        .collect();
    let mut records = Vec::new();
    let mut report = InitReport::default();
    // Kept paths that are this project's own (D-25), marked as overrides below.
    let mut overrides: Vec<PathBuf> = Vec::new();
    for rel in &rels {
        if prior_state.has_record(rel) {
            actions.push((rel.clone(), InitAction::Skip));
            continue;
        }
        let target = project.join(rel);
        // What init writes, or records as the ancestor of a kept file (CR-03).
        let template = crate::kept_ancestor(renderer, Some(root), rel, ctx)?;
        if kept_committed.contains(&rel) {
            report.kept_committed.push(rel.clone());
            // The kept bytes decide whether the file is an override, so an unreadable
            // one stops init in the pre-flight rather than lose that marker (D-10).
            let kept = fs::read(&target)
                .map_err(|e| format!("Cannot read committed {}: {e}", rel.display()))?;
            if kept_differs(&kept, template.as_deref()) {
                overrides.push(rel.clone());
            }
            match template {
                Some(bytes) => records.push((rel.clone(), ancestor_record(&bytes))),
                // No template: a fresh clone cannot tell a template deleted upstream
                // from one that never existed, so the file is left unmanaged (a kept
                // tombstone).
                None => {
                    records.push((rel.clone(), unmanaged_record(&kept)));
                    report.unmanaged_kept.push(rel.clone());
                }
            }
            actions.push((rel.clone(), InitAction::KeepCommitted));
            continue;
        }
        if rel.as_path() == Path::new(".gitignore") && target.exists() {
            // Opaque bytes: a non-UTF-8 file is appended to, and an unreadable one stops
            // init instead of being replaced by the block alone.
            let existing =
                fs::read(&target).map_err(|e| format!("Cannot read existing .gitignore: {e}"))?;
            let append = (!existing
                .windows(GRAPHIFY_MARKER.len())
                .any(|window| window == GRAPHIFY_MARKER))
            .then(|| {
                let mut updated = existing.clone();
                if !updated.ends_with(b"\n") {
                    updated.push(b'\n');
                }
                updated.extend_from_slice(GRAPHIFY_BLOCK.as_bytes());
                updated
            });
            // The template is the ancestor, so kept rules read as a local edit; with no
            // template an uncommitted kept .gitignore records nothing.
            // What init leaves on disk is an override only when it differs from the
            // render or has no template (D-25): a template-absent .gitignore stays
            // marked, so push never creates the shared template from it.
            let kept = append.as_deref().unwrap_or(&existing);
            if kept_differs(kept, template.as_deref()) {
                overrides.push(rel.clone());
            }
            if let Some(bytes) = template {
                records.push((rel.clone(), ancestor_record(&bytes)));
            }
            actions.push((rel.clone(), InitAction::KeepGitignore { append }));
            continue;
        }
        let local = match fs::read(&target) {
            Ok(bytes) => Some(bytes),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                None
            }
            Err(e) => return Err(format!("cannot read {}: {e}", rel.display())),
        };
        let action = match (template, local) {
            (None, Some(bytes)) => {
                records.push((rel.clone(), unmanaged_record(&bytes)));
                report.unmanaged_local.push(rel.clone());
                InitAction::KeepUnmanaged
            }
            (None, None) => {
                let template = sync::map_to_upstream(root, rel).unwrap_or_else(|| root.join(rel));
                return Err(missing_template(root, &template, rel));
            }
            (Some(bytes), local) => {
                records.push((rel.clone(), ancestor_record(&bytes)));
                match local {
                    Some(original) if original != bytes => {
                        InitAction::BackupThenWrite { original, bytes }
                    }
                    _ => InitAction::Write { bytes },
                }
            }
        };
        actions.push((rel.clone(), action));
    }

    if inputs.mempalace {
        let template = root.join(MEMPALACE_TEMPLATE);
        let rel = PathBuf::from(MEMPALACE_STAGE);
        let rendered = crate::rendered_template(renderer, root, &template, ctx)?
            .ok_or_else(|| missing_template(root, &template, &rel))?;
        actions.push((
            rel,
            InitAction::Write {
                bytes: rendered.into_bytes(),
            },
        ));
    }
    if inputs.graphify {
        actions.push((
            PathBuf::from(GRAPHIFY_ROOT),
            InitAction::Write {
                bytes: b".\n".to_vec(),
            },
        ));
    }

    // A tracked file that is missing stays missing (D-15); what sync sees for each
    // decides what push will do with it, so the comparison is part of the pre-flight.
    let missing = crate::missing_tracked_files(project, prior_state, &rels);
    let scanned = if missing.is_empty() {
        Vec::new()
    } else {
        sync::SyncEngine::new()
            .scan_project(project, root, Some(ctx))
            .map_err(|e| format!("could not compare missing files with their templates: {e}"))?
    };
    report.missing = missing
        .into_iter()
        .map(|rel| {
            let status = scanned
                .iter()
                .find(|state| state.relative_path == rel)
                .map(|state| state.status.clone());
            (rel, status)
        })
        .collect();

    // A managed hook init does not write keeps its content, but one that lost its execute
    // bit gets it back: git skips a non-executable hook, which silently disables it
    // (D-12 IN-01). Hooks init writes take their mode from staging.
    let restore_exec: Vec<PathBuf> = actions
        .iter()
        .filter(|(rel, action)| {
            rel.parent() == Some(Path::new(HOOKS_DIR))
                && !matches!(
                    action,
                    InitAction::Write { .. } | InitAction::BackupThenWrite { .. }
                )
                && lacks_owner_exec(&project.join(rel))
        })
        .map(|(rel, _)| rel.clone())
        .collect();
    for rel in &restore_exec {
        sync::refuse_symlink_under(project, &project.join(rel))?;
    }

    // An explicit --type that changes the recorded type leaves every recorded file to
    // pull (D-07), so list the ones whose render differs between the two types: each is
    // rendered for the recorded type and for the new one, with the same context
    // otherwise (D-12 WR-02).
    let type_change = match (inputs.explicit_type, prior_state.project_type.as_deref()) {
        (Some(_), Some(from)) if from != ctx.project_type => {
            let mut from_ctx = ctx.clone();
            from_ctx.project_type = from.to_string();
            let mut files = Vec::new();
            for rel in rels.iter().filter(|rel| prior_state.has_record(rel)) {
                let old = crate::kept_ancestor(renderer, Some(root), rel, &from_ctx)?;
                let new = crate::kept_ancestor(renderer, Some(root), rel, ctx)?;
                if old != new {
                    files.push(rel.clone());
                }
            }
            Some(TypeChange {
                from: from.to_string(),
                to: ctx.project_type.clone(),
                files,
            })
        }
        _ => None,
    };

    let mut state = prior_state.clone();
    // The type that was rendered: "generic" resolves to a detected type, and sync must
    // render the same one or mise.toml reads as changed upstream.
    state.project_type = Some(ctx.project_type.clone());
    // A kept file that differs from the render, or has no template, is this project's
    // own: push never publishes it (D-13, D-25). Pull still merges into it. A kept file
    // equal to the render is not marked, so it publishes like any other.
    for rel in &overrides {
        state.mark_project_override(rel);
    }
    // A mark lasts only while the file differs from the shared render (D-26): clear
    // the mark of a recorded file whose bytes match the render again. A file that is
    // absent, unreadable or not a regular file, a missing template, or a failed render
    // keeps the mark, the conservative state; status reports a render failure. Re-init
    // still writes nothing for a recorded file.
    for rel in rels
        .iter()
        .filter(|rel| prior_state.has_record(rel) && prior_state.is_project_override(rel))
    {
        let path = project.join(rel);
        if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        let Ok(local) = fs::read(&path) else {
            continue;
        };
        let Ok(Some(template)) = crate::kept_ancestor(renderer, Some(root), rel, ctx) else {
            continue;
        };
        if !kept_differs(&local, Some(&template)) {
            state.clear_project_override(rel);
            report.cleared_overrides.push(rel.clone());
        }
    }
    Ok(InitPlan {
        actions,
        state,
        records,
        backup_stamp: inputs.backup_stamp.to_string(),
        report,
        type_change,
        restore_exec,
    })
}

/// `path` when it is a directory, else its nearest ancestor that is one (`.` when none
/// is): a directory init can run read-only git lookups from before it creates `path`.
pub fn nearest_existing_dir(path: &Path) -> PathBuf {
    path.ancestors()
        .find(|dir| !dir.as_os_str().is_empty() && dir.is_dir())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Creates `dir` and its missing ancestors one level at a time, appending each
/// directory it created to `created`.
fn create_missing_dirs(dir: &Path, created: &mut Vec<PathBuf>) -> Result<(), String> {
    let missing: Vec<&Path> = dir
        .ancestors()
        .take_while(|path| fs::symlink_metadata(path).is_err())
        .collect();
    for path in missing.into_iter().rev() {
        fs::create_dir(path)
            .map_err(|e| format!("Failed to create directory {}: {e}", path.display()))?;
        created.push(path.to_path_buf());
    }
    Ok(())
}

/// Removes this run's backups and directories (deepest first); best effort, used only
/// on a failure before the commit.
fn roll_back(project: &Path, backups: &[(PathBuf, PathBuf)], created_dirs: &[PathBuf]) {
    for dir in created_dirs.iter().rev() {
        let _ = fs::remove_dir(dir);
    }
    for (_, backup) in backups {
        let _ = fs::remove_file(project.join(backup));
    }
}

/// Applies `plan` to `project`: the backups first, in managed-path order, before any
/// directory or write (each sits beside an existing file); then the project and
/// scaffold directories; then every write staged through one [`StagedTransaction`]
/// and committed together; then the git settings and `state.json`.
///
/// A failed backup removes the backups made before it. A failure while creating
/// directories or staging drops the transaction and removes this run's directories
/// and backups, so the tree is as it was. A failed commit keeps the backups: they may
/// hold the only copy of a file the commit already replaced.
pub fn apply_init_plan(project: &Path, plan: &InitPlan) -> Result<ApplyReport, String> {
    let mut backups: Vec<(PathBuf, PathBuf)> = Vec::new();
    for (rel, action) in &plan.actions {
        if let InitAction::BackupThenWrite { original, .. } = action {
            match create_backup(project, rel, original, &plan.backup_stamp) {
                Ok(backup) => backups.push((rel.clone(), backup)),
                Err(e) => {
                    roll_back(project, &backups, &[]);
                    return Err(e);
                }
            }
        }
    }

    let mut created_dirs: Vec<PathBuf> = Vec::new();
    let staged = (|| {
        create_missing_dirs(project, &mut created_dirs).map_err(|e| {
            format!(
                "Failed to create project directory {}: {e}",
                project.display()
            )
        })?;
        for (rel, action) in &plan.actions {
            if *action == InitAction::CreateDir {
                create_missing_dirs(&project.join(rel), &mut created_dirs)?;
            }
        }
        let mut transaction = StagedTransaction::new(project);
        for (rel, action) in &plan.actions {
            let bytes = match action {
                InitAction::Write { bytes } | InitAction::BackupThenWrite { bytes, .. } => bytes,
                InitAction::KeepGitignore {
                    append: Some(bytes),
                } => bytes,
                _ => continue,
            };
            let mode = file_mode_for(rel, &project.join(rel));
            transaction.stage_write(rel, bytes, mode)?;
        }
        Ok::<_, String>(transaction)
    })();
    let transaction = match staged {
        Ok(transaction) => transaction,
        Err(e) => {
            roll_back(project, &backups, &created_dirs);
            return Err(e);
        }
    };
    transaction.commit()?;

    // Mode only (D-12 IN-01): never a rewrite and never a git call. A path that is no
    // longer a regular file since planning is left alone.
    #[cfg(unix)]
    for rel in &plan.restore_exec {
        use std::os::unix::fs::PermissionsExt;
        let target = project.join(rel);
        if !fs::symlink_metadata(&target).is_ok_and(|meta| meta.is_file()) {
            continue;
        }
        let mode = file_mode_for(rel, &target);
        fs::set_permissions(&target, fs::Permissions::from_mode(mode)).map_err(|e| {
            format!(
                "Failed to restore the executable bit of {}: {e}",
                rel.display()
            )
        })?;
    }

    // Git settings after the baseline files exist and before state is saved. Only the
    // hooks written above are registered in the index (D-12 WR-03).
    if project.join(".git").exists() {
        crate::register_init_git_config(project, &plan.written_hooks())?;
    }
    // Without state.json the unmanaged markers are lost and push would treat a user's
    // own file as publishable.
    plan.final_state()
        .save_to_dir(project)
        .map_err(|e| format!("cannot persist .eidetic/state.json: {e}"))?;
    Ok(ApplyReport { backups })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Every file and directory under `root` with each file's bytes.
    fn listing(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
        walkdir::WalkDir::new(root)
            .sort_by_file_name()
            .into_iter()
            .map(|entry| {
                let entry = entry.unwrap();
                let bytes = entry
                    .file_type()
                    .is_file()
                    .then(|| fs::read(entry.path()).unwrap());
                (
                    entry.path().strip_prefix(root).unwrap().to_path_buf(),
                    bytes,
                )
            })
            .collect()
    }

    /// A copy of this repository's `templates/` under `dest`.
    fn copy_templates(dest: &Path) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        for entry in walkdir::WalkDir::new(&source) {
            let entry = entry.unwrap();
            let target = dest.join(entry.path().strip_prefix(&source).unwrap());
            if entry.file_type().is_dir() {
                fs::create_dir_all(&target).unwrap();
            } else {
                fs::copy(entry.path(), &target).unwrap();
            }
        }
    }

    fn action_for<'p>(plan: &'p InitPlan, rel: &str) -> &'p InitAction {
        &plan
            .actions
            .iter()
            .find(|(path, _)| path == Path::new(rel))
            .unwrap_or_else(|| panic!("no action for {rel}"))
            .1
    }

    #[test]
    fn test_plan_init_classifies_paths() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("templates");
        copy_templates(&root);
        fs::remove_file(root.join("projects/generic/container/check-in-container.sh")).unwrap();
        let project = temp.path().join("project");
        fs::create_dir_all(project.join("scripts")).unwrap();
        let fixture_roots = template::ContextRoots {
            home: temp.path().join("home").to_string_lossy().into_owned(),
            xdg_config: temp.path().join("config").to_string_lossy().into_owned(),
            xdg_data: temp.path().join("data").to_string_lossy().into_owned(),
        };
        let ctx = template::TemplateContext::build(
            &project,
            &fixture_roots,
            "project",
            "rust",
            std::collections::BTreeMap::new(),
        );
        let renderer = template::TemplateRenderer::new();
        let gitconfig = crate::kept_ancestor(&renderer, Some(&root), Path::new(".gitconfig"), &ctx)
            .unwrap()
            .unwrap();
        fs::write(project.join(".gitconfig"), &gitconfig).unwrap();
        fs::write(project.join(".gitignore"), "secrets/\n").unwrap();
        fs::write(project.join("mise.toml"), "custom\n").unwrap();
        fs::write(project.join("scripts/check-in-container.sh"), "#!/bin/sh\n").unwrap();
        let mut prior = sync::ProjectState::default();
        prior.record_file(
            Path::new("scripts/hooks/pre-push"),
            sync::SyncEngine::fingerprint(b"recorded\n"),
            None,
        );
        let inputs = InitInputs {
            project: &project,
            prior_state: &prior,
            ctx: &ctx,
            renderer: &renderer,
            template_root: &root,
            mempalace: true,
            graphify: true,
            backup_stamp: "20000229T000000Z",
            explicit_type: Some("rust"),
        };

        let before = listing(&project);
        let plan = plan_init(&inputs).unwrap();
        let again = plan_init(&inputs).unwrap();
        assert_eq!(plan, again, "planning twice gives the same plan");
        assert_eq!(listing(&project), before, "the planner writes nothing");

        assert!(matches!(
            action_for(&plan, "scripts/hooks/commit-msg"),
            InitAction::Write { .. }
        ));
        assert!(matches!(
            action_for(&plan, "mise.toml"),
            InitAction::BackupThenWrite { original, .. } if original == b"custom\n"
        ));
        assert_eq!(
            action_for(&plan, ".gitconfig"),
            &InitAction::Write { bytes: gitconfig }
        );
        assert!(matches!(
            action_for(&plan, ".gitignore"),
            InitAction::KeepGitignore { append: Some(_) }
        ));
        assert_eq!(
            action_for(&plan, "scripts/hooks/pre-push"),
            &InitAction::Skip
        );
        assert_eq!(
            action_for(&plan, "scripts/check-in-container.sh"),
            &InitAction::KeepUnmanaged
        );
        assert_eq!(action_for(&plan, "scripts"), &InitAction::CreateDir);
        assert_eq!(plan.backups().collect::<Vec<_>>(), [Path::new("mise.toml")]);
        assert_eq!(
            plan.report.unmanaged_local,
            [PathBuf::from("scripts/check-in-container.sh")]
        );

        // Control (removes the difference): mise.toml holding the render needs no backup.
        let InitAction::BackupThenWrite { bytes, .. } = action_for(&plan, "mise.toml") else {
            unreachable!()
        };
        fs::write(project.join("mise.toml"), bytes).unwrap();
        let identical = plan_init(&inputs).unwrap();
        assert!(matches!(
            action_for(&identical, "mise.toml"),
            InitAction::Write { .. }
        ));
        assert_eq!(identical.backups().count(), 0);
    }

    /// A context for `project_type` with fixture home and XDG roots under `temp`.
    fn fixture_ctx(temp: &Path, project: &Path, project_type: &str) -> template::TemplateContext {
        let roots = template::ContextRoots {
            home: temp.join("home").to_string_lossy().into_owned(),
            xdg_config: temp.join("config").to_string_lossy().into_owned(),
            xdg_data: temp.join("data").to_string_lossy().into_owned(),
        };
        template::TemplateContext::build(
            project,
            &roots,
            "project",
            project_type,
            std::collections::BTreeMap::new(),
        )
    }

    #[test]
    fn test_type_change_lists_only_changed_renders() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("templates");
        copy_templates(&root);
        let project = temp.path().join("project");
        fs::create_dir_all(&project).unwrap();
        let rust = fixture_ctx(temp.path(), &project, "rust");
        let node = fixture_ctx(temp.path(), &project, "node");
        let renderer = template::TemplateRenderer::new();
        let mut prior = sync::ProjectState::default();
        for rel in ["mise.toml", ".gitconfig"] {
            let bytes = crate::kept_ancestor(&renderer, Some(&root), Path::new(rel), &rust)
                .unwrap()
                .unwrap();
            fs::write(project.join(rel), &bytes).unwrap();
            prior.record_file(Path::new(rel), sync::SyncEngine::fingerprint(&bytes), None);
        }
        prior.project_type = Some("rust".to_string());
        let inputs = |ctx, explicit_type| InitInputs {
            project: &project,
            prior_state: &prior,
            ctx,
            renderer: &renderer,
            template_root: &root,
            mempalace: false,
            graphify: false,
            backup_stamp: "20000229T000000Z",
            explicit_type,
        };

        let plan = plan_init(&inputs(&node, Some("node"))).unwrap();
        assert_eq!(
            plan.type_change,
            Some(TypeChange {
                from: "rust".to_string(),
                to: "node".to_string(),
                files: vec![PathBuf::from("mise.toml")],
            }),
            ".gitconfig renders the same for both types"
        );
        assert_eq!(action_for(&plan, "mise.toml"), &InitAction::Skip);

        // Negative control (removes the difference): the recorded type again.
        let same = plan_init(&inputs(&rust, Some("rust"))).unwrap();
        assert_eq!(same.type_change, None);
    }

    #[test]
    fn test_kept_differs_rows() {
        let template: &[u8] = b"line one\nline two\n";
        for (kept, template, expected, row) in [
            (template, Some(template), false, "identical bytes"),
            (
                &b"line one\r\nline two\r\n"[..],
                Some(template),
                false,
                "CRLF against an LF template",
            ),
            (
                &b"line one\nline 2\n"[..],
                Some(template),
                true,
                "one changed line",
            ),
            (template, None, true, "no template"),
            (&b""[..], Some(template), true, "empty kept bytes"),
        ] {
            assert_eq!(kept_differs(kept, template), expected, "{row}");
        }
    }

    #[test]
    fn test_plan_init_marks_only_differing_gitignore() {
        let rendered = |root: &Path, ctx: &template::TemplateContext| {
            crate::kept_ancestor(
                &template::TemplateRenderer::new(),
                Some(root),
                Path::new(".gitignore"),
                ctx,
            )
            .unwrap()
        };
        // (row, existing .gitignore or None for the render, remove the template)
        let rows: [(&str, Option<&[u8]>, bool); 4] = [
            ("a: equal to the render", None, false),
            ("b: own rules", Some(b"secrets/\n"), false),
            ("c: no template", Some(b"secrets/\n"), true),
            ("d: Graphify block appended", Some(b"target/\n"), false),
        ];
        for (row, existing, remove_template) in rows {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().join("templates");
            copy_templates(&root);
            if remove_template {
                fs::remove_file(root.join("projects/generic/gitignore.repo")).unwrap();
            }
            let project = temp.path().join("project");
            fs::create_dir_all(&project).unwrap();
            let ctx = fixture_ctx(temp.path(), &project, "rust");
            let render = rendered(&root, &ctx);
            assert_eq!(render.is_none(), remove_template, "{row}");
            let bytes = existing.map_or_else(|| render.clone().unwrap(), <[u8]>::to_vec);
            fs::write(project.join(".gitignore"), &bytes).unwrap();
            let renderer = template::TemplateRenderer::new();
            let prior = sync::ProjectState::default();
            let plan = plan_init(&InitInputs {
                project: &project,
                prior_state: &prior,
                ctx: &ctx,
                renderer: &renderer,
                template_root: &root,
                mempalace: false,
                graphify: false,
                backup_stamp: "20000229T000000Z",
                explicit_type: Some("rust"),
            })
            .unwrap();
            let marked = plan.state.is_project_override(Path::new(".gitignore"));
            match row.chars().next() {
                Some('a') => {
                    assert_eq!(
                        action_for(&plan, ".gitignore"),
                        &InitAction::KeepGitignore { append: None },
                        "{row}"
                    );
                    assert!(
                        !marked,
                        "{row}: a .gitignore equal to the render was marked"
                    );
                }
                Some('d') => {
                    let InitAction::KeepGitignore {
                        append: Some(appended),
                    } = action_for(&plan, ".gitignore")
                    else {
                        panic!("{row}: expected the Graphify block appended");
                    };
                    assert_ne!(Some(appended), render.as_ref(), "{row}");
                    assert!(
                        marked,
                        "{row}: a differing appended .gitignore was not marked"
                    );
                }
                _ => assert!(marked, "{row}: a differing .gitignore was not marked"),
            }
        }
    }

    /// D-26: re-init clears the mark of a recorded file whose bytes match the render
    /// (CRLF-insensitive) and keeps it when they differ, when the template is gone or
    /// when the file is absent. Re-init still writes nothing for a recorded file.
    #[test]
    fn test_plan_init_clears_matching_override() {
        let gitignore = Path::new(".gitignore");
        // (row, local bytes: None = absent, Some(None) = the render, remove the template)
        type Row = (&'static str, Option<Option<&'static [u8]>>, bool, bool);
        let rows: [Row; 5] = [
            ("a: equal to the render", Some(None), false, true),
            ("b: the render with CRLF", Some(None), false, true),
            ("c: differs", Some(Some(b"secrets/\n")), false, false),
            ("d: template removed", Some(None), true, false),
            ("e: file absent", None, false, false),
        ];
        for (row, local, remove_template, clears) in rows {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().join("templates");
            copy_templates(&root);
            let project = temp.path().join("project");
            fs::create_dir_all(&project).unwrap();
            let ctx = fixture_ctx(temp.path(), &project, "rust");
            let renderer = template::TemplateRenderer::new();
            let render = crate::kept_ancestor(&renderer, Some(&root), gitignore, &ctx)
                .unwrap()
                .unwrap();
            if remove_template {
                fs::remove_file(root.join("projects/generic/gitignore.repo")).unwrap();
            }
            if let Some(bytes) = local {
                let bytes = match bytes {
                    Some(bytes) => bytes.to_vec(),
                    None if row.starts_with('b') => String::from_utf8(render.clone())
                        .unwrap()
                        .replace('\n', "\r\n")
                        .into_bytes(),
                    None => render.clone(),
                };
                fs::write(project.join(".gitignore"), bytes).unwrap();
            }
            let mut prior = sync::ProjectState::default();
            prior.record_file(
                gitignore,
                sync::SyncEngine::fingerprint(&render),
                Some(String::from_utf8(render.clone()).unwrap()),
            );
            prior.mark_project_override(gitignore);
            let plan = plan_init(&InitInputs {
                project: &project,
                prior_state: &prior,
                ctx: &ctx,
                renderer: &renderer,
                template_root: &root,
                mempalace: false,
                graphify: false,
                backup_stamp: "20000229T000000Z",
                explicit_type: Some("rust"),
            })
            .unwrap();
            assert_eq!(action_for(&plan, ".gitignore"), &InitAction::Skip, "{row}");
            assert_eq!(
                plan.state.is_project_override(gitignore),
                !clears,
                "{row}: wrong mark after re-init"
            );
            let expected: Vec<PathBuf> = if clears {
                vec![PathBuf::from(".gitignore")]
            } else {
                Vec::new()
            };
            assert_eq!(plan.report.cleared_overrides, expected, "{row}");
        }
    }

    #[test]
    fn test_utc_backup_stamp_rows() {
        for (secs, expected) in [
            (0, "19700101T000000Z"),
            (951_782_400, "20000229T000000Z"),
            (1_735_689_599, "20241231T235959Z"),
            (4_102_444_800, "21000101T000000Z"),
        ] {
            assert_eq!(utc_backup_stamp(secs), expected, "{secs}");
        }
    }

    #[test]
    fn test_create_backup_never_overwrites() {
        let project = tempfile::tempdir().unwrap();
        let stamp = "20000229T000000Z";
        fs::write(project.path().join("mise.toml"), "fixture original\n").unwrap();
        let first = project
            .path()
            .join(format!("mise.toml.eidetic-{stamp}.bak"));
        fs::write(&first, "fixture earlier backup\n").unwrap();

        let second = create_backup(
            project.path(),
            Path::new("mise.toml"),
            b"fixture original\n",
            stamp,
        )
        .unwrap();
        assert_eq!(
            second,
            PathBuf::from(format!("mise.toml.eidetic-{stamp}-1.bak"))
        );
        assert_eq!(
            fs::read(project.path().join(&second)).unwrap(),
            b"fixture original\n"
        );
        assert_eq!(fs::read(&first).unwrap(), b"fixture earlier backup\n");

        let third =
            create_backup(project.path(), Path::new("mise.toml"), b"again\n", stamp).unwrap();
        assert_eq!(
            third,
            PathBuf::from(format!("mise.toml.eidetic-{stamp}-2.bak"))
        );
        assert_eq!(fs::read(project.path().join(&third)).unwrap(), b"again\n");
        assert_eq!(
            fs::read(project.path().join(&second)).unwrap(),
            b"fixture original\n"
        );
    }
}
