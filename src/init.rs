//! Init's backup helpers (TMPL-02, D-08).

use std::path::{Path, PathBuf};

/// `unix_secs` as a UTC `YYYYMMDDTHHMMSSZ` stamp for backup names.
pub fn utc_backup_stamp(unix_secs: u64) -> String {
    let _ = unix_secs;
    String::new()
}

/// Copies `bytes` (the current content of `rel` under `project`) to a new backup beside
/// it and returns the backup's project-relative path.
pub fn create_backup(
    project: &Path,
    rel: &Path,
    bytes: &[u8],
    stamp: &str,
) -> Result<PathBuf, String> {
    let _ = (project, bytes, stamp);
    Err(format!("backups are not implemented for {}", rel.display()))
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
