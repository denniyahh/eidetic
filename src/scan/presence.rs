//! Presence of a fixed list of paths below the home directory.

use super::{
    Collector, CollectorScope, CoverageStatus, ItemClass, LiveScope, LiveState, PresenceKind,
    RawId, RawItem, ScanEnv,
};
use std::fs::{self, FileType};
use std::io::ErrorKind;

/// The directories a scan looks for, as the labels it reports. Only the kind of each path
/// is read: no size, time, link target or content.
const DIRECTORIES: [&str; 9] = [
    "~/.config",
    "~/.local/bin",
    "~/bin",
    "~/.local/share/applications",
    "~/.config/systemd/user",
    "~/.local/share/chezmoi",
    "~/.cargo",
    "~/.rustup",
    "~/.local/share/mise",
];

pub(super) const DIRECTORIES_AT: CollectorScope = CollectorScope {
    collector: Collector::Directories,
    scope: LiveScope::User,
};

pub(super) fn directories(env: &ScanEnv) -> (CoverageStatus, Vec<RawItem>) {
    let observed: Option<Vec<_>> = DIRECTORIES
        .into_iter()
        .map(|label| {
            Some(RawItem {
                at: DIRECTORIES_AT,
                // The taxonomy has no rule for a bare directory.
                class: ItemClass::Unclassified,
                name: RawId::label(label),
                slot: None,
                state: LiveState::Presence {
                    presence: observe(env, label)?,
                },
            })
        })
        .collect();
    match observed {
        Some(items) => (CoverageStatus::Complete, items),
        None => (CoverageStatus::Failed, Vec::new()),
    }
}

/// `None` when the home is unknown or the path could not be examined, so an unreadable
/// path never reads as absent.
fn observe(env: &ScanEnv, label: &str) -> Option<PresenceKind> {
    let path = env.home_path(label.strip_prefix("~/")?)?;
    match fs::symlink_metadata(path) {
        Ok(metadata) => Some(kind(metadata.file_type())),
        Err(error) => matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
            .then_some(PresenceKind::Absent),
    }
}

fn kind(file_type: FileType) -> PresenceKind {
    if file_type.is_symlink() {
        PresenceKind::Symlink
    } else if file_type.is_dir() {
        PresenceKind::Directory
    } else if file_type.is_file() {
        PresenceKind::File
    } else {
        PresenceKind::Other
    }
}
