//! Names of the files Eidetic keeps, and the `ude` names they replaced.
//!
//! Eidetic absorbed the UDE project and its command was called `ude`. Files written under
//! the old names stay readable: Eidetic writes only the new name, reads the old one when
//! the new one does not exist, and refuses to choose when both exist and differ. This
//! module and the sanitizer's entropy marker are the only code that knows the old names.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Project configuration file, relative to the project root.
pub const PROJECT_CONFIG: &str = ".eidetic.toml";
pub const LEGACY_PROJECT_CONFIG: &str = ".ude.toml";

/// Global configuration file, relative to the user's config directory.
pub const GLOBAL_CONFIG: &str = "eidetic/config.toml";
pub const LEGACY_GLOBAL_CONFIG: &str = "ude/config.toml";

/// Sync state, relative to the project root.
pub const STATE_FILE: &str = ".eidetic/state.json";
pub const LEGACY_STATE_FILE: &str = ".ude/state.json";

/// Directories of project-only overrides. A file in either one counts.
pub const OVERRIDE_DIRS: [&str; 2] = [".eidetic/overrides", ".ude/overrides"];

/// Template trees below the user's data directory, in search order.
pub const DATA_TEMPLATES: [&str; 2] = ["eidetic/templates", "ude/templates"];

/// Template trees below an installation's `bin` directory, in search order.
pub const SHARE_TEMPLATES: [&str; 2] = ["../share/eidetic/templates", "../share/ude/templates"];

/// Whether something is at `path`. A dangling link counts, and so does a path that cannot
/// be examined, so that reading it reports the problem instead of using the other name.
fn present(path: &Path) -> bool {
    match fs::symlink_metadata(path) {
        Ok(_) => true,
        Err(e) => !matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory),
    }
}

/// The path to read: `current`, or `legacy` when only that one exists.
///
/// When both exist they must hold the same bytes. Otherwise this is an error that names
/// both files and never their contents.
pub fn resolve(current: &Path, legacy: &Path) -> Result<PathBuf, String> {
    if !present(legacy) {
        return Ok(current.to_path_buf());
    }
    if !present(current) {
        return Ok(legacy.to_path_buf());
    }
    match (fs::read(current), fs::read(legacy)) {
        (Ok(new), Ok(old)) if new == old => Ok(current.to_path_buf()),
        (Ok(_), Ok(_)) => Err(format!(
            "{} and its old name {} both exist and differ; keep the one you want as {} and remove the other",
            current.display(),
            legacy.display(),
            current.display()
        )),
        (Err(e), _) => Err(format!(
            "{} and its old name {} both exist, and {} could not be read: {e}",
            current.display(),
            legacy.display(),
            current.display()
        )),
        (_, Err(e)) => Err(format!(
            "{} and its old name {} both exist, and {} could not be read: {e}",
            current.display(),
            legacy.display(),
            legacy.display()
        )),
    }
}

/// Moves the content of `legacy` to `current`, whose directory must exist, and returns
/// whether there was anything to move.
///
/// The move is one rename, so an interruption leaves the content under exactly one of the
/// names. An identical copy under the old name is removed. A pair that differs is refused
/// by [`resolve`] and left as it is. The old directory is removed once it is empty.
pub fn adopt(current: &Path, legacy: &Path) -> Result<bool, String> {
    if !present(legacy) {
        return Ok(false);
    }
    let failed = |e: std::io::Error| {
        format!(
            "Failed to move {} to {}: {e}",
            legacy.display(),
            current.display()
        )
    };
    if resolve(current, legacy)? == legacy {
        fs::rename(legacy, current).map_err(failed)?;
    } else {
        fs::remove_file(legacy).map_err(failed)?;
    }
    if let Some(directory) = legacy.parent() {
        // Fails when the directory still holds something, such as overrides.
        let _ = fs::remove_dir(directory);
    }
    Ok(true)
}
