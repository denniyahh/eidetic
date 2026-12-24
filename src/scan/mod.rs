//! A read-only inventory of this machine. Nothing is saved, sent or scheduled.

mod coverage;
mod plan;
mod presence;
mod report;
#[cfg(test)]
mod tests;

use self::coverage::{Collected, CoverageReason};
use self::plan::Selection;
pub(crate) use self::plan::Selector;
use crate::cli::{ScanArgs, ScanFormat};
use crate::records::live::{
    Collector, CollectorScope, ItemClass, LiveScope, LiveState, PresenceKind, RawId, RawItem,
    SafeId, ScanProjection,
};
use crate::records::{CoverageStatus, project_scan};
use std::collections::BTreeMap;
use std::io::{self, Write};
#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// The host values a scan depends on, read once.
pub(super) struct ScanEnv {
    /// `None` when the home directory is unknown. Nothing stands in for it.
    pub(super) home: Option<PathBuf>,
    /// Seconds since the Unix epoch.
    pub(super) captured_at: u64,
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
        }
    }

    /// A host below `root` whose home is `root/home`. Tests change fields on this value and
    /// never build the struct themselves.
    #[cfg(test)]
    pub(super) fn for_tests(root: &Path) -> Self {
        Self {
            home: Some(root.join("home")),
            captured_at: 1_700_000_000,
        }
    }

    pub(super) fn home_path(&self, below_home: &str) -> Option<PathBuf> {
        self.home.as_ref().map(|home| home.join(below_home))
    }
}

/// One collector for one scope.
pub(super) struct CollectorSpec {
    pub(super) at: CollectorScope,
    /// Private, so only this module and its children can name it. `Collected` has no wider
    /// visibility.
    collect: fn(&ScanEnv) -> Collected,
}

/// Every known collector and scope pair.
fn registry() -> Vec<CollectorSpec> {
    vec![
        CollectorSpec {
            at: presence::CONFIG_AT,
            collect: presence::config,
        },
        CollectorSpec {
            at: presence::DIRECTORIES_AT,
            collect: presence::directories,
        },
    ]
}

/// Parses a value of `--include` or `--exclude` against the registry.
pub(crate) fn parse_selector(raw: &str) -> Result<Selector, String> {
    let known: Vec<_> = registry().iter().map(|spec| spec.at).collect();
    plan::parse(raw, &known)
}

pub(crate) fn run(args: &ScanArgs) -> Result<(), &'static str> {
    run_with(
        args,
        ScanEnv::from_host(),
        &registry(),
        &mut io::stdout().lock(),
    )
}

/// Runs the selected `specs` and writes one report with a coverage row for every spec. Failed
/// coverage is part of the report. Errors are fixed codes without host data.
fn run_with(
    args: &ScanArgs,
    env: ScanEnv,
    specs: &[CollectorSpec],
    writer: &mut dyn Write,
) -> Result<(), &'static str> {
    let known: Vec<_> = specs.iter().map(|spec| spec.at).collect();
    let selection = plan::select(&known, &args.include, &args.exclude);
    let mut items = Vec::new();
    let mut coverage = BTreeMap::new();
    let mut reasons = BTreeMap::new();
    for spec in specs {
        let collected = match selection[&spec.at] {
            Selection::Run => (spec.collect)(&env),
            Selection::NotSelected => Collected::excluded(CoverageReason::NotSelected),
            Selection::ExcludedByRequest => Collected::excluded(CoverageReason::ExcludedByRequest),
        };
        let (status, why, found) = collected.into_parts();
        coverage.insert(spec.at, status);
        reasons.insert(spec.at, why);
        items.extend(found);
    }
    let projection = project_scan(items, coverage, env.captured_at)?;
    let report = report::Report::new(&projection, &reasons);
    let rendered = match args.format {
        ScanFormat::Text => report.text(),
        ScanFormat::Json => report.json()?,
    };
    writer
        .write_all(rendered.as_bytes())
        .and_then(|()| writer.flush())
        .map_err(|_| "scan.output-error")
}
