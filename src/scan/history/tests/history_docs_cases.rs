use super::super::{Selector, compare::Gap, valid_baseline, valid_id};
use crate::cli::Cli;
use crate::scan::coverage::CoverageReason;
use clap::{CommandFactory, Parser};

pub(super) fn verify_history_docs() {
    let spec = include_str!("../../../../docs/SPECIFICATION.md");
    let history = spec
        .split_once("### 2.5. Local Snapshot History")
        .unwrap()
        .1
        .split_once("## 3.")
        .unwrap()
        .0;
    let commands = [
        "eidetic scan --save --profile-input profiles.json --target workstation --baseline before-change",
        "eidetic history list --format json",
        "eidetic history baseline archive id:0123456789abcdefghijklmN",
        "eidetic history compare baseline:before-change id:0123456789abcdefghijklmN --format json",
    ];
    for command in commands {
        assert!(history.contains(command), "missing example: {command}");
        assert!(Cli::try_parse_from(command.split_whitespace()).is_ok());
    }

    let cli = Cli::command();
    let scan = cli.find_subcommand("scan").unwrap();
    for flag in ["save", "profile-input", "target", "baseline"] {
        assert!(scan.get_arguments().any(|arg| arg.get_long() == Some(flag)));
    }
    let history_cli = cli.find_subcommand("history").unwrap();
    for command in ["list", "baseline", "compare"] {
        assert!(history_cli.find_subcommand(command).is_some());
    }
    for command in [
        scan,
        history_cli.find_subcommand("list").unwrap(),
        history_cli.find_subcommand("compare").unwrap(),
    ] {
        let format = command
            .get_arguments()
            .find(|arg| arg.get_long() == Some("format"))
            .unwrap();
        assert_eq!(format.get_default_values(), &["text"]);
    }
    assert!(Selector::parse("id:0123456789abcdefghijklmN").is_ok());
    assert!(Selector::parse("baseline:before-change").is_ok());
    assert!(Selector::parse("before-change").is_err());
    assert!(valid_id(&"a".repeat(24)) && !valid_id(&"a".repeat(25)));
    assert!(valid_baseline(&"a".repeat(64)) && !valid_baseline(&"a".repeat(65)));

    for label in [
        Gap::MissingScope.label(),
        Gap::DifferentTarget.label(),
        Gap::UnprovenPopulation.label(),
        Gap::DifferentPopulation.label(),
        Gap::IncompleteCoverage.label(),
        CoverageReason::UnstableObservation.label(),
        "history.uncertain-commit",
        "After an uncertain save, check that exact capture ID with `eidetic history list`",
        "After an uncertain standalone baseline command, use `eidetic history list` to check that the requested baseline name maps to that exact capture ID.",
        "Text is the default format for scans, listings, and comparisons.",
        "24 ASCII letters or digits",
        "64 ASCII letters, digits, periods, underscores, or dashes",
        "8 MiB",
        "64 MiB",
        "10,000 captures",
        "10,000 baseline names",
    ] {
        assert!(history.contains(label), "missing history contract: {label}");
    }
    let store_source = include_str!("../store.rs");
    for definition in [
        "const MAX_CATALOG: u64 = 8 * 1024 * 1024;",
        "const MAX_BODY: u64 = 64 * 1024 * 1024;",
        "const MAX_CAPTURES: usize = 10_000;",
        "const MAX_BASELINES: usize = 10_000;",
    ] {
        assert!(
            store_source.contains(definition),
            "update the stored bounds in the specification"
        );
    }
}
