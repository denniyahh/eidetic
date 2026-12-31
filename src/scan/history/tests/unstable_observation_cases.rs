use super::{BREW, Reader, Report, Target, Writer, history_path, store};
use crate::records::CoverageStatus;
use crate::records::live::{Field, LiveState, Requested};
use crate::scan::host::with_receipt_probe;
use crate::scan::presence::DIRECTORIES_AT;
use crate::scan::tests::{scan_args, support::FakeHost};
use crate::scan::{
    Budget, CapturedScan, Collected, CoverageReason, ScanEnv, acquire, registry, tools,
};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

const BREW_PREFIX: &str = "system/home/linuxbrew/.linuxbrew";
const CHURNING: &str = "Cellar/churning-tool/1.0/INSTALL_RECEIPT.json";
const STABLE: &str = "Cellar/stable-tool/1.0/INSTALL_RECEIPT.json";
const PRIVATE_MARKER: &str = "private-receipt-marker";
const STABLE_RECEIPT: &str = r#"{"installed_on_request":true,"source":{"tap":"example/core"}}"#;

fn save(root: &Path, captured: &CapturedScan) -> String {
    let report = Report::new(&captured.projection, &captured.reasons);
    Writer::open_at(store(root))
        .unwrap()
        .publish(
            &captured.projection,
            &report,
            &captured.evidence,
            Target::LocalUnassigned {},
            None,
        )
        .unwrap()
        .id
}

fn homebrew(env: &ScanEnv, budget: &Budget) -> Collected {
    let spec = tools::SPECS.iter().find(|spec| spec.at == BREW).unwrap();
    (spec.collect)(env, budget)
}

#[test]
fn unresolved_receipt_preserves_the_prior_complete_snapshot() {
    let host = FakeHost::new();
    let unstable_file = format!("{BREW_PREFIX}/{CHURNING}");
    let input = format!(
        r#"{{"installed_on_request":true,"source":{{"tap":"example/core"}},"private":"{PRIVATE_MARKER}"}}"#
    );
    host.file(&unstable_file, &input);
    host.file(&format!("{BREW_PREFIX}/{STABLE}"), STABLE_RECEIPT);
    let args = scan_args(&["--include", "homebrew", "--include", "directories"]);
    let mut specs = registry();
    let initial = acquire(&args, host.env(), &specs).unwrap();
    assert_eq!(
        initial.projection.coverage[&BREW].status,
        CoverageStatus::Complete
    );
    assert_eq!(
        initial.projection.coverage[&DIRECTORIES_AT].status,
        CoverageStatus::Complete
    );
    let root = host.path("");
    let original = save(&root, &initial);

    specs
        .iter_mut()
        .find(|spec| spec.at == BREW)
        .unwrap()
        .collect = |env, budget| {
        let receipt = env.homebrew_prefix().join(CHURNING);
        with_receipt_probe(
            move |path| {
                if path == receipt {
                    // A length change is observable even with coarse filesystem timestamps.
                    OpenOptions::new()
                        .append(true)
                        .open(path)
                        .unwrap()
                        .write_all(b" ")
                        .unwrap();
                }
            },
            || homebrew(env, budget),
        )
    };
    fs::create_dir(host.path("home/bin")).unwrap();
    let changed = acquire(&args, host.env(), &specs).unwrap();
    assert_eq!(
        changed.projection.coverage[&BREW].status,
        CoverageStatus::Partial,
        "an unstable receipt must make the Homebrew scope partial",
    );
    assert_eq!(
        changed.reasons[&BREW],
        BTreeSet::from([CoverageReason::UnstableObservation])
    );
    assert_eq!(
        changed.projection.coverage[&DIRECTORIES_AT].status,
        CoverageStatus::Complete
    );
    assert_eq!(
        fs::metadata(host.path(&unstable_file)).unwrap().len(),
        input.len() as u64 + 2
    );
    let state = |name| {
        &changed
            .projection
            .items
            .iter()
            .find(|item| item.key.name.as_str() == name)
            .unwrap()
            .state
    };
    assert!(matches!(
        state("churning-tool"),
        LiveState::Package {
            requested: Requested::Unknown,
            origin: Field::Unknown,
            ..
        }
    ));
    assert!(matches!(
        state("stable-tool"),
        LiveState::Package {
            requested: Requested::ByUser,
            ..
        }
    ));

    let report = Report::new(&changed.projection, &changed.reasons);
    let text = report.text();
    let json = report.json().unwrap();
    let wire: serde_json::Value = serde_json::from_str(&json).unwrap();
    let brew_row = wire["coverage"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["collector"] == "homebrew")
        .unwrap();
    assert_eq!(brew_row["status"], "partial");
    assert_eq!(
        brew_row["reasons"],
        serde_json::json!(["unstable-observation"])
    );
    assert!(text.contains("unstable-observation"));

    let current = save(&root, &changed);
    let reader = Reader::open_at(store(&root)).unwrap();
    let last = |at| {
        reader
            .catalog
            .last_complete
            .iter()
            .find(|reference| reference.at == at)
            .unwrap()
            .id
            .as_str()
    };
    assert_eq!(last(BREW), original);
    assert_eq!(last(DIRECTORIES_AT), current);
    let retained = reader.read_capture(&current).unwrap();
    assert_eq!(retained.reasons[&BREW], changed.reasons[&BREW]);
    assert_eq!(
        retained.projection.coverage[&BREW].status,
        CoverageStatus::Partial
    );
    assert!(!retained.evidence.contains_key(&BREW));
    let bytes = fs::read_to_string(
        history_path(&root)
            .join("bodies")
            .join(format!("{current}.json")),
    )
    .unwrap();
    for output in [text, json, bytes] {
        assert!(!output.contains(PRIVATE_MARKER));
        assert!(!output.contains(root.to_str().unwrap().trim_end_matches('/')));
    }
}

#[test]
fn stable_second_attempt_supplies_the_screened_receipt_values() {
    let host = FakeHost::new();
    host.file(
        &format!("{BREW_PREFIX}/{STABLE}"),
        r#"{"installed_on_request":false}"#,
    );
    let args = scan_args(&["--include", "homebrew"]);
    let mut specs = registry();
    specs
        .iter_mut()
        .find(|spec| spec.at == BREW)
        .unwrap()
        .collect = |env, budget| {
        let mut replaced = false;
        with_receipt_probe(
            move |path| {
                if !replaced {
                    fs::write(path, STABLE_RECEIPT).unwrap();
                    replaced = true;
                }
            },
            || homebrew(env, budget),
        )
    };
    let captured = acquire(&args, host.env(), &specs).unwrap();
    assert_eq!(
        captured.projection.coverage[&BREW].status,
        CoverageStatus::Complete
    );
    assert!(captured.reasons[&BREW].is_empty());
    assert!(captured.evidence.contains_key(&BREW));
    assert!(matches!(
        &captured.projection.items[..],
        [item] if matches!(&item.state, LiveState::Package {
            requested: Requested::ByUser,
            origin: Field::Known(tap),
            ..
        } if tap.as_str() == "example/core")
    ));
}

#[test]
fn provider_retry_does_not_grant_a_third_receipt_attempt() {
    let host = FakeHost::new();
    host.file(&format!("{BREW_PREFIX}/{STABLE}"), STABLE_RECEIPT);
    let env = host.env();
    let caskroom = env.homebrew_prefix().join("Caskroom");
    let reads = Rc::new(Cell::new(0));
    let counted = Rc::clone(&reads);
    let captured = with_receipt_probe(
        move |path| {
            counted.set(counted.get() + 1);
            if counted.get() == 1 {
                // This forces both a receipt retry and a separate provider retry.
                fs::write(path, format!("{STABLE_RECEIPT} ")).unwrap();
                fs::create_dir(&caskroom).unwrap();
            }
        },
        || homebrew(&env, &Budget::start(Duration::from_secs(5))),
    );
    let (status, reasons, _) = captured.into_parts();
    assert_eq!(status, CoverageStatus::Partial);
    assert_eq!(
        reads.get(),
        2,
        "a scope retry must share prior receipt attempts"
    );
    assert!(reasons.contains(&CoverageReason::UnstableObservation));
    assert!(reasons.contains(&CoverageReason::LimitReached));
}
