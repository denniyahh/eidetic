//! Scans of synthetic hosts through the real argument parser and the real registry.

mod docs;
mod engine;
#[cfg(unix)]
mod isolation;
mod presence;
mod selection;
#[cfg(unix)]
pub(super) mod support;

use super::{CollectorSpec, ScanEnv, registry, run_with};
use crate::cli::{Cli, Commands, ScanArgs};
use crate::records::live::{
    Collector, CollectorScope, ItemClass, LiveScope, LiveState, PresenceKind, RawId, RawItem,
};
use clap::Parser;
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

const FLATPAK_SYSTEM: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::System,
};
const FLATPAK_USER: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::User,
};

/// The time limit of a fake collector that finishes on its own. It never comes near it.
const LIMIT: Duration = Duration::from_secs(30);

fn fake_item(at: CollectorScope, name: &'static str) -> RawItem {
    RawItem {
        at,
        class: ItemClass::Applications,
        name: RawId::label(name),
        slot: None,
        state: LiveState::Presence {
            presence: PresenceKind::File,
        },
    }
}

pub(super) fn scan_args(flags: &[&str]) -> ScanArgs {
    let cli =
        Cli::try_parse_from(["eidetic", "scan"].iter().chain(flags)).expect("valid scan flags");
    let Commands::Scan(args) = cli.command else {
        panic!("expected scan command");
    };
    args
}

/// The registered specs of one collector.
pub(super) fn registered(collector: Collector) -> Vec<CollectorSpec> {
    registry()
        .into_iter()
        .filter(|spec| spec.at.collector == collector)
        .collect()
}

fn output(args: &ScanArgs, env: ScanEnv, specs: &[CollectorSpec]) -> String {
    let mut bytes = Vec::new();
    run_with(args, env, specs, &mut bytes).expect("a scan with failed coverage still reports");
    String::from_utf8(bytes).expect("UTF-8 report")
}

/// The text and the JSON report of the same host.
pub(super) struct Scan {
    pub(super) text: String,
    pub(super) json: Value,
}

impl Scan {
    pub(super) fn of(specs: &[CollectorSpec], env: impl Fn() -> ScanEnv) -> Self {
        let json = output(&scan_args(&["--format", "json"]), env(), specs);
        Self {
            text: output(&scan_args(&[]), env(), specs),
            json: serde_json::from_str(&json).expect("JSON report"),
        }
    }

    fn below(root: &Path, collector: Collector) -> Self {
        Self::of(&registered(collector), || ScanEnv::for_tests(root))
    }

    pub(super) fn rows(&self, list: &str) -> &[Value] {
        self.json[list].as_array().expect("a list of rows")
    }

    /// The only coverage row.
    pub(super) fn coverage(&self) -> &Value {
        let rows = self.rows("coverage");
        assert_eq!(rows.len(), 1, "one coverage row\n{}", self.text);
        &rows[0]
    }

    /// Checks that both formats say near the top whether the scan is incomplete.
    pub(super) fn assert_incomplete(&self, expected: bool) {
        let heading = if expected { "Incomplete" } else { "Complete" };
        let second = self.text.lines().nth(1).expect("a second text line");
        assert!(second.starts_with(heading), "{}", self.text);
        assert_eq!(self.json["incomplete"], expected);
    }
}
