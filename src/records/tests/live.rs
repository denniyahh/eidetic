use super::live::*;
use super::model::observe_capture;
use super::{CoverageStatus, project_scan, screened_capture};
use std::collections::BTreeMap;

const CAPTURED_AT: u64 = 1_700_000_000;

const HOMEBREW: CollectorScope = CollectorScope {
    collector: Collector::Homebrew,
    scope: LiveScope::System,
};
const FLATPAK: CollectorScope = CollectorScope {
    collector: Collector::Flatpak,
    scope: LiveScope::User,
};
const UNITS: CollectorScope = CollectorScope {
    collector: Collector::UserServices,
    scope: LiveScope::User,
};

fn id(text: &str, rule: IdRule) -> RawId {
    RawId::provider(text.into(), rule)
}

fn versions(list: &[&str]) -> Field<Vec<RawId>> {
    Field::Known(list.iter().map(|text| id(text, IdRule::Version)).collect())
}

/// An item with the given name and no other text.
fn named(at: CollectorScope, name: RawId) -> RawItem {
    RawItem {
        at,
        class: ItemClass::Packages,
        name,
        slot: None,
        state: LiveState::Presence {
            presence: PresenceKind::Directory,
        },
    }
}

/// An installed package with one version.
fn package(at: CollectorScope, name: &str, version: &str) -> RawItem {
    RawItem {
        state: LiveState::Package {
            versions: versions(&[version]),
            requested: Requested::ByUser,
            origin: Field::Known(id("example/tap", IdRule::Reference)),
        },
        ..named(at, id(name, IdRule::Package))
    }
}

/// Calls the scope of every item complete.
fn complete(items: &[RawItem]) -> BTreeMap<CollectorScope, CoverageStatus> {
    items
        .iter()
        .map(|item| (item.at, CoverageStatus::Complete))
        .collect()
}

/// The projection of a scan that read every scope, with the real sanitizer.
fn project(items: Vec<RawItem>) -> ScanProjection {
    let coverage = complete(&items);
    project_scan(items, coverage, CAPTURED_AT).expect("a projection")
}

fn capture(items: Vec<RawItem>) -> LiveCapture {
    let coverage = complete(&items);
    screened_capture(items, coverage, CAPTURED_AT)
}

fn canonical_text(capture: &LiveCapture) -> String {
    let observed = observe_capture(capture.raw()).expect("a capture");
    String::from_utf8(observed.canonical.bytes).expect("UTF-8 records")
}

fn names(projection: &ScanProjection) -> Vec<&str> {
    projection
        .items
        .iter()
        .map(|item| item.key.name.as_str())
        .collect()
}

/// Whether an item with this name is reported.
fn accepts(name: RawId) -> bool {
    let text = project(vec![named(HOMEBREW, name)]);
    text.items.len() == 1
}

/// A synthetic value in the shape of a GitHub token. It is joined at run time, so the source
/// holds no token.
fn secret_shaped() -> String {
    ["ghp", "111122223333444455556666777788889999"].join("_")
}

#[test]
fn live_accepts_provider_identifiers() {
    assert!(
        accepts(id("example-tool@1.2", IdRule::Package)),
        "a versioned formula name is accepted"
    );
    for (text, rule) in [
        ("example-lib++", IdRule::Package),
        ("_example", IdRule::Package),
        ("7example", IdRule::Package),
        ("x86_64/stable", IdRule::Reference),
        ("example@tap+more", IdRule::Reference),
        (r"dev-disk-by\x2dlabel.path", IdRule::Unit),
        ("app-example@autostart.service", IdRule::Unit),
        ("example:unit_1.timer", IdRule::Unit),
        ("1:2.3~rc1-4^git", IdRule::Version),
        ("1.2_3+4@5,6", IdRule::Version),
        ("~/example project/Cargo.toml", IdRule::Path),
        ("~/a!\"#$%&'()*+,-.:;<=>?@[\\]^_`{|}~", IdRule::Path),
    ] {
        assert!(accepts(id(text, rule)), "{text:?} is accepted");
    }
    assert!(accepts(id(&"a".repeat(255), IdRule::Package)));
    assert!(accepts(id(&"a".repeat(1024), IdRule::Path)));
}

#[test]
fn live_rejects_unsafe_identifiers() {
    let long = "a".repeat(256);
    let long_path = "a".repeat(1025);
    for (text, rule) in [
        ("", IdRule::Package),
        (long.as_str(), IdRule::Package),
        (long.as_str(), IdRule::Version),
        (long_path.as_str(), IdRule::Path),
        ("_-.", IdRule::Package),
        ("~/", IdRule::Path),
        ("example\u{1b}[31m", IdRule::Path),
        ("example\nname", IdRule::Path),
        ("example\u{7f}", IdRule::Path),
        ("ex\u{e4}mple", IdRule::Path),
        ("-example", IdRule::Package),
        (".example", IdRule::Package),
        ("@example", IdRule::Package),
        ("example/name", IdRule::Package),
        ("example name", IdRule::Package),
        ("example:name", IdRule::Reference),
        ("example/unit.service", IdRule::Unit),
        ("example+unit.service", IdRule::Unit),
        ("1.2/3", IdRule::Version),
        (r"1.2\3", IdRule::Version),
        ("~/example@1", IdRule::Label),
    ] {
        let projection = project(vec![named(HOMEBREW, id(text, rule))]);
        assert_eq!(names(&projection), [""; 0], "{text:?} is rejected");
        let outcome = &projection.coverage[&HOMEBREW];
        assert_eq!(outcome.withheld_identities, 1, "{text:?} is counted");
        assert_eq!(outcome.status, CoverageStatus::Partial);
    }

    let mut bad_slot = package(FLATPAK, "org.example.Editor", "1.2.0");
    bad_slot.slot = Some(id("x86_64 stable", IdRule::Reference));
    let projection = project(vec![bad_slot]);
    assert_eq!(names(&projection), [""; 0], "an unsafe slot is rejected");
    assert_eq!(projection.coverage[&FLATPAK].withheld_identities, 1);
}

#[test]
fn live_withholds_secret_shaped_names() {
    let marker = secret_shaped();
    let items = || {
        vec![
            package(HOMEBREW, &marker, "1.2.0"),
            package(HOMEBREW, "example-tool", "1.2.0"),
        ]
    };
    let projection = project(items());
    assert_eq!(
        names(&projection),
        ["example-tool"],
        "a secret-shaped name is withheld"
    );
    let outcome = &projection.coverage[&HOMEBREW];
    assert_eq!(outcome.status, CoverageStatus::Partial);
    assert_eq!(outcome.withheld_identities, 1);
    assert!(!canonical_text(&capture(items())).contains(&marker));
    assert!(!format!("{projection:?}").contains(&marker));

    assert!(
        !accepts(id(&marker, IdRule::Label)),
        "provider text is screened"
    );
    assert!(
        accepts(RawId::label(marker.leak())),
        "text compiled into the program is not screened"
    );
}

#[test]
fn live_withholds_unsafe_values() {
    let marker = secret_shaped();
    let mut tool = package(HOMEBREW, "example-tool", "1.2.0");
    tool.state = LiveState::Package {
        versions: versions(&["1.2.0", "1.2 beta"]),
        requested: Requested::ByUser,
        origin: Field::Known(id(&marker, IdRule::Reference)),
    };
    let mut unit = named(UNITS, id("example-sync.service", IdRule::Unit));
    unit.state = LiveState::Unit {
        state: Field::Known(id("not a state", IdRule::Unit)),
        preset: Field::Known(id("enabled\n", IdRule::Unit)),
        local: Locality::LocalFile,
        instances_withheld: false,
    };
    let mut failed = package(FLATPAK, "org.example.Editor", "not a version");
    failed.class = ItemClass::Applications;
    let coverage = BTreeMap::from([
        (HOMEBREW, CoverageStatus::Complete),
        (UNITS, CoverageStatus::Complete),
        (FLATPAK, CoverageStatus::Failed),
    ]);
    let projection =
        project_scan(vec![tool, unit, failed], coverage, CAPTURED_AT).expect("a projection");

    let state = |at: CollectorScope| {
        let mut found = projection
            .items
            .iter()
            .filter(|item| item.key.collector == at.collector && item.key.scope == at.scope);
        &found.next().expect("the item stays").state
    };
    assert_eq!(
        state(HOMEBREW),
        &LiveState::Package {
            versions: Field::Withheld,
            requested: Requested::ByUser,
            origin: Field::Withheld,
        },
        "one bad version withholds the whole list"
    );
    assert_eq!(
        state(UNITS),
        &LiveState::Unit {
            state: Field::Withheld,
            preset: Field::Withheld,
            local: Locality::LocalFile,
            instances_withheld: false,
        }
    );
    for (at, status, withheld_values) in [
        (HOMEBREW, CoverageStatus::Partial, 2),
        (UNITS, CoverageStatus::Partial, 2),
        (FLATPAK, CoverageStatus::Failed, 1),
    ] {
        let expected = ScopeOutcome {
            status,
            withheld_identities: 0,
            withheld_values,
            duplicate_identities: 0,
        };
        assert_eq!(projection.coverage[&at], expected);
    }
    assert!(!format!("{projection:?}").contains(&marker));
}

#[test]
fn live_merges_equal_duplicates() {
    let twice = || package(HOMEBREW, "example-tool", "1.2.0");
    let items = vec![twice(), twice()];
    let coverage = complete(&items);
    let projection =
        project_scan(items, coverage, CAPTURED_AT).expect("a repeated item is not an error");
    assert_eq!(names(&projection), ["example-tool"]);
    assert_eq!(
        projection.coverage[&HOMEBREW],
        ScopeOutcome {
            status: CoverageStatus::Complete,
            withheld_identities: 0,
            withheld_values: 0,
            duplicate_identities: 0,
        }
    );
}

#[test]
fn live_conflicting_duplicate_costs_one_scope() {
    let items = || {
        vec![
            package(HOMEBREW, "example-tool", "2.0.0"),
            package(HOMEBREW, "example-tool", "1.0.0"),
            package(FLATPAK, "org.example.Editor", "1.2.0"),
        ]
    };
    let coverage = complete(&items());
    let projection =
        project_scan(items(), coverage, CAPTURED_AT).expect("a conflict is not an error");
    assert_eq!(names(&projection), ["org.example.Editor", "example-tool"]);
    let outcome = |status, duplicate_identities| ScopeOutcome {
        status,
        withheld_identities: 0,
        withheld_values: 0,
        duplicate_identities,
    };
    assert_eq!(
        projection.coverage[&HOMEBREW],
        outcome(CoverageStatus::Partial, 1)
    );
    assert_eq!(
        projection.coverage[&FLATPAK],
        outcome(CoverageStatus::Complete, 0),
        "the other scope is unchanged"
    );

    let mut reversed = items();
    reversed.reverse();
    let bytes = canonical_text(&capture(items()));
    assert_eq!(
        bytes,
        canonical_text(&capture(reversed)),
        "input order does not choose the kept state"
    );
    assert!(bytes.contains("1.0.0") && !bytes.contains("2.0.0"));
}
