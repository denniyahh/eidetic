//! The systemd units of the user manager.

use super::host::{ToolCall, resolve_tool, run_tool};
use super::units::unit_rows;
use super::{
    Budget, Collected, Collector, CollectorScope, CollectorSpec, CoverageReason, Field, IdRule,
    ItemClass, LiveScope, LiveState, Locality, RawId, RawItem, ScanEnv,
};
use std::ffi::OsStr;
use std::time::Duration;

const USER_SERVICES_AT: CollectorScope = CollectorScope {
    collector: Collector::UserServices,
    scope: LiveScope::User,
};

const LIMIT: Duration = Duration::from_secs(15);

pub(super) const SPECS: &[CollectorSpec] = &[CollectorSpec {
    at: USER_SERVICES_AT,
    limit: LIMIT,
    collect: user_services,
}];

fn user_services(env: &ScanEnv, budget: &Budget) -> Collected {
    let Some(program) = resolve_tool(env, "systemctl") else {
        return Collected::unsupported(CoverageReason::ProviderMissing);
    };
    let call = ToolCall {
        program: &program,
        args: &["--user", "--output=json", "list-unit-files"].map(OsStr::new),
        limit: LIMIT,
        extra_env: &[],
        accepted_exits: &[0],
    };
    let output = run_tool(env, budget, &call).unwrap_or_default();
    let rows = unit_rows(&output).unwrap_or_default();
    let known = |text| Field::Known(RawId::provider(text, IdRule::Unit));
    let items = rows.into_iter().map(|row| RawItem {
        at: USER_SERVICES_AT,
        class: ItemClass::Services,
        name: RawId::provider(row.unit_file, IdRule::Unit),
        slot: None,
        state: LiveState::Unit {
            state: known(row.state),
            preset: row.preset.map_or(Field::Unknown, known),
            local: Locality::Unknown,
            instances_withheld: false,
        },
    });
    Collected::complete(items.collect())
}

#[cfg(all(test, unix))]
#[path = "tests/services.rs"]
mod tests;
