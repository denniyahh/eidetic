//! Presence of fixed lists of paths below the home directory.

use super::{
    Collected, Collector, CollectorScope, CoverageReason, ItemClass, LiveScope, LiveState,
    PresenceKind, RawId, RawItem, ScanEnv,
};
use std::fs::{self, FileType};
use std::io::{self, ErrorKind};
use std::path::Path;

/// The directories a scan looks for, as the labels it reports. Only the kind of each path
/// is read: no size, time, link target or content.
pub(super) const DIRECTORIES: [&str; 9] = [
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

/// The configuration a scan looks for, as the labels it reports. Only the kind of each path
/// is read and no file is opened, so a scan does not detect an edited preference.
pub(super) const CONFIG: [&str; 13] = [
    "~/.bashrc",
    "~/.bash_profile",
    "~/.zshrc",
    "~/.profile",
    "~/.config/fish/config.fish",
    "~/.gitconfig",
    "~/.config/git/config",
    "~/.config/mise/config.toml",
    "~/.cargo/config.toml",
    "~/.config/starship.toml",
    "~/.tmux.conf",
    "~/.config/nvim",
    "~/.config/Code/User/settings.json",
];

pub(super) const DIRECTORIES_AT: CollectorScope = CollectorScope {
    collector: Collector::Directories,
    scope: LiveScope::User,
};

pub(super) const CONFIG_AT: CollectorScope = CollectorScope {
    collector: Collector::Config,
    scope: LiveScope::User,
};

pub(super) fn directories(env: &ScanEnv) -> Collected {
    // The taxonomy has no rule for a bare directory.
    observe(env, DIRECTORIES_AT, ItemClass::Unclassified, &DIRECTORIES)
}

pub(super) fn config(env: &ScanEnv) -> Collected {
    observe(env, CONFIG_AT, ItemClass::Configuration, &CONFIG)
}

/// Reports each label whose state could be observed. The rest are left out and make the
/// scope partial, so an unreadable path never reads as absent.
fn observe(
    env: &ScanEnv,
    at: CollectorScope,
    class: ItemClass,
    labels: &[&'static str],
) -> Collected {
    if let Err(reason) = check_home(env) {
        return Collected::failed(reason);
    }
    let items: Vec<_> = labels
        .iter()
        .filter_map(|label| {
            let path = env.home_path(label.strip_prefix("~/")?)?;
            Some(RawItem {
                at,
                class,
                name: RawId::label(label),
                slot: None,
                state: LiveState::Presence {
                    presence: presence(&path)?,
                },
            })
        })
        .collect();
    if items.len() == labels.len() {
        Collected::complete(items)
    } else {
        Collected::partial(items, [CoverageReason::ItemsUnreadable])
    }
}

/// Whether paths below the home can be examined. A home that does not exist is unknown and
/// not empty, because it may be a disk that is not mounted.
pub(super) fn check_home(env: &ScanEnv) -> Result<(), CoverageReason> {
    // The trailing dot makes the lookup need search permission on the home itself.
    let inside = env.home_path(".").ok_or(CoverageReason::HomeUnknown)?;
    fs::metadata(inside)
        .map(|_| ())
        .map_err(|error| home_reason(&error))
}

/// Why the home could not be examined.
pub(super) fn home_reason(error: &io::Error) -> CoverageReason {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => CoverageReason::HomeUnknown,
        ErrorKind::PermissionDenied => CoverageReason::AccessDenied,
        _ => CoverageReason::ItemsUnreadable,
    }
}

/// `None` when the path could not be examined.
pub(super) fn presence(path: &Path) -> Option<PresenceKind> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Some(kind(metadata.file_type())),
        Err(error) => (matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
            && !is_behind_broken_link(path))
        .then_some(PresenceKind::Absent),
    }
}

/// Whether a missing path is missing because it, or a directory above it, is a link to nothing.
/// The target may be on a disk that is not mounted, so nothing behind it is known to be absent.
pub(super) fn is_behind_broken_link(path: &Path) -> bool {
    path.ancestors()
        .find(|above| fs::symlink_metadata(above).is_ok())
        .is_some_and(|existing| fs::metadata(existing).is_err())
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
