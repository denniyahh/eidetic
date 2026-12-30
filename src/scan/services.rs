//! The systemd units of the user manager.

use super::coverage::scope::ProviderKind;
use super::host::{ProviderWork, Reasons, ToolCall, below_home, run_tool_with_exit};
use super::units::{UnitName, UnitRow, unit_name, unit_rows};
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, Field, IdRule,
    ItemClass, LiveScope, LiveState, Locality, PresenceKind, RawId, RawItem, ScanEnv, presence,
};
use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::path::Path;
use std::time::Duration;

const USER_SERVICES_AT: CollectorScope = CollectorScope {
    collector: Collector::UserServices,
    scope: LiveScope::User,
};

const LIMIT: Duration = Duration::from_secs(15);
const LOCAL_UNITS: &str = ".config/systemd/user";

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: USER_SERVICES_AT,
    limit: LIMIT,
    collect: user_services,
}];

fn user_services(env: &ScanEnv, budget: &Budget) -> Collected {
    let home = env.home.as_deref();
    let local = home.map(|home| home.join(LOCAL_UNITS));
    let runtime = env.absolute_var("XDG_RUNTIME_DIR");
    ProviderWork::new(budget, Some(1)).observe_tool(
        env,
        "systemctl",
        ProviderKind::UserServices,
        |work, program| {
            [
                work.directory(&env.system_root, None),
                home.and_then(|home| work.directory(home, None)),
                local
                    .as_deref()
                    .and_then(|local| work.directory(local, home)),
                runtime
                    .as_deref()
                    .and_then(|runtime| work.directory(runtime, None)),
                program,
            ]
        },
        |work, program| match work.command() {
            Ok(budget) => user_services_once(env, budget, program),
            Err(reason) => Collected::failed(reason),
        },
    )
}

fn user_services_once(env: &ScanEnv, budget: &Budget, program: &Path) -> Collected {
    let mut reasons = Reasons::new();
    let rows = match unit_files(env, budget, program, &mut reasons) {
        Ok(rows) => rows,
        Err(reason) => return Collected::failed(reason),
    };
    let known = |text| Field::Known(RawId::provider(text, IdRule::Unit));
    let mut units = Vec::new();
    let mut listed = BTreeSet::new();
    // The templates of the instances that are left out.
    let mut templates = BTreeSet::new();
    // The names of transient units change with every session.
    for row in rows.into_iter().filter(|row| row.state != "transient") {
        match unit_name(&row.unit_file) {
            Some(UnitName::Plain | UnitName::Template | UnitName::Autostart) => {
                listed.insert(row.unit_file.clone());
                let preset = row.preset.map_or(Field::Unknown, known);
                units.push((row.unit_file, known(row.state), preset));
            }
            unreported => {
                if let Some(UnitName::Instance { template }) = unreported {
                    templates.insert(template);
                }
                // An empty name is never accepted. The unit is counted as withheld, and no
                // other part of the program sees its real name.
                units.push((String::new(), Field::Unknown, Field::Unknown));
            }
        }
    }
    // The state of an instance says nothing about its template.
    for template in templates.difference(&listed) {
        units.push((template.clone(), Field::Unknown, Field::Unknown));
    }

    if !templates.is_empty() {
        reasons.insert(CoverageReason::InstanceWithheld);
    }
    let names = units.iter().map(|(name, ..)| name.as_str());
    let local = local_files(env, budget, names, &mut reasons);
    let items = units
        .into_iter()
        .map(|(name, state, preset)| RawItem {
            at: USER_SERVICES_AT,
            class: ItemClass::Services,
            slot: None,
            state: LiveState::Unit {
                state,
                preset,
                local: if local.contains(&name) {
                    Locality::LocalFile
                } else {
                    Locality::Unknown
                },
                instances_withheld: templates.contains(&name),
            },
            name: RawId::provider(name, IdRule::Unit),
        })
        .collect();
    if reasons.is_empty() {
        Collected::complete(items)
    } else {
        Collected::partial(items, reasons)
    }
}

fn unit_files(
    env: &ScanEnv,
    budget: &Budget,
    program: &Path,
    reasons: &mut Reasons,
) -> Result<Vec<UnitRow>, CoverageReason> {
    let call = ToolCall {
        program,
        args: &[
            "--user",
            "--no-ask-password",
            "--no-pager",
            "--output=json",
            "list-unit-files",
            "--type=service,timer,path,socket",
        ]
        .map(OsStr::new),
        limit: LIMIT,
        extra_env: &[],
        accepted_exits: &[0, 1],
    };
    let (output, exit) = run_tool_with_exit(env, budget, &call)?;
    // A manager that answers prints at least an empty list.
    if output.is_empty() {
        return Err(CoverageReason::ProviderUnreachable);
    }
    let rows = unit_rows(&output).ok_or(CoverageReason::MalformedOutput)?;
    // The rows are real, but a tool that failed may have left some out.
    if exit != 0 {
        reasons.insert(CoverageReason::ProviderError);
    }
    Ok(rows)
}

/// The units that are defined by a regular file of this user. No unit file is opened, and a
/// link can lead to a file that the user did not write.
fn local_files<'a>(
    env: &ScanEnv,
    budget: &Budget,
    names: impl Iterator<Item = &'a str>,
    reasons: &mut Reasons,
) -> BTreeSet<String> {
    let directory = match below_home(env, LOCAL_UNITS) {
        Ok(directory) => directory,
        Err(reason) => {
            reasons.insert(reason);
            return BTreeSet::new();
        }
    };
    // An accepted name has no slash, so it cannot lead out of the directory.
    let mut local = BTreeSet::new();
    for name in names.filter(|name| IdRule::Unit.accepts(name)) {
        if let Err(reason) = budget.allow(Duration::MAX) {
            reasons.insert(reason);
            break;
        }
        match presence::presence(&directory.join(name)) {
            Some(PresenceKind::File) => {
                local.insert(name.to_owned());
            }
            None => {
                reasons.insert(CoverageReason::ItemsUnreadable);
            }
            Some(_) => {}
        }
    }
    local
}

#[cfg(all(test, unix))]
#[path = "tests/services.rs"]
mod tests;
