//! How collectors reach the host, apart from the presence of fixed paths. Every child process
//! and every read here has a limit.

use super::coverage::scope::{
    DirectoryIdentity, DirectorySource, ProviderKind, ScopeEvidence, Stability,
};
use super::{Budget, Collected, CoverageReason, ScanEnv, presence};
use crate::process::{CappedError, OutputCaps, run_capped};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirEntry, File, FileType};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const OUTPUT_CAPS: OutputCaps = OutputCaps {
    stdout: 4 * 1024 * 1024,
    stderr: 64 * 1024,
};

/// The variables that move the data of mise and rustup.
const MANAGER_DATA: [&str; 3] = ["MISE_DATA_DIR", "RUSTUP_HOME", "XDG_DATA_HOME"];

/// One run of a tool. The arguments are fixed, apart from names the caller has checked.
pub(super) struct ToolCall<'a> {
    /// A path from [`resolve_tool`], or a program that is known not to be a shim.
    pub(super) program: &'a Path,
    pub(super) args: &'a [&'a OsStr],
    pub(super) limit: Duration,
    pub(super) extra_env: &'a [(&'a str, &'a OsStr)],
    pub(super) accepted_exits: &'a [i32],
}

/// Finds `name` on PATH, without links. Version managers and Homebrew put shims there that
/// install software or run configuration, so a program in the Homebrew prefix or in any home is
/// skipped, and so is a link to a program with another name. HOME can be unset or point elsewhere,
/// so the usual places of a home are refused too. The default Homebrew prefix is in one of them.
/// Version managers can keep their data outside the home.
pub(super) fn resolve_tool(env: &ScanEnv, name: &str) -> Option<PathBuf> {
    tool_candidates(env, name, None)?.next()
}

fn tool_candidates<'a>(
    env: &ScanEnv,
    name: &'a str,
    budget: Option<&'a Budget>,
) -> Option<impl Iterator<Item = PathBuf> + use<'a>> {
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
        .chain(["home", "var/home", "root"].map(|directory| env.system_path(directory)))
        .chain(
            MANAGER_DATA
                .into_iter()
                .filter_map(|name| env.absolute_var(name)),
        )
        .map(|directory| fs::canonicalize(&directory).unwrap_or(directory))
        .collect();
    let candidates = which::which_in_all(name, Some(search), "/")
        .ok()?
        .take_while(move |_| budget.is_none_or(|budget| budget.allow(Duration::MAX).is_ok()))
        .filter_map(|candidate| fs::canonicalize(candidate).ok())
        .filter(move |program| {
            is_named_like(program, name)
                && !skipped
                    .iter()
                    .any(|directory| program.starts_with(directory))
        });
    Some(candidates)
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
    run_tool_with_exit(env, budget, call).map(|(stdout, _)| stdout)
}

/// [`run_tool`] for a caller that treats the accepted exit codes differently.
pub(super) fn run_tool_with_exit(
    env: &ScanEnv,
    budget: &Budget,
    call: &ToolCall,
) -> Result<(Vec<u8>, i32), CoverageReason> {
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
        Some(code) if call.accepted_exits.contains(&code) => Ok((output.stdout, code)),
        _ => Err(CoverageReason::ProviderError),
    }
}

/// The reasons a collector gathers while it reads.
pub(super) type Reasons = BTreeSet<CoverageReason>;

/// The directory in `variable`, or `name` in the user's data directory.
pub(super) fn user_data_dir(
    env: &ScanEnv,
    variable: &str,
    name: &str,
) -> Result<PathBuf, CoverageReason> {
    if let Some(directory) = env.absolute_var(variable) {
        return Ok(directory);
    }
    match env.absolute_var("XDG_DATA_HOME") {
        Some(data) => Ok(data.join(name)),
        None => below_home(env, &format!(".local/share/{name}")),
    }
}

/// A path below the home. An unreadable home is an error, because nothing below it can be
/// called missing.
pub(super) fn below_home(env: &ScanEnv, path: &str) -> Result<PathBuf, CoverageReason> {
    presence::check_home(env)?;
    env.home_path(path).ok_or(CoverageReason::HomeUnknown)
}

/// Why a path could not be read. It holds no text from the system.
#[derive(Debug, Eq, PartialEq)]
pub(super) enum FileIssue {
    Missing,
    Denied,
    NotRegular,
    TooLarge,
    Unreadable,
    Unstable,
    Budget(CoverageReason),
}

impl FileIssue {
    /// Why the directory with this issue is not reported.
    pub(super) fn directory_reason(self) -> CoverageReason {
        match self {
            Self::Denied => CoverageReason::AccessDenied,
            Self::Unstable => CoverageReason::UnstableObservation,
            Self::Budget(reason) => reason,
            Self::Missing | Self::NotRegular | Self::TooLarge | Self::Unreadable => {
                CoverageReason::ItemsUnreadable
            }
        }
    }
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

/// Work charged to one receipt across retries, including a collector retry.
pub(super) struct ReceiptAllowance {
    bytes: u64,
    attempts: u8,
    unstable: bool,
}

impl ReceiptAllowance {
    pub(super) fn new(aggregate_bytes: u64) -> Self {
        Self {
            bytes: aggregate_bytes,
            attempts: 2,
            unstable: false,
        }
    }
}

pub(super) fn read_receipt(
    path: &Path,
    budget: &Budget,
    cap: u64,
    allowance: &mut ReceiptAllowance,
) -> Result<Vec<u8>, FileIssue> {
    read_receipt_until(path, cap, allowance, || {
        budget.allow(Duration::MAX).map(|_| ())
    })
}

pub(super) fn read_receipt_until(
    path: &Path,
    cap: u64,
    allowance: &mut ReceiptAllowance,
    check_time: impl Fn() -> Result<(), CoverageReason>,
) -> Result<Vec<u8>, FileIssue> {
    loop {
        let read = (|| {
            check_time().map_err(FileIssue::Budget)?;
            if allowance.bytes == 0 {
                return Err(FileIssue::Budget(CoverageReason::LimitReached));
            }
            allowance.attempts = allowance
                .attempts
                .checked_sub(1)
                .ok_or(FileIssue::Budget(CoverageReason::LimitReached))?;
            read_receipt_attempt(path, cap, &mut allowance.bytes, &check_time)
        })();
        match read {
            Ok(bytes) => {
                allowance.unstable = false;
                return Ok(bytes);
            }
            Err(FileIssue::Unstable) => allowance.unstable = true,
            Err(_) if allowance.unstable => return Err(FileIssue::Unstable),
            Err(issue) => return Err(issue),
        }
    }
}

fn read_receipt_attempt(
    path: &Path,
    cap: u64,
    remaining: &mut u64,
    check_time: &impl Fn() -> Result<(), CoverageReason>,
) -> Result<Vec<u8>, FileIssue> {
    let name =
        FileWitness::from_metadata(&fs::symlink_metadata(path)?).ok_or(FileIssue::NotRegular)?;
    if name.len > cap {
        return Err(FileIssue::TooLarge);
    }
    if name.len > *remaining {
        return Err(FileIssue::Budget(CoverageReason::LimitReached));
    }
    check_time().map_err(FileIssue::Budget)?;
    let mut file = File::open(path).map_err(receipt_after_name_check)?;
    if FileWitness::from_metadata(&file.metadata()?) != Some(name) {
        return Err(FileIssue::Unstable);
    }
    check_time().map_err(FileIssue::Budget)?;
    let mut bytes = Vec::new();
    // A growth beyond the known length is detected by the post-read witness,
    // so even at an exact byte boundary no extra byte has to be read.
    let read = file.by_ref().take(name.len).read_to_end(&mut bytes);
    *remaining = remaining
        .checked_sub(bytes.len() as u64)
        .ok_or(FileIssue::Budget(CoverageReason::LimitReached))?;
    #[cfg(all(test, target_os = "linux"))]
    receipt_read_probe(path);
    if FileWitness::from_metadata(&file.metadata()?) != Some(name)
        || FileWitness::from_metadata(
            &fs::symlink_metadata(path).map_err(receipt_after_name_check)?,
        ) != Some(name)
    {
        return Err(FileIssue::Unstable);
    }
    read?;
    if bytes.len() as u64 != name.len {
        return Err(FileIssue::Unstable);
    }
    check_time().map_err(FileIssue::Budget)?;
    Ok(bytes)
}

fn receipt_after_name_check(error: io::Error) -> FileIssue {
    match error.kind() {
        ErrorKind::NotFound => FileIssue::Unstable,
        _ => error.into(),
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct FileWitness {
    len: u64,
    #[cfg(unix)]
    identity: (u64, u64),
    #[cfg(unix)]
    modified: (i64, i64),
    #[cfg(unix)]
    changed: (i64, i64),
    #[cfg(not(unix))]
    modified: Option<std::time::SystemTime>,
    #[cfg(not(unix))]
    created: Option<std::time::SystemTime>,
}

impl FileWitness {
    fn from_metadata(metadata: &fs::Metadata) -> Option<Self> {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        metadata.is_file().then(|| Self {
            len: metadata.len(),
            #[cfg(unix)]
            identity: (metadata.dev(), metadata.ino()),
            #[cfg(unix)]
            modified: (metadata.mtime(), metadata.mtime_nsec()),
            #[cfg(unix)]
            changed: (metadata.ctime(), metadata.ctime_nsec()),
            #[cfg(not(unix))]
            modified: metadata.modified().ok(),
            #[cfg(not(unix))]
            created: metadata.created().ok(),
        })
    }
}

fn settle_executable(
    population: Stability,
    before: Option<FileWitness>,
    after: Option<FileWitness>,
    reselection: bool,
) -> Stability {
    match (before.zip(after), population) {
        _ if reselection => Stability::Changed,
        (Some((a, b)), _) if a != b => Stability::Changed,
        (None, Stability::Proven(_)) => Stability::Unproven,
        (_, population) => population,
    }
}

#[cfg(all(test, target_os = "linux"))]
type ReceiptProbe = Box<dyn FnMut(&Path)>;

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    static RECEIPT_PROBE: std::cell::RefCell<Option<ReceiptProbe>> =
        const { std::cell::RefCell::new(None) };
}

/// Tests can change a disposable receipt between reading its bytes and checking its witness.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn with_receipt_probe<T>(
    probe: impl FnMut(&Path) + 'static,
    run: impl FnOnce() -> T,
) -> T {
    struct RemoveProbe;
    impl Drop for RemoveProbe {
        fn drop(&mut self) {
            RECEIPT_PROBE.with_borrow_mut(|probe| *probe = None);
        }
    }

    RECEIPT_PROBE.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(Box::new(probe));
    });
    let _guard = RemoveProbe;
    run()
}

#[cfg(all(test, target_os = "linux"))]
fn receipt_read_probe(path: &Path) {
    RECEIPT_PROBE.with_borrow_mut(|probe| {
        if let Some(probe) = probe {
            probe(path);
        }
    });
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

impl Listing {
    /// An entry that could not be examined is still an entry.
    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty() && self.unreadable == 0
    }

    /// The names of all entries of one kind, and whether that is all of them. Hidden entries
    /// hold metadata.
    pub(super) fn names(&self, kind: EntryKind, reasons: &mut Reasons) -> (Vec<String>, bool) {
        let mut whole = self.unreadable == 0;
        let mut names = Vec::new();
        for row in self.rows.iter().filter(|row| row.kind == kind) {
            match &row.name {
                Some(name) if name.starts_with('.') => {}
                Some(name) => names.push(name.clone()),
                None => whole = false,
            }
        }
        if !whole {
            reasons.insert(CoverageReason::ItemsUnreadable);
        }
        if self.limit_reached {
            reasons.insert(CoverageReason::LimitReached);
        }
        (names, whole && !self.limit_reached)
    }
}

/// How many entries of one directory a collector reads.
pub(super) const MAX_ENTRIES: usize = 20_000;

/// Retrying a provider shares its original deadline, per-directory allowance,
/// and command allowance. Proof probes have a separate small, fixed limit.
pub(super) struct ProviderWork<'a> {
    budget: &'a Budget,
    listed: BTreeMap<PathBuf, usize>,
    receipts: BTreeMap<PathBuf, ReceiptAllowance>,
    entry_limit: usize,
    probes: usize,
    calls: Option<usize>,
}

impl<'a> ProviderWork<'a> {
    pub(super) fn new(budget: &'a Budget, calls: Option<usize>) -> Self {
        Self {
            budget,
            listed: BTreeMap::new(),
            receipts: BTreeMap::new(),
            entry_limit: MAX_ENTRIES,
            probes: 128,
            calls,
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn with_entry_limit(mut self, limit: usize) -> Self {
        self.entry_limit = limit;
        self
    }

    pub(super) fn check(&self) -> Result<(), CoverageReason> {
        self.budget.allow(Duration::MAX).map(|_| ())
    }

    pub(super) fn receipt(
        &mut self,
        path: &Path,
        cap: u64,
        aggregate_bytes: u64,
    ) -> Result<Vec<u8>, FileIssue> {
        let allowance = self
            .receipts
            .entry(path.to_owned())
            .or_insert_with(|| ReceiptAllowance::new(aggregate_bytes));
        read_receipt(path, self.budget, cap, allowance)
    }

    pub(super) fn command(&mut self) -> Result<&'a Budget, CoverageReason> {
        self.check()?;
        let calls = self.calls.as_mut().ok_or(CoverageReason::LimitReached)?;
        *calls = calls.checked_sub(1).ok_or(CoverageReason::LimitReached)?;
        Ok(self.budget)
    }

    pub(super) fn observe<const N: usize>(
        &mut self,
        provider: ProviderKind,
        mut stamp: impl FnMut(&mut Self) -> [Option<DirectorySource>; N],
        mut collect: impl FnMut(&mut Self) -> Collected,
    ) -> Collected {
        self.settle_attempts(|work| {
            let before = stamp(work);
            let result = collect(work);
            let after = stamp(work);
            (
                result,
                ScopeEvidence::settle_provider(provider, before, after),
            )
        })
    }

    /// Brackets a command with the same executable selection policy used to
    /// choose the actual executable. File identity is checked only within
    /// this attempt. Parent identity permits a stable upgrade between scans.
    pub(super) fn observe_tool<const N: usize>(
        &mut self,
        env: &ScanEnv,
        name: &str,
        provider: ProviderKind,
        mut stamp: impl FnMut(&mut Self, Option<DirectorySource>) -> [Option<DirectorySource>; N],
        mut collect: impl FnMut(&mut Self, &Path) -> Collected,
    ) -> Collected {
        self.settle_attempts(|work| {
            let (program, source) = match work.tool_choice(env, name) {
                Ok(choice) => choice,
                Err(CoverageReason::ProviderMissing) => {
                    return (
                        Collected::unsupported(CoverageReason::ProviderMissing),
                        Stability::Unproven,
                    );
                }
                Err(reason) => return (Collected::failed(reason), Stability::Unproven),
            };
            let before = stamp(work, source);
            let before_program = work.program_witness(&program);
            let result = collect(work, &program);
            let (after_program, source, reselection) = match work.tool_choice(env, name) {
                Ok((selected, source)) => {
                    (work.program_witness(&selected), source, program != selected)
                }
                Err(reason) => (None, None, reason == CoverageReason::ProviderMissing),
            };
            let after = stamp(work, source);
            (
                result,
                settle_executable(
                    ScopeEvidence::settle_provider(provider, before, after),
                    before_program,
                    after_program,
                    reselection,
                ),
            )
        })
    }

    fn program_witness(&mut self, path: &Path) -> Option<FileWitness> {
        FileWitness::from_metadata(&self.probe(path, false)?.ok()?)
    }

    fn tool_choice(
        &mut self,
        env: &ScanEnv,
        name: &str,
    ) -> Result<(PathBuf, Option<DirectorySource>), CoverageReason> {
        self.check()?;
        let mut candidates =
            tool_candidates(env, name, Some(self.budget)).ok_or(CoverageReason::ProviderMissing)?;
        let Some(program) = candidates.next() else {
            self.check()?;
            return Err(CoverageReason::ProviderMissing);
        };
        // An unusually large PATH still has the normal first-match behavior.
        // Proof only checks a bounded number of candidate locations.
        let bounded = env
            .vars
            .get("PATH")
            .is_some_and(|path| env::split_paths(path).take(129).count() <= 128);
        let unique = bounded && candidates.all(|candidate| candidate == program);
        let source = if unique {
            program
                .parent()
                .and_then(|parent| self.directory(parent, None))
        } else {
            None
        };
        Ok((program, source))
    }

    fn settle_attempts(
        &mut self,
        mut attempt: impl FnMut(&mut Self) -> (Collected, Stability),
    ) -> Collected {
        let (result, stability) = attempt(self);
        match stability {
            Stability::Proven(evidence) => result.with_evidence(evidence),
            Stability::Unproven => result,
            Stability::Changed
                if self.calls != Some(0) && self.probes > 0 && self.check().is_ok() =>
            {
                let (retry, stability) = attempt(self);
                retry.unstable(matches!(stability, Stability::Proven(_)))
            }
            Stability::Changed => result.unstable(false),
        }
    }

    pub(super) fn list(&mut self, path: &Path) -> Result<Listing, FileIssue> {
        self.check().map_err(FileIssue::Budget)?;
        let consumed = self.listed.entry(path.to_owned()).or_default();
        let allowance = self.entry_limit.saturating_sub(*consumed);
        if allowance == 0 {
            return Err(FileIssue::Budget(CoverageReason::LimitReached));
        }
        let mut entries = read_entries(path)?;
        let mut expired = false;
        let bounded = std::iter::from_fn(|| {
            if self.budget.allow(Duration::MAX).is_err() {
                expired = true;
                None
            } else {
                entries.next()
            }
        });
        let listing = collect_entries(bounded, allowance);
        *consumed += listing.rows.len() + listing.unreadable;
        if expired || self.check().is_err() {
            return Err(FileIssue::Budget(CoverageReason::TimedOut));
        }
        Ok(listing)
    }

    fn probe(&mut self, path: &Path, follow: bool) -> Option<io::Result<fs::Metadata>> {
        self.check().ok()?;
        self.probes = self.probes.checked_sub(1)?;
        let metadata = if follow {
            fs::metadata(path)
        } else {
            fs::symlink_metadata(path)
        };
        self.check().ok()?;
        Some(metadata)
    }

    /// A missing path is provable only below an explicit fixed anchor. An
    /// unresolved link or a missing caller-supplied root leaves no proof.
    pub(super) fn directory(
        &mut self,
        path: &Path,
        fixed_anchor: Option<&Path>,
    ) -> Option<DirectorySource> {
        match self.probe(path, true)? {
            Ok(metadata) => {
                return DirectoryIdentity::from_metadata(&metadata)
                    .map(|directory| DirectorySource::Present { directory });
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(_) => return None,
        }
        let anchor = fixed_anchor?;
        let steps = path.strip_prefix(anchor).ok()?.components().count();
        for (levels, ancestor) in path.ancestors().take(steps.min(8) + 1).enumerate() {
            match self.probe(ancestor, false)? {
                Ok(metadata) => {
                    let metadata = if metadata.is_symlink() {
                        self.probe(ancestor, true)?.ok()?
                    } else {
                        metadata
                    };
                    let ancestor = DirectoryIdentity::from_metadata(&metadata)?;
                    return Some(if levels == 0 {
                        DirectorySource::Present {
                            directory: ancestor,
                        }
                    } else {
                        DirectorySource::Absent {
                            ancestor,
                            levels: u8::try_from(levels).ok()?,
                        }
                    });
                }
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(_) => return None,
            }
        }
        None
    }
}

fn read_entries(
    path: &Path,
) -> Result<impl Iterator<Item = io::Result<(OsString, FileType)>>, FileIssue> {
    let entries = fs::read_dir(path).map_err(|error| {
        if error.kind() == ErrorKind::NotFound && presence::is_behind_broken_link(path) {
            FileIssue::Unreadable
        } else {
            error.into()
        }
    })?;
    let typed = |entry: DirEntry| Ok((entry.file_name(), entry.file_type()?));
    Ok(entries.map(move |entry| entry.and_then(typed)))
}

/// Collects already-typed entries. Tests can inject entry errors here.
pub(super) fn collect_entries(
    entries: impl Iterator<Item = io::Result<(OsString, FileType)>>,
    max_entries: usize,
) -> Listing {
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
        match entry {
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
    listing
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig {
            failure_persistence: None,
            ..ProptestConfig::default()
        })]

        #[test]
        fn provider_scope_executable_witnesses_gate_complete_proof(
            before in prop::option::of(0_u64..4),
            after in prop::option::of(0_u64..4),
            reselection in any::<bool>(),
        ) {
            let witness = |inode| FileWitness {
                len: 0,
                identity: (1, inode),
                modified: (0, 0),
                changed: (0, 0),
            };
            let directory = DirectoryIdentity::from_metadata(&fs::metadata(".").unwrap()).unwrap();
            let outcome = settle_executable(
                Stability::Proven(ScopeEvidence::home(directory)),
                before.map(witness),
                after.map(witness),
                reselection,
            );
            let pair = before.zip(after);
            prop_assert_eq!(
                matches!(outcome, Stability::Changed),
                reselection || pair.is_some_and(|(a, b)| a != b),
            );
            prop_assert_eq!(
                matches!(outcome, Stability::Proven(_)),
                !reselection && pair.is_some_and(|(a, b)| a == b),
            );
        }
    }
}
