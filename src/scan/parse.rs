//! Parsers from provider bytes to the approved fields. Other fields are never kept.
//!
//! Integration tests compile this file by path, so it uses nothing from this crate and has no
//! test module.

use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// The input is not what the provider writes. It holds no text from the input.
pub(super) struct Malformed;

/// The packages a user asked rpm-ostree to change in the booted deployment.
pub(super) struct RequestedLayers {
    /// Names, or capabilities that a package provides.
    pub(super) packages: Vec<String>,
    /// Full package strings, such as `example-local-1.2.3-1.x86_64`.
    pub(super) local_packages: Vec<String>,
    pub(super) base_removals: Vec<String>,
    /// Full package strings of local packages that may replace files of other packages.
    pub(super) local_fileoverrides: Vec<String>,
    /// Full package strings of local packages that replace a package of the base image.
    pub(super) base_local_replacements: Vec<String>,
    /// Names of packages that replace a package of the base image with one from a repository.
    pub(super) base_remote_replacements: Vec<String>,
    /// Whether there are changes that none of these lists names.
    pub(super) has_unlisted: bool,
}

#[derive(Deserialize)]
struct Status {
    deployments: Vec<Deployment>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Deployment {
    #[serde(default)]
    booted: bool,
    requested_packages: Option<Vec<String>>,
    requested_local_packages: Option<Vec<String>>,
    requested_base_removals: Option<Vec<String>>,
    // Older versions may not write the keys below, so an absent one is empty.
    #[serde(default)]
    requested_local_fileoverride_packages: Vec<String>,
    #[serde(default)]
    requested_base_local_replacements: Vec<String>,
    /// Each source with its package names.
    #[serde(default)]
    requested_base_remote_replacements: Vec<(String, Vec<String>)>,
    /// The replacements in effect, by source.
    #[serde(default)]
    base_remote_replacements: BTreeMap<String, Vec<Value>>,
    #[serde(default)]
    requested_modules: Vec<String>,
    #[serde(default)]
    requested_modules_enabled: Vec<String>,
}

/// Parses `rpm-ostree status --json`. Every version writes the first three lists, so without one
/// of them evidence is missing.
pub(super) fn rpm_ostree_status(bytes: &[u8]) -> Result<RequestedLayers, Malformed> {
    let status: Status = serde_json::from_slice(bytes).map_err(|_| Malformed)?;
    let booted = status
        .deployments
        .into_iter()
        .find(|deployment| deployment.booted)
        .ok_or(Malformed)?;
    // Both keys name a source in the same way. A request without an effect is normal.
    let requests = &booted.requested_base_remote_replacements;
    let is_requested = |source: &String, name: &str| {
        requests
            .iter()
            .any(|(from, names)| from == source && names.iter().any(|requested| requested == name))
    };
    let has_unrequested = booted
        .base_remote_replacements
        .iter()
        .flat_map(|(source, applied)| applied.iter().map(move |entry| (source, entry)))
        // An entry is the new and the old package. Each starts with its full string and its name.
        .any(|(source, entry)| {
            !entry[0][1]
                .as_str()
                .is_some_and(|name| is_requested(source, name))
        });
    let has_unlisted = !booted.requested_modules.is_empty()
        || !booted.requested_modules_enabled.is_empty()
        || has_unrequested;
    let base_remote_replacements = booted
        .requested_base_remote_replacements
        .into_iter()
        .flat_map(|(_, names)| names)
        .collect();
    Ok(RequestedLayers {
        packages: booted.requested_packages.ok_or(Malformed)?,
        local_packages: booted.requested_local_packages.ok_or(Malformed)?,
        base_removals: booted.requested_base_removals.ok_or(Malformed)?,
        local_fileoverrides: booted.requested_local_fileoverride_packages,
        base_local_replacements: booted.requested_base_local_replacements,
        base_remote_replacements,
        has_unlisted,
    })
}

/// The name in `NAME-VERSION-RELEASE.ARCH`. Only the name may contain a dash.
pub(super) fn local_package_name(package: &str) -> Option<&str> {
    let (rest, arch) = package.rsplit_once('.')?;
    let (rest, release) = rest.rsplit_once('-')?;
    let (name, version) = rest.rsplit_once('-')?;
    // Without this check, a string without an architecture would split inside its version.
    let is_arch = arch.starts_with(|first: char| first.is_ascii_alphabetic())
        && arch
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
    (is_arch && !name.is_empty() && !version.is_empty() && !release.is_empty()).then_some(name)
}

/// What `rpm -q` said about a list of names.
#[derive(Default)]
pub(super) struct RpmAnswer {
    /// The installed versions of each name, with and without its architecture.
    pub(super) versions: BTreeMap<String, Vec<String>>,
    /// Names that rpm says are not installed. A capability is one of them.
    pub(super) not_installed: BTreeSet<String>,
}

/// Parses rows of name, version and architecture. rpm mixes them with messages, so other lines
/// are ignored.
pub(super) fn rpm_rows(bytes: &[u8]) -> Result<RpmAnswer, Malformed> {
    let text = std::str::from_utf8(bytes).map_err(|_| Malformed)?;
    let mut answer = RpmAnswer {
        versions: BTreeMap::new(),
        not_installed: BTreeSet::new(),
    };
    for line in text.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if let [name, version, arch] = fields[..] {
            // A request can name the architecture too.
            for requested in [name.into(), format!("{name}.{arch}")] {
                let versions = answer.versions.entry(requested).or_default();
                versions.push(version.into());
            }
        } else if let Some(name) = line
            .strip_prefix("package ")
            .and_then(|rest| rest.strip_suffix(" is not installed"))
        {
            answer.not_installed.insert(name.into());
        }
    }
    Ok(answer)
}

/// One application that `flatpak list` printed.
pub(super) struct FlatpakRow {
    pub(super) id: String,
    /// Empty when the application states no version.
    pub(super) version: String,
    pub(super) branch: String,
    pub(super) arch: String,
    pub(super) origin: String,
}

/// Parses rows of application, version, branch, architecture and origin. One other line means
/// that the format is not the expected one, so no row counts.
pub(super) fn flatpak_rows(bytes: &[u8]) -> Result<Vec<FlatpakRow>, Malformed> {
    let text = std::str::from_utf8(bytes).map_err(|_| Malformed)?;
    text.lines()
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            let [id, version, branch, arch, origin] = fields[..] else {
                return Err(Malformed);
            };
            Ok(FlatpakRow {
                id: id.into(),
                version: version.into(),
                branch: branch.into(),
                arch: arch.into(),
                origin: origin.into(),
            })
        })
        .collect()
}

/// The version in `rustc 1.90.0 (0000000 2026-01-01)`.
pub(super) fn rustc_version(bytes: &[u8]) -> Result<String, Malformed> {
    version_after(bytes, "rustc ")
}

/// The version in `Python 3.14.1`.
pub(super) fn python_version(bytes: &[u8]) -> Result<String, Malformed> {
    version_after(bytes, "Python ")
}

/// The version in `v24.2.0`.
pub(super) fn node_version(bytes: &[u8]) -> Result<String, Malformed> {
    version_after(bytes, "v")
}

/// The first word after `prefix` in output of exactly one line.
fn version_after(bytes: &[u8], prefix: &str) -> Result<String, Malformed> {
    let text = std::str::from_utf8(bytes).map_err(|_| Malformed)?;
    let mut lines = text.lines();
    let (Some(line), None) = (lines.next(), lines.next()) else {
        return Err(Malformed);
    };
    line.strip_prefix(prefix)
        .and_then(|rest| rest.split(' ').next())
        .filter(|version| version.starts_with(|first: char| first.is_ascii_digit()))
        .map(str::to_owned)
        .ok_or(Malformed)
}

/// The approved fields of a Homebrew install receipt. Receipts often leave them out, and a
/// field that is absent states nothing.
#[derive(Deserialize)]
pub(super) struct HomebrewReceipt {
    pub(super) installed_on_request: Option<bool>,
    pub(super) installed_as_dependency: Option<bool>,
    source: Option<ReceiptSource>,
}

#[derive(Deserialize)]
struct ReceiptSource {
    tap: Option<String>,
}

impl HomebrewReceipt {
    pub(super) fn tap(&self) -> Option<&str> {
        self.source.as_ref()?.tap.as_deref()
    }
}

pub(super) fn homebrew_receipt(bytes: &[u8]) -> Result<HomebrewReceipt, Malformed> {
    serde_json::from_slice(bytes).map_err(|_| Malformed)
}
