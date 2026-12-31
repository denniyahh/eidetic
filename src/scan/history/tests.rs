use super::super::CoverageReason;
use super::store::{PublicationBoundary, Reader, Store, Writer, with_publication_probe};
use super::{
    Capture, INCOMPATIBLE, INVALID, LIMIT, Report, ScanProjection, ScopeProofs, Summary, Target,
    codec,
};
use crate::records::live::{
    Collector, CollectorScope, Field, IdRule, ItemClass, LiveScope, LiveState, RawId, RawItem,
    Requested,
};
use crate::records::{CoverageStatus, project_scan};
use proptest::prelude::*;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

mod generated_history_cases;
mod historical_compare_cases;
mod history_docs_cases;
mod last_complete_cases;
mod publication;
mod receipt_stability_cases;
mod unstable_observation_cases;
mod verification_cases;
use publication::Process;

#[test]
fn phase09_property_gate_requires_a_nonempty_target() {
    verification_cases::verify_property_gate();
}

#[test]
fn phase09_history_cli_gate_requires_nonempty_selection() {
    verification_cases::verify_history_gate();
}

#[test]
fn history_docs_match_cli_contract() {
    history_docs_cases::verify_history_docs();
}

const PROJECTS: CollectorScope = CollectorScope {
    collector: Collector::Projects,
    scope: LiveScope::Project,
};
const BREW: CollectorScope = CollectorScope {
    collector: Collector::Homebrew,
    scope: LiveScope::System,
};
const FLATPAK: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::User,
};

fn projection() -> ScanProjection {
    let manifest = |name: &str| RawItem {
        at: PROJECTS,
        class: ItemClass::Projects,
        name: RawId::provider(name.to_owned(), IdRule::Path),
        slot: None,
        state: LiveState::Manifest {
            manifest: RawId::label("Cargo.toml"),
        },
    };
    let brew = |version: &str| RawItem {
        at: BREW,
        class: ItemClass::DevelopmentTools,
        name: RawId::provider("example-tool".to_owned(), IdRule::Package),
        slot: None,
        state: LiveState::Package {
            versions: Field::Known(vec![RawId::provider(version.to_owned(), IdRule::Version)]),
            requested: Requested::Unknown,
            origin: Field::Unknown,
        },
    };
    project_scan(
        vec![
            manifest("~/work/Cargo.toml"),
            manifest("!"),
            brew("bad/version"),
        ],
        BTreeMap::from([
            (PROJECTS, CoverageStatus::Complete),
            (BREW, CoverageStatus::Complete),
            (FLATPAK, CoverageStatus::Complete),
        ]),
        42,
    )
    .unwrap()
}

fn encoded(projection: &ScanProjection) -> (Capture, Value) {
    let reasons = BTreeMap::new();
    let report = Report::new(projection, &reasons);
    let mut entry = capture(report.summary.clone());
    entry.digest.clone_from(&report.digest);
    let encoded = serde_json::to_value(codec::encode(
        &entry,
        projection,
        &report,
        &ScopeProofs::new(),
    ))
    .unwrap();
    (entry, encoded)
}

#[test]
#[ignore = "spawned with an isolated fixture by the publication tests"]
fn publication_child() {
    publication::run_child();
}

fn publication_fixture() -> tempfile::TempDir {
    let fixture = tempfile::tempdir().unwrap();
    fs::create_dir(fixture.path().join("home")).unwrap();
    fixture
}

fn history_path(fixture: &Path) -> PathBuf {
    fixture.join("state/eidetic/history")
}

fn store(fixture: &Path) -> Store {
    Store::at(history_path(fixture)).unwrap()
}

#[test]
fn provider_scope_fixed_sources_keep_their_proof_across_selections() {
    use crate::scan::tests::{scan_args, support::FakeHost};
    use crate::scan::{acquire, registry};

    let mut host = FakeHost::new();
    fs::create_dir(host.path("work/runtime")).unwrap();
    host.set("XDG_RUNTIME_DIR", host.path("work/runtime"));
    host.script(
        "bin/rpm-ostree",
        "printf '%s\\n' '{\"deployments\":[{\"booted\":true,\"requested-packages\":[],\"requested-local-packages\":[],\"requested-base-removals\":[]}]}'",
    );
    host.script("bin/python3", "printf 'Python 3.12.0\\n'");
    host.script("bin/node", "printf 'v22.1.0\\n'");
    host.script("bin/systemctl", "printf '[]\\n'");
    let flags = [
        "--include",
        "rpm-ostree",
        "--include",
        "python",
        "--include",
        "node",
        "--include",
        "user-services",
    ];
    let captured = acquire(&scan_args(&flags), host.env(), &registry()).unwrap();
    assert_eq!(
        captured.evidence.len(),
        4,
        "every stable fixed provider proves its scope"
    );

    let mut including_directories = flags.to_vec();
    including_directories.extend(["--include", "directories"]);
    let expanded = acquire(&scan_args(&including_directories), host.env(), &registry()).unwrap();
    let report = Report::new(&captured.projection, &captured.reasons);
    let root = host.path("");
    let saved = Writer::open_at(store(&root))
        .unwrap()
        .publish(
            &captured.projection,
            &report,
            &captured.evidence,
            Target::LocalUnassigned {},
            None,
        )
        .unwrap();
    let reader = Reader::open_at(store(&root)).unwrap();
    let stored = reader.read_capture(&saved.id).unwrap();
    assert_eq!(stored.evidence, captured.evidence);
    for (at, proof) in &captured.evidence {
        assert_eq!(expanded.evidence.get(at), Some(proof));
    }
    let rendered = super::report::Listing::new(&reader.catalog)
        .unwrap()
        .render(crate::cli::ScanFormat::Json)
        .unwrap();
    assert!(!rendered.contains("work/runtime"));
    let json: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(json["last_complete"].as_array().unwrap().len(), 4);
}

#[test]
fn provider_scope_runtime_relocation_and_ambiguous_choices() {
    use crate::scan::tests::{scan_args, support::FakeHost};
    use crate::scan::{acquire, registry};

    let mut host = FakeHost::new();
    host.script("bin/node", "printf 'v22.1.0\\n'");
    host.script("work/alternate/node", "printf 'v22.1.0\\n'");
    let at = CollectorScope {
        collector: Collector::Node,
        scope: LiveScope::System,
    };
    let collect = |host: &FakeHost| {
        acquire(&scan_args(&["--include", "node"]), host.env(), &registry()).unwrap()
    };
    let original = collect(&host);
    let before = &original.evidence[&at];
    assert!(!super::valid_scope_proof(
        CollectorScope {
            collector: Collector::Python,
            scope: LiveScope::System,
        },
        before,
    ));
    host.set(
        "PATH",
        std::env::join_paths([host.path("bin"), host.path("work/alternate")]).unwrap(),
    );
    let ambiguous = collect(&host);
    assert!(ambiguous.evidence.is_empty());
    assert_eq!(ambiguous.projection, original.projection);
    host.set("PATH", host.path("work/alternate"));
    let moved = collect(&host);
    assert_ne!(&moved.evidence[&at], before);
    assert_eq!(moved.projection, original.projection);
    host.script("work/alternate/new-node", "printf 'v22.2.0\\n'");
    fs::rename(
        host.path("work/alternate/new-node"),
        host.path("work/alternate/node"),
    )
    .unwrap();
    let upgraded = collect(&host);
    assert_eq!(upgraded.evidence, moved.evidence);
    assert_ne!(upgraded.projection, moved.projection);
}

#[test]
fn provider_scope_user_units_require_the_runtime_and_local_population() {
    use crate::scan::tests::{scan_args, support::FakeHost};
    use crate::scan::{acquire, registry};

    let mut host = FakeHost::new();
    host.script("bin/systemctl", "printf '[]\\n'");
    fs::create_dir(host.path("work/runtime")).unwrap();
    host.set("XDG_RUNTIME_DIR", host.path("work/runtime"));
    let units = host.path("home/.config/systemd/user");
    fs::create_dir_all(&units).unwrap();
    let collect = |host: &FakeHost| {
        acquire(
            &scan_args(&["--include", "user-services"]),
            host.env(),
            &registry(),
        )
        .unwrap()
    };
    let original = collect(&host);
    assert_eq!(original.evidence.len(), 1);
    fs::rename(&units, host.path("work/previous-units")).unwrap();
    fs::create_dir(&units).unwrap();
    let moved = collect(&host);
    assert_ne!(moved.evidence, original.evidence);
    assert_eq!(moved.projection, original.projection);
    host.set("XDG_RUNTIME_DIR", host.path("work/unknown-runtime"));
    let unproven = collect(&host);
    assert!(unproven.evidence.is_empty());
    assert_eq!(unproven.projection, original.projection);
}

#[test]
fn provider_scope_runtime_replaced_during_collection_preserves_last_complete() {
    use crate::scan::tests::{scan_args, support::FakeHost};
    use crate::scan::{acquire, registry};

    let host = FakeHost::new();
    host.script("bin/node", "printf 'v22.1.0\\n'");
    host.script("work/replacement/node", "printf 'v22.1.0\\n'");
    let args = scan_args(&["--include", "node"]);
    let specs = registry();
    let capture = || acquire(&args, host.env(), &specs).unwrap();
    let save = |capture: &crate::scan::CapturedScan| {
        let report = Report::new(&capture.projection, &capture.reasons);
        Writer::open_at(store(&host.path("")))
            .unwrap()
            .publish(
                &capture.projection,
                &report,
                &capture.evidence,
                Target::LocalUnassigned {},
                None,
            )
            .unwrap()
    };
    let original = save(&capture());
    let actual = host.path("bin");
    let previous = host.path("work/previous");
    let replacement = host.path("work/replacement");
    let calls = host.path("calls/node");
    host.script(
        "bin/node",
        &format!(
            "printf 'called\\n' >> '{}'
             /bin/mv '{}' '{}' && /bin/mv '{}' '{}' || exit 1
             printf 'v22.1.0\\n'",
            calls.display(),
            actual.display(),
            previous.display(),
            replacement.display(),
            actual.display(),
        ),
    );
    let changed = capture();
    let at = CollectorScope {
        collector: Collector::Node,
        scope: LiveScope::System,
    };
    assert_eq!(
        changed.projection.coverage[&at].status,
        CoverageStatus::Partial
    );
    assert!(changed.reasons[&at].contains(&CoverageReason::UnstableObservation));
    assert!(changed.evidence.is_empty());
    assert_eq!(host.calls("node").as_deref(), Some("called\n"));
    let incomplete = save(&changed);
    assert_ne!(original.id, incomplete.id);
    let reader = Reader::open_at(store(&host.path(""))).unwrap();
    let rendered = super::report::Listing::new(&reader.catalog)
        .unwrap()
        .render(crate::cli::ScanFormat::Json)
        .unwrap();
    let json: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(
        json["last_complete"][0]["reference"],
        format!("id:{}", original.id)
    );
}

#[test]
fn provider_scope_executable_reselection_preserves_last_complete() {
    use crate::scan::tests::{scan_args, support::FakeHost};
    use crate::scan::{acquire, registry};
    use std::os::unix::fs::symlink;

    for retarget in [true, false] {
        let host = FakeHost::new();
        let selected = if retarget { "bin/node22.1" } else { "bin/node" };
        let replacement = if retarget {
            "bin/next-node"
        } else {
            "work/node"
        };
        host.script(selected, "printf 'v22.1.0\n'");
        host.script("work/node", "printf 'v22.2.0\n'");
        if retarget {
            host.script("bin/node22.2", "printf 'v22.2.0\n'");
            symlink("node22.1", host.path("bin/node")).unwrap();
            symlink("node22.2", host.path(replacement)).unwrap();
        }
        let capture =
            || acquire(&scan_args(&["--include", "node"]), host.env(), &registry()).unwrap();
        let save = |capture: &crate::scan::CapturedScan| {
            let report = Report::new(&capture.projection, &capture.reasons);
            Writer::open_at(store(&host.path("")))
                .unwrap()
                .publish(
                    &capture.projection,
                    &report,
                    &capture.evidence,
                    Target::LocalUnassigned {},
                    None,
                )
                .unwrap()
        };
        let original = capture();
        let saved = save(&original);
        host.script(
            selected,
            &format!(
                "printf 'called\n' >> '{}'
                 /bin/mv -Tf '{}' '{}' || exit 1
                 printf 'v22.1.0\n'",
                host.path("calls/node").display(),
                host.path(replacement).display(),
                host.path("bin/node").display(),
            ),
        );
        let changed = capture();
        let at = CollectorScope {
            collector: Collector::Node,
            scope: LiveScope::System,
        };
        assert_eq!(
            changed.projection.coverage[&at].status,
            CoverageStatus::Partial
        );
        assert!(changed.reasons[&at].contains(&CoverageReason::UnstableObservation));
        assert!(changed.evidence.is_empty());
        assert_eq!(host.calls("node").as_deref(), Some("called\n"));
        save(&changed);
        let reader = Reader::open_at(store(&host.path(""))).unwrap();
        assert_eq!(reader.catalog.last_complete[0].id, saved.id);

        let stable = capture();
        assert_eq!(
            stable.projection.coverage[&at].status,
            CoverageStatus::Complete
        );
        assert_eq!(stable.evidence, original.evidence);
        assert_ne!(stable.projection, original.projection);
        let latest = save(&stable);
        let reader = Reader::open_at(store(&host.path(""))).unwrap();
        assert_eq!(reader.catalog.last_complete[0].id, latest.id);
    }
}

#[test]
fn last_complete_tracks_empty_proven_scope() {
    use crate::scan::{Budget, ScanEnv, registry};
    use std::time::Duration;

    let fixture = publication_fixture();
    fs::create_dir(fixture.path().join("work")).unwrap();
    let env = ScanEnv::for_tests(fixture.path());
    let spec = registry()
        .into_iter()
        .find(|spec| spec.at == PROJECTS)
        .unwrap();
    let mut observation = (spec.collect)(&env, &Budget::start(Duration::from_secs(5)));
    let evidence = ScopeProofs::from([(PROJECTS, observation.take_evidence().unwrap())]);
    let (status, reasons, items) = observation.into_parts();
    assert_eq!(status, CoverageStatus::Complete);
    assert!(items.is_empty());
    let projection = project_scan(items, BTreeMap::from([(PROJECTS, status)]), 42).unwrap();
    let report = Report::new(&projection, &BTreeMap::from([(PROJECTS, reasons)]));
    let entry = Writer::open_at(store(fixture.path()))
        .unwrap()
        .publish(
            &projection,
            &report,
            &evidence,
            Target::LocalUnassigned {},
            None,
        )
        .unwrap();
    let reader = Reader::open_at(store(fixture.path())).unwrap();
    assert_eq!(reader.read_capture(&entry.id).unwrap().evidence, evidence);
    let rendered = super::report::Listing::new(&reader.catalog)
        .unwrap()
        .render(crate::cli::ScanFormat::Json)
        .unwrap();
    let data: Value = serde_json::from_str(&rendered).unwrap();
    assert_eq!(
        data["last_complete"][0]["reference"],
        format!("id:{}", entry.id),
        "a complete empty scope advances its own reference"
    );
}

fn child_result(child: Process) -> Value {
    serde_json::from_slice(&child.finish()).unwrap()
}

fn fresh_list(fixture: &Path, role: &str) -> Value {
    child_result(Process::start(fixture, role))
}

#[test]
fn publication_existing_reader_opens_the_replacement_generation() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let first = child_result(Process::start(root, "prior"));
    let mut reader = Process::start(root, "existing-reader");
    reader.wait_at("open");
    let second = child_result(Process::start(root, "replacement"));
    reader.resume("open");
    let listed = child_result(reader);
    assert_eq!(listed["captures"].as_array().unwrap().len(), 2);
    assert_eq!(listed["captures"][0]["id"], first["saved"]["id"]);
    assert_eq!(listed["captures"][1]["id"], second["saved"]["id"]);
    assert_eq!(listed["baselines"].as_array().unwrap().len(), 2);
}

#[test]
fn publication_interrupted_writer_preserves_the_prior_view() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let prior = child_result(Process::start(root, "prior"));
    let prior_id = prior["saved"]["id"].as_str().unwrap();
    let held_reader = Reader::open_at(store(root)).unwrap();
    let old_body = history_path(root).join(format!("bodies/{prior_id}.json"));
    let original_body = fs::read(&old_body).unwrap();
    let original_catalog = fs::read(history_path(root).join("catalog.json")).unwrap();
    let prior_listing = fresh_list(root, "prior-reader");
    assert_eq!(
        prior_listing["last_complete"][0]["reference"],
        format!("id:{prior_id}")
    );

    let mut writer = Process::start(root, "before-catalog");
    let uncommitted = writer.wait_at("body").unwrap();
    assert!(
        history_path(root)
            .join(format!("bodies/{uncommitted}.json"))
            .is_file()
    );
    assert_eq!(fresh_list(root, "paused-reader"), prior_listing);
    assert_eq!(
        Writer::open_at(store(root)).err().as_deref(),
        Some("history.busy")
    );
    writer.kill();
    assert_eq!(fresh_list(root, "interrupted-reader"), prior_listing);
    assert_eq!(fs::read(&old_body).unwrap(), original_body);
    assert_eq!(
        fs::read(history_path(root).join("catalog.json")).unwrap(),
        original_catalog
    );
    assert!(
        Reader::open_at(store(root))
            .unwrap()
            .read_capture(prior_id)
            .is_ok()
    );

    let mut writer = Process::start(root, "after-catalog");
    writer.wait_at("visible");
    let visible = fresh_list(root, "visible-reader");
    assert_eq!(visible["captures"].as_array().unwrap().len(), 2);
    let new_id = visible["captures"][1]["id"].as_str().unwrap();
    let new_reader = Reader::open_at(store(root)).unwrap();
    assert_eq!(visible["baselines"][0]["id"], new_id);
    assert_eq!(
        visible["last_complete"][0]["reference"],
        format!("id:{new_id}")
    );
    assert_ne!(new_id, uncommitted);
    assert!(new_reader.read_capture(new_id).is_ok());
    assert!(held_reader.read_capture(prior_id).is_ok());
    assert!(matches!(
        held_reader.read_capture(new_id),
        Err("history.unknown-id")
    ));
    writer.resume("visible");
    assert_eq!(child_result(writer)["saved"]["id"], new_id);
}

#[test]
fn publication_bootstrap_reopens_empty_and_retries() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let mut writer = Process::start(root, "first-writer");
    writer.wait_at("bootstrap");
    writer.resume("bootstrap");
    let orphan = writer.wait_at("body").unwrap();
    writer.kill();

    let listing = fresh_list(root, "empty-reader");
    assert_eq!(listing["captures"], json!([]));
    assert_eq!(listing["baselines"], json!([]));
    let reader = Reader::open_at(store(root)).unwrap();
    assert!(matches!(
        reader.read_capture(&orphan),
        Err("history.unknown-id")
    ));
    assert!(
        history_path(root)
            .join(format!("bodies/{orphan}.json"))
            .is_file()
    );
    let saved = child_result(Process::start(root, "retry"));
    let saved = &saved["saved"]["id"];
    assert_ne!(saved, &orphan);
    let listing = fresh_list(root, "retry-reader");
    assert_eq!(listing["captures"].as_array().unwrap().len(), 1);
    assert_eq!(&listing["captures"][0]["id"], saved);
    assert_eq!(&listing["baselines"][0]["id"], saved);
}

#[test]
fn publication_interrupted_empty_bootstrap_has_no_visible_body() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let mut writer = Process::start(root, "first-writer");
    writer.wait_at("bootstrap");
    writer.kill();
    assert!(!history_path(root).join("catalog.json").exists());
    assert_eq!(
        fs::read_dir(history_path(root).join("bodies"))
            .unwrap()
            .count(),
        0
    );
    assert_eq!(fresh_list(root, "empty-reader")["captures"], json!([]));
    assert_eq!(
        child_result(Process::start(root, "retry"))["saved"]["sequence"],
        1
    );
}

#[test]
fn first_save_reader_rechecks_catalog() {
    for completes_before_reopen in [false, true] {
        let fixture = publication_fixture();
        let root = fixture.path();
        let mut writer = Process::start(root, "first-writer");
        writer.wait_at("bootstrap");
        let mut reader = Process::start(root, "missing-reader");
        reader.wait_at("missing");
        writer.resume("bootstrap");
        let candidate = writer.wait_at("body").unwrap();
        let listing = if completes_before_reopen {
            writer.resume("body");
            assert_eq!(child_result(writer)["saved"]["id"], candidate);
            reader.resume("missing");
            let listing = child_result(reader);
            assert_eq!(listing["captures"][0]["id"], candidate);
            listing
        } else {
            reader.resume("missing");
            let empty = child_result(reader);
            assert_eq!(empty["captures"], json!([]));
            assert_eq!(empty["baselines"], json!([]));
            writer.resume("body");
            assert_eq!(child_result(writer)["saved"]["id"], candidate);
            fresh_list(root, "committed-reader")
        };
        assert_eq!(listing["captures"].as_array().unwrap().len(), 1);
        assert_eq!(listing["baselines"][0]["id"], candidate);
    }
}

#[test]
fn publication_catalog_recheck_refuses_missing_or_malformed_generation() {
    let fixture = publication_fixture();
    let root = fixture.path();
    child_result(Process::start(root, "prior"));
    let catalog = history_path(root).join("catalog.json");
    fs::remove_file(&catalog).unwrap();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = calls.clone();
    let result = with_publication_probe(
        move |event| {
            if matches!(event, PublicationBoundary::BeforeCatalogRecheck) {
                seen.set(seen.get() + 1);
            }
            Ok(())
        },
        || Reader::open_at(store(root)),
    );
    assert!(matches!(result, Err(INVALID)));
    assert_eq!(calls.get(), 1);

    let result = with_publication_probe(
        move |event| {
            if matches!(event, PublicationBoundary::MissingCatalog) {
                create_private(&catalog, b"{malformed}");
            }
            Ok(())
        },
        || Reader::open_at(store(root)),
    );
    assert!(matches!(result, Err(INVALID)));
}

#[test]
fn publication_reader_refuses_symlink_substituted_during_open() {
    use std::os::unix::fs::symlink;

    let fixture = publication_fixture();
    let root = fixture.path();
    child_result(Process::start(root, "prior"));
    let catalog = history_path(root).join("catalog.json");
    let renamed = history_path(root).join("moved-catalog.json");
    let result = with_publication_probe(
        move |event| {
            if matches!(event, PublicationBoundary::BeforeCatalogOpen) {
                fs::rename(&catalog, &renamed).unwrap();
                symlink(&renamed, &catalog).unwrap();
            }
            Ok(())
        },
        || Reader::open_at(store(root)),
    );
    assert!(matches!(result, Err(INVALID)));
}

fn create_private(path: &Path, bytes: &[u8]) {
    use std::io::Write as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .unwrap()
        .write_all(bytes)
        .unwrap();
}

#[test]
fn publication_noclobber_preserves_the_conflicting_body() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let writer = Writer::open_at(store(root)).unwrap();
    let original_catalog = fs::read(history_path(root).join("catalog.json")).unwrap();
    let projection = projection();
    let report = Report::new(&projection, &BTreeMap::new());
    let result = with_publication_probe(
        |event| {
            if let PublicationBoundary::BeforeBodyInstall(path) = event {
                create_private(path, b"existing fixture");
            }
            Ok(())
        },
        || {
            writer.publish(
                &projection,
                &report,
                &ScopeProofs::new(),
                Target::LocalUnassigned {},
                Some("collision"),
            )
        },
    );
    assert_eq!(result.err().as_deref(), Some("history.unavailable"));
    assert_eq!(
        fs::read(history_path(root).join("catalog.json")).unwrap(),
        original_catalog
    );
    let bodies = fs::read_dir(history_path(root).join("bodies"))
        .unwrap()
        .map(|entry| fs::read(entry.unwrap().path()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(bodies, [b"existing fixture".to_vec()]);
}

#[test]
fn publication_after_replace_reports_uncertain_and_retains_committed_id() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let writer = Writer::open_at(store(root)).unwrap();
    let projection = projection();
    let report = Report::new(&projection, &BTreeMap::new());
    let error = with_publication_probe(
        |event| {
            if matches!(event, PublicationBoundary::AfterReplace) {
                return Err("synthetic directory sync failure");
            }
            Ok(())
        },
        || {
            writer.publish(
                &projection,
                &report,
                &ScopeProofs::new(),
                Target::LocalUnassigned {},
                Some("uncertain"),
            )
        },
    )
    .unwrap_err();
    let id = error.strip_prefix("history.uncertain-commit id:").unwrap();
    let reader = Reader::open_at(store(root)).unwrap();
    assert_eq!(reader.catalog.captures.len(), 1);
    assert_eq!(reader.catalog.baselines[0].id, id);
    assert!(reader.read_capture(id).is_ok());
}

proptest! {
#![proptest_config(ProptestConfig {
    failure_persistence: None,
    ..ProptestConfig::default()
})]

#[test]
fn publication_catalog_limit_rejection_does_not_install_orphans(
    reduction in 0_u64..=256,
    retries in 1_usize..=3,
) {
    let fixture = publication_fixture();
    let root = fixture.path();
    let projection = projection();
    let report = Report::new(&projection, &BTreeMap::new());
    let save = || {
        Writer::open_at(store(root)).unwrap().publish(
            &projection,
            &report,
            &ScopeProofs::new(),
            Target::LocalUnassigned {},
            None,
        )
    };
    let prior = save().unwrap();
    let history = history_path(root);
    let catalog = fs::read(history.join("catalog.json")).unwrap();
    let body_names = || {
        fs::read_dir(history.join("bodies"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<BTreeSet<_>>()
    };
    let initial_bodies = body_names();
    assert_eq!(initial_bodies.len(), 1);
    let prior_body = history.join("bodies").join(format!("{}.json", prior.id));
    let expected_body = fs::read(&prior_body).unwrap();
    let cap = (catalog.len() as u64).saturating_sub(reduction);
    with_publication_probe(
        move |event| {
            if let PublicationBoundary::BeforeCatalogStage(limit) = event {
                *limit = cap;
            }
            Ok(())
        },
        || {
            for _ in 0..retries {
                assert_eq!(save().unwrap_err(), LIMIT);
                assert_eq!(fs::read(history.join("catalog.json")).unwrap(), catalog);
                assert_eq!(body_names(), initial_bodies);
            }
        },
    );
    prop_assert_eq!(fs::read(prior_body).unwrap(), expected_body);
    let reader = Reader::open_at(store(root)).unwrap();
    prop_assert_eq!(&reader.catalog.captures, &[prior]);
}
}

#[test]
fn publication_sequence_uses_checked_arithmetic() {
    let fixture = publication_fixture();
    let root = fixture.path();
    child_result(Process::start(root, "prior"));
    let path = history_path(root);
    let catalog_path = path.join("catalog.json");
    let mut catalog: Value = serde_json::from_slice(&fs::read(&catalog_path).unwrap()).unwrap();
    let id = catalog["captures"][0]["id"].as_str().unwrap();
    let body = path.join(format!("bodies/{id}.json"));
    let mut snapshot: Value = serde_json::from_slice(&fs::read(&body).unwrap()).unwrap();
    catalog["captures"][0]["sequence"] = json!(u64::MAX);
    snapshot["capture"]["sequence"] = json!(u64::MAX);
    let catalog_bytes = serde_json::to_vec(&catalog).unwrap();
    fs::write(&catalog_path, &catalog_bytes).unwrap();
    fs::write(body, serde_json::to_vec(&snapshot).unwrap()).unwrap();
    let writer = Writer::open_at(store(root)).unwrap();
    let projection = projection();
    let report = Report::new(&projection, &BTreeMap::new());
    assert_eq!(
        writer
            .publish(
                &projection,
                &report,
                &ScopeProofs::new(),
                Target::LocalUnassigned {},
                Some("overflow")
            )
            .err()
            .as_deref(),
        Some(LIMIT)
    );
    assert_eq!(fs::read(catalog_path).unwrap(), catalog_bytes);
    assert_eq!(fs::read_dir(path.join("bodies")).unwrap().count(), 1);
}

fn capture(summary: Summary) -> Capture {
    Capture {
        id: "a".repeat(24),
        sequence: 1,
        target: Target::LocalUnassigned {},
        captured_at: 42,
        representation_version: 2,
        normalization_version: 2,
        digest: "0".repeat(64),
        summary,
        complete_scopes: Vec::new(),
    }
}

#[test]
fn stored_catalog_rejects_items_without_observed_coverage() {
    let mut entry = capture(Summary {
        items: 1,
        failed: 1,
        ..Summary::default()
    });
    assert_eq!(entry.validate(), Err(INVALID));
    entry.summary.complete = 1;
    assert!(entry.validate().is_ok());
}

#[test]
fn stored_rpm_slots_require_the_corresponding_origin() {
    use crate::scan::packages::retained_rpm_slot;

    let cases = [
        (None, "layered"),
        (Some("local"), "local"),
        (Some("local-fileoverride"), "local-fileoverride"),
        (Some("base-local-replacement"), "base-local-replacement"),
        (Some("base-remote-replacement"), "base-remote-replacement"),
        (Some("base-removal"), "base-image"),
    ];
    for (index, (slot, _)) in cases.iter().enumerate() {
        for (origin_index, (_, origin)) in cases.iter().enumerate() {
            assert_eq!(
                retained_rpm_slot(*slot, &Field::Known((*origin).to_owned())),
                index == origin_index,
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn stored_rpm_rejects_arbitrary_slots(text in "[a-z]{1,24}") {
        use crate::scan::packages::retained_rpm_slot;

        let unrecognized = format!("unknown-{text}");
        prop_assert!(!retained_rpm_slot(Some(&unrecognized), &Field::Withheld));
        prop_assert!(!retained_rpm_slot(Some("local"), &Field::Known(unrecognized)));
    }
}

#[test]
fn stored_round_trip_opens_only_the_committed_snapshot() {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().join("state/eidetic/history");
    let projection = projection();
    let reasons = BTreeMap::from([(BREW, BTreeSet::from([CoverageReason::VersionUnavailable]))]);
    let report = Report::new(&projection, &reasons);
    let pin = Target::Declared {
        target_id: "workstation".to_owned(),
        profile_id: "base".to_owned(),
        revision_id: "r1".to_owned(),
    };
    let writer = Writer::open_at(Store::at(root.clone()).unwrap()).unwrap();
    let entry = writer
        .publish(&projection, &report, &ScopeProofs::new(), pin, None)
        .unwrap();
    let reader = Reader::open_at(Store::at(root.clone()).unwrap()).unwrap();
    let snapshot = reader.read_capture(&entry.id).unwrap();
    assert_eq!(snapshot.capture, entry);
    assert_eq!(snapshot.projection, projection);
    assert_eq!(snapshot.reasons[&FLATPAK], BTreeSet::new());
    assert_eq!(
        snapshot.reasons[&PROJECTS],
        BTreeSet::from([CoverageReason::IdentifierWithheld])
    );
    assert_eq!(
        snapshot.reasons[&BREW],
        BTreeSet::from([
            CoverageReason::ValueWithheld,
            CoverageReason::VersionUnavailable,
        ])
    );

    let path = root.join("bodies").join(format!("{}.json", entry.id));
    let orphan = "b".repeat(24);
    fs::copy(&path, root.join("bodies").join(format!("{orphan}.json"))).unwrap();
    assert_eq!(reader.read_capture(&orphan), Err("history.unknown-id"));
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_len(64 * 1024 * 1024 + 1)
        .unwrap();
    assert_eq!(reader.read_capture(&entry.id), Err(LIMIT));
}

#[test]
fn stored_body_rejects_invalid_shapes_and_membership() {
    let projection = projection();
    let (entry, body) = encoded(&projection);
    let decode = |body: &Value| codec::decode(&serde_json::to_vec(body).unwrap(), &entry);
    assert_eq!(decode(&body).unwrap().projection, projection);

    let mut bad = body.clone();
    bad["version"] = json!(2);
    assert_eq!(decode(&bad), Err(INCOMPATIBLE));
    let mut bad = body.clone();
    bad["capture"]["normalization_version"] = json!(3);
    assert_eq!(decode(&bad), Err(INCOMPATIBLE));

    let mut samples = Vec::new();
    for (field, value) in [("sequence", json!(2)), ("id", json!("b".repeat(24)))] {
        let mut bad = body.clone();
        bad["capture"][field] = value;
        samples.push(bad);
    }
    for (field, index) in [("coverage", 0), ("items", 0)] {
        let mut bad = body.clone();
        let row = bad[field][index].clone();
        bad[field].as_array_mut().unwrap().insert(index, row);
        samples.push(bad);
    }
    for name in [
        "/private-marker/Cargo.toml",
        "~/../Cargo.toml",
        "<root-0>/Cargo.toml",
    ] {
        let mut bad = body.clone();
        bad["items"][1]["key"]["name"] = json!(name);
        samples.push(bad);
    }
    let mut bad = body.clone();
    bad["items"][0]["key"]["class"] = json!("configuration");
    samples.push(bad);
    let mut bad = body.clone();
    bad["items"][0]["key"]["name"] =
        json!(["ghp", "111122223333444455556666777788889999"].join("_"));
    samples.push(bad);
    let mut bad = body.clone();
    bad["items"][0]["state"]["versions"] = json!({"known": ["bad/version"]});
    samples.push(bad);
    let mut bad = body.clone();
    bad["items"][0]["state"]["origin"] = json!({"known": "/private-marker"});
    samples.push(bad);
    let mut bad = body.clone();
    bad["items"][0]["state"]["private-field"] = json!("private-marker");
    samples.push(bad);
    let mut bad = body.clone();
    bad["coverage"][0]["reasons"] = json!(["private-marker"]);
    samples.push(bad);
    let mut bad = body.clone();
    bad["coverage"][0]["withheld_values"] = json!(2);
    samples.push(bad);
    let mut bad = body.clone();
    bad["coverage"][0]["at"]["scope"] = json!("project");
    samples.push(bad);
    let mut bad = body.clone();
    bad["items"][1]["key"]["name"] = json!("~/different/Cargo.toml");
    samples.push(bad);
    for bad in samples {
        assert_eq!(decode(&bad), Err(INVALID));
    }
    let duplicate = body
        .to_string()
        .replacen("\"sequence\":1", "\"sequence\":1,\"sequence\":1", 1);
    assert_ne!(duplicate, body.to_string());
    assert_eq!(codec::decode(duplicate.as_bytes(), &entry), Err(INVALID));
}

#[test]
fn stored_partial_flatpak_keeps_a_valid_reference_with_unknown_branch() {
    let projection = project_scan(
        vec![RawItem {
            at: FLATPAK,
            class: ItemClass::Applications,
            name: RawId::provider("org.example.Viewer".to_owned(), IdRule::Package),
            slot: Some(RawId::provider("x86_64/".to_owned(), IdRule::Reference)),
            state: LiveState::Package {
                versions: Field::Unknown,
                requested: Requested::Unknown,
                origin: Field::Unknown,
            },
        }],
        BTreeMap::from([(FLATPAK, CoverageStatus::Partial)]),
        42,
    )
    .unwrap();
    let (entry, body) = encoded(&projection);
    let decoded = codec::decode(&serde_json::to_vec(&body).unwrap(), &entry).unwrap();
    assert_eq!(decoded.projection, projection);
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn provider_scope_checked_proofs_accept_only_their_fixed_role(index in 0usize..4) {
        use crate::scan::coverage::scope::{DirectoryIdentity, DirectorySource, ProviderKind, ScopeEvidence, Stability};

        let roles = [
            (Collector::RpmOstree, LiveScope::System, ProviderKind::RpmOstree),
            (Collector::Python, LiveScope::System, ProviderKind::Python),
            (Collector::Node, LiveScope::System, ProviderKind::Node),
            (Collector::UserServices, LiveScope::User, ProviderKind::UserServices),
        ];
        let fixture = publication_fixture();
        let directory = DirectoryIdentity::from_metadata(&fs::metadata(fixture.path()).unwrap()).unwrap();
        let witness = Some(DirectorySource::Present { directory });
        let kind = roles[index].2;
        let state = match kind {
            ProviderKind::RpmOstree => ScopeEvidence::settle_provider(kind, [witness; 2], [witness; 2]),
            ProviderKind::UserServices => ScopeEvidence::settle_provider(kind, [witness; 5], [witness; 5]),
            _ => ScopeEvidence::settle_provider(kind, [witness], [witness]),
        };
        let Stability::Proven(proof) = state else {
            return Err(TestCaseError::fail("the fixed role requires its complete proof"));
        };
        for (other_index, (collector, scope, _)) in roles.into_iter().enumerate() {
            prop_assert_eq!(
                super::valid_scope_proof(CollectorScope { collector, scope }, &proof),
                index == other_index,
            );
        }
    }

    #[test]
    fn publication_sequence_and_baselines_survive_nonmonotonic_clocks(
        earlier in any::<u64>(),
        gap in 0..=1024u64,
    ) {
        let fixture = publication_fixture();
        let root = fixture.path();
        let later = earlier.saturating_add(gap);
        let mut projection = projection();
        let reasons = BTreeMap::new();
        let mut ids = Vec::new();
        let times = [later, later, earlier];
        for (time, name) in times.into_iter().zip(["z-first", "m-second", "a-third"]) {
            projection.captured_at = time;
            let report = Report::new(&projection, &reasons);
            let writer = Writer::open_at(store(root)).unwrap();
            let saved = writer
                .publish(
                    &projection,
                    &report,
                    &ScopeProofs::new(),
                    Target::LocalUnassigned {},
                    Some(name),
                )
                .unwrap();
            ids.push(saved.id);
        }
        let reader = Reader::open_at(store(root)).unwrap();
        let captures = &reader.catalog.captures;
        prop_assert_eq!(captures.iter().map(|entry| entry.sequence).collect::<Vec<_>>(), [1, 2, 3]);
        prop_assert_eq!(captures.iter().map(|entry| entry.captured_at).collect::<Vec<_>>(), times);
        for (entry, id) in captures.iter().zip(&ids) {
            prop_assert_eq!(&entry.id, id);
            prop_assert!(reader.read_capture(id).is_ok());
        }
        let named = reader.catalog.baselines.iter().map(|entry| (entry.name.as_str(), &entry.id));
        prop_assert_eq!(named.collect::<Vec<_>>(), [("a-third", &ids[2]), ("m-second", &ids[1]), ("z-first", &ids[0])]);
    }

    #[test]
    fn stored_prop_unobserved_catalog_entries_have_no_items_or_withholding(
        items in 1usize..=100,
        failed in 1usize..=3,
        withheld in 1usize..=100,
    ) {
        let mut entry = capture(Summary { items, failed, ..Summary::default() });
        prop_assert_eq!(entry.validate(), Err(INVALID));
        entry.summary.items = 0;
        entry.summary.withheld = withheld;
        prop_assert_eq!(entry.validate(), Err(INVALID));
        entry.summary.withheld = 0;
        prop_assert!(entry.validate().is_ok());
    }

    #[test]
    fn stored_prop_profile_pins_round_trip_independently_of_content(
        target_id in "[a-z]{1,6}",
        profile_id in "[a-z]{1,6}",
        first in 1u32..10_000,
        second in 10_000u32..20_000,
    ) {
        let projection = projection();
        let (mut before, _) = encoded(&projection);
        let target = |revision| Target::Declared {
            target_id: target_id.clone(),
            profile_id: profile_id.clone(),
            revision_id: format!("r{revision}"),
        };
        before.target = target(first);
        let mut after = before.clone();
        after.target = target(second);
        let reasons = BTreeMap::new();
        let report = Report::new(&projection, &reasons);
        let evidence = ScopeProofs::new();
        let bytes = serde_json::to_vec(&codec::encode(&before, &projection, &report, &evidence)).unwrap();
        let new_bytes = serde_json::to_vec(&codec::encode(&after, &projection, &report, &evidence)).unwrap();
        prop_assert_eq!(codec::decode(&new_bytes, &after).unwrap().capture, after.clone());
        prop_assert_eq!(codec::decode(&bytes, &before).unwrap().capture, before.clone());
        prop_assert_eq!(codec::decode(&bytes, &after), Err(INVALID));
        prop_assert_eq!(&before.digest, &after.digest);
    }
}
