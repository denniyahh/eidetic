//! System packages that the user asked rpm-ostree to layer, replace or remove, and Flatpak applications.

use super::coverage::scope::ProviderKind;
use super::host::{
    EntryKind, FileIssue, ProviderWork, Reasons, ToolCall, resolve_tool, run_tool,
    run_tool_with_exit, user_data_dir,
};
use super::parse::{self, FlatpakRow, Malformed, RequestedLayers, RpmAnswer};
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, Field, IdRule,
    ItemClass, LiveScope, LiveState, PresenceKind, RawId, RawItem, Requested, ScanEnv, presence,
};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

const RPM_OSTREE_AT: CollectorScope = CollectorScope {
    collector: Collector::RpmOstree,
    scope: LiveScope::System,
};
const FLATPAK_SYSTEM_AT: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::System,
};
const FLATPAK_USER_AT: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::User,
};

pub(super) const SPECS: &[CollectorSpec] = &[
    CollectorSpec {
        at: RPM_OSTREE_AT,
        limit: Duration::from_secs(20),
        collect: rpm_ostree,
    },
    CollectorSpec {
        at: FLATPAK_SYSTEM_AT,
        limit: Duration::from_secs(10),
        collect: |env, budget| flatpak(env, budget, FLATPAK_SYSTEM_AT),
    },
    CollectorSpec {
        at: FLATPAK_USER_AT,
        limit: Duration::from_secs(10),
        collect: |env, budget| flatpak(env, budget, FLATPAK_USER_AT),
    },
];

/// The limit of each tool call.
const CALL_LIMIT: Duration = Duration::from_secs(10);

/// rpm itself replaces the escapes.
const RPM_FORMAT: &str = r"%{NAME}\t%{EPOCHNUM}:%{VERSION}-%{RELEASE}\t%{ARCH}\n";

fn rpm_ostree(env: &ScanEnv, budget: &Budget) -> Collected {
    ProviderWork::new(budget, Some(1)).observe_tool(
        env,
        "rpm-ostree",
        ProviderKind::RpmOstree,
        |work, source| [work.directory(&env.system_root, None), source],
        |work, program| {
            let budget = match work.command() {
                Ok(budget) => budget,
                Err(reason) => return Collected::failed(reason),
            };
            match requested_layers(env, budget, program) {
                Ok(layers) => with_versions(env, budget, layers),
                Err(CoverageReason::ProviderMissing) => {
                    Collected::unsupported(CoverageReason::ProviderMissing)
                }
                Err(reason) => Collected::failed(reason),
            }
        },
    )
}

fn requested_layers(
    env: &ScanEnv,
    budget: &Budget,
    program: &Path,
) -> Result<RequestedLayers, CoverageReason> {
    let call = ToolCall {
        program,
        args: &["status", "--json", "--booted"].map(OsStr::new),
        limit: CALL_LIMIT,
        extra_env: &[],
        accepted_exits: &[0],
    };
    let output = run_tool(env, budget, &call).map_err(|reason| {
        // The tool can be installed on a system that does not use it.
        let marker = env.system_path("run/ostree-booted");
        if reason == CoverageReason::ProviderError
            && presence::presence(&marker) == Some(PresenceKind::Absent)
        {
            CoverageReason::ProviderMissing
        } else {
            reason
        }
    })?;
    parse::rpm_ostree_status(&output).map_err(|Malformed| CoverageReason::MalformedOutput)
}

/// One package in the request, before rpm was asked about it.
struct Layer {
    name: String,
    kind: RequestKind,
    /// Whether `name` is only a name, so that rpm can look it up.
    is_name: bool,
}

#[derive(Clone, Copy)]
enum RequestKind {
    Layered,
    Local,
    LocalFileOverride,
    BaseLocalReplacement,
    BaseRemoteReplacement,
    BaseRemoval,
}

impl RequestKind {
    fn origin(self) -> &'static str {
        match self {
            Self::Layered => "layered",
            Self::Local => "local",
            Self::LocalFileOverride => "local-fileoverride",
            Self::BaseLocalReplacement => "base-local-replacement",
            Self::BaseRemoteReplacement => "base-remote-replacement",
            Self::BaseRemoval => "base-image",
        }
    }

    fn slot(self) -> Option<&'static str> {
        match self {
            Self::Layered => None,
            Self::BaseRemoval => Some("base-removal"),
            _ => Some(self.origin()),
        }
    }
}

#[cfg(target_os = "linux")]
pub(super) fn retained_rpm_slot(slot: Option<&str>, origin: &Field<String>) -> bool {
    [
        RequestKind::Layered,
        RequestKind::Local,
        RequestKind::LocalFileOverride,
        RequestKind::BaseLocalReplacement,
        RequestKind::BaseRemoteReplacement,
        RequestKind::BaseRemoval,
    ]
    .into_iter()
    .any(|kind| {
        slot == kind.slot()
            && match origin {
                Field::Known(origin) => origin == kind.origin(),
                // A producer value may have been withheld during screening.
                Field::Withheld => true,
                Field::Unknown => false,
            }
    })
}

fn with_versions(env: &ScanEnv, budget: &Budget, requested: RequestedLayers) -> Collected {
    let mut reasons = Reasons::new();
    if requested.has_unlisted {
        reasons.insert(CoverageReason::ItemsUnreadable);
    }
    let mut layers = Vec::new();
    for (names, kind) in [
        (requested.packages, RequestKind::Layered),
        (
            requested.base_remote_replacements,
            RequestKind::BaseRemoteReplacement,
        ),
    ] {
        layers.extend(names.into_iter().map(|name| Layer {
            name,
            kind,
            is_name: true,
        }));
    }
    for (packages, kind) in [
        (requested.local_packages, RequestKind::Local),
        (
            requested.local_fileoverrides,
            RequestKind::LocalFileOverride,
        ),
        (
            requested.base_local_replacements,
            RequestKind::BaseLocalReplacement,
        ),
    ] {
        for package in packages {
            // A version in the name would turn an upgrade into a removal and an addition.
            let name = parse::local_package_name(&package).map(str::to_owned);
            if name.is_none() {
                reasons.insert(CoverageReason::ItemsUnreadable);
            }
            layers.push(Layer {
                is_name: name.is_some(),
                name: name.unwrap_or(package),
                kind,
            });
        }
    }

    // The rule rejects a leading dash. The projection withholds the names it rejects.
    // rpm answers a repeated name twice, which would repeat its versions.
    let mut seen = BTreeSet::new();
    let names: Vec<_> = layers
        .iter()
        .filter(|layer| layer.is_name && IdRule::Package.accepts(&layer.name))
        .map(|layer| layer.name.as_str())
        .filter(|name| seen.insert(*name))
        .collect();
    let answer = installed_versions(env, budget, &names).unwrap_or_else(|reason| {
        reasons.insert(reason);
        RpmAnswer::default()
    });
    // A version is only known to be missing when rpm says that the package is not installed.
    let answered =
        |name: &&str| answer.versions.contains_key(*name) || answer.not_installed.contains(*name);
    if !names.iter().all(answered) {
        reasons.insert(CoverageReason::VersionUnavailable);
    }

    let mut items: Vec<_> = layers
        .iter()
        .map(|layer| {
            let versions = answer
                .versions
                .get(&layer.name)
                .filter(|_| layer.is_name)
                .map_or(Field::Unknown, |versions| {
                    let raw = |version: &String| RawId::provider(version.clone(), IdRule::Version);
                    Field::Known(versions.iter().map(raw).collect())
                });
            item(layer.name.clone(), layer.kind, versions)
        })
        .collect();
    items.extend(
        requested
            .base_removals
            .into_iter()
            .map(|name| item(name, RequestKind::BaseRemoval, Field::Unknown)),
    );
    if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    }
}

/// The lists of rpm-ostree hold only what the user requested.
fn item(name: String, kind: RequestKind, versions: Field<Vec<RawId>>) -> RawItem {
    RawItem {
        at: RPM_OSTREE_AT,
        class: ItemClass::Packages,
        name: RawId::provider(name, IdRule::Package),
        slot: kind.slot().map(RawId::label),
        state: LiveState::Package {
            versions,
            requested: Requested::ByUser,
            origin: Field::Known(RawId::label(kind.origin())),
        },
    }
}

/// Asks rpm about checked names. The caller must check that it answered for each of them.
///
/// rpm exits with the number of unknown names, up to 254. With any other number it failed, and
/// may have left out rows.
fn installed_versions(
    env: &ScanEnv,
    budget: &Budget,
    names: &[&str],
) -> Result<RpmAnswer, CoverageReason> {
    if names.is_empty() {
        return Ok(RpmAnswer::default());
    }
    let program = resolve_tool(env, "rpm").ok_or(CoverageReason::VersionUnavailable)?;
    let any_exit: Vec<_> = (0..=255).collect();
    let args: Vec<_> = ["-q", "--qf", RPM_FORMAT, "--"]
        .iter()
        .chain(names)
        .map(OsStr::new)
        .collect();
    let call = ToolCall {
        program: &program,
        args: &args,
        limit: CALL_LIMIT,
        extra_env: &[],
        accepted_exits: &any_exit,
    };
    let (output, exit) = run_tool_with_exit(env, budget, &call)?;
    let answer = parse::rpm_rows(&output).map_err(|Malformed| CoverageReason::MalformedOutput)?;
    if usize::try_from(exit) == Ok(answer.not_installed.len().min(254)) {
        Ok(answer)
    } else {
        Err(CoverageReason::ProviderError)
    }
}

/// Lists the applications of one installation. The tool prints nothing and exits 0 when it
/// cannot read the installation, so its answer is compared with the directories.
fn flatpak(env: &ScanEnv, budget: &Budget, at: CollectorScope) -> Collected {
    if let Err(reason) = budget.allow(Duration::MAX) {
        return Collected::failed(reason);
    }
    let Some(program) = resolve_tool(env, "flatpak") else {
        return Collected::unsupported(CoverageReason::ProviderMissing);
    };
    let installation = match flatpak_installation(env, at.scope) {
        Ok(installation) => installation,
        Err(reason) => return Collected::failed(reason),
    };
    let installation_anchor = match at.scope {
        LiveScope::System if env.absolute_var("FLATPAK_SYSTEM_DIR").is_none() => {
            Some(env.system_root.clone())
        }
        LiveScope::User if env.absolute_var("FLATPAK_USER_DIR").is_none() => env
            .absolute_var("XDG_DATA_HOME")
            .or_else(|| env.home.clone()),
        _ => None,
    };
    let config_override = env.absolute_var("FLATPAK_CONFIG_DIR");
    let config_anchor = config_override
        .is_none()
        .then_some(env.system_root.as_path());
    let config = config_override.unwrap_or_else(|| env.system_path("etc/flatpak"));
    ProviderWork::new(budget, Some(1)).observe(
        ProviderKind::Flatpak,
        |work| {
            let installed = work.directory(&installation, installation_anchor.as_deref());
            let configured = work.directory(&config, config_anchor);
            let installation_child_anchor = if installed.is_some_and(|source| source.is_present()) {
                Some(installation.as_path())
            } else {
                installation_anchor.as_deref()
            };
            let config_child_anchor = if configured.is_some_and(|source| source.is_present()) {
                Some(config.as_path())
            } else {
                config_anchor
            };
            [
                installed,
                work.directory(&installation.join("repo"), installation_child_anchor),
                work.directory(&installation.join("app"), installation_child_anchor),
                configured,
                work.directory(&config.join("installations.d"), config_child_anchor),
            ]
        },
        |work| flatpak_once(env, work, at, &program, &installation, &config),
    )
}

fn flatpak_once(
    env: &ScanEnv,
    work: &mut ProviderWork<'_>,
    at: CollectorScope,
    program: &Path,
    installation: &Path,
    config: &Path,
) -> Collected {
    let mut reasons = Reasons::new();
    let rows = (|| {
        let on_disk = deployed_applications(work, installation, &mut reasons)?;
        let mut rows = Vec::new();
        if has_repository(work, installation)? {
            rows = flatpak_list(env, work.command()?, program, at.scope)?;
        }
        let mut listed: Vec<_> = rows.iter().map(deployment).collect();
        listed.sort_unstable();
        if listed != on_disk {
            reasons.insert(CoverageReason::CountMismatch);
        }
        Ok(rows)
    })();
    let rows = match rows {
        Ok(rows) => rows,
        Err(reason) => return Collected::failed(reason),
    };
    if at.scope == LiveScope::System {
        reasons.extend(extra_installations(work, config));
    }
    let items = rows.into_iter().map(|row| application(at, row)).collect();
    if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    }
}

fn flatpak_installation(env: &ScanEnv, scope: LiveScope) -> Result<PathBuf, CoverageReason> {
    if scope == LiveScope::System {
        return Ok(env
            .absolute_var("FLATPAK_SYSTEM_DIR")
            .unwrap_or_else(|| env.system_path("var/lib/flatpak")));
    }
    user_data_dir(env, "FLATPAK_USER_DIR", "flatpak")
}

/// Whether to run the tool. Without a repository it could create one.
fn has_repository(
    work: &mut ProviderWork<'_>,
    installation: &Path,
) -> Result<bool, CoverageReason> {
    match work.list(&installation.join("repo")) {
        Ok(_) => Ok(true),
        Err(FileIssue::Missing) => Ok(false),
        Err(issue) => Err(issue.directory_reason()),
    }
}

/// An application ID, architecture and branch.
type Deployment = [String; 3];

fn deployment(row: &FlatpakRow) -> Deployment {
    [row.id.clone(), row.arch.clone(), row.branch.clone()]
}

/// The deployed applications in `app/ID/ARCH/BRANCH`, sorted. Links such as `current` point to
/// one of them.
fn deployed_applications(
    work: &mut ProviderWork<'_>,
    installation: &Path,
    reasons: &mut Reasons,
) -> Result<Vec<Deployment>, CoverageReason> {
    let apps = installation.join("app");
    let ids = match work.list(&apps) {
        Ok(listing) => listing.names(EntryKind::Directory, reasons).0,
        // An installation without the directory never had an application.
        Err(FileIssue::Missing) => Vec::new(),
        Err(issue) => return Err(issue.directory_reason()),
    };
    let mut below = |directory: &Path| match work.list(directory) {
        Ok(listing) => listing.names(EntryKind::Directory, reasons).0,
        Err(issue) => {
            reasons.insert(match issue {
                FileIssue::Budget(reason) => reason,
                _ => CoverageReason::ItemsUnreadable,
            });
            Vec::new()
        }
    };
    let mut branches = Vec::new();
    for id in ids {
        let archs = apps.join(&id);
        for arch in below(&archs) {
            for branch in below(&archs.join(&arch)) {
                branches.push([id.clone(), arch.clone(), branch]);
            }
        }
    }
    branches.retain(|[id, arch, branch]| {
        if let Err(reason) = work.check() {
            reasons.insert(reason);
            return false;
        }
        let active = apps.join(id).join(arch).join(branch).join("active");
        match presence::presence(&active) {
            Some(PresenceKind::Absent) => false,
            Some(_) => true,
            None => {
                reasons.insert(CoverageReason::ItemsUnreadable);
                false
            }
        }
    });
    branches.sort_unstable();
    Ok(branches)
}

fn flatpak_list(
    env: &ScanEnv,
    budget: &Budget,
    program: &Path,
    scope: LiveScope,
) -> Result<Vec<FlatpakRow>, CoverageReason> {
    // The tool writes to its cache, and this directory is removed when the call is over.
    let cache = tempfile::tempdir().map_err(|_| CoverageReason::CollectorError)?;
    let directories: Vec<_> = [
        "FLATPAK_SYSTEM_DIR",
        "FLATPAK_USER_DIR",
        "FLATPAK_CONFIG_DIR",
        "XDG_DATA_HOME",
    ]
    .into_iter()
    .filter_map(|name| Some((name, env.absolute_var(name)?)))
    .collect();
    let extra_env: Vec<_> = directories
        .iter()
        .map(|(name, directory)| (*name, directory.as_os_str()))
        .chain([("XDG_CACHE_HOME", cache.path().as_os_str())])
        .collect();
    let installation = if scope == LiveScope::System {
        "--system"
    } else {
        "--user"
    };
    let columns = "--columns=application,version,branch,arch,origin";
    let call = ToolCall {
        program,
        args: &["list", "--app", installation, columns].map(OsStr::new),
        limit: CALL_LIMIT,
        extra_env: &extra_env,
        accepted_exits: &[0],
    };
    let output = run_tool(env, budget, &call)?;
    parse::flatpak_rows(&output).map_err(|Malformed| CoverageReason::MalformedOutput)
}

/// Why other system installations may be missing from the report. They are not scanned.
fn extra_installations(work: &mut ProviderWork<'_>, config: &Path) -> Option<CoverageReason> {
    match work.list(&config.join("installations.d")) {
        Ok(listing) if listing.is_empty() => None,
        Ok(_) => Some(CoverageReason::ExtraInstallations),
        Err(FileIssue::Missing) => None,
        Err(issue) => Some(issue.directory_reason()),
    }
}

/// Flatpak does not record who asked for an application.
fn application(at: CollectorScope, row: FlatpakRow) -> RawItem {
    let slot = format!("{}/{}", row.arch, row.branch);
    let known = |text: String, rule| (!text.is_empty()).then(|| RawId::provider(text, rule));
    RawItem {
        at,
        class: ItemClass::Applications,
        name: RawId::provider(row.id, IdRule::Package),
        slot: Some(RawId::provider(slot, IdRule::Reference)),
        state: LiveState::Package {
            versions: known(row.version, IdRule::Version)
                .map_or(Field::Unknown, |version| Field::Known(vec![version])),
            requested: Requested::Unknown,
            origin: known(row.origin, IdRule::Reference).map_or(Field::Unknown, Field::Known),
        },
    }
}

#[cfg(all(test, unix))]
#[path = "tests/packages.rs"]
mod tests;
