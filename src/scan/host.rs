//! How collectors reach the host, apart from the presence of fixed paths. Every child process
//! and every read here has a limit.

use super::{Budget, CoverageReason, ScanEnv};
use crate::process::{CappedError, OutputCaps, run_capped};
use std::env;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const OUTPUT_CAPS: OutputCaps = OutputCaps {
    stdout: 4 * 1024 * 1024,
    stderr: 64 * 1024,
};

/// One run of a tool. The arguments are fixed, apart from names the caller has checked.
pub(super) struct ToolCall<'a> {
    /// A path from [`resolve_tool`].
    pub(super) program: &'a Path,
    pub(super) args: &'a [&'a OsStr],
    pub(super) limit: Duration,
    pub(super) extra_env: &'a [(&'a str, &'a OsStr)],
    pub(super) accepted_exits: &'a [i32],
}

/// Finds `name` on PATH, without links. Version managers and Homebrew put shims there that
/// install software or run configuration, so a program in the home or in the Homebrew prefix is
/// skipped, and so is a link to a program with another name.
pub(super) fn resolve_tool(env: &ScanEnv, name: &str) -> Option<PathBuf> {
    // A relative entry depends on the working directory.
    let entries = env::split_paths(env.vars.get("PATH")?).filter(|entry| entry.is_absolute());
    let search = env::join_paths(entries).ok()?;
    // Fedora Atomic reaches `/var/home` through a link. This runs in the collector and not when
    // the scan starts, because a stalled home must cost only the collectors that use it.
    let skipped: Vec<_> = env
        .home
        .clone()
        .into_iter()
        .chain([env.homebrew_prefix()])
        .map(|directory| fs::canonicalize(&directory).unwrap_or(directory))
        .collect();
    which::which_in_all(name, Some(search), "/")
        .ok()?
        .filter_map(|candidate| fs::canonicalize(candidate).ok())
        .find(|program| {
            is_named_like(program, name)
                && !skipped
                    .iter()
                    .any(|directory| program.starts_with(directory))
        })
}

/// Accepts `python3.15` for `python3`.
fn is_named_like(program: &Path, name: &str) -> bool {
    program
        .file_name()
        .and_then(OsStr::to_str)
        .and_then(|file| file.strip_prefix(name))
        .is_some_and(|rest| {
            rest.bytes()
                .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-'))
        })
}

/// Runs a tool from `/` with a cleared environment and returns all of its stdout.
///
/// The tool must have exited by itself with an accepted status, so its own output is complete.
/// That also holds when a background process kept the pipes open until the limit.
pub(super) fn run_tool(
    env: &ScanEnv,
    budget: &Budget,
    call: &ToolCall,
) -> Result<Vec<u8>, CoverageReason> {
    let limit = budget.allow(call.limit)?;
    let mut command = Command::new(call.program);
    command
        .args(call.args)
        .current_dir("/")
        .env_clear()
        .env("LC_ALL", "C.UTF-8");
    if let Some(home) = &env.home {
        command.env("HOME", home);
    }
    if let Some(directory) = env.absolute_var("XDG_RUNTIME_DIR") {
        command.env("XDG_RUNTIME_DIR", directory);
    }
    command.envs(call.extra_env.iter().copied());
    let output = run_capped(command, limit, OUTPUT_CAPS).map_err(|error| match error {
        CappedError::TimedOut => CoverageReason::TimedOut,
        CappedError::Spawn | CappedError::Wait | CappedError::OutputHeld => {
            CoverageReason::ProviderError
        }
    })?;
    // A tool that wrote too much can still exit 0.
    if output.truncated {
        return Err(CoverageReason::OutputLimit);
    }
    match output.status.code() {
        Some(code) if call.accepted_exits.contains(&code) => Ok(output.stdout),
        _ => Err(CoverageReason::ProviderError),
    }
}

/// Why a path could not be read. It holds no text from the system.
pub(super) enum FileIssue {
    Missing,
    Denied,
    NotRegular,
    TooLarge,
    Unreadable,
}

impl From<io::Error> for FileIssue {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::Missing,
            ErrorKind::PermissionDenied => Self::Denied,
            _ => Self::Unreadable,
        }
    }
}

/// Reads a regular file of at most `cap` bytes. A link is not a regular file.
///
/// The type is checked before opening, because opening a named pipe waits for a writer. The
/// opened file is checked too, because the path can change in between.
pub(super) fn read_regular(path: &Path, cap: u64) -> Result<Vec<u8>, FileIssue> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(FileIssue::NotRegular);
    }
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(FileIssue::NotRegular);
    }
    let mut bytes = Vec::new();
    file.take(cap.saturating_add(1)).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > cap {
        return Err(FileIssue::TooLarge);
    }
    Ok(bytes)
}

/// What a directory entry is, without following links.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum EntryKind {
    File,
    Directory,
    Symlink,
    Other,
}

pub(super) struct DirRow {
    /// `None` when the name is not UTF-8.
    pub(super) name: Option<String>,
    pub(super) kind: EntryKind,
}

pub(super) struct Listing {
    /// Sorted by name.
    pub(super) rows: Vec<DirRow>,
    /// Entries that could not be examined.
    pub(super) unreadable: usize,
    /// Whether there were more entries than allowed.
    pub(super) limit_reached: bool,
}

/// Lists at most `max_entries` entries of a directory. `path` itself may be a link.
pub(super) fn list_dir(path: &Path, max_entries: usize) -> Result<Listing, FileIssue> {
    let entries = fs::read_dir(path).map_err(|error| {
        // A link to nothing is not an absent directory. Its target may not be mounted.
        if error.kind() == ErrorKind::NotFound && fs::symlink_metadata(path).is_ok() {
            FileIssue::Unreadable
        } else {
            error.into()
        }
    })?;
    let mut listing = Listing {
        rows: Vec::new(),
        unreadable: 0,
        limit_reached: false,
    };
    for (index, entry) in entries.enumerate() {
        if index == max_entries {
            listing.limit_reached = true;
            break;
        }
        match entry.and_then(|entry| Ok((entry.file_name(), entry.file_type()?))) {
            Ok((name, file_type)) => listing.rows.push(DirRow {
                name: name.into_string().ok(),
                kind: if file_type.is_symlink() {
                    EntryKind::Symlink
                } else if file_type.is_dir() {
                    EntryKind::Directory
                } else if file_type.is_file() {
                    EntryKind::File
                } else {
                    EntryKind::Other
                },
            }),
            Err(_) => listing.unreadable += 1,
        }
    }
    listing.rows.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(listing)
}
