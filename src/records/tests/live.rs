use super::live::*;
use super::model::{
    CURRENT_CONTRACT, ChangeSummary, ContractAxes, RecordError, compare_captures, observe_capture,
};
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

const PROJECTS: CollectorScope = CollectorScope {
    collector: Collector::Projects,
    scope: LiveScope::Project,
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

fn changes(before: &LiveCapture, after: &LiveCapture) -> ChangeSummary {
    compare_captures(before.raw(), after.raw())
        .expect("comparable captures")
        .changes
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
        ("example/1..2", IdRule::Reference),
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
        ("/home/example", IdRule::Reference),
        ("../example", IdRule::Reference),
        ("example/../name", IdRule::Reference),
        ("example/..", IdRule::Reference),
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

    let mut bad_manifest = named(PROJECTS, id("~/example/Cargo.toml", IdRule::Path));
    bad_manifest.state = LiveState::Manifest {
        manifest: id("Cargo\n.toml", IdRule::Path),
    };
    let projection = project(vec![bad_manifest]);
    assert_eq!(
        names(&projection),
        [""; 0],
        "an unsafe manifest is rejected"
    );
    assert_eq!(projection.coverage[&PROJECTS].withheld_identities, 1);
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

/// One record of every state, out of order and with an unsorted version list.
fn known_items() -> Vec<RawItem> {
    let item = |collector, scope, class, name, slot, state| RawItem {
        at: CollectorScope { collector, scope },
        class,
        name,
        slot,
        state,
    };
    vec![
        item(
            Collector::Projects,
            LiveScope::Project,
            ItemClass::Projects,
            id("~/example-project/Cargo.toml", IdRule::Path),
            None,
            LiveState::Manifest {
                manifest: RawId::label("Cargo.toml"),
            },
        ),
        item(
            Collector::Homebrew,
            LiveScope::System,
            ItemClass::DevelopmentTools,
            id("example-tool@1.2", IdRule::Package),
            None,
            LiveState::Package {
                versions: versions(&["1.2.1_1", "1.2.0", "1.2.1_1"]),
                requested: Requested::ByUser,
                origin: Field::Known(id("example/tap", IdRule::Reference)),
            },
        ),
        item(
            Collector::Directories,
            LiveScope::User,
            ItemClass::Unclassified,
            RawId::label("~/.config"),
            None,
            LiveState::Presence {
                presence: PresenceKind::Directory,
            },
        ),
        item(
            Collector::Flatpak,
            LiveScope::System,
            ItemClass::Applications,
            id("org.example.Editor", IdRule::Package),
            Some(id("x86_64/stable", IdRule::Reference)),
            LiveState::Package {
                versions: versions(&["1.2.0"]),
                requested: Requested::Unknown,
                origin: Field::Known(id("example-remote", IdRule::Reference)),
            },
        ),
        item(
            Collector::UserServices,
            LiveScope::User,
            ItemClass::Services,
            id("example-sync@.service", IdRule::Unit),
            None,
            LiveState::Unit {
                state: Field::Known(id("static", IdRule::Unit)),
                preset: Field::Unknown,
                local: Locality::LocalFile,
                instances_withheld: true,
            },
        ),
        item(
            Collector::RpmOstree,
            LiveScope::System,
            ItemClass::Packages,
            id("example-lib++", IdRule::Package),
            None,
            LiveState::Package {
                versions: versions(&["0:1.2.3-1"]),
                requested: Requested::ByUser,
                origin: Field::Known(id("layered", IdRule::Reference)),
            },
        ),
    ]
}

#[test]
fn live_version_two_bytes_are_pinned() {
    let expected = concat!(
        r#"{"representation_version":2,"normalization_version":2,"records":["#,
        r#"{"key":{"target":"this-machine","collector":"rpm-ostree","scope":"system","class":"packages","name":"example-lib++","slot":null},"revision":{"kind":"package","versions":{"known":["0:1.2.3-1"]},"requested":"by-user","origin":{"known":"layered"}},"steps":[]},"#,
        r#"{"key":{"target":"this-machine","collector":"flatpak","scope":"system","class":"applications","name":"org.example.Editor","slot":"x86_64/stable"},"revision":{"kind":"package","versions":{"known":["1.2.0"]},"requested":"unknown","origin":{"known":"example-remote"}},"steps":[]},"#,
        r#"{"key":{"target":"this-machine","collector":"homebrew","scope":"system","class":"development-tools","name":"example-tool@1.2","slot":null},"revision":{"kind":"package","versions":{"known":["1.2.0","1.2.1_1"]},"requested":"by-user","origin":{"known":"example/tap"}},"steps":[]},"#,
        r#"{"key":{"target":"this-machine","collector":"user-services","scope":"user","class":"services","name":"example-sync@.service","slot":null},"revision":{"kind":"unit","state":{"known":"static"},"preset":"unknown","local":"local-file","instances_withheld":true},"steps":[]},"#,
        r#"{"key":{"target":"this-machine","collector":"directories","scope":"user","class":"unclassified","name":"~/.config","slot":null},"revision":{"kind":"presence","presence":"directory"},"steps":[]},"#,
        r#"{"key":{"target":"this-machine","collector":"projects","scope":"project","class":"projects","name":"~/example-project/Cargo.toml","slot":null},"revision":{"kind":"manifest","manifest":"Cargo.toml"},"steps":[]}]}"#,
    );
    assert_eq!(
        canonical_text(&capture(known_items())),
        expected,
        "version 2 canonical bytes"
    );
    let digest: String = project(known_items())
        .digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(
        digest,
        "361544289f7e323074f0a34a2592e68773d57c84b00745525fc09e4da5e58937"
    );
}

#[test]
fn live_upgrade_keeps_identity() {
    let tool = |version, requested, origin| {
        let mut item = package(HOMEBREW, "example-tool", "1.2.0");
        item.state = LiveState::Package {
            versions: versions(&[version]),
            requested,
            origin: Field::Known(id(origin, IdRule::Reference)),
        };
        item
    };
    let unit = |state| {
        let mut item = named(UNITS, id("example-sync.service", IdRule::Unit));
        item.state = LiveState::Unit {
            state: Field::Known(id(state, IdRule::Unit)),
            preset: Field::Unknown,
            local: Locality::LocalFile,
            instances_withheld: false,
        };
        item
    };
    let before = capture(vec![
        tool("1.2.0", Requested::ByUser, "example/tap"),
        unit("enabled"),
    ]);
    for (tool, unit, changed) in [
        (
            tool("1.3.0", Requested::ByUser, "example/tap"),
            unit("enabled"),
            "version",
        ),
        (
            tool("1.2.0", Requested::Dependency, "example/tap"),
            unit("enabled"),
            "requested status",
        ),
        (
            tool("1.2.0", Requested::ByUser, "example/other"),
            unit("enabled"),
            "origin",
        ),
        (
            tool("1.2.0", Requested::ByUser, "example/tap"),
            unit("disabled"),
            "unit state",
        ),
    ] {
        assert_eq!(
            changes(&before, &capture(vec![tool, unit])),
            ChangeSummary {
                modified: 1,
                ..ChangeSummary::default()
            },
            "a changed {changed} modifies the same item"
        );
    }
}

#[test]
fn live_parallel_installs_stay_distinct() {
    let editor = || {
        let mut item = package(FLATPAK, "org.example.Editor", "1.2.0");
        item.slot = Some(id("x86_64/stable", IdRule::Reference));
        item
    };
    let mut collector = editor();
    collector.at.collector = Collector::Homebrew;
    let mut scope = editor();
    scope.at.scope = LiveScope::System;
    let mut class = editor();
    class.class = ItemClass::Applications;
    let mut slot = editor();
    slot.slot = Some(id("x86_64/beta", IdRule::Reference));
    for (other, differs_in) in [
        (collector, "collector"),
        (scope, "scope"),
        (class, "class"),
        (slot, "slot"),
    ] {
        let projection = project(vec![editor(), other]);
        assert_eq!(
            names(&projection),
            ["org.example.Editor"; 2],
            "another {differs_in} is another record"
        );
        assert!(
            projection
                .coverage
                .values()
                .all(|outcome| outcome.status == CoverageStatus::Complete)
        );
    }
}

#[test]
fn live_incomplete_coverage_is_uncertain() {
    let kept = || package(HOMEBREW, "example-tool", "1.2.0");
    let before = capture(vec![kept(), package(HOMEBREW, "example-old", "1.0.0")]);
    let after = |status| {
        let coverage = BTreeMap::from([(HOMEBREW, status)]);
        screened_capture(vec![kept()], coverage, CAPTURED_AT)
    };
    let uncertain = ChangeSummary {
        uncertain: 1,
        ..ChangeSummary::default()
    };
    for status in [
        CoverageStatus::Excluded,
        CoverageStatus::Failed,
        CoverageStatus::Partial,
        CoverageStatus::Unsupported,
        CoverageStatus::Unavailable,
    ] {
        assert_eq!(changes(&before, &after(status)), uncertain, "{status:?}");
    }
    assert_eq!(
        changes(&before, &after(CoverageStatus::Complete)),
        ChangeSummary {
            removed: 1,
            ..ChangeSummary::default()
        },
        "complete coverage confirms a removal"
    );

    // The collector calls the scope complete, but one value was withheld.
    let lowered = capture(vec![kept(), package(HOMEBREW, "example-new", "not safe")]);
    assert_eq!(
        changes(&before, &lowered),
        ChangeSummary {
            added: 1,
            uncertain: 1,
            ..ChangeSummary::default()
        }
    );
}

#[test]
fn live_capture_time_is_not_content() {
    let before = capture(known_items());
    let items = known_items();
    let coverage = complete(&items);
    let after = screened_capture(items, coverage, CAPTURED_AT + 1);
    let compared = compare_captures(before.raw(), after.raw()).expect("comparable captures");
    assert_eq!(compared.before, compared.after, "the same bytes and digest");
    assert_eq!(compared.changes, ChangeSummary::default());
    assert_eq!(compared.after_evidence.captured_at, CAPTURED_AT + 1);
}

#[test]
fn live_and_fixture_contracts_differ() {
    let live = capture(known_items());
    let mut raw = live.raw().clone();
    raw.contract = CURRENT_CONTRACT;
    let both = ContractAxes {
        representation: true,
        normalization: true,
    };
    assert_eq!(
        observe_capture(&raw).err(),
        Some(RecordError::IncompatibleContract {
            before: CURRENT_CONTRACT,
            after: CURRENT_CONTRACT,
            before_axes: both,
            after_axes: both,
        })
    );
    assert_eq!(
        compare_captures(live.raw(), &raw).err(),
        Some(RecordError::IncompatibleContract {
            before: live.raw().contract,
            after: CURRENT_CONTRACT,
            before_axes: ContractAxes::default(),
            after_axes: both,
        })
    );
}

#[test]
fn live_state_descriptions_are_safe_text() {
    // In key order.
    let texts: Vec<_> = project(known_items())
        .items
        .iter()
        .map(|item| item.state.describe())
        .collect();
    assert_eq!(
        texts,
        [
            "version 0:1.2.3-1; requested by-user; origin layered",
            "version 1.2.0; requested unknown; origin example-remote",
            "version 1.2.0, 1.2.1_1; requested by-user; origin example/tap",
            "state static; preset unknown; definition local-file; instances withheld",
            "directory",
            "manifest Cargo.toml",
        ]
    );

    let describe = |state| {
        let mut item = package(HOMEBREW, "example-tool", "1.2.0");
        item.state = state;
        project(vec![item]).items[0].state.describe()
    };
    let bare = |versions, requested, origin| LiveState::Package {
        versions,
        requested,
        origin,
    };
    let unsafe_origin = || Field::Known(id("not safe", IdRule::Reference));
    for (state, expected) in [
        (
            bare(Field::Unknown, Requested::NotRequested, Field::Unknown),
            "version unknown; requested not-requested; origin unknown",
        ),
        (
            bare(
                versions(&["not safe"]),
                Requested::Dependency,
                unsafe_origin(),
            ),
            "version withheld; requested dependency; origin withheld",
        ),
        (
            bare(versions(&[]), Requested::Unknown, Field::Withheld),
            "version unknown; requested unknown; origin withheld",
        ),
        (
            LiveState::Unit {
                state: Field::Unknown,
                preset: Field::Known(id("enabled", IdRule::Unit)),
                local: Locality::Unknown,
                instances_withheld: false,
            },
            "state unknown; preset enabled; definition unknown",
        ),
    ] {
        assert_eq!(describe(state), expected);
    }
}
