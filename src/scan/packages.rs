//! System packages that the user asked rpm-ostree to layer or remove.

use super::host::{ToolCall, resolve_tool, run_tool};
use super::parse::{self, Malformed, RequestedLayers, RpmAnswer};
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, Field, IdRule,
    ItemClass, LiveScope, LiveState, PresenceKind, RawId, RawItem, Requested, ScanEnv, presence,
};
use std::collections::BTreeSet;
use std::ffi::OsStr;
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
        collect: |_, _| Collected::complete(Vec::new()),
    },
    CollectorSpec {
        at: FLATPAK_USER_AT,
        limit: Duration::from_secs(10),
        collect: |_, _| Collected::complete(Vec::new()),
    },
];

/// The limit of each of the two tool calls.
const CALL_LIMIT: Duration = Duration::from_secs(10);

/// rpm itself replaces the escapes.
const RPM_FORMAT: &str = r"%{NAME}\t%{EPOCHNUM}:%{VERSION}-%{RELEASE}\t%{ARCH}\n";

fn rpm_ostree(env: &ScanEnv, budget: &Budget) -> Collected {
    match requested_layers(env, budget) {
        Ok(layers) => with_versions(env, budget, layers),
        Err(CoverageReason::ProviderMissing) => {
            Collected::unsupported(CoverageReason::ProviderMissing)
        }
        Err(reason) => Collected::failed(reason),
    }
}

fn requested_layers(env: &ScanEnv, budget: &Budget) -> Result<RequestedLayers, CoverageReason> {
    let program = resolve_tool(env, "rpm-ostree").ok_or(CoverageReason::ProviderMissing)?;
    let call = ToolCall {
        program: &program,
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
    origin: &'static str,
    /// Whether `name` is only a name, so that rpm can look it up.
    is_name: bool,
}

fn with_versions(env: &ScanEnv, budget: &Budget, requested: RequestedLayers) -> Collected {
    let mut reasons = BTreeSet::new();
    let mut layers: Vec<_> = requested
        .packages
        .into_iter()
        .map(|name| Layer {
            name,
            origin: "layered",
            is_name: true,
        })
        .collect();
    for package in requested.local_packages {
        // A version in the name would turn an upgrade into a removal and an addition.
        let name = parse::local_package_name(&package).map(str::to_owned);
        if name.is_none() {
            reasons.insert(CoverageReason::ItemsUnreadable);
        }
        layers.push(Layer {
            is_name: name.is_some(),
            name: name.unwrap_or(package),
            origin: "local",
        });
    }

    // The rule rejects a leading dash. The projection withholds the names it rejects.
    let names: Vec<_> = layers
        .iter()
        .filter(|layer| layer.is_name && IdRule::Package.accepts(&layer.name))
        .map(|layer| layer.name.as_str())
        .collect();
    let answer = installed_versions(env, budget, &names);
    // rpm also exits 1 when its database is broken, so a version is only known to be missing
    // when rpm says that the package is not installed.
    let answered = |name: &&str| {
        answer.as_ref().is_some_and(|answer| {
            answer.versions.contains_key(*name) || answer.not_installed.contains(*name)
        })
    };
    if !names.iter().all(answered) {
        reasons.insert(CoverageReason::VersionUnavailable);
    }

    let mut items: Vec<_> = layers
        .iter()
        .map(|layer| {
            let versions = answer
                .as_ref()
                .filter(|_| layer.is_name)
                .and_then(|answer| answer.versions.get(&layer.name))
                .map_or(Field::Unknown, |versions| {
                    let raw = |version: &String| RawId::provider(version.clone(), IdRule::Version);
                    Field::Known(versions.iter().map(raw).collect())
                });
            item(layer.name.clone(), None, versions, layer.origin)
        })
        .collect();
    items.extend(requested.base_removals.into_iter().map(|name| {
        let slot = Some(RawId::label("base-removal"));
        item(name, slot, Field::Unknown, "base-image")
    }));
    if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    }
}

/// The lists of rpm-ostree hold only what the user requested.
fn item(
    name: String,
    slot: Option<RawId>,
    versions: Field<Vec<RawId>>,
    origin: &'static str,
) -> RawItem {
    RawItem {
        at: RPM_OSTREE_AT,
        class: ItemClass::Packages,
        name: RawId::provider(name, IdRule::Package),
        slot,
        state: LiveState::Package {
            versions,
            requested: Requested::ByUser,
            origin: Field::Known(RawId::label(origin)),
        },
    }
}

/// Asks rpm about checked names. `None` when it gave no usable answer.
fn installed_versions(env: &ScanEnv, budget: &Budget, names: &[&str]) -> Option<RpmAnswer> {
    if names.is_empty() {
        return None;
    }
    let program = resolve_tool(env, "rpm")?;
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
        // One unknown name gives exit 1.
        accepted_exits: &[0, 1],
    };
    let output = run_tool(env, budget, &call).ok()?;
    parse::rpm_rows(&output).ok()
}

#[cfg(all(test, unix))]
#[path = "tests/packages.rs"]
mod tests;
