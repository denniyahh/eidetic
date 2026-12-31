//! Project manifests below the chosen roots.
//!
//! Only names are read. A project is written by someone else, so no file is opened and no link
//! is followed.

use super::coverage::scope::{
    DirectoryIdentity, DirectoryNamespace, MAX_LABEL_ANCESTORS, MAX_PROJECT_ROOTS, ProjectRoot,
    ScopeEvidence, Stability,
};
use super::host::{FileIssue, Reasons};
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, IdRule, ItemClass,
    LiveScope, LiveState, RawId, RawItem, ScanEnv, ScopeWork, collect_scope, presence,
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
// Two attempts, each with four home-resolution operations, two operations
// per root, and two evidence reads. Each read checks HOME, every root, and
// at most MAX_LABEL_ANCESTORS containing directories per root.
const MAX_ROOT_PROBES: usize =
    2 * (4 + 2 * MAX_PROJECT_ROOTS + 2 * (1 + MAX_PROJECT_ROOTS * (1 + MAX_LABEL_ANCESTORS)));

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
    projects_with(env, budget, max_entries, || {})
}

fn projects_with(
    env: &ScanEnv,
    budget: &Budget,
    max_entries: usize,
    mut after_walk: impl FnMut(),
) -> Collected {
    let mut entries_left = max_entries;
    let mut work = ScopeWork::new(budget, MAX_ROOT_PROBES);
    collect_scope(&mut work, |work| {
        projects_once(env, work, &mut entries_left, &mut after_walk)
    })
}

fn projects_once(
    env: &ScanEnv,
    work: &mut ScopeWork<'_>,
    entries_left: &mut usize,
    after_walk: &mut impl FnMut(),
) -> (Collected, Stability) {
    let chosen = match &env.roots {
        Ok(chosen) => chosen,
        Err(reason) => return (Collected::failed(*reason), Stability::Unproven),
    };
    let home = match real_home(env, work) {
        Ok(home) => home,
        Err(reason @ (CoverageReason::LimitReached | CoverageReason::TimedOut)) => {
            return (
                Collected::partial(Vec::new(), [reason]),
                Stability::Unproven,
            );
        }
        Err(reason) => return (Collected::failed(reason), Stability::Unproven),
    };

    let mut reasons = Reasons::new();
    let mut roots = BTreeSet::new();
    for root in chosen {
        match usable_root(root, &home, work) {
            Ok(root) => {
                roots.insert(root);
            }
            Err(reason @ (CoverageReason::LimitReached | CoverageReason::TimedOut)) => {
                reasons.insert(reason);
                break;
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
        return (Collected::failed(reason), Stability::Unproven);
    }

    let labels = Labels::new(home.clone(), &roots);
    let before = evidence(&labels, &roots, work, &mut reasons);
    let (manifests, root_changed) = find_manifests(&roots, work.budget, entries_left, &mut reasons);
    let items = manifests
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
    after_walk();
    let stability = if root_changed {
        Stability::Changed
    } else {
        match real_home(env, work) {
            Ok(current_home) if current_home == home => {
                let after = evidence(&labels, &roots, work, &mut reasons);
                ScopeEvidence::settle(before, after)
            }
            Ok(_) => Stability::Changed,
            Err(reason) => {
                reasons.insert(reason);
                Stability::Unproven
            }
        }
    };
    let result = if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    };
    (result, stability)
}

fn evidence(
    labels: &Labels,
    roots: &BTreeSet<PathBuf>,
    work: &mut ScopeWork<'_>,
    reasons: &mut Reasons,
) -> Option<ScopeEvidence> {
    if !cfg!(target_os = "linux") || roots.is_empty() || roots.len() > MAX_PROJECT_ROOTS {
        return None;
    }
    match read_evidence(labels, roots, work) {
        Ok(proof) => proof,
        Err(reason) => {
            reasons.insert(reason);
            None
        }
    }
}

fn read_evidence(
    labels: &Labels,
    roots: &BTreeSet<PathBuf>,
    work: &mut ScopeWork<'_>,
) -> Result<Option<ScopeEvidence>, CoverageReason> {
    let home = labels.home.as_path();
    let mut metadata = |path: &Path| {
        work.take()?;
        fs::symlink_metadata(path).map_err(|error| FileIssue::from(error).directory_reason())
    };
    let home_meta = metadata(home)?;
    let home_identity =
        DirectoryIdentity::from_metadata(&home_meta).ok_or(CoverageReason::ItemsUnreadable)?;
    let indexes: BTreeMap<_, _> = roots
        .iter()
        .enumerate()
        .map(|(index, root)| (root.as_path(), index))
        .collect();
    let mut evidence = Vec::with_capacity(roots.len());
    let mut outer_roots: Vec<&Path> = Vec::with_capacity(roots.len());
    let mut namespaces = BTreeMap::new();
    for root in roots {
        let parent = root
            .ancestors()
            .skip(1)
            .find_map(|ancestor| indexes.get(ancestor).copied());
        let outer = parent.map_or(root.as_path(), |parent| outer_roots[parent]);
        outer_roots.push(outer);
        let home_label = root.starts_with(home);
        let anchor = if home_label {
            Some(home)
        } else {
            parent.map(|_| outer)
        };
        let label = if anchor.is_some() {
            let label = labels.label(root);
            if !valid_root_label(&label, home_label) {
                return Ok(None);
            }
            Some(label)
        } else {
            None
        };
        let label_namespace = if let Some(anchor) = anchor {
            let mut ancestors = Vec::new();
            // Adding or removing a manifest below the requested root does
            // not change the directories that give the root its label.
            for ancestor in root
                .ancestors()
                .skip(1)
                .take_while(|path| path.starts_with(anchor))
            {
                if ancestors.len() == MAX_LABEL_ANCESTORS {
                    return Ok(None);
                }
                let witness = match namespaces.entry(ancestor) {
                    std::collections::btree_map::Entry::Occupied(slot) => *slot.get(),
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        let meta = if ancestor == home {
                            &home_meta
                        } else {
                            &metadata(ancestor)?
                        };
                        *slot.insert(
                            DirectoryNamespace::from_metadata(meta)
                                .ok_or(CoverageReason::ItemsUnreadable)?,
                        )
                    }
                };
                ancestors.push(witness);
            }
            Some(ancestors)
        } else {
            None
        };
        evidence.push(ProjectRoot {
            identity: DirectoryIdentity::from_metadata(&metadata(root)?)
                .ok_or(CoverageReason::ItemsUnreadable)?,
            parent,
            home_label,
            label,
            label_namespace,
        });
    }
    Ok(Some(ScopeEvidence::projects(home_identity, evidence)))
}

/// The home without links. Fedora Atomic reaches `/var/home` through one.
///
/// Without it, it is unknown whether a root is the home or contains it. This runs in the
/// collector and not when the scan starts, because a stalled home must cost only the collectors
/// that use it.
fn real_home(env: &ScanEnv, work: &mut ScopeWork<'_>) -> Result<PathBuf, CoverageReason> {
    let home = env.home.as_ref().ok_or(CoverageReason::HomeUnknown)?;
    work.take()?;
    let home = fs::canonicalize(home).map_err(|error| presence::home_reason(&error))?;
    work.take()?;
    if home.is_dir() {
        Ok(home)
    } else {
        Err(CoverageReason::HomeUnknown)
    }
}

/// The real path of a root. The home directory and everything above it is refused, because a
/// walk from there would collect private paths.
fn usable_root(
    root: &Path,
    home: &Path,
    work: &mut ScopeWork<'_>,
) -> Result<PathBuf, CoverageReason> {
    let unreadable = |error: io::Error| FileIssue::from(error).directory_reason();
    work.take()?;
    let root = fs::canonicalize(root).map_err(unreadable)?;
    if home.starts_with(&root) {
        return Err(CoverageReason::RootTooBroad);
    }
    work.take()?;
    fs::read_dir(&root).map_err(unreadable)?;
    Ok(root)
}

/// The manifests below all roots by path, so that a file below two roots is found once. Every
/// root is walked, because an inner root reaches deeper than the root around it.
fn find_manifests(
    roots: &BTreeSet<PathBuf>,
    budget: &Budget,
    entries_left: &mut usize,
    reasons: &mut Reasons,
) -> (BTreeMap<PathBuf, &'static str>, bool) {
    let mut found = BTreeMap::new();
    'roots: for root in roots {
        let mut entries = WalkDir::new(root)
            .follow_links(false)
            .follow_root_links(false)
            .max_depth(MAX_DEPTH)
            .same_file_system(true)
            .into_iter();
        loop {
            if let Err(reason) = budget.allow(Duration::MAX) {
                reasons.insert(reason);
                break 'roots;
            }
            let Some(entry) = entries.next() else {
                break;
            };
            if let Ok(entry) = &entry
                && entry.depth() == 0
            {
                if !entry.file_type().is_dir() {
                    // The normalized root was checked as a directory before
                    // the walk. A substituted link or file cannot prove an
                    // empty collection, even when it is replaced again later.
                    return (found, true);
                }
                continue;
            }
            if *entries_left == 0 {
                reasons.insert(CoverageReason::LimitReached);
                break 'roots;
            }
            *entries_left -= 1;
            match entry {
                Ok(entry) if is_skipped(&entry) => {
                    if entry.depth() < MAX_DEPTH {
                        entries.skip_current_dir();
                    }
                }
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
    }
    (found, false)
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

pub(super) fn relative_label(path: &str) -> Option<&str> {
    let relative = path.strip_prefix("~/").or_else(|| {
        let (number, tail) = path.strip_prefix("<root-")?.split_once(">/")?;
        (!number.starts_with('0')
            && number.bytes().all(|byte| byte.is_ascii_digit())
            && number.parse::<usize>().is_ok())
        .then_some(tail)
    })?;
    relative
        .split('/')
        .all(|component| !matches!(component, "" | "." | ".."))
        .then_some(relative)
}

pub(super) fn valid_root_label(label: &str, home_label: bool) -> bool {
    label.starts_with("~/") == home_label
        && relative_label(label).is_some()
        && IdRule::Path.accepts(label)
        && crate::sanitizer::Sanitizer::new()
            .scan_bytes(label.as_bytes(), Path::new("scan/identifier"))
            .is_none()
}

#[cfg(all(test, unix))]
#[path = "tests/projects.rs"]
mod tests;
