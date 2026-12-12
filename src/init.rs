//! Init's backup helpers (TMPL-02, D-08).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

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
/// `<rel>.ude-<stamp>.bak` beside it and returns the backup's project-relative path.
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
            format!("{name}.ude-{stamp}.bak")
        } else {
            format!("{name}.ude-{stamp}-{suffix}.bak")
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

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
        let first = project.path().join(format!("mise.toml.ude-{stamp}.bak"));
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
            PathBuf::from(format!("mise.toml.ude-{stamp}-1.bak"))
        );
        assert_eq!(
            fs::read(project.path().join(&second)).unwrap(),
            b"fixture original\n"
        );
        assert_eq!(fs::read(&first).unwrap(), b"fixture earlier backup\n");

        let third =
            create_backup(project.path(), Path::new("mise.toml"), b"again\n", stamp).unwrap();
        assert_eq!(third, PathBuf::from(format!("mise.toml.ude-{stamp}-2.bak")));
        assert_eq!(fs::read(project.path().join(&third)).unwrap(), b"again\n");
        assert_eq!(
            fs::read(project.path().join(&second)).unwrap(),
            b"fixture original\n"
        );
    }
}
