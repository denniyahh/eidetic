//! Inventory this machine. Only an explicit save writes local observation history.

mod coverage;
mod engine;
#[cfg(target_os = "linux")]
pub(crate) mod history;
mod host;
mod packages;
mod parse;
mod plan;
mod presence;
mod projects;
mod report;
mod services;
#[cfg(test)]
mod tests;
mod tools;
mod units;

#[cfg(target_os = "linux")]
pub(crate) use tools::mise_class;

#[cfg(target_os = "linux")]
pub(crate) fn listed_unit(name: &str) -> bool {
    use units::UnitName;
    matches!(
        units::unit_name(name),
        Some(UnitName::Plain | UnitName::Template | UnitName::Autostart)
    )
}

use self::coverage::scope::Stability;
use self::coverage::{Collected, CoverageReason};
use self::engine::{Budget, SETTLE_GRACE};
use self::plan::Selection;
pub(crate) use self::plan::Selector;
use crate::cli::{ScanArgs, ScanFormat};
use crate::records::live::{
    Collector, CollectorScope, Field, IdRule, ItemClass, LiveScope, LiveState, Locality,
    PresenceKind, RawId, RawItem, Requested, SafeId, ScanProjection,
};
use crate::records::{CoverageStatus, project_scan};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
#[cfg(test)]
use std::path::Path;
use std::path::{self, PathBuf};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The environment variables a scan reads.
const HOST_VARS: [&str; 9] = [
    "PATH",
    "XDG_RUNTIME_DIR",
    "XDG_DATA_HOME",
    "HOMEBREW_PREFIX",
    "RUSTUP_HOME",
    "MISE_DATA_DIR",
    "FLATPAK_SYSTEM_DIR",
    "FLATPAK_USER_DIR",
    "FLATPAK_CONFIG_DIR",
];

/// How long a scan waits for the check of `--root`.
const ROOT_LIMIT: Duration = Duration::from_secs(5);

type ResolveRoots = fn(&[PathBuf]) -> Result<Vec<PathBuf>, &'static str>;

/// The host values a scan depends on, read once.
pub(super) struct ScanEnv {
    /// `None` when the home directory is unknown. Nothing stands in for it.
    pub(super) home: Option<PathBuf>,
    /// Seconds since the Unix epoch.
    pub(super) captured_at: u64,
    /// The directory that holds the operating system. It is `/` outside tests.
    pub(super) system_root: PathBuf,
    /// Where to look for projects: the working directory or the values of `--root`.
    roots: Result<Vec<PathBuf>, CoverageReason>,
    /// The values of `HOST_VARS` that are set.
    vars: BTreeMap<&'static str, OsString>,
}

impl ScanEnv {
    fn from_host() -> Self {
        Self {
            home: directories::BaseDirs::new()
                .map(|dirs| dirs.home_dir().to_path_buf())
                .filter(|home| home.is_absolute()),
            captured_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |elapsed| elapsed.as_secs()),
            system_root: PathBuf::from("/"),
            roots: env::current_dir()
                .map(|directory| vec![directory])
                .map_err(|error| host::FileIssue::from(error).directory_reason()),
            vars: HOST_VARS
                .into_iter()
                .filter_map(|name| Some((name, env::var_os(name)?)))
                .collect(),
        }
    }

    /// A host below `root` with `home`, `system` as the system root, `work` as the working
    /// directory and `bin` as the only PATH entry. Tests change fields on this value and never build the struct themselves.
    #[cfg(test)]
    pub(super) fn for_tests(root: &Path) -> Self {
        Self {
            home: Some(root.join("home")),
            captured_at: 1_700_000_000,
            system_root: root.join("system"),
            roots: Ok(vec![root.join("work")]),
            vars: BTreeMap::from([("PATH", root.join("bin").into())]),
        }
    }

    /// Uses the values of `--root`, if there are any, in place of the working directory.
    ///
    /// They are checked on another thread, because a stalled mount would hold up the whole scan.
    /// Without an answer they stay as given, and only the projects collector waits for them.
    fn with_roots(self, roots: &[PathBuf]) -> Result<Self, &'static str> {
        self.with_roots_by(roots, ROOT_LIMIT, projects::validate_roots)
    }

    /// [`Self::with_roots`] with another limit and another way to resolve the roots.
    fn with_roots_by(
        mut self,
        roots: &[PathBuf],
        limit: Duration,
        resolve: ResolveRoots,
    ) -> Result<Self, &'static str> {
        if roots.is_empty() {
            return Ok(self);
        }
        let given = roots
            .iter()
            .map(path::absolute)
            .collect::<io::Result<Vec<_>>>()
            .map_err(|_| projects::INVALID_ROOT)?;
        let (sender, receiver) = mpsc::channel();
        let unresolved = given.clone();
        // A thread that does not start drops its sender, which ends the wait below. The projects
        // collector resolves the roots again.
        let _ = thread::Builder::new().spawn(move || sender.send(resolve(&unresolved)));
        self.roots = Ok(match receiver.recv_timeout(limit) {
            Ok(resolved) => resolved?,
            Err(_) => given,
        });
        Ok(self)
    }

    pub(super) fn home_path(&self, below_home: &str) -> Option<PathBuf> {
        self.home.as_ref().map(|home| home.join(below_home))
    }

    /// The path in `name`. `None` when it is unset, empty or relative.
    pub(super) fn absolute_var(&self, name: &str) -> Option<PathBuf> {
        self.vars
            .get(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    }

    pub(super) fn system_path(&self, below_root: &str) -> PathBuf {
        self.system_root.join(below_root)
    }

    /// Where Homebrew installs. The fallback is its fixed prefix on Linux.
    pub(super) fn homebrew_prefix(&self) -> PathBuf {
        self.absolute_var("HOMEBREW_PREFIX")
            .unwrap_or_else(|| self.system_path("home/linuxbrew/.linuxbrew"))
    }
}

/// One collector for one scope.
#[derive(Clone, Copy)]
pub(super) struct CollectorSpec {
    pub(super) at: CollectorScope,
    /// How long the collector may take.
    pub(super) limit: Duration,
    /// Private, so only this module and its children can name it. `Collected` has no wider
    /// visibility.
    collect: fn(&ScanEnv, &Budget) -> Collected,
}

/// The deadline for the fixed paths below home, including an instability retry.
const PATH_LIMIT: Duration = Duration::from_secs(5);

/// Filesystem work and the original collector deadline carry over to a retry.
struct ScopeWork<'a> {
    budget: &'a Budget,
    remaining: usize,
}

impl<'a> ScopeWork<'a> {
    fn new(budget: &'a Budget, remaining: usize) -> Self {
        Self { budget, remaining }
    }

    fn check(&self) -> Result<(), CoverageReason> {
        self.budget.allow(Duration::MAX)?;
        if self.remaining == 0 {
            return Err(CoverageReason::LimitReached);
        }
        Ok(())
    }

    fn take(&mut self) -> Result<(), CoverageReason> {
        self.check()?;
        self.remaining -= 1;
        Ok(())
    }
}

fn collect_scope(
    work: &mut ScopeWork<'_>,
    mut attempt: impl FnMut(&mut ScopeWork<'_>) -> (Collected, Stability),
) -> Collected {
    let (result, stability) = attempt(work);
    match stability {
        Stability::Proven(evidence) => result.with_evidence(evidence),
        Stability::Unproven => result,
        Stability::Changed if work.check().is_ok() => {
            let (result, stability) = attempt(work);
            // Only a stable retry supplies items. The witnessed change still
            // prevents this capture from replacing its last complete result.
            result.unstable(matches!(stability, Stability::Proven(_)))
        }
        Stability::Changed => result.unstable(false),
    }
}

/// Every known collector and scope pair.
fn registry() -> Vec<CollectorSpec> {
    let presence = [
        CollectorSpec {
            at: presence::CONFIG_AT,
            limit: PATH_LIMIT,
            collect: presence::config,
        },
        CollectorSpec {
            at: presence::DIRECTORIES_AT,
            limit: PATH_LIMIT,
            collect: presence::directories,
        },
    ];
    [
        packages::SPECS,
        tools::SPECS,
        services::SPECS,
        projects::SPECS,
        &presence,
    ]
    .concat()
}

/// Parses a value of `--include` or `--exclude` against the registry.
pub(crate) fn parse_selector(raw: &str) -> Result<Selector, String> {
    let known: Vec<_> = registry().iter().map(|spec| spec.at).collect();
    plan::parse(raw, &known)
}

pub(crate) fn run_history(action: crate::cli::HistoryAction) -> Result<(), String> {
    #[cfg(not(target_os = "linux"))]
    {
        let _ = action;
        Err("history.unsupported".into())
    }
    #[cfg(target_os = "linux")]
    match action {
        crate::cli::HistoryAction::List { format } => {
            Ok(history::list(format, &mut io::stdout().lock())?)
        }
        crate::cli::HistoryAction::Baseline { name, reference } => {
            history::name_baseline(&name, &reference, &mut io::stdout().lock())
        }
        crate::cli::HistoryAction::Compare {
            before,
            after,
            format,
        } => Ok(history::compare(
            &before,
            &after,
            format,
            &mut io::stdout().lock(),
        )?),
    }
}

pub(crate) fn run(args: &ScanArgs) -> Result<(), String> {
    if args.profile_input.is_some() != args.target.is_some()
        || (!args.save && args.target.is_some())
    {
        return Err("history.invalid-profile-options".into());
    }
    if args.baseline.is_some() && !args.save {
        return Err("history.invalid-baseline-options".into());
    }
    if args.save {
        #[cfg(not(target_os = "linux"))]
        return Err("history.unsupported".into());
        #[cfg(target_os = "linux")]
        return history::save(args, &mut io::stdout().lock());
    }
    let env = ScanEnv::from_host().with_roots(&args.root)?;
    Ok(run_with(args, env, &registry(), &mut io::stdout().lock())?)
}

/// Runs the selected `specs` and writes one report with a coverage row for every spec. Failed
/// coverage is part of the report. Errors are fixed codes without host data.
fn run_with(
    args: &ScanArgs,
    env: ScanEnv,
    specs: &[CollectorSpec],
    writer: &mut dyn Write,
) -> Result<(), &'static str> {
    let captured = acquire(args, env, specs)?;
    let report = report::Report::new(&captured.projection, &captured.reasons);
    let rendered = match args.format {
        ScanFormat::Text => report.text(),
        ScanFormat::Json => report.json()?,
    };
    writer
        .write_all(rendered.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| "scan.output-error")
}

struct CapturedScan {
    projection: ScanProjection,
    reasons: BTreeMap<CollectorScope, BTreeSet<CoverageReason>>,
    #[cfg(target_os = "linux")]
    evidence: BTreeMap<CollectorScope, self::coverage::scope::ScopeEvidence>,
}

fn acquire(
    args: &ScanArgs,
    env: ScanEnv,
    specs: &[CollectorSpec],
) -> Result<CapturedScan, &'static str> {
    let known: Vec<_> = specs.iter().map(|spec| spec.at).collect();
    let selection = plan::select(&known, &args.include, &args.exclude);
    let selected: Vec<_> = specs
        .iter()
        .copied()
        .filter(|spec| selection[&spec.at] == Selection::Run)
        .collect();
    let env = Arc::new(env);
    let mut results = engine::execute(&selected, &env, SETTLE_GRACE);
    for (at, choice) in selection {
        let reason = match choice {
            Selection::Run => continue,
            Selection::NotSelected => CoverageReason::NotSelected,
            Selection::ExcludedByRequest => CoverageReason::ExcludedByRequest,
        };
        results.insert(at, Collected::excluded(reason));
    }
    let mut items = Vec::new();
    let mut coverage = BTreeMap::new();
    let mut reasons = BTreeMap::new();
    #[cfg(target_os = "linux")]
    let mut evidence = BTreeMap::new();
    for (at, collected) in results {
        #[cfg(target_os = "linux")]
        let mut collected = collected;
        #[cfg(target_os = "linux")]
        if let Some(proof) = collected.take_evidence() {
            evidence.insert(at, proof);
        }
        let (status, why, found) = collected.into_parts();
        coverage.insert(at, status);
        reasons.insert(at, why);
        items.extend(found);
    }
    let projection = project_scan(items, coverage, env.captured_at)?;
    Ok(CapturedScan {
        projection,
        reasons,
        #[cfg(target_os = "linux")]
        evidence,
    })
}
