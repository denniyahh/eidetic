//! Developer tools and applications from Homebrew.
//!
//! Everything comes from the files Homebrew keeps. `brew` never runs, because even its list and
//! version commands write to disk.

use super::host::{EntryKind, FileIssue, Listing, list_dir, read_regular};
use super::parse::{self, HomebrewReceipt};
use super::{
    Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, Field, IdRule, ItemClass,
    LiveScope, LiveState, PresenceKind, RawId, RawItem, Requested, ScanEnv, presence,
};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

/// The Linux prefix is shared by all users.
const HOMEBREW_AT: CollectorScope = CollectorScope {
    collector: Collector::Homebrew,
    scope: LiveScope::System,
};

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: HOMEBREW_AT,
    limit: Duration::from_secs(10),
    collect: |env, _| homebrew(env),
}];

const RECEIPT_NAME: &str = "INSTALL_RECEIPT.json";
const MAX_RECEIPT_BYTES: u64 = 1024 * 1024;
const MAX_ENTRIES: usize = 20_000;

type Reasons = BTreeSet<CoverageReason>;
/// Reads one formula or cask from its directory. `None` when nothing is installed there.
type ReadItem = fn(&Path, String, &mut Reasons) -> Option<RawItem>;

fn homebrew(env: &ScanEnv) -> Collected {
    let prefix = env.homebrew_prefix();
    let sources: [(&str, ReadItem); 2] = [("Cellar", formula), ("Caskroom", cask)];
    let mut items = Vec::new();
    let mut reasons = Reasons::new();
    let mut readable = false;
    for (below_prefix, read) in sources {
        let directory = prefix.join(below_prefix);
        match list_dir(&directory, MAX_ENTRIES) {
            Ok(listing) => {
                readable = true;
                let (names, _) = directory_names(listing, &mut reasons);
                items.extend(
                    names
                        .into_iter()
                        .filter_map(|name| read(&directory.join(&name), name, &mut reasons)),
                );
            }
            // Homebrew creates each directory with the first install.
            Err(FileIssue::Missing) => {}
            Err(issue) => {
                reasons.insert(directory_reason(issue));
            }
        }
    }
    if readable {
        return if reasons.is_empty() {
            Collected::complete(items)
        } else {
            Collected::partial(items, reasons)
        };
    }
    if let Some(reason) = reasons.pop_first() {
        return Collected::failed(reason);
    }
    match list_dir(&prefix, MAX_ENTRIES) {
        Ok(_) => Collected::complete(Vec::new()),
        Err(FileIssue::Missing) => Collected::unsupported(CoverageReason::ProviderMissing),
        Err(issue) => Collected::failed(directory_reason(issue)),
    }
}

fn directory_reason(issue: FileIssue) -> CoverageReason {
    match issue {
        FileIssue::Denied => CoverageReason::AccessDenied,
        FileIssue::Missing
        | FileIssue::NotRegular
        | FileIssue::TooLarge
        | FileIssue::Unreadable => CoverageReason::ItemsUnreadable,
    }
}

fn formula(rack: &Path, name: String, reasons: &mut Reasons) -> Option<RawItem> {
    let (versions, whole) = version_names(rack, reasons);
    if versions.is_empty() && whole {
        return None;
    }
    let mut receipts: Vec<_> = versions
        .iter()
        .map(|version| receipt(&rack.join(version), reasons))
        .collect();
    if !whole {
        // The versions that could not be listed have receipts too.
        receipts.push(None);
    }
    let versions = known_versions(versions, whole);
    Some(item(ItemClass::DevelopmentTools, name, versions, &receipts))
}

fn cask(rack: &Path, token: String, reasons: &mut Reasons) -> Option<RawItem> {
    let metadata = rack.join(".metadata");
    let (versions, whole) = version_names(rack, reasons);
    if versions.is_empty() && whole && presence::presence(&metadata) == Some(PresenceKind::Absent) {
        return None;
    }
    let receipts = [receipt(&metadata, reasons)];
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

/// The directories below a formula or cask, and whether that is all of them.
fn version_names(rack: &Path, reasons: &mut Reasons) -> (Vec<String>, bool) {
    if let Ok(listing) = list_dir(rack, MAX_ENTRIES) {
        directory_names(listing, reasons)
    } else {
        reasons.insert(CoverageReason::ItemsUnreadable);
        (Vec::new(), false)
    }
}

/// The names of real directories, and whether that is all of them. A renamed formula leaves a
/// link to its new name, which would count it twice. Hidden directories hold metadata.
fn directory_names(listing: Listing, reasons: &mut Reasons) -> (Vec<String>, bool) {
    let mut whole = listing.unreadable == 0;
    let mut names = Vec::new();
    for row in listing.rows {
        if row.kind == EntryKind::Directory {
            match row.name {
                Some(name) if name.starts_with('.') => {}
                Some(name) => names.push(name),
                None => whole = false,
            }
        }
    }
    if !whole {
        reasons.insert(CoverageReason::ItemsUnreadable);
    }
    if listing.limit_reached {
        reasons.insert(CoverageReason::LimitReached);
    }
    (names, whole && !listing.limit_reached)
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

fn receipt(directory: &Path, reasons: &mut Reasons) -> Option<HomebrewReceipt> {
    let receipt = read_regular(&directory.join(RECEIPT_NAME), MAX_RECEIPT_BYTES)
        .ok()
        .and_then(|bytes| parse::homebrew_receipt(&bytes).ok());
    if receipt.is_none() {
        reasons.insert(CoverageReason::ItemsUnreadable);
    }
    receipt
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

/// The tap, when the receipts name exactly one.
fn tap(receipts: &[Option<HomebrewReceipt>]) -> Field<RawId> {
    let mut taps: BTreeSet<_> = receipts
        .iter()
        .flatten()
        .filter_map(HomebrewReceipt::tap)
        .collect();
    match (taps.pop_first(), taps.is_empty()) {
        (Some(tap), true) => Field::Known(RawId::provider(tap.into(), IdRule::Reference)),
        _ => Field::Unknown,
    }
}

#[cfg(all(test, unix))]
#[path = "tests/tools.rs"]
mod tests;
