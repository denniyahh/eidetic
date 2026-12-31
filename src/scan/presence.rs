//! Presence of fixed lists of paths below the home directory.

use super::coverage::scope::{DirectoryIdentity, ScopeEvidence, Stability};
use super::{
    Budget, Collected, Collector, CollectorScope, CoverageReason, ItemClass, LiveScope, LiveState,
    PresenceKind, RawId, RawItem, ScanEnv, ScopeWork, collect_scope,
};
use std::collections::BTreeSet;
use std::fs::{self, FileType, Metadata};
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

pub(super) fn directories(env: &ScanEnv, budget: &Budget) -> Collected {
    // The taxonomy has no rule for a bare directory.
    observe(
        env,
        budget,
        DIRECTORIES_AT,
        ItemClass::Unclassified,
        &DIRECTORIES,
    )
}

pub(super) fn config(env: &ScanEnv, budget: &Budget) -> Collected {
    observe(env, budget, CONFIG_AT, ItemClass::Configuration, &CONFIG)
}

// Fixed paths are short below home. Charge every path and ancestor probe in
// both attempts, including the checks of the home directory itself.
const MAX_PROBES: usize = 512;

fn observe(
    env: &ScanEnv,
    budget: &Budget,
    at: CollectorScope,
    class: ItemClass,
    labels: &[&'static str],
) -> Collected {
    collect_scope(&mut ScopeWork::new(budget, MAX_PROBES), |work| {
        observe_once(env, at, class, labels, work)
    })
}

/// Reports each label whose state could be observed. An unreadable path cannot
/// read as absent, even when another path under the same home is usable.
fn observe_once(
    env: &ScanEnv,
    at: CollectorScope,
    class: ItemClass,
    labels: &[&'static str],
    work: &mut ScopeWork<'_>,
) -> (Collected, Stability) {
    let anchor = |work: &mut ScopeWork<'_>| {
        work.take()?;
        home_metadata(env)
            .map(|meta| DirectoryIdentity::from_metadata(&meta).map(ScopeEvidence::home))
    };
    let before = match anchor(work) {
        Ok(before) => before,
        Err(reason) => return (Collected::failed(reason), Stability::Unproven),
    };
    let mut items = Vec::new();
    let mut reasons = BTreeSet::new();
    for label in labels {
        let Some(path) = label
            .strip_prefix("~/")
            .and_then(|relative| env.home_path(relative))
        else {
            reasons.insert(CoverageReason::ItemsUnreadable);
            continue;
        };
        match presence_by(&path, &mut || work.take()) {
            Ok(Some(presence)) => items.push(RawItem {
                at,
                class,
                name: RawId::label(label),
                slot: None,
                state: LiveState::Presence { presence },
            }),
            Ok(None) => {
                reasons.insert(CoverageReason::ItemsUnreadable);
            }
            Err(reason) => {
                reasons.insert(reason);
                break;
            }
        }
    }
    let stability = match anchor(work) {
        Ok(after) => ScopeEvidence::settle(before, after),
        Err(reason) => {
            reasons.insert(reason);
            // In particular, do not report absence from a disappearing home.
            items.retain(|item| {
                !matches!(
                    item.state,
                    LiveState::Presence {
                        presence: PresenceKind::Absent
                    }
                )
            });
            Stability::Unproven
        }
    };
    let result = if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    };
    (result, stability)
}

/// Whether paths below the home can be examined. A home that does not exist is unknown and
/// not empty, because it may be a disk that is not mounted.
pub(super) fn check_home(env: &ScanEnv) -> Result<(), CoverageReason> {
    home_metadata(env).map(|_| ())
}

fn home_metadata(env: &ScanEnv) -> Result<Metadata, CoverageReason> {
    // The trailing dot makes the lookup need search permission on the home itself.
    let inside = env.home_path(".").ok_or(CoverageReason::HomeUnknown)?;
    fs::metadata(inside).map_err(|error| home_reason(&error))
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
    presence_by(path, &mut || Ok(())).ok().flatten()
}

fn presence_by(
    path: &Path,
    probe: &mut impl FnMut() -> Result<(), CoverageReason>,
) -> Result<Option<PresenceKind>, CoverageReason> {
    probe()?;
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(kind(metadata.file_type()))),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok((!behind_broken_link_by(path, probe)?).then_some(PresenceKind::Absent))
        }
        Err(_) => Ok(None),
    }
}

/// Whether a missing path is missing because it, or a directory above it, is a link to nothing.
/// The target may be on a disk that is not mounted, so nothing behind it is known to be absent.
pub(super) fn is_behind_broken_link(path: &Path) -> bool {
    behind_broken_link_by(path, &mut || Ok(())).unwrap_or(false)
}

fn behind_broken_link_by(
    path: &Path,
    probe: &mut impl FnMut() -> Result<(), CoverageReason>,
) -> Result<bool, CoverageReason> {
    for above in path.ancestors() {
        probe()?;
        if fs::symlink_metadata(above).is_ok() {
            probe()?;
            return Ok(fs::metadata(above).is_err());
        }
    }
    Ok(false)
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
