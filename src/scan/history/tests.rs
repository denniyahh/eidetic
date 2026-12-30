use super::super::CoverageReason;
use super::store::{Reader, Store, Writer};
use super::{
    Capture, INCOMPATIBLE, INVALID, LIMIT, Report, ScanProjection, Summary, Target, codec,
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
    let encoded = serde_json::to_value(codec::encode(&entry, projection, &report)).unwrap();
    (entry, encoded)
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
    let entry = writer.publish(&projection, &report, pin, None).unwrap();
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
        let bytes = serde_json::to_vec(&codec::encode(&before, &projection, &report)).unwrap();
        let new_bytes = serde_json::to_vec(&codec::encode(&after, &projection, &report)).unwrap();
        prop_assert_eq!(codec::decode(&new_bytes, &after).unwrap().capture, after.clone());
        prop_assert_eq!(codec::decode(&bytes, &before).unwrap().capture, before.clone());
        prop_assert_eq!(codec::decode(&bytes, &after), Err(INVALID));
        prop_assert_eq!(&before.digest, &after.digest);
    }
}
