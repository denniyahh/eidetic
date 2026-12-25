//! Rules of a scan that must hold for every input, not only for the examples in the unit tests.

// The binary compiles the same files. These tests use only a part of each.
#[allow(dead_code)]
#[path = "../src/scan/coverage.rs"]
mod coverage;
#[allow(dead_code)]
#[path = "../src/records/live.rs"]
mod live;
#[allow(dead_code)]
#[path = "../src/records/model.rs"]
mod model;
#[allow(dead_code)]
#[path = "../src/scan/parse.rs"]
mod parse;
#[allow(dead_code)]
#[path = "../src/scan/plan.rs"]
mod plan;
#[allow(dead_code)]
#[path = "../src/scan/report.rs"]
mod report;
#[allow(dead_code)]
#[path = "../src/scan/units.rs"]
mod units;

// The included files also reach these names through `super`.
use coverage::CoverageReason;
use live::{
    Collector, CollectorScope, Field, IdRule, ItemClass, LiveCapture, LiveScope, LiveState,
    Locality, PresenceKind, RawId, RawItem, Requested, SafeId, ScanProjection, live_capture,
    project_live,
};
use model::{ChangeSummary, CoverageStatus, compare_captures, observe_capture};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{Index, select, subsequence};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Part of every rejected text that is not empty, and of no other text.
const MARKER: &str = "privatemarker";
/// The only text the screen rejects. The other rejected texts must fail the identifier rules.
const SECRET: &str = "secretprivatemarker";

/// The package has no library, so these tests cannot call the sanitizer. This screen stands in
/// for it. The tests in `src/records/tests/live.rs` cover the real one.
fn screen(bytes: &[u8]) -> bool {
    !bytes
        .windows(SECRET.len())
        .any(|part| part == SECRET.as_bytes())
}

const fn pair(collector: Collector, scope: LiveScope) -> CollectorScope {
    CollectorScope { collector, scope }
}

const PAIRS: [CollectorScope; 5] = [
    pair(Collector::Projects, LiveScope::Project),
    pair(Collector::Flatpak, LiveScope::User),
    pair(Collector::Flatpak, LiveScope::System),
    pair(Collector::UserServices, LiveScope::User),
    pair(Collector::RpmOstree, LiveScope::System),
];

const INCOMPLETE: [CoverageStatus; 5] = [
    CoverageStatus::Partial,
    CoverageStatus::Failed,
    CoverageStatus::Excluded,
    CoverageStatus::Unsupported,
    CoverageStatus::Unavailable,
];

/// Generated text, and whether a report may show it.
#[derive(Clone, Debug)]
struct Text {
    value: String,
    safe: bool,
}

fn accepted(values: &'static [&'static str]) -> impl Strategy<Value = Text> {
    select(values).prop_map(|value| Text {
        value: value.into(),
        safe: true,
    })
}

fn rejected() -> impl Strategy<Value = Text> {
    let control = select(('\0'..'\x20').chain(['\x7f']).collect::<Vec<_>>());
    let non_ascii = proptest::char::range('\u{80}', '\u{d7ff}');
    let with_marker = |suffix: char| format!("example{MARKER}{suffix}tool");
    prop_oneof![
        3 => "[a-z]{0,4}".prop_map(|start| format!("{start}{SECRET}")),
        1 => control.prop_map(with_marker),
        1 => non_ascii.prop_map(with_marker),
        1 => (1024usize..1100).prop_map(|length| format!("{MARKER}{}", "x".repeat(length))),
        1 => Just(String::new()),
    ]
    .prop_map(|value| Text { value, safe: false })
}

#[derive(Clone, Debug)]
struct Observation {
    at: CollectorScope,
    class: ItemClass,
    name: Text,
    slot: Option<Text>,
    state: LiveState<Text>,
}

type Identity<'a> = (Collector, LiveScope, ItemClass, &'a str, Option<&'a str>);

impl Observation {
    fn identity(&self) -> Identity<'_> {
        (
            self.at.collector,
            self.at.scope,
            self.class,
            &self.name.value,
            self.slot.as_ref().map(|slot| slot.value.as_str()),
        )
    }

    fn raw(&self) -> RawItem {
        let id = |rule| move |text: &Text| RawId::provider(text.value.clone(), rule);
        let (name_rule, state) = match &self.state {
            LiveState::Presence { presence } => (
                IdRule::Label,
                LiveState::Presence {
                    presence: *presence,
                },
            ),
            LiveState::Package {
                versions,
                requested,
                origin,
            } => (
                IdRule::Package,
                LiveState::Package {
                    versions: map(versions, |list| {
                        list.iter().map(id(IdRule::Version)).collect()
                    }),
                    requested: *requested,
                    origin: map(origin, id(IdRule::Reference)),
                },
            ),
            LiveState::Unit {
                state,
                preset,
                local,
                instances_withheld,
            } => (
                IdRule::Unit,
                LiveState::Unit {
                    state: map(state, id(IdRule::Unit)),
                    preset: map(preset, id(IdRule::Unit)),
                    local: *local,
                    instances_withheld: *instances_withheld,
                },
            ),
            LiveState::Manifest { manifest } => (
                IdRule::Path,
                LiveState::Manifest {
                    manifest: id(IdRule::Label)(manifest),
                },
            ),
        };
        RawItem {
            at: self.at,
            class: self.class,
            name: id(name_rule)(&self.name),
            slot: self.slot.as_ref().map(id(IdRule::Reference)),
            state,
        }
    }

    /// Puts `text` into one of the places that hold text from a provider.
    fn inject(&mut self, place: u8, text: Text) {
        match (place, &mut self.state) {
            (0, LiveState::Package { versions, .. }) => match versions {
                Field::Known(list) => list.push(text),
                other => *other = Field::Known(vec![text]),
            },
            (0, LiveState::Unit { state, .. }) => *state = Field::Known(text),
            (0, LiveState::Manifest { manifest }) => *manifest = text,
            (
                1,
                LiveState::Package { origin: field, .. } | LiveState::Unit { preset: field, .. },
            ) => {
                *field = Field::Known(text);
            }
            (2, _) => self.slot = Some(text),
            _ => self.name = text,
        }
    }

    /// An item is left out when its name, slot or manifest is unsafe.
    fn is_reported(&self) -> bool {
        let manifest_is_safe = match &self.state {
            LiveState::Manifest { manifest } => manifest.safe,
            _ => true,
        };
        self.name.safe && self.slot.as_ref().is_none_or(|slot| slot.safe) && manifest_is_safe
    }

    /// How many withheld values a reported item has. One unsafe version withholds the list.
    fn withheld_values(&self) -> usize {
        let one = |field: &Field<Text>| matches!(field, Field::Known(text) if !text.safe);
        match &self.state {
            LiveState::Presence { .. } | LiveState::Manifest { .. } => 0,
            LiveState::Package {
                versions, origin, ..
            } => {
                let versions =
                    matches!(versions, Field::Known(list) if list.iter().any(|text| !text.safe));
                usize::from(versions) + usize::from(one(origin))
            }
            LiveState::Unit { state, preset, .. } => {
                usize::from(one(state)) + usize::from(one(preset))
            }
        }
    }
}

fn map<T, U>(field: &Field<T>, known: impl FnOnce(&T) -> U) -> Field<U> {
    match field {
        Field::Known(value) => Field::Known(known(value)),
        Field::Unknown => Field::Unknown,
        Field::Withheld => Field::Withheld,
    }
}

fn field<T: Clone + std::fmt::Debug>(
    known: impl Strategy<Value = T>,
) -> impl Strategy<Value = Field<T>> {
    proptest::option::of(known).prop_map(|known| known.map_or(Field::Unknown, Field::Known))
}

fn state() -> impl Strategy<Value = LiveState<Text>> {
    let presence = select(vec![
        PresenceKind::Absent,
        PresenceKind::File,
        PresenceKind::Directory,
        PresenceKind::Symlink,
        PresenceKind::Other,
    ]);
    let requested = select(vec![
        Requested::ByUser,
        Requested::Dependency,
        Requested::NotRequested,
        Requested::Unknown,
    ]);
    let unit = || field(accepted(&["enabled", "disabled", "static"]));
    prop_oneof![
        presence.prop_map(|presence| LiveState::Presence { presence }),
        (
            field(vec(accepted(&["1.2.0", "1:2.3~rc1-4", "2.0"]), 0..3)),
            requested,
            field(accepted(&["example/tap", "example-remote"])),
        )
            .prop_map(|(versions, requested, origin)| LiveState::Package {
                versions,
                requested,
                origin,
            }),
        (
            unit(),
            unit(),
            select(vec![Locality::LocalFile, Locality::Unknown]),
            any::<bool>(),
        )
            .prop_map(
                |(state, preset, local, instances_withheld)| LiveState::Unit {
                    state,
                    preset,
                    local,
                    instances_withheld,
                }
            ),
        accepted(&["Cargo.toml", "package.json"])
            .prop_map(|manifest| LiveState::Manifest { manifest }),
    ]
}

/// Items with safe text. The sets are small, so some items have the same identity.
fn observations() -> impl Strategy<Value = Vec<Observation>> {
    let classes = vec![
        ItemClass::Packages,
        ItemClass::Applications,
        ItemClass::Services,
        ItemClass::Unclassified,
    ];
    let item = (
        select(&PAIRS[..]),
        select(classes),
        accepted(&["example-tool", "example.editor", "example_lib"]),
        proptest::option::of(accepted(&["stable", "x86_64/beta"])),
        state(),
    )
        .prop_map(|(at, class, name, slot, state)| Observation {
            at,
            class,
            name,
            slot,
            state,
        });
    vec(item, 1..12)
}

fn distinct_observations() -> impl Strategy<Value = Vec<Observation>> {
    observations().prop_map(|items| {
        let mut seen = BTreeSet::new();
        items
            .iter()
            .filter(|item| seen.insert(item.identity()))
            .cloned()
            .collect()
    })
}

/// Rejected text, the item that receives it and the place in that item.
type Injection = (Index, u8, Text);

fn injections(count: std::ops::Range<usize>) -> impl Strategy<Value = Vec<Injection>> {
    vec((any::<Index>(), 0u8..4, rejected()), count)
}

fn inject(items: &mut [Observation], injections: Vec<Injection>) {
    for (index, place, text) in injections {
        let index = index.index(items.len());
        items[index].inject(place, text);
    }
}

fn complete() -> BTreeMap<CollectorScope, CoverageStatus> {
    PAIRS.map(|at| (at, CoverageStatus::Complete)).into()
}

fn capture<'a>(
    items: impl IntoIterator<Item = &'a Observation>,
    coverage: BTreeMap<CollectorScope, CoverageStatus>,
) -> LiveCapture {
    let items = items.into_iter().map(Observation::raw).collect();
    live_capture(items, coverage, 1_700_000_000, &screen)
}

fn changes(before: &LiveCapture, after: &LiveCapture) -> ChangeSummary {
    compare_captures(before.raw(), after.raw())
        .expect("comparable captures")
        .changes
}

fn digest(capture: &LiveCapture) -> [u8; 32] {
    project_live(capture).expect("a valid capture").digest
}

/// Every form in which a scan leaves the projection.
struct Outputs {
    canonical: String,
    digest: [u8; 32],
    json: String,
    text: String,
    debug: String,
}

fn outputs(
    capture: &LiveCapture,
    reasons: &BTreeMap<CollectorScope, BTreeSet<CoverageReason>>,
) -> Outputs {
    let observed = observe_capture(capture.raw()).expect("a valid capture");
    let projection = project_live(capture).expect("a valid capture");
    let report = report::Report::new(&projection, reasons);
    Outputs {
        canonical: String::from_utf8(observed.canonical.bytes).expect("canonical JSON is text"),
        digest: projection.digest,
        json: report.json().expect("a report is valid JSON"),
        text: report.text(),
        debug: format!("{projection:?} {:?}", observed.envelope),
    }
}

fn word(value: &Value) -> &str {
    value.as_str().expect("a string")
}

fn rows<'a>(json: &'a Value, name: &str) -> &'a [Value] {
    json[name].as_array().expect("a list of rows")
}

/// The words that the text report must use for the state of a JSON row.
fn described(state: &Value) -> String {
    let field = |name: &str| match &state[name] {
        Value::String(unknown_or_withheld) => unknown_or_withheld.clone(),
        known => match &known["known"] {
            Value::Array(list) => list.iter().map(word).collect::<Vec<_>>().join(", "),
            one => word(one).into(),
        },
    };
    match word(&state["kind"]) {
        "presence" => word(&state["presence"]).into(),
        "package" => format!(
            "version {}; requested {}; origin {}",
            field("versions"),
            word(&state["requested"]),
            field("origin")
        ),
        "unit" => format!(
            "state {}; preset {}; definition {}{}",
            field("state"),
            field("preset"),
            word(&state["local"]),
            if state["instances_withheld"] == true {
                "; instances withheld"
            } else {
                ""
            }
        ),
        "manifest" => format!("manifest {}", word(&state["manifest"])),
        other => panic!("unknown kind of state: {other}"),
    }
}

/// Each JSON row has exactly one text row, in the same order and with the same facts.
fn check_text_against_json(text: &str, json: &Value) -> Result<(), TestCaseError> {
    let (_, tables) = text.split_once("\nCoverage\n").expect("a coverage table");
    let (coverage, items) = tables.split_once("\n\nItems (").expect("an item table");

    let expected: Vec<_> = rows(json, "items")
        .iter()
        .map(|row| {
            let collector = word(&row["collector"]);
            let slot = row["slot"]
                .as_str()
                .map_or(String::new(), |slot| format!(" [{slot}]"));
            let hint = if row["class"] == "unclassified" {
                format!(" (exclude with --exclude {collector})")
            } else {
                String::new()
            };
            format!(
                "  {collector} {} {} {}{slot}: {}{hint}",
                word(&row["scope"]),
                word(&row["class"]),
                word(&row["name"]),
                described(&row["state"])
            )
        })
        .collect();
    let item_rows: Vec<_> = items.lines().skip(1).collect();
    prop_assert_eq!(item_rows, expected, "one text row for each JSON item");

    let coverage: Vec<_> = coverage.lines().collect();
    prop_assert_eq!(coverage.len(), rows(json, "coverage").len());
    for (line, row) in coverage.iter().zip(rows(json, "coverage")) {
        let withheld = match row["withheld"].as_u64() {
            Some(0) => String::new(),
            count => format!(", {} withheld", count.expect("a count")),
        };
        let expected = format!(
            "  {} {} {}, {} items{withheld}, source ",
            word(&row["collector"]),
            word(&row["scope"]),
            word(&row["status"]),
            row["items"]
        );
        prop_assert!(
            line.starts_with(&expected),
            "text and JSON show the same coverage: {line:?} and {expected:?}"
        );
    }
    Ok(())
}

type Declaration = (CollectorScope, CoverageStatus, Vec<CoverageReason>);

/// One declaration for every pair, with any status and reasons.
fn declarations() -> impl Strategy<Value = Vec<Declaration>> {
    let mut statuses = INCOMPLETE.to_vec();
    statuses.push(CoverageStatus::Complete);
    let reasons = vec![
        CoverageReason::TimedOut,
        CoverageReason::AccessDenied,
        CoverageReason::RootTooBroad,
    ];
    vec((select(statuses), vec(select(reasons), 0..3)), PAIRS.len()).prop_map(|declared| {
        PAIRS
            .into_iter()
            .zip(declared)
            .map(|(at, (status, reasons))| (at, status, reasons))
            .collect()
    })
}

fn shuffled<T: Clone + std::fmt::Debug + 'static>(
    list: impl Strategy<Value = Vec<T>>,
) -> impl Strategy<Value = (Vec<T>, Vec<T>)> {
    list.prop_flat_map(|list| (Just(list.clone()), Just(list).prop_shuffle()))
}

fn observed_with_rejected_text() -> impl Strategy<Value = Vec<Observation>> {
    (observations(), injections(0..4)).prop_map(|(mut items, injections)| {
        inject(&mut items, injections);
        items
    })
}

/// Some of the pairs that can exist, in any order.
fn known_pairs() -> impl Strategy<Value = Vec<CollectorScope>> {
    let collectors = [
        Collector::RpmOstree,
        Collector::Flatpak,
        Collector::Homebrew,
        Collector::UserServices,
        Collector::Projects,
    ];
    let scopes = [LiveScope::System, LiveScope::User, LiveScope::Project];
    let pairs: Vec<_> = collectors
        .into_iter()
        .flat_map(|collector| scopes.map(|scope| pair(collector, scope)))
        .collect();
    let count = pairs.len();
    subsequence(pairs, 1..=count).prop_shuffle()
}

/// Selected pairs, and whether each one is named with its scope.
fn named_pairs() -> impl Strategy<Value = Vec<(Index, bool)>> {
    vec((any::<Index>(), any::<bool>()), 0..4)
}

/// Valid provider output. Each parser accepts at least one of them.
const DOCUMENTS: [&str; 9] = [
    concat!(
        r#"{"deployments":[{"booted":true,"requested-packages":["example-tool"],"#,
        r#""requested-local-packages":["example-local-1.2.3-1.x86_64"],"requested-base-removals":[],"#,
        r#""requested-local-fileoverride-packages":["example-file-1.0-1.x86_64"],"#,
        r#""requested-base-local-replacements":["example-swap-2.0-1.x86_64"],"#,
        r#""requested-base-remote-replacements":[["example-source",["example-remote"]]],"#,
        r#""base-remote-replacements":{"example-source":[[["","example-remote"],[]]]},"requested-modules":["example:1"],"#,
        r#""requested-modules-enabled":[]}]}"#
    ),
    "example-tool\t1.2.0-1\tx86_64\npackage example-lib is not installed\n",
    "org.example.Editor\t1.2.0\tstable\tx86_64\texample-remote\norg.example.Viewer\t\tbeta\tx86_64\texample-remote\n",
    "rustc 1.90.0 (0000000 2026-01-01)\n",
    "Python 3.14.1\n",
    "v24.2.0\n",
    r#"{"installed_on_request":true,"installed_as_dependency":false,"source":{"tap":"example/tap"}}"#,
    r#"[{"unit_file":"example-sync@work.service","state":"enabled","preset":null}]"#,
    "example-sync@work.service",
];

/// Without this check, a document that no parser accepts would test only the error paths.
fn check_documents() {
    let [
        layers,
        rpm,
        flatpak,
        rustc,
        python,
        node,
        receipt,
        units,
        unit,
    ] = DOCUMENTS;
    assert!(
        parse::rpm_ostree_status(layers.as_bytes()).is_ok_and(|layers| layers
            .base_remote_replacements
            .len()
            == 1
            && layers.has_unlisted)
    );
    let answer = parse::rpm_rows(rpm.as_bytes()).ok();
    assert!(answer.is_some_and(|rows| rows.versions.len() == 2 && rows.not_installed.len() == 1));
    let rows = parse::flatpak_rows(flatpak.as_bytes()).ok();
    assert!(rows.is_some_and(|rows| rows.len() == 2));
    assert!(parse::rustc_version(rustc.as_bytes()).is_ok());
    assert!(parse::python_version(python.as_bytes()).is_ok());
    assert!(parse::node_version(node.as_bytes()).is_ok());
    assert!(
        parse::homebrew_receipt(receipt.as_bytes()).is_ok_and(|receipt| receipt.tap().is_some())
    );
    assert!(units::unit_rows(units.as_bytes()).is_some_and(|rows| rows.len() == 1));
    assert!(units::unit_name(unit).is_some());
}

/// The keys of a deployment that hold a list of strings. Only the first three must be there.
const STRING_LISTS: [&str; 7] = [
    "requested-packages",
    "requested-local-packages",
    "requested-base-removals",
    "requested-local-fileoverride-packages",
    "requested-base-local-replacements",
    "requested-modules",
    "requested-modules-enabled",
];

/// Any bytes, or a valid document with one byte changed, removed or added.
fn provider_bytes() -> impl Strategy<Value = Vec<u8>> {
    // Half of the new bytes are separators, which change the shape of a document.
    let byte = prop_oneof![any::<u8>(), select(&b"\t\n\"-.@"[..])];
    let edited = (select(&DOCUMENTS[..]), any::<Index>(), 0u8..3, byte).prop_map(
        |(document, at, edit, byte)| {
            let mut bytes = document.as_bytes().to_vec();
            let at = at.index(bytes.len());
            match edit {
                0 => bytes[at] = byte,
                1 => {
                    bytes.remove(at);
                }
                _ => bytes.insert(at, byte),
            }
            bytes
        },
    );
    prop_oneof![vec(any::<u8>(), 0..256), edited]
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn phase08_prop_order(
        (items, shuffled_items) in shuffled(observed_with_rejected_text()),
        (declared, shuffled_declared) in shuffled(declarations()),
    ) {
        let scan = |items: &[Observation], declared: &[Declaration]| {
            let coverage = declared.iter().map(|&(at, status, _)| (at, status)).collect();
            let reasons = declared
                .iter()
                .map(|(at, _, reasons)| (*at, reasons.iter().copied().collect()))
                .collect();
            let capture = capture(items, coverage);
            let outputs = outputs(&capture, &reasons);
            (capture, outputs)
        };
        let (capture, first) = scan(&items, &declared);
        let (_, second) = scan(&shuffled_items, &shuffled_declared);
        prop_assert_eq!(&first.canonical, &second.canonical, "order leaves the bytes unchanged");
        prop_assert_eq!(first.digest, second.digest);
        prop_assert_eq!(&first.json, &second.json);
        prop_assert_eq!(&first.text, &second.text);

        // The live capture is sorted already, so the encoding needs its own check.
        let mut reversed = capture.raw().clone();
        reversed.installations.reverse();
        let reversed = observe_capture(&reversed).expect("a valid capture").canonical;
        prop_assert_eq!(reversed.digest, first.digest, "the encoding sorts its records");

        let json: Value = serde_json::from_str(&first.json).unwrap();
        let reported: Vec<_> = rows(&json, "items")
            .iter()
            .map(|row| {
                (
                    ["collector", "scope", "class", "name"].map(|field| word(&row[field])),
                    row["slot"].as_str(),
                )
            })
            .collect();
        let expected: BTreeSet<_> = items
            .iter()
            .filter(|item| item.is_reported())
            .map(Observation::identity)
            .collect();
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(collector, scope, class, name, slot)| {
                ([collector.name(), scope.name(), class.name(), name], slot)
            })
            .collect();
        prop_assert_eq!(reported, expected, "each safe identity is reported once, in key order");
        prop_assert_eq!(rows(&json, "coverage").len(), PAIRS.len(), "every pair is reported once");
        check_text_against_json(&first.text, &json)?;
    }

    #[test]
    fn phase08_prop_coverage(
        items in distinct_observations(),
        lost in vec(any::<Index>(), 1..6),
        unsafe_name in rejected(),
    ) {
        let before = capture(&items, complete());
        let lost: BTreeSet<_> = lost.iter().map(|index| index.index(items.len())).collect();
        let kept = items
            .iter()
            .enumerate()
            .filter(|(index, _)| !lost.contains(index))
            .map(|(_, item)| item);
        let uncertain = |count| ChangeSummary {
            uncertain: count,
            ..ChangeSummary::default()
        };

        // `None` is a scope that nothing declared.
        for status in INCOMPLETE.map(Some).into_iter().chain([None]) {
            let mut coverage = complete();
            for &index in &lost {
                match status {
                    Some(status) => coverage.insert(items[index].at, status),
                    None => coverage.remove(&items[index].at),
                };
            }
            let after = capture(kept.clone(), coverage);
            prop_assert_ne!(digest(&after), digest(&before));
            prop_assert_eq!(changes(&before, &after), uncertain(lost.len()),
                "{:?} coverage cannot confirm a removal", status);
        }
        let restored = capture(&items, complete());
        prop_assert_eq!(digest(&restored), digest(&before), "restored evidence restores the digest");
        prop_assert_eq!(changes(&before, &restored), ChangeSummary::default());

        let first = *lost.first().expect("at least one lost item");
        let mut without_one = items.clone();
        without_one.remove(first);
        let removed = changes(&before, &capture(&without_one, complete()));
        prop_assert_eq!(removed, ChangeSummary { removed: 1, ..ChangeSummary::default() },
            "complete coverage confirms a removal");

        // The collector says complete, but the name of one item is withheld.
        let mut with_unsafe = items.clone();
        with_unsafe[first].name = unsafe_name;
        let withheld = changes(&before, &capture(&with_unsafe, complete()));
        prop_assert_eq!(withheld, uncertain(1), "a withheld name is not a removal");
    }

    #[test]
    fn phase08_prop_privacy(
        mut items in distinct_observations(),
        injections in injections(1..5),
    ) {
        inject(&mut items, injections);
        let outputs = outputs(&capture(&items, complete()), &BTreeMap::new());
        for (output, content) in [
            ("canonical bytes", &outputs.canonical),
            ("JSON", &outputs.json),
            ("text", &outputs.text),
            ("debug output", &outputs.debug),
        ] {
            prop_assert!(!content.contains(MARKER), "no rejected text in the {output}");
        }

        let json: Value = serde_json::from_str(&outputs.json).unwrap();
        let mut total = 0;
        prop_assert_eq!(rows(&json, "coverage").len(), PAIRS.len());
        for at in PAIRS {
            let (reported, left_out): (Vec<_>, Vec<_>) = items
                .iter()
                .filter(|item| item.at == at)
                .partition(|item| item.is_reported());
            let values: usize = reported.iter().map(|item| item.withheld_values()).sum();
            let withheld = left_out.len() + values;
            total += withheld;
            let row = rows(&json, "coverage")
                .iter()
                .find(|row| row["collector"] == at.collector.name() && row["scope"] == at.scope.name())
                .expect("a row for every pair");
            prop_assert_eq!(&row["withheld"], withheld, "withheld count of {:?}", at);
            prop_assert_eq!(&row["items"], reported.len());
            prop_assert_eq!(&row["status"], if withheld > 0 { "partial" } else { "complete" },
                "a scope with withheld text is not complete");
            let mut reasons = Vec::new();
            if !left_out.is_empty() {
                reasons.push("identifier-withheld");
            }
            if values > 0 {
                reasons.push("value-withheld");
            }
            prop_assert_eq!(&row["reasons"], &serde_json::json!(reasons));
        }
        prop_assert_eq!(&json["summary"]["withheld"], total);
        check_text_against_json(&outputs.text, &json)?;
    }

    #[test]
    fn phase08_prop_selection(
        known in known_pairs(),
        include in named_pairs(),
        exclude in named_pairs(),
    ) {
        let choose = |named: &[(Index, bool)]| -> Vec<(CollectorScope, bool)> {
            named.iter().map(|(index, scoped)| (known[index.index(known.len())], *scoped)).collect()
        };
        let (include, exclude) = (choose(&include), choose(&exclude));
        let parsed = |named: &[(CollectorScope, bool)]| -> Vec<plan::Selector> {
            named
                .iter()
                .map(|(at, scoped)| {
                    let mut raw = at.collector.name().to_owned();
                    if *scoped {
                        raw = format!("{raw}/{}", at.scope.name());
                    }
                    plan::parse(&raw, &known).expect("a known name")
                })
                .collect()
        };
        let is_named = |named: &[(CollectorScope, bool)], at: CollectorScope| {
            named.iter().any(|(selected, scoped)| {
                selected.collector == at.collector && (!scoped || selected.scope == at.scope)
            })
        };

        let selection = plan::select(&known, &parsed(&include), &parsed(&exclude));
        let expected: BTreeMap<_, _> = known
            .iter()
            .map(|&at| {
                let decision = if is_named(&exclude, at) {
                    plan::Selection::ExcludedByRequest
                } else if include.is_empty() || is_named(&include, at) {
                    plan::Selection::Run
                } else {
                    plan::Selection::NotSelected
                };
                (at, decision)
            })
            .collect();
        prop_assert_eq!(selection.len(), known.len(), "every known pair has one decision");
        prop_assert_eq!(&selection, &expected, "exclusion wins over selection");

        let repeated = |named: &[(CollectorScope, bool)]| {
            let mut twice: Vec<_> = named.iter().rev().copied().collect();
            twice.extend(named);
            parsed(&twice)
        };
        let reversed: Vec<_> = known.iter().rev().copied().collect();
        let again = plan::select(&reversed, &repeated(&include), &repeated(&exclude));
        prop_assert_eq!(again, selection, "order and repeats change nothing");
    }

    /// An origin, tap or branch is a name. A path in its place could show a private directory.
    #[test]
    fn phase08_prop_references_are_no_paths(text in "[a-c/.]{1,8}") {
        let is_name = !text.starts_with('/')
            && text.split('/').all(|part| part != "..")
            && text.contains(|letter: char| letter.is_ascii_alphanumeric());
        prop_assert_eq!(IdRule::Reference.accepts(&text), is_name);
    }

    #[test]
    fn phase08_prop_rpm_ostree_requests(
        lists in vec(proptest::option::of(vec("[a-z:.-]{0,6}", 0..3)), STRING_LISTS.len()),
        remote in proptest::option::of(vec(("[a-c]", vec("[a-c]", 0..3)), 0..3)),
        applied in proptest::option::of(proptest::collection::btree_map("[a-c]", vec("[a-c]", 0..3), 0..3)),
        misshapen in (0..STRING_LISTS.len() + 2, 0usize..4),
    ) {
        let mut deployment = serde_json::json!({"booted": true});
        for (key, list) in STRING_LISTS.iter().zip(&lists) {
            if let Some(list) = list {
                deployment[key] = serde_json::json!(list);
            }
        }
        if let Some(remote) = &remote {
            deployment["requested-base-remote-replacements"] = serde_json::json!(remote);
        }
        if let Some(applied) = &applied {
            let applied: BTreeMap<_, _> =
                applied.iter().map(|(source, names)| {
                    let entry = |name| serde_json::json!([["example", name, 0], ["example", name, 0]]);
                    (source, names.iter().map(entry).collect::<Vec<_>>())
                }).collect();
            deployment["base-remote-replacements"] = serde_json::json!(applied);
        }
        let parse = |deployment: &Value| {
            let status = serde_json::json!({"deployments": [deployment]});
            parse::rpm_ostree_status(status.to_string().as_bytes()).ok()
        };

        let parsed = parse(&deployment);
        prop_assert_eq!(parsed.is_some(), lists[..3].iter().all(Option::is_some),
            "only the first three lists are required");
        if let Some(parsed) = parsed {
            let list = |index: usize| lists[index].clone().unwrap_or_default();
            let is_requested = |source: &String, name: &String| {
                remote.iter().flatten().any(|(from, names)| from == source && names.contains(name))
            };
            let unexplained = applied.iter().flatten().any(|(source, names)| {
                names.iter().any(|name| !is_requested(source, name))
            });
            let names: Vec<_> = remote.iter().flatten().cloned().flat_map(|(_, names)| names).collect();
            let unlisted = !list(5).is_empty()
                || !list(6).is_empty()
                || unexplained;
            prop_assert_eq!(parsed.has_unlisted, unlisted, "a change without a name is flagged");
            prop_assert_eq!(
                [
                    parsed.packages,
                    parsed.local_packages,
                    parsed.base_removals,
                    parsed.local_fileoverrides,
                    parsed.base_local_replacements,
                    parsed.base_remote_replacements,
                ],
                [list(0), list(1), list(2), list(3), list(4), names],
                "every requested name is kept in its own list"
            );
        }

        // An optional key with another shape is an error and not an empty list.
        for key in &STRING_LISTS[..3] {
            deployment[key] = serde_json::json!([]);
        }
        prop_assert!(parse(&deployment).is_some());
        let (key, shape) = misshapen;
        let key = STRING_LISTS.get(key).copied().unwrap_or(if key == STRING_LISTS.len() {
            "requested-base-remote-replacements"
        } else {
            "base-remote-replacements"
        });
        let shapes = [Value::Null, true.into(), "example".into(), serde_json::json!([7])];
        deployment[key] = shapes[shape].clone();
        prop_assert!(parse(&deployment).is_none(), "{} has an unexpected shape", key);
    }

    #[test]
    fn phase08_prop_parsers(
        bytes in provider_bytes(),
        table in vec(vec("[a-z.]{0,3}", 3..8), 0..3),
        prefix in "[a-z]{0,6}",
        instance in "[A-Z@.:-]{0,6}",
        unit_type in select(vec!["service", "timer", "path", "socket"]),
    ) {
        check_documents();
        let text = String::from_utf8_lossy(&bytes);
        let _ = parse::rpm_ostree_status(&bytes);
        let _ = parse::local_package_name(&text);
        let _ = parse::rpm_rows(&bytes);
        let _ = parse::rustc_version(&bytes);
        let _ = parse::python_version(&bytes);
        let _ = parse::node_version(&bytes);
        if let Ok(receipt) = parse::homebrew_receipt(&bytes) {
            let _ = receipt.tap();
        }
        if let Ok(rows) = parse::flatpak_rows(&bytes) {
            let rows: Vec<_> = rows
                .into_iter()
                .map(|row| [row.id, row.version, row.branch, row.arch, row.origin].join("\t"))
                .collect();
            let lines: Vec<_> = text.lines().collect();
            prop_assert_eq!(&rows, &lines, "an accepted line has exactly five fields");
        }

        let lines: Vec<_> = table.iter().map(|fields| fields.join("\t")).collect();
        prop_assert_eq!(
            parse::flatpak_rows(lines.join("\n").as_bytes()).is_ok(),
            table.iter().all(|fields| fields.len() == 5),
            "only rows of five fields are accepted"
        );

        let mut names = vec![text.to_string()];
        names.extend(units::unit_rows(&bytes).into_iter().flatten().map(|row| row.unit_file));
        for name in names {
            if let Some(units::UnitName::Instance { template }) = units::unit_name(&name) {
                let (prefix, rest) = name.split_once('@').expect("an instance has a separator");
                let (_, unit_type) = rest.rsplit_once('.').expect("a unit has a type");
                prop_assert_eq!(template, format!("{prefix}@.{unit_type}"));
            }
        }

        let instance = format!("{MARKER}{instance}");
        let Some(units::UnitName::Instance { template }) =
            units::unit_name(&format!("{prefix}@{instance}.{unit_type}"))
        else {
            return Err(TestCaseError::fail("a unit with an instance"));
        };
        prop_assert!(!template.contains(&instance), "no instance text in the template");
        prop_assert_eq!(template, format!("{prefix}@.{unit_type}"));
    }
}
