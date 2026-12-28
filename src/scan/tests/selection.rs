use super::{FLATPAK_SYSTEM, FLATPAK_USER, LIMIT, Scan, fake_item, output, scan_args};
use crate::cli::{Cli, ScanArgs};
use crate::records::live::{Collector, Field, IdRule, LiveState, PresenceKind, RawId, Requested};
use crate::records::{CoverageStatus, project_scan};
use crate::scan::coverage::{Collected, CoverageReason};
use crate::scan::report::Report;
use crate::scan::{CollectorSpec, ScanEnv, plan, registry};
use clap::Parser;
use clap::error::ErrorKind;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use tempfile::TempDir;

fn empty_home() -> TempDir {
    let root = tempfile::tempdir().expect("create isolated root");
    fs::create_dir(root.path().join("home")).unwrap();
    root
}

/// Scans `specs` below an empty home with the selection in `args`.
fn select(args: &mut ScanArgs, specs: &[CollectorSpec]) -> Scan {
    let root = empty_home();
    let mut report = |format| {
        args.format = format;
        output(args, ScanEnv::for_tests(root.path()), specs)
    };
    Scan {
        text: report(crate::cli::ScanFormat::Text),
        json: serde_json::from_str(&report(crate::cli::ScanFormat::Json)).expect("JSON report"),
    }
}

fn selected(flags: &[&str]) -> Scan {
    select(&mut scan_args(flags), &registry())
}

/// The coverage row of one pair.
fn row<'a>(scan: &'a Scan, collector: &str, scope: &str) -> &'a Value {
    scan.rows("coverage")
        .iter()
        .find(|row| row["collector"] == collector && row["scope"] == scope)
        .unwrap_or_else(|| panic!("{collector}/{scope} has a coverage row\n{}", scan.text))
}

fn assert_excluded(scan: &Scan, collector: &str, scope: &str, reason: &str) {
    let row = row(scan, collector, scope);
    assert_eq!(row["status"], "excluded", "{}", scan.text);
    assert_eq!(row["reasons"], json!([reason]));
    assert_eq!(row["items"], 0);
    assert!(
        !scan
            .rows("items")
            .iter()
            .any(|item| item["collector"] == collector && item["scope"] == scope),
        "an excluded scope has no items\n{}",
        scan.text
    );
    let line = format!("  {collector} {scope} excluded, 0 items, source ");
    assert!(
        scan.text
            .lines()
            .any(|text| text.starts_with(&line) && text.ends_with(reason)),
        "text says why {collector}/{scope} is excluded\n{}",
        scan.text
    );
}

#[test]
fn selection_exclusion_wins() {
    let scan = selected(&["--include", "config", "--exclude", "config"]);
    assert_eq!(
        row(&scan, "config", "user")["status"],
        "excluded",
        "exclusion wins over inclusion"
    );
    assert_excluded(&scan, "config", "user", "excluded-by-request");
    assert_excluded(&scan, "directories", "user", "not-selected");

    let scan = selected(&["--include", "config", "--exclude", "config/user"]);
    assert_excluded(&scan, "config", "user", "excluded-by-request");
    let scan = selected(&["--include", "config/user", "--exclude", "config"]);
    assert_excluded(&scan, "config", "user", "excluded-by-request");
    // A pair that is both unselected and excluded was left out on request.
    let scan = selected(&["--include", "config", "--exclude", "directories"]);
    assert_excluded(&scan, "directories", "user", "excluded-by-request");
    assert_eq!(row(&scan, "config", "user")["status"], "complete");
}

#[test]
fn selection_scope_exclusion_keeps_the_other_scope() {
    let specs = [
        CollectorSpec {
            at: FLATPAK_SYSTEM,
            limit: LIMIT,
            collect: |_, _| Collected::complete(vec![fake_item(FLATPAK_SYSTEM, "org.example.One")]),
        },
        CollectorSpec {
            at: FLATPAK_USER,
            limit: LIMIT,
            collect: |_, _| Collected::complete(vec![fake_item(FLATPAK_USER, "org.example.Two")]),
        },
    ];
    let known = [FLATPAK_SYSTEM, FLATPAK_USER];
    let mut args = scan_args(&[]);
    args.exclude = vec![plan::parse("flatpak/system", &known).expect("a known scope")];
    let scan = select(&mut args, &specs);
    assert_excluded(&scan, "flatpak", "system", "excluded-by-request");
    assert_eq!(row(&scan, "flatpak", "user")["status"], "complete");
    assert_eq!(row(&scan, "flatpak", "user")["items"], 1);

    let mut args = scan_args(&[]);
    args.include = vec![plan::parse("flatpak/system", &known).expect("a known scope")];
    let scan = select(&mut args, &specs);
    assert_excluded(&scan, "flatpak", "user", "not-selected");
    assert_eq!(row(&scan, "flatpak", "system")["items"], 1);

    let mut args = scan_args(&[]);
    args.exclude = vec![plan::parse("flatpak", &known).expect("a known collector")];
    let scan = select(&mut args, &specs);
    assert_excluded(&scan, "flatpak", "system", "excluded-by-request");
    assert_excluded(&scan, "flatpak", "user", "excluded-by-request");
}

#[test]
fn selection_unselected_pairs_stay_visible() {
    let known: Vec<_> = registry().iter().map(|spec| spec.at).collect();
    let scan = selected(&["--include", "config"]);
    assert_eq!(scan.rows("coverage").len(), known.len(), "{}", scan.text);
    for at in known {
        if at.collector == Collector::Config {
            assert_eq!(row(&scan, "config", at.scope.name())["status"], "complete");
        } else {
            assert_excluded(&scan, at.collector.name(), at.scope.name(), "not-selected");
        }
    }
    assert_eq!(scan.json["summary"]["items"], 13);

    let both = selected(&["--include", "config", "--include", "directories"]);
    assert_eq!(both.json["summary"]["items"], 22, "the flag is repeatable");
}

#[test]
fn selection_excluded_collector_never_runs() {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let specs = [CollectorSpec {
        at: FLATPAK_USER,
        limit: LIMIT,
        collect: |_, _| {
            CALLS.fetch_add(1, Ordering::SeqCst);
            Collected::complete(Vec::new())
        },
    }];
    let selector = plan::parse("flatpak", &[FLATPAK_USER]).expect("a known collector");
    let mut args = scan_args(&[]);
    args.exclude = vec![selector];
    select(&mut args, &specs);
    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        0,
        "an excluded collector never runs"
    );

    // Without the exclusion the counter does move, once for each report format.
    select(&mut scan_args(&[]), &specs);
    assert_eq!(CALLS.load(Ordering::SeqCst), 2);
}

#[test]
fn selection_unknown_names_are_errors() {
    for flag in ["--include", "--exclude"] {
        for value in [
            "brew",
            "flatpak/project",
            "config/",
            "/user",
            "",
            "Config",
            "config/system",
            "config/user/",
        ] {
            let error = Cli::try_parse_from(["eidetic", "scan", flag, value])
                .err()
                .unwrap_or_else(|| panic!("{flag} {value:?} is an error"));
            assert_eq!(error.kind(), ErrorKind::ValueValidation, "{value:?}");
            assert_eq!(error.exit_code(), 2);
            let message = error.to_string();
            for spec in registry() {
                let name = format!("{}/{}", spec.at.collector.name(), spec.at.scope.name());
                assert!(message.contains(&name), "{message}");
            }
        }
    }
    // The other names are checked too when one is valid.
    let mixed = [
        "eidetic",
        "scan",
        "--include",
        "config",
        "--include",
        "brew",
    ];
    assert!(Cli::try_parse_from(mixed).is_err());
}

#[test]
fn selection_everything_excluded_is_a_report() {
    let known: Vec<_> = registry().iter().map(|spec| spec.at).collect();
    let flags: Vec<_> = known
        .iter()
        .flat_map(|at| ["--exclude", at.collector.name()])
        .collect();
    let scan = selected(&flags);
    for at in &known {
        assert_excluded(
            &scan,
            at.collector.name(),
            at.scope.name(),
            "excluded-by-request",
        );
    }
    assert_eq!(scan.rows("items"), [] as [Value; 0]);
    assert_eq!(scan.json["summary"]["excluded"], known.len());
    scan.assert_incomplete(false);
}

/// Every `--exclude` value a report prints can be passed back and leaves out its row. The
/// hint on a coverage row leaves out nothing else.
#[test]
fn selection_printed_hints_are_accepted() {
    let scan = selected(&[]);
    let mut hints = BTreeSet::new();
    for list in ["coverage", "items"] {
        for printed in scan.rows(list) {
            let field = |name: &str| printed[name].as_str().unwrap_or_default();
            let hint = field("exclude");
            if hint.is_empty() || !hints.insert((list, hint)) {
                continue;
            }
            let flags: Vec<_> = hint.split(' ').collect();
            let narrowed = selected(&flags);
            assert_excluded(
                &narrowed,
                field("collector"),
                field("scope"),
                "excluded-by-request",
            );
            if list == "coverage" {
                assert_eq!(narrowed.json["summary"]["excluded"], 1, "{hint}");
            }
        }
    }
    assert!(hints.contains(&("items", "--exclude directories")));
    let rows = hints.iter().filter(|(list, _)| *list == "coverage").count();
    assert_eq!(rows, registry().len(), "each coverage row has its own hint");
}

/// A withheld identifier lowers coverage that the collector called complete, and the row
/// says why without repeating the text.
#[test]
fn selection_report_explains_withheld_identifiers() {
    let specs = [CollectorSpec {
        at: FLATPAK_USER,
        limit: LIMIT,
        collect: |_, _| {
            Collected::complete(vec![
                fake_item(FLATPAK_USER, "org.example.One"),
                fake_item(FLATPAK_USER, "rejected name"),
            ])
        },
    }];
    let scan = select(&mut scan_args(&[]), &specs);
    let row = row(&scan, "flatpak", "user");
    assert_eq!(row["status"], "partial");
    assert_eq!(row["reasons"], json!(["identifier-withheld"]));
    assert_eq!((&row["items"], &row["withheld"]), (&json!(1), &json!(1)));
    assert!(!scan.text.contains("rejected"), "{}", scan.text);
    scan.assert_incomplete(true);
}

/// An unsafe value and a repeated identity pass through the real screen and projection. Both
/// formats report the loss, and neither shows the value.
#[test]
fn selection_report_explains_withheld_values_and_duplicates() {
    let specs = [CollectorSpec {
        at: FLATPAK_USER,
        limit: LIMIT,
        collect: |_, _| {
            let mut unsafe_origin = fake_item(FLATPAK_USER, "org.example.One");
            unsafe_origin.state = LiveState::Package {
                versions: Field::Known(vec![RawId::provider("1.0".into(), IdRule::Version)]),
                requested: Requested::Unknown,
                origin: Field::Known(RawId::provider("private marker".into(), IdRule::Reference)),
            };
            let file = fake_item(FLATPAK_USER, "org.example.Two");
            let mut directory = fake_item(FLATPAK_USER, "org.example.Two");
            directory.state = LiveState::Presence {
                presence: PresenceKind::Directory,
            };
            Collected::complete(vec![unsafe_origin, file, directory])
        },
    }];
    let scan = select(&mut scan_args(&[]), &specs);
    let row = row(&scan, "flatpak", "user");
    assert_eq!(row["status"], "partial");
    assert_eq!(
        row["reasons"],
        json!(["value-withheld", "duplicate-identity"])
    );
    assert_eq!((&row["items"], &row["withheld"]), (&json!(2), &json!(1)));
    assert_eq!(scan.rows("items")[0]["state"]["origin"], "withheld");
    for line in [
        "  flatpak user partial: value-withheld, duplicate-identity",
        "  flatpak user applications org.example.One: version 1.0; requested unknown; origin withheld",
    ] {
        assert!(scan.text.lines().any(|text| text == line), "{}", scan.text);
    }
    for report in [&scan.text, &scan.json.to_string()] {
        assert!(!report.contains("private marker"), "{report}");
    }
    scan.assert_incomplete(true);
}

#[test]
fn selection_report_explains_projected_coverage() {
    let coverage = BTreeMap::from([
        (FLATPAK_SYSTEM, CoverageStatus::Partial),
        (FLATPAK_USER, CoverageStatus::Unavailable),
    ]);
    let mut projection = project_scan(Vec::new(), coverage, 0).expect("an empty projection");
    let outcome = projection.coverage.get_mut(&FLATPAK_SYSTEM).unwrap();
    outcome.withheld_values = 2;
    outcome.duplicate_identities = 1;
    let reasons = BTreeMap::from([(
        FLATPAK_SYSTEM,
        BTreeSet::from([
            CoverageReason::RootTooBroad,
            CoverageReason::ItemsUnreadable,
        ]),
    )]);
    let report = Report::new(&projection, &reasons);
    let scan = Scan {
        text: report.text(),
        json: serde_json::from_str(&report.json().unwrap()).unwrap(),
    };
    assert_eq!(
        row(&scan, "flatpak", "system")["reasons"],
        json!([
            "items-unreadable",
            "value-withheld",
            "duplicate-identity",
            "root-too-broad"
        ])
    );
    let line = "  flatpak system partial, 0 items, 2 withheld, source flatpak list, reasons: \
                items-unreadable, value-withheld, duplicate-identity, \
                root-too-broad (choose a project folder with --root)";
    assert!(scan.text.lines().any(|text| text == line), "{}", scan.text);
    let summary: Vec<_> = scan.text.lines().skip(2).take(2).collect();
    assert_eq!(
        summary,
        [
            "  flatpak system partial: items-unreadable, value-withheld, duplicate-identity, \
             root-too-broad (choose a project folder with --root)",
            "  flatpak user failed: collector-error",
        ],
        "a partial scope is named below the incomplete line too"
    );
    let unavailable = row(&scan, "flatpak", "user");
    assert_eq!(unavailable["status"], "failed");
    assert_eq!(unavailable["reasons"], json!(["collector-error"]));
}
