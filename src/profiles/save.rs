use super::edit::ProposedEdit;
use std::fs;
#[cfg(unix)]
use std::fs::File;
use std::io::{self, Read, Seek, Write};
use std::path::Component;
use std::path::{Path, PathBuf};

const INVALID_TOKEN: &str = "profiles.edit.invalid-confirmation";
const STALE: &str = "profiles.edit.stale-review";
const OCCUPIED: &str = "profiles.edit.destination-occupied";
const INVALID_DESTINATION: &str = "profiles.edit.invalid-destination";
const STAGE_FAILED: &str = "profiles.edit.stage-failed";
const INSTALL_FAILED: &str = "profiles.edit.install-failed";
const PUBLISHED_SYNC_FAILED: &str = "profiles.edit.published-directory-sync-error";

fn fresh_path(path: &Path) -> Result<PathBuf, &'static str> {
    let name = path.file_name().ok_or(INVALID_DESTINATION)?;
    // Path::file_name normalizes away a trailing separator or "/.".
    let tail = path
        .as_os_str()
        .as_encoded_bytes()
        .rsplit(|&byte| std::path::is_separator(char::from(byte)))
        .next()
        .ok_or(INVALID_DESTINATION)?;
    if matches!(tail, b"" | b"." | b"..") {
        return Err(INVALID_DESTINATION);
    }
    #[cfg(windows)]
    if tail.contains(&b':') || tail.ends_with(b".") || tail.ends_with(b" ") {
        return Err(INVALID_DESTINATION);
    }
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut prefix = PathBuf::new();
    for component in parent.components() {
        prefix.push(component);
        if !matches!(component, Component::Normal(_) | Component::ParentDir) {
            continue;
        }
        let metadata = fs::symlink_metadata(&prefix).map_err(|_| INVALID_DESTINATION)?;
        if !metadata.is_dir() || linked_directory(&metadata) {
            return Err(INVALID_DESTINATION);
        }
    }
    let destination = fs::canonicalize(parent)
        .map_err(|_| INVALID_DESTINATION)?
        .join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => Err(OCCUPIED),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(destination),
        Err(_) => Err(INVALID_DESTINATION),
    }
}

fn linked_directory(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    metadata.file_type().is_symlink()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Boundary {
    BeforeStageSync,
    AfterStage,
    BeforeInstall,
    AfterInstall,
}

pub(super) fn confirm(
    destination: &Path,
    token: &str,
    reload: impl Fn() -> Result<ProposedEdit, &'static str>,
) -> Result<ProposedEdit, &'static str> {
    confirm_at(destination, token, reload, |_, _| Ok(()))
}

fn confirm_at(
    destination: &Path,
    token: &str,
    reload: impl Fn() -> Result<ProposedEdit, &'static str>,
    boundary: impl Fn(Boundary, &Path) -> io::Result<()>,
) -> Result<ProposedEdit, &'static str> {
    let digest = token.strip_prefix("v1-").ok_or(INVALID_TOKEN)?;
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(INVALID_TOKEN);
    }
    let proposal = reload()?;
    if token != proposal.preview.review_token {
        return Err(STALE);
    }
    let fresh = fresh_path(destination)?;
    let parent = fresh.parent().ok_or(INVALID_DESTINATION)?;
    #[cfg(unix)]
    let directory = File::open(parent).map_err(|_| INVALID_DESTINATION)?;
    let mut stage = tempfile::Builder::new()
        .prefix(".eidetic-edit-")
        .rand_bytes(24)
        .tempfile_in(parent)
        .map_err(|_| STAGE_FAILED)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if stage
            .as_file()
            .metadata()
            .map_err(|_| STAGE_FAILED)?
            .permissions()
            .mode()
            & 0o7777
            != 0o600
        {
            return Err(STAGE_FAILED);
        }
    }
    write_candidate(stage.as_file_mut(), &proposal.bytes).map_err(|_| STAGE_FAILED)?;
    boundary(Boundary::BeforeStageSync, stage.path()).map_err(|_| STAGE_FAILED)?;
    stage.as_file().sync_all().map_err(|_| STAGE_FAILED)?;
    boundary(Boundary::AfterStage, stage.path()).map_err(|_| STAGE_FAILED)?;

    let rechecked = reload()?;
    let file = stage.as_file_mut();
    file.rewind().map_err(|_| STAGE_FAILED)?;
    let mut staged = Vec::with_capacity(proposal.bytes.len());
    file.take(proposal.bytes.len() as u64 + 1)
        .read_to_end(&mut staged)
        .map_err(|_| STAGE_FAILED)?;
    if token != rechecked.preview.review_token || staged != rechecked.bytes {
        return Err(STALE);
    }
    if fresh_path(destination)? != fresh {
        return Err(INVALID_DESTINATION);
    }
    #[cfg(unix)]
    if !same_file(&directory, parent)? || !same_file(stage.as_file(), stage.path())? {
        return Err(INVALID_DESTINATION);
    }
    boundary(Boundary::BeforeInstall, stage.path()).map_err(|_| INSTALL_FAILED)?;
    stage.persist_noclobber(&fresh).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            OCCUPIED
        } else {
            INSTALL_FAILED
        }
    })?;
    boundary(Boundary::AfterInstall, &fresh).map_err(|_| PUBLISHED_SYNC_FAILED)?;
    #[cfg(unix)]
    directory.sync_all().map_err(|_| PUBLISHED_SYNC_FAILED)?;
    Ok(rechecked)
}

fn write_candidate(writer: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    writer.write_all(bytes)?;
    writer.flush()
}

#[cfg(unix)]
fn same_file(opened: &File, path: &Path) -> Result<bool, &'static str> {
    use std::os::unix::fs::MetadataExt as _;
    let actual = fs::symlink_metadata(path).map_err(|_| INVALID_DESTINATION)?;
    let expected = opened.metadata().map_err(|_| INVALID_DESTINATION)?;
    Ok(actual.dev() == expected.dev() && actual.ino() == expected.ino())
}

#[cfg(test)]
mod tests {
    use super::super::edit::{self, EditOperation, EditRequest, Review};
    use super::super::input::read_declaration;
    use super::*;

    const INPUT: &[u8] = br#"{"profiles":[
        {"profile_id":"base","revision_id":"r1","entries":[{"key":"compiler","op":"set","value":"clang"}]},
        {"profile_id":"leaf","revision_id":"r1","entries":[{"key":"keep","op":"omit"}]}
    ]}"#;

    fn request(mapping: Option<&Path>) -> EditRequest<'_> {
        EditRequest {
            operation: EditOperation::Copy,
            from: Some("revision:base/r1"),
            mapping,
            key: "compiler",
            profile: "leaf",
            revision: "r1",
            new_revision: "next",
        }
    }

    #[test]
    fn edit_publication_boundaries() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let input = root.join("input.json");
        let destination = root.join("new.json");
        fs::write(&input, INPUT).unwrap();
        let request = request(None);
        let reload = || {
            edit::prepare(read_declaration(&input)?, &request, &|_| true, |_, _, _| {
                Ok(Review::default())
            })
        };
        let reviewed = reload().unwrap();
        let token = &reviewed.preview.review_token;
        confirm(&destination, token, reload).unwrap();
        assert_eq!(
            fs::read(&destination).expect("confirmed edit must install the destination"),
            reviewed.bytes
        );
        assert_eq!(fs::read(input).unwrap(), INPUT);
    }

    #[test]
    fn edit_publication_boundaries_discard_only_the_private_stage() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let input = root.join("input.json");
        let destination = root.join("new.json");
        fs::write(&input, INPUT).unwrap();
        let request = request(None);
        let reload = || {
            edit::prepare(read_declaration(&input)?, &request, &|_| true, |_, _, _| {
                Ok(Review::default())
            })
        };
        let reviewed = reload().unwrap();
        let token = &reviewed.preview.review_token;
        let assert_clean = || {
            assert!(root.read_dir().unwrap().all(|entry| {
                !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".eidetic-edit-")
            }));
        };
        let changed = String::from_utf8_lossy(INPUT).replace("clang", "gcc");
        let stale = confirm_at(&destination, token, reload, |point, stage| {
            if point == Boundary::AfterStage {
                assert_eq!(fs::read(stage)?, reviewed.bytes);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt as _;
                    assert_eq!(fs::metadata(stage)?.permissions().mode() & 0o7777, 0o600);
                }
                fs::write(&input, &changed)?;
            }
            Ok(())
        });
        assert_eq!(stale.err(), Some(STALE));
        assert!(!destination.exists());
        assert_clean();
        fs::write(&input, INPUT).unwrap();

        for (point, error, installed) in [
            (Boundary::BeforeStageSync, STAGE_FAILED, false),
            (Boundary::BeforeInstall, INSTALL_FAILED, false),
            (Boundary::AfterInstall, PUBLISHED_SYNC_FAILED, true),
        ] {
            let result = confirm_at(&destination, token, reload, |actual, _| {
                if actual == point {
                    Err(io::Error::other("test interruption"))
                } else {
                    Ok(())
                }
            });
            assert_eq!(result.err(), Some(error));
            if installed {
                assert_eq!(fs::read(&destination).unwrap(), reviewed.bytes);
                fs::remove_file(&destination).unwrap();
            } else {
                assert!(!destination.exists());
            }
            assert_clean();
        }
        let tampered = confirm_at(&destination, token, reload, |point, stage| {
            if point == Boundary::AfterStage {
                fs::OpenOptions::new()
                    .append(true)
                    .open(stage)?
                    .write_all(b"x")?;
            }
            Ok(())
        });
        assert_eq!(tampered.err(), Some(STALE));
        assert!(!destination.exists());
        assert_clean();

        let reads = std::cell::Cell::new(0);
        let changed_binding = || {
            reads.set(reads.get() + 1);
            edit::prepare(read_declaration(&input)?, &request, &|_| true, |_, _, _| {
                Ok(Review {
                    mapping_binding: (reads.get() == 2).then(|| "{}".into()),
                    ..Review::default()
                })
            })
        };
        assert_eq!(
            confirm(&destination, token, changed_binding).err(),
            Some(STALE)
        );
        assert_eq!(reads.get(), 2);
        assert!(!destination.exists());
        assert_clean();

        let winner = b"another writer";
        let collision = confirm_at(&destination, token, reload, |point, _| {
            if point == Boundary::BeforeInstall {
                fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&destination)?
                    .write_all(winner)?;
            }
            Ok(())
        });
        assert_eq!(collision.err(), Some(OCCUPIED));
        assert_eq!(fs::read(&destination).unwrap(), winner);
        assert_clean();

        let control = root.join("overwrite-control.json");
        fs::write(&control, winner).unwrap();
        fs::write(&control, &reviewed.bytes).unwrap();
        assert_ne!(fs::read(control).unwrap(), winner);
        assert_eq!(fs::read(&input).unwrap(), INPUT);
    }

    #[test]
    fn edit_publication_boundaries_reject_links_and_invalid_parent() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().canonicalize().unwrap();
        let source = root.join("original");
        fs::write(&source, INPUT).unwrap();
        let hard = root.join("hard");
        fs::hard_link(&source, &hard).unwrap();
        for path in [&source, &hard, &root] {
            assert_eq!(fresh_path(path).err(), Some(OCCUPIED));
        }
        assert_eq!(
            fresh_path(&source.join("child")).err(),
            Some(INVALID_DESTINATION)
        );
        assert_eq!(
            fresh_path(&root.join("missing/child")).err(),
            Some(INVALID_DESTINATION)
        );
        for invalid in ["new/", "new/.", "new/.."] {
            assert_eq!(
                fresh_path(&root.join(invalid)).err(),
                Some(INVALID_DESTINATION)
            );
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let live = root.join("live");
            let dangling = root.join("dangling");
            let linked_dir = root.join("linked");
            symlink(&source, &live).unwrap();
            symlink(root.join("missing"), &dangling).unwrap();
            symlink(&root, &linked_dir).unwrap();
            assert_eq!(fresh_path(&live).err(), Some(OCCUPIED));
            assert_eq!(fresh_path(&dangling).err(), Some(OCCUPIED));
            assert_eq!(
                fresh_path(&linked_dir.join("./child")).err(),
                Some(INVALID_DESTINATION)
            );
        }
        assert_eq!(fs::read(&source).unwrap(), INPUT);
    }

    #[test]
    fn edit_publication_boundaries_handle_short_writes_before_flush() {
        #[derive(Default)]
        struct ShortWriter {
            written: Vec<u8>,
            budget: usize,
            flushed: bool,
        }
        impl Write for ShortWriter {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                let size = bytes.len().min(self.budget).min(2);
                self.written.extend_from_slice(&bytes[..size]);
                self.budget -= size;
                Ok(size)
            }
            fn flush(&mut self) -> io::Result<()> {
                self.flushed = true;
                Ok(())
            }
        }
        let mut short = ShortWriter {
            budget: 3,
            ..ShortWriter::default()
        };
        assert_eq!(
            write_candidate(&mut short, b"sample").unwrap_err().kind(),
            io::ErrorKind::WriteZero
        );
        assert_eq!(short.written, b"sam");
        assert!(!short.flushed);
        let mut complete = ShortWriter {
            budget: 6,
            ..ShortWriter::default()
        };
        write_candidate(&mut complete, b"sample").unwrap();
        assert_eq!(complete.written, b"sample");
        assert!(complete.flushed);
    }

    #[test]
    fn edit_publication_boundaries_reject_malformed_tokens_before_reload() {
        for token in [
            format!("v1-{}", "a".repeat(63)),
            format!("v1-{}", "A".repeat(64)),
            format!("v1-{}", "g".repeat(64)),
            format!("v2-{}", "a".repeat(64)),
        ] {
            let reload = || panic!("malformed tokens must be refused before reloading inputs");
            assert_eq!(
                confirm(Path::new("not-used"), &token, reload).err(),
                Some(INVALID_TOKEN)
            );
        }
    }
}
