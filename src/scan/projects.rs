//! Project manifests below the chosen roots.
//!
//! Only names are read. A project is written by someone else, so no file is opened and no link
//! is followed.

use super::host::{FileIssue, Reasons};
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, IdRule, ItemClass,
    LiveScope, LiveState, RawId, RawItem, ScanEnv, presence,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;
use walkdir::{DirEntry, WalkDir};

const PROJECTS_AT: CollectorScope = CollectorScope {
    collector: Collector::Projects,
    scope: LiveScope::Project,
};

/// The exact file names a scan looks for.
pub(super) const MANIFESTS: [&str; 17] = [
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "go.mod",
    "mise.toml",
    ".tool-versions",
    "rust-toolchain.toml",
    "Gemfile",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "CMakeLists.txt",
    "Dockerfile",
    "Containerfile",
    "compose.yaml",
    "docker-compose.yml",
    "flake.nix",
];

/// Directories that hold dependencies, build output or metadata, not projects of the user.
pub(super) const SKIPPED: [&str; 5] = [".git", "node_modules", "target", "vendor", ".venv"];

/// A manifest in a root has depth 1.
const MAX_DEPTH: usize = 4;

/// How many entries below all roots together are examined.
const MAX_WALK_ENTRIES: usize = 20_000;

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: PROJECTS_AT,
    limit: Duration::from_secs(10),
    collect: |env, budget| projects(env, budget, MAX_WALK_ENTRIES),
}];

/// The error for a wrong value of `--root`. It does not repeat the path.
pub(super) const INVALID_ROOT: &str = "scan.invalid-root";

/// Resolves the values of `--root`.
pub(super) fn validate_roots(roots: &[PathBuf]) -> Result<Vec<PathBuf>, &'static str> {
    roots
        .iter()
        .map(|root| fs::canonicalize(root).ok().filter(|root| root.is_dir()))
        .collect::<Option<_>>()
        .ok_or(INVALID_ROOT)
}

fn projects(env: &ScanEnv, budget: &Budget, max_entries: usize) -> Collected {
    let chosen = match &env.roots {
        Ok(chosen) => chosen,
        Err(reason) => return Collected::failed(*reason),
    };
    let home = match real_home(env) {
        Ok(home) => home,
        Err(reason) => return Collected::failed(reason),
    };

    let mut reasons = Reasons::new();
    let mut roots = BTreeSet::new();
    for root in chosen {
        match usable_root(root, &home) {
            Ok(root) => {
                roots.insert(root);
            }
            Err(reason) => {
                reasons.insert(reason);
            }
        }
    }
    if let Some(&reason) = reasons.first()
        && roots.is_empty()
        && !reasons.contains(&CoverageReason::RootTooBroad)
    {
        return Collected::failed(reason);
    }

    let labels = Labels::new(home, &roots);
    let items = find_manifests(&roots, budget, max_entries, &mut reasons)
        .into_iter()
        .map(|(path, manifest)| RawItem {
            at: PROJECTS_AT,
            class: ItemClass::Projects,
            name: RawId::provider(labels.label(&path), IdRule::Path),
            slot: None,
            state: LiveState::Manifest {
                manifest: RawId::label(manifest),
            },
        })
        .collect();
    if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    }
}

/// The home without links. Fedora Atomic reaches `/var/home` through one.
///
/// Without it, it is unknown whether a root is the home or contains it. This runs in the
/// collector and not when the scan starts, because a stalled home must cost only the collectors
/// that use it.
fn real_home(env: &ScanEnv) -> Result<PathBuf, CoverageReason> {
    let home = env.home.as_ref().ok_or(CoverageReason::HomeUnknown)?;
    let home = fs::canonicalize(home).map_err(|error| presence::home_reason(&error))?;
    if home.is_dir() {
        Ok(home)
    } else {
        Err(CoverageReason::HomeUnknown)
    }
}

/// The real path of a root. The home directory and everything above it is refused, because a
/// walk from there would collect private paths.
fn usable_root(root: &Path, home: &Path) -> Result<PathBuf, CoverageReason> {
    let unreadable = |error: io::Error| FileIssue::from(error).directory_reason();
    let root = fs::canonicalize(root).map_err(unreadable)?;
    if home.starts_with(&root) {
        return Err(CoverageReason::RootTooBroad);
    }
    fs::read_dir(&root).map_err(unreadable)?;
    Ok(root)
}

/// The manifests below all roots by path, so that a file below two roots is found once. Every
/// root is walked, because an inner root reaches deeper than the root around it.
fn find_manifests(
    roots: &BTreeSet<PathBuf>,
    budget: &Budget,
    max_entries: usize,
    reasons: &mut Reasons,
) -> BTreeMap<PathBuf, &'static str> {
    let mut found = BTreeMap::new();
    let entries = roots.iter().flat_map(|root| {
        WalkDir::new(root)
            .follow_links(false)
            // Leaves out the root itself, which is searched whatever its name is.
            .min_depth(1)
            .max_depth(MAX_DEPTH)
            .same_file_system(true)
            .sort_by_file_name()
            .into_iter()
            .filter_entry(|entry| !is_skipped(entry))
    });
    for (index, entry) in entries.enumerate() {
        if index == max_entries {
            reasons.insert(CoverageReason::LimitReached);
            break;
        }
        if let Err(reason) = budget.allow(Duration::MAX) {
            reasons.insert(reason);
            break;
        }
        match entry {
            Ok(entry) => {
                if let Some(manifest) = manifest(&entry) {
                    found.insert(entry.into_path(), manifest);
                }
            }
            Err(_) => {
                reasons.insert(CoverageReason::ItemsUnreadable);
            }
        }
    }
    found
}

fn is_skipped(entry: &DirEntry) -> bool {
    entry.file_type().is_dir() && SKIPPED.iter().any(|name| entry.file_name() == *name)
}

fn manifest(entry: &DirEntry) -> Option<&'static str> {
    MANIFESTS
        .into_iter()
        .find(|name| entry.file_type().is_file() && entry.file_name() == *name)
}

/// Replaces the private start of a path with a token.
struct Labels {
    home: PathBuf,
    /// The roots that are not inside another root, in sorted order.
    outermost: Vec<PathBuf>,
}

impl Labels {
    fn new(home: PathBuf, roots: &BTreeSet<PathBuf>) -> Self {
        let mut outermost: Vec<PathBuf> = Vec::new();
        // A root sorts directly before everything inside it.
        for root in roots {
            if !outermost.last().is_some_and(|last| root.starts_with(last)) {
                outermost.push(root.clone());
            }
        }
        Self { home, outermost }
    }

    /// Text that is not UTF-8 gets a replacement character, which the path rule rejects. An
    /// empty label is rejected too.
    fn label(&self, path: &Path) -> String {
        if let Ok(below) = path.strip_prefix(&self.home) {
            return format!("~/{}", below.to_string_lossy());
        }
        self.outermost
            .iter()
            .zip(1..)
            .find_map(|(root, number)| {
                let below = path.strip_prefix(root).ok()?;
                Some(format!("<root-{number}>/{}", below.to_string_lossy()))
            })
            .unwrap_or_default()
    }
}

#[cfg(all(test, unix))]
#[path = "tests/projects.rs"]
mod tests;
