//! Developer tools and applications from Homebrew, and language runtimes.
//!
//! Homebrew, rustup and mise items come from the files and directories those tools keep. The
//! tools never run: even the list and version commands of `brew` write to disk, rustup and its
//! proxies can install a toolchain, and mise runs commands from its configuration.

use super::coverage::scope::{DirectorySource, ProviderKind};
use super::host::{
    EntryKind, FileIssue, Listing, MAX_ENTRIES, ProviderWork, Reasons, ToolCall, below_home,
    run_tool, user_data_dir,
};
use super::parse::{self, HomebrewReceipt, Malformed};
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, Field, IdRule,
    ItemClass, LiveScope, LiveState, PresenceKind, RawId, RawItem, Requested, ScanEnv, presence,
};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Duration;

/// The Linux prefix is shared by all users.
const HOMEBREW_AT: CollectorScope = CollectorScope {
    collector: Collector::Homebrew,
    scope: LiveScope::System,
};

const RUSTUP_AT: CollectorScope = CollectorScope {
    collector: Collector::Rustup,
    scope: LiveScope::User,
};
const MISE_AT: CollectorScope = CollectorScope {
    collector: Collector::Mise,
    scope: LiveScope::User,
};
const PYTHON_AT: CollectorScope = CollectorScope {
    collector: Collector::Python,
    scope: LiveScope::System,
};
const NODE_AT: CollectorScope = CollectorScope {
    collector: Collector::Node,
    scope: LiveScope::System,
};

pub(super) const SPECS: &[CollectorSpec] = &[
    CollectorSpec {
        at: HOMEBREW_AT,
        limit: Duration::from_secs(10),
        collect: homebrew,
    },
    CollectorSpec {
        at: RUSTUP_AT,
        limit: Duration::from_secs(10),
        collect: rustup,
    },
    CollectorSpec {
        at: MISE_AT,
        limit: Duration::from_secs(5),
        collect: mise,
    },
    CollectorSpec {
        at: PYTHON_AT,
        limit: VERSION_LIMIT,
        collect: |env, budget| {
            system_runtime(
                env,
                budget,
                PYTHON_AT,
                ProviderKind::Python,
                "python3",
                parse::python_version,
            )
        },
    },
    CollectorSpec {
        at: NODE_AT,
        limit: VERSION_LIMIT,
        collect: |env, budget| {
            system_runtime(
                env,
                budget,
                NODE_AT,
                ProviderKind::Node,
                "node",
                parse::node_version,
            )
        },
    },
];

/// The limit of one `--version` call. A toolchain that hangs leaves time for the others.
const VERSION_LIMIT: Duration = Duration::from_secs(5);

/// The directories of mise that hold a language runtime. The others hold tools.
const MISE_RUNTIMES: [&str; 7] = ["node", "python", "go", "java", "ruby", "deno", "bun"];

pub(crate) fn mise_class(tool: &str) -> ItemClass {
    if MISE_RUNTIMES.contains(&tool) {
        ItemClass::LanguageRuntimes
    } else {
        ItemClass::DevelopmentTools
    }
}

const RECEIPT_NAME: &str = "INSTALL_RECEIPT.json";
const MAX_RECEIPT_BYTES: u64 = 1024 * 1024;
const MAX_RECEIPT_TOTAL_BYTES: u64 = 2 * MAX_RECEIPT_BYTES;

/// Reads one formula or cask from its directory. `None` when nothing is installed there.
type ReadItem = fn(&mut ProviderWork<'_>, &Path, String, &mut Reasons) -> Option<RawItem>;

fn homebrew(env: &ScanEnv, budget: &Budget) -> Collected {
    let prefix = env.homebrew_prefix();
    ProviderWork::new(budget, None).observe(
        ProviderKind::Homebrew,
        |work| homebrew_scope(work, &prefix),
        |work| homebrew_once(work, &prefix),
    )
}

fn homebrew_scope(work: &mut ProviderWork<'_>, prefix: &Path) -> [Option<DirectorySource>; 3] {
    [
        work.directory(prefix, None),
        work.directory(&prefix.join("Cellar"), Some(prefix)),
        work.directory(&prefix.join("Caskroom"), Some(prefix)),
    ]
}

fn homebrew_once(work: &mut ProviderWork<'_>, prefix: &Path) -> Collected {
    let sources: [(&str, ReadItem); 2] = [("Cellar", formula), ("Caskroom", cask)];
    let mut items = Vec::new();
    let mut reasons = Reasons::new();
    let mut readable = false;
    for (below_prefix, read) in sources {
        let directory = prefix.join(below_prefix);
        match work.list(&directory) {
            Ok(listing) => {
                readable = true;
                let (names, _) = directory_names(work, &directory, &listing, &mut reasons);
                for name in names {
                    if let Err(reason) = work.check() {
                        reasons.insert(reason);
                        break;
                    }
                    items.extend(read(work, &directory.join(&name), name, &mut reasons));
                }
            }
            // Homebrew creates each directory with the first install.
            Err(FileIssue::Missing) => {}
            Err(issue) => {
                reasons.insert(issue.directory_reason());
            }
        }
    }
    if readable {
        return with_reasons(items, reasons);
    }
    if let Some(reason) = reasons.pop_first() {
        return Collected::failed(reason);
    }
    match work.list(prefix) {
        Ok(_) => Collected::complete(Vec::new()),
        Err(issue) => without_directory(issue),
    }
}

fn formula(
    work: &mut ProviderWork<'_>,
    rack: &Path,
    name: String,
    reasons: &mut Reasons,
) -> Option<RawItem> {
    let (versions, whole) = version_names(work, rack, reasons);
    if versions.is_empty() && whole {
        return None;
    }
    let mut receipts = Vec::new();
    for version in &versions {
        if let Err(reason) = work.check() {
            reasons.insert(reason);
            receipts.push(None);
            break;
        }
        receipts.push(receipt(work, &rack.join(version), reasons));
    }
    if !whole {
        // The versions that could not be listed have receipts too.
        receipts.push(None);
    }
    let versions = known_versions(versions, whole);
    Some(item(ItemClass::DevelopmentTools, name, versions, &receipts))
}

fn cask(
    work: &mut ProviderWork<'_>,
    rack: &Path,
    token: String,
    reasons: &mut Reasons,
) -> Option<RawItem> {
    let metadata = rack.join(".metadata");
    let (versions, whole) = version_names(work, rack, reasons);
    if versions.is_empty() && whole && presence::presence(&metadata) == Some(PresenceKind::Absent) {
        return None;
    }
    if versions.is_empty() && whole {
        reasons.insert(CoverageReason::VersionUnavailable);
    }
    let receipts = [receipt(work, &metadata, reasons)];
    let versions = known_versions(versions, whole);
    Some(item(ItemClass::Applications, token, versions, &receipts))
}

fn item(
    class: ItemClass,
    name: String,
    versions: Field<Vec<RawId>>,
    receipts: &[Option<HomebrewReceipt>],
) -> RawItem {
    RawItem {
        at: HOMEBREW_AT,
        class,
        name: RawId::provider(name, IdRule::Package),
        slot: None,
        state: LiveState::Package {
            versions,
            requested: requested(receipts),
            origin: tap(receipts),
        },
    }
}

/// The version directories of a formula, cask or tool, and whether that is all of them.
fn version_names(
    work: &mut ProviderWork<'_>,
    rack: &Path,
    reasons: &mut Reasons,
) -> (Vec<String>, bool) {
    match work.list(rack) {
        Ok(listing) => directory_names(work, rack, &listing, reasons),
        Err(FileIssue::Budget(reason)) => {
            reasons.insert(reason);
            (Vec::new(), false)
        }
        Err(_) => {
            reasons.insert(CoverageReason::ItemsUnreadable);
            (Vec::new(), false)
        }
    }
}

/// The names of the directories in a listing of `directory`, and whether that is all of them.
///
/// A link to one of these directories is an alias, such as `latest` or the old name of a renamed
/// formula. Its target is listed already, or it was removed and the alias stayed behind. Any
/// other link stands for something that is not listed.
fn directory_names(
    work: &ProviderWork<'_>,
    directory: &Path,
    listing: &Listing,
    reasons: &mut Reasons,
) -> (Vec<String>, bool) {
    let (names, all_names) = listing.names(EntryKind::Directory, reasons);
    let (links, all_links) = listing.names(EntryKind::Symlink, reasons);
    let real = if links.is_empty() {
        None
    } else {
        work.check()
            .ok()
            .and_then(|()| fs::canonicalize(directory).ok())
    };
    let is_alias = |link: &String| {
        if let Err(reason) = work.check() {
            reasons.insert(reason);
            return false;
        }
        let link = directory.join(link);
        match fs::canonicalize(&link) {
            Ok(target) => real
                .as_ref()
                .and_then(|real| target.strip_prefix(real).ok()?.to_str())
                .is_some_and(|below| {
                    names
                        .binary_search_by(|name| name.as_str().cmp(below))
                        .is_ok()
                }),
            Err(error) => error.kind() == ErrorKind::NotFound && names_an_entry_beside(&link),
        }
    };
    let only_aliases = links.iter().all(is_alias);
    if !only_aliases {
        reasons.insert(CoverageReason::ItemsUnreadable);
    }
    (names, all_names && all_links && only_aliases)
}

/// Whether a link is written as the plain name of another visible entry in its own directory.
fn names_an_entry_beside(link: &Path) -> bool {
    fs::read_link(link).is_ok_and(|target| {
        let target = target.strip_prefix(".").unwrap_or(&target);
        target.file_name().is_some_and(|name| {
            Path::new(name) == target && !name.as_encoded_bytes().starts_with(b".")
        })
    })
}

/// A shorter list would look like a removal, so part of a list is unknown.
fn known_versions(versions: Vec<String>, whole: bool) -> Field<Vec<RawId>> {
    if !whole {
        return Field::Unknown;
    }
    Field::Known(
        versions
            .into_iter()
            .map(|version| RawId::provider(version, IdRule::Version))
            .collect(),
    )
}

fn receipt(
    work: &mut ProviderWork<'_>,
    directory: &Path,
    reasons: &mut Reasons,
) -> Option<HomebrewReceipt> {
    let receipt = work
        .receipt(
            &directory.join(RECEIPT_NAME),
            MAX_RECEIPT_BYTES,
            MAX_RECEIPT_TOTAL_BYTES,
        )
        .map_err(|issue| match issue {
            FileIssue::Unstable => CoverageReason::UnstableObservation,
            FileIssue::Budget(reason) => reason,
            _ => CoverageReason::ItemsUnreadable,
        })
        .and_then(|bytes| {
            parse::homebrew_receipt(&bytes).map_err(|_| CoverageReason::ItemsUnreadable)
        });
    match receipt {
        Ok(value) => Some(value),
        Err(reason) => {
            reasons.insert(reason);
            None
        }
    }
}

/// What the receipts of all installed versions say together. `None` is a receipt that could
/// not be read. It may name a request, so without another request the answer is unknown.
fn requested(receipts: &[Option<HomebrewReceipt>]) -> Requested {
    let stated: Vec<_> = receipts
        .iter()
        .map(|receipt| {
            let Some(receipt) = receipt else {
                return Requested::Unknown;
            };
            match (
                receipt.installed_on_request,
                receipt.installed_as_dependency,
            ) {
                (Some(true), _) => Requested::ByUser,
                (_, Some(true)) => Requested::Dependency,
                (Some(false), _) => Requested::NotRequested,
                (None, _) => Requested::Unknown,
            }
        })
        .collect();
    [
        Requested::ByUser,
        Requested::Unknown,
        Requested::Dependency,
        Requested::NotRequested,
    ]
    .into_iter()
    .find(|answer| stated.contains(answer))
    .unwrap_or(Requested::Unknown)
}

/// The tap, when all receipts name the same one.
fn tap(receipts: &[Option<HomebrewReceipt>]) -> Field<RawId> {
    let mut taps: BTreeSet<_> = receipts
        .iter()
        .map(|receipt| receipt.as_ref().and_then(HomebrewReceipt::tap))
        .collect();
    match (taps.pop_first(), taps.is_empty()) {
        (Some(Some(tap)), true) => Field::Known(RawId::provider(tap.into(), IdRule::Reference)),
        _ => Field::Unknown,
    }
}

/// Lists the toolchains rustup installed.
fn rustup(env: &ScanEnv, budget: &Budget) -> Collected {
    let home = match env
        .absolute_var("RUSTUP_HOME")
        .map_or_else(|| below_home(env, ".rustup"), Ok)
    {
        Ok(home) => home,
        Err(reason) => return Collected::failed(reason),
    };
    let toolchains = home.join("toolchains");
    ProviderWork::new(budget, Some(MAX_ENTRIES)).observe(
        ProviderKind::Rustup,
        |work| {
            [
                work.directory(&home, None),
                work.directory(&toolchains, Some(&home)),
            ]
        },
        |work| rustup_once(env, work, &toolchains),
    )
}

fn rustup_once(env: &ScanEnv, work: &mut ProviderWork<'_>, toolchains: &Path) -> Collected {
    let listing = match work.list(toolchains) {
        Ok(listing) => listing,
        Err(issue) => return without_directory(issue),
    };
    let mut reasons = Reasons::new();
    let mut items = Vec::new();
    // A link is a custom toolchain. Its target is private, and nothing in it is run.
    let (linked, _) = listing.names(EntryKind::Symlink, &mut reasons);
    for name in linked {
        items.push(toolchain(name, Field::Unknown));
    }
    let (installed, _) = listing.names(EntryKind::Directory, &mut reasons);
    for name in installed {
        if let Err(reason) = work.check() {
            reasons.insert(reason);
            break;
        }
        let version = toolchain_version(env, work, &toolchains.join(&name));
        items.push(toolchain(name, known_version(version, &mut reasons)));
    }
    with_reasons(items, reasons)
}

fn toolchain(name: String, versions: Field<Vec<RawId>>) -> RawItem {
    let name = RawId::provider(name, IdRule::Package);
    runtime(RUSTUP_AT, ItemClass::LanguageRuntimes, name, versions)
}

/// Asks the compiler inside a toolchain. Links are not followed, because they can lead to the
/// proxies of rustup.
fn toolchain_version(
    env: &ScanEnv,
    work: &mut ProviderWork<'_>,
    toolchain: &Path,
) -> Result<String, CoverageReason> {
    let bin = toolchain.join("bin");
    let rustc = bin.join("rustc");
    if presence::presence(&bin) != Some(PresenceKind::Directory)
        || presence::presence(&rustc) != Some(PresenceKind::File)
    {
        return Err(CoverageReason::VersionUnavailable);
    }
    version(env, work.command()?, &rustc, parse::rustc_version)
}

/// Lists the tools mise installed, with all their versions.
fn mise(env: &ScanEnv, budget: &Budget) -> Collected {
    let data = match user_data_dir(env, "MISE_DATA_DIR", "mise") {
        Ok(data) => data,
        Err(reason) => return Collected::failed(reason),
    };
    let installs = data.join("installs");
    ProviderWork::new(budget, None).observe(
        ProviderKind::Mise,
        |work| {
            [
                work.directory(&data, None),
                work.directory(&installs, Some(&data)),
            ]
        },
        |work| mise_once(work, &installs),
    )
}

fn mise_once(work: &mut ProviderWork<'_>, installs: &Path) -> Collected {
    let listing = match work.list(installs) {
        Ok(listing) => listing,
        Err(issue) => return without_directory(issue),
    };
    let mut reasons = Reasons::new();
    let (tools, _) = directory_names(work, installs, &listing, &mut reasons);
    let items = tools
        .into_iter()
        .filter_map(|tool| {
            let (versions, whole) = version_names(work, &installs.join(&tool), &mut reasons);
            if versions.is_empty() && whole {
                return None;
            }
            let class = mise_class(&tool);
            let name = RawId::provider(tool, IdRule::Package);
            Some(runtime(
                MISE_AT,
                class,
                name,
                known_versions(versions, whole),
            ))
        })
        .collect();
    with_reasons(items, reasons)
}

/// Reports the runtime that the system itself provides. Shims are not accepted.
fn system_runtime(
    env: &ScanEnv,
    budget: &Budget,
    at: CollectorScope,
    provider: ProviderKind,
    program: &str,
    parse: ParseVersion,
) -> Collected {
    ProviderWork::new(budget, Some(1)).observe_tool(
        env,
        program,
        provider,
        |_, source| [source],
        |work, program| {
            let mut reasons = Reasons::new();
            let version = work
                .command()
                .and_then(|budget| version(env, budget, program, parse));
            let versions = known_version(version, &mut reasons);
            let name = RawId::label(at.collector.name());
            let item = runtime(at, ItemClass::LanguageRuntimes, name, versions);
            with_reasons(vec![item], reasons)
        },
    )
}

type ParseVersion = fn(&[u8]) -> Result<String, Malformed>;

fn version(
    env: &ScanEnv,
    budget: &Budget,
    program: &Path,
    parse: ParseVersion,
) -> Result<String, CoverageReason> {
    let call = ToolCall {
        program,
        args: &[OsStr::new("--version")],
        limit: VERSION_LIMIT,
        extra_env: &[],
        accepted_exits: &[0],
    };
    let output = run_tool(env, budget, &call)?;
    parse(&output).map_err(|Malformed| CoverageReason::MalformedOutput)
}

/// The item is known to exist, so a failed call only makes its version unknown.
fn known_version(
    version: Result<String, CoverageReason>,
    reasons: &mut Reasons,
) -> Field<Vec<RawId>> {
    match version {
        Ok(version) => known_versions(vec![version], true),
        Err(reason) => {
            reasons.insert(reason);
            Field::Unknown
        }
    }
}

/// No runtime source states who asked for an item or where it came from.
fn runtime(
    at: CollectorScope,
    class: ItemClass,
    name: RawId,
    versions: Field<Vec<RawId>>,
) -> RawItem {
    RawItem {
        at,
        class,
        name,
        slot: None,
        state: LiveState::Package {
            versions,
            requested: Requested::Unknown,
            origin: Field::Unknown,
        },
    }
}

fn without_directory(issue: FileIssue) -> Collected {
    match issue {
        FileIssue::Missing => Collected::unsupported(CoverageReason::ProviderMissing),
        issue => Collected::failed(issue.directory_reason()),
    }
}

fn with_reasons(items: Vec<RawItem>, reasons: Reasons) -> Collected {
    if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    }
}

#[cfg(all(test, unix))]
#[path = "tests/tools.rs"]
mod tests;
