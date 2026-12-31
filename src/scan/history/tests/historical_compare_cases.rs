use super::*;
use crate::scan::coverage::scope::{
    DirectoryIdentity, DirectoryNamespace, DirectorySource, ProjectRoot, ProviderKind, Stability,
};
use crate::scan::history::{
    ScopeEvidence,
    codec::StoredSnapshot,
    compare::{ChangeKind, Gap, between},
    complete_scopes,
};

const CONFIG: CollectorScope = CollectorScope {
    collector: Collector::Config,
    scope: LiveScope::User,
};

fn directory(path: &Path) -> DirectoryIdentity {
    DirectoryIdentity::from_metadata(&fs::metadata(path).unwrap()).unwrap()
}

fn project_proof(root: &Path) -> ScopeEvidence {
    ScopeEvidence::projects(
        directory(&root.join("home")),
        vec![ProjectRoot {
            identity: directory(root),
            parent: None,
            home_label: false,
            label: None,
            label_namespace: None,
        }],
    )
}

fn project_item() -> RawItem {
    RawItem {
        at: PROJECTS,
        class: ItemClass::Projects,
        name: RawId::provider("<root-1>/Cargo.toml".into(), IdRule::Path),
        slot: None,
        state: LiveState::Manifest {
            manifest: RawId::label("Cargo.toml"),
        },
    }
}

fn snapshot(
    at: CollectorScope,
    status: Option<CoverageStatus>,
    proof: Option<ScopeEvidence>,
    items: Vec<RawItem>,
) -> StoredSnapshot {
    use CoverageStatus::*;

    let mut coverage = BTreeMap::from([(CONFIG, Excluded)]);
    let mut reasons = BTreeMap::from([(CONFIG, BTreeSet::from([CoverageReason::NotSelected]))]);
    if let Some(status) = status {
        coverage.insert(at, status);
        if status == Complete {
            reasons.remove(&at);
        } else {
            let reason = match status {
                Excluded => CoverageReason::ExcludedByRequest,
                Unsupported => CoverageReason::ProviderMissing,
                _ => CoverageReason::ItemsUnreadable,
            };
            reasons.insert(at, BTreeSet::from([reason]));
        }
    }
    let evidence: ScopeProofs = proof
        .filter(|_| matches!(status, Some(Complete | Partial)))
        .map(|proof| (at, proof))
        .into_iter()
        .collect();
    let projection = project_scan(items, coverage, 42).unwrap();
    let report = Report::new(&projection, &reasons);
    let mut entry = capture(report.summary.clone());
    entry.digest.clone_from(&report.digest);
    entry.complete_scopes = complete_scopes(&projection, &evidence);
    let body = serde_json::to_vec(&codec::encode(&entry, &projection, &report, &evidence)).unwrap();
    codec::decode(&body, &entry).unwrap()
}

#[test]
fn historical_compare_only_reports_absence_with_complete_missing_side() {
    use CoverageStatus::*;

    let fixture = publication_fixture();
    let proof = project_proof(fixture.path());
    let before = snapshot(
        PROJECTS,
        Some(Complete),
        Some(proof.clone()),
        vec![project_item()],
    );
    for status in [
        Some(Complete),
        Some(Partial),
        Some(Failed),
        Some(Unsupported),
        Some(Excluded),
        Some(Unavailable),
        None,
    ] {
        let after = snapshot(PROJECTS, status, Some(proof.clone()), Vec::new());
        let comparison = between(&before, &after).unwrap();
        let reverse = between(&after, &before).unwrap();
        let coverage = comparison
            .coverage
            .iter()
            .find(|scope| scope.at == PROJECTS)
            .unwrap();
        assert_eq!(coverage.before.as_ref().unwrap().status, Complete);
        assert_eq!(coverage.after.as_ref().map(|side| side.status), status);
        match status {
            Some(Complete) => {
                assert_eq!(comparison.changes[0].kind, ChangeKind::Removed);
                assert_eq!(reverse.changes[0].kind, ChangeKind::Added);
                assert_eq!(coverage.gap, None);
            }
            Some(Partial) => {
                assert_eq!(comparison.changes[0].kind, ChangeKind::Uncertain);
                assert_eq!(reverse.changes[0].kind, ChangeKind::Uncertain);
                assert_eq!(coverage.gap, Some(Gap::IncompleteCoverage));
                assert_eq!(
                    coverage.after.as_ref().unwrap().reasons,
                    [CoverageReason::ItemsUnreadable]
                );
            }
            _ => {
                assert!(comparison.changes.is_empty());
                assert!(reverse.changes.is_empty());
                assert!(coverage.gap.is_some());
            }
        }
    }
}

#[test]
fn historical_compare_equal_items_do_not_qualify_different_roots() {
    let root_a = publication_fixture();
    let root_b = publication_fixture();
    let complete = Some(CoverageStatus::Complete);
    let before = snapshot(
        PROJECTS,
        complete,
        Some(project_proof(root_a.path())),
        vec![project_item()],
    );
    let after = snapshot(
        PROJECTS,
        complete,
        Some(project_proof(root_b.path())),
        vec![project_item()],
    );
    assert_eq!(before.projection.digest, after.projection.digest);
    let comparison = between(&before, &after).unwrap();
    assert_eq!(
        comparison.coverage.last().unwrap().gap,
        Some(Gap::DifferentPopulation)
    );
    assert!(comparison.changes.is_empty());
    let empty = snapshot(
        PROJECTS,
        complete,
        Some(project_proof(root_b.path())),
        Vec::new(),
    );
    assert!(between(&before, &empty).unwrap().changes.is_empty());
}

#[test]
fn historical_compare_old_evidence_cannot_establish_inherited_label_equality() {
    let root = publication_fixture();
    let home = root.path().join("home");
    let work = root.path().join("work");
    fs::create_dir(&work).unwrap();
    for home_label in [true, false] {
        let mut roots = Vec::new();
        if !home_label {
            roots.push(ProjectRoot {
                identity: directory(root.path()),
                parent: None,
                home_label: false,
                label: None,
                label_namespace: None,
            });
        }
        roots.push(ProjectRoot {
            identity: directory(&work),
            parent: (!home_label).then_some(0),
            home_label,
            label: None,
            label_namespace: None,
        });
        let proof = ScopeEvidence::projects(directory(&home), roots);
        assert!(proof.valid(), "legacy proofs remain readable");
        let complete = Some(CoverageStatus::Complete);
        let before = snapshot(
            PROJECTS,
            complete,
            Some(proof.clone()),
            vec![project_item()],
        );
        let after = snapshot(PROJECTS, complete, Some(proof), Vec::new());
        let comparison = between(&before, &after).unwrap();
        assert_eq!(
            comparison.coverage.last().unwrap().gap,
            Some(Gap::UnprovenPopulation),
        );
        assert!(comparison.changes.is_empty());
    }
}

#[test]
fn historical_compare_checks_contract_before_examining_changes() {
    let root = publication_fixture();
    let save = || {
        snapshot(
            PROJECTS,
            Some(CoverageStatus::Complete),
            Some(project_proof(root.path())),
            Vec::new(),
        )
    };
    let mut before = save();
    let mut after = save();
    after.projection.normalization_version += 1;
    assert_eq!(between(&before, &after).unwrap_err(), INCOMPATIBLE);
    before.projection.normalization_version += 1;
    assert_eq!(between(&before, &after).unwrap_err(), INCOMPATIBLE);
}

#[test]
fn historical_compare_unknown_fields_do_not_create_known_changes() {
    let fixture = publication_fixture();
    let sources = [Some(DirectorySource::Present {
        directory: directory(fixture.path()),
    }); 3];
    let Stability::Proven(proof) =
        ScopeEvidence::settle_provider(ProviderKind::Homebrew, sources, sources)
    else {
        panic!("fixture has a stable provider source");
    };
    let package = |version: Option<&str>, requested| RawItem {
        at: BREW,
        class: ItemClass::DevelopmentTools,
        name: RawId::provider("example-tool".into(), IdRule::Package),
        slot: None,
        state: LiveState::Package {
            versions: version.map_or(Field::Unknown, |value| {
                Field::Known(vec![RawId::provider(value.into(), IdRule::Version)])
            }),
            requested,
            origin: Field::Unknown,
        },
    };
    let saved = |version, requested, status| {
        snapshot(
            BREW,
            Some(status),
            Some(proof.clone()),
            vec![package(version, requested)],
        )
    };
    let before = saved(Some("1.0"), Requested::Unknown, CoverageStatus::Complete);
    let after = saved(Some("2.0"), Requested::ByUser, CoverageStatus::Partial);
    let comparison = between(&before, &after).unwrap();
    let change = &comparison.changes[0];
    assert_eq!(change.kind, ChangeKind::Modified);
    assert_eq!(change.changed_fields, ["versions"]);
    assert_eq!(change.uncertain_fields, ["requested"]);
    assert_eq!(change.source, "homebrew install receipts");
    let uncertain = saved(None, Requested::Unknown, CoverageStatus::Partial);
    let comparison = between(&before, &uncertain).unwrap();
    assert_eq!(comparison.changes[0].kind, ChangeKind::Uncertain);
    assert_eq!(comparison.changes[0].uncertain_fields, ["versions"]);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn history_document_keeps_future_versions_distinct_from_invalid_current_data(
        future in 2_u16..=u16::MAX,
        extra in any::<u64>(),
    ) {
        #[derive(Debug, serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Sample {
            version: u16,
        }

        let document = |version| serde_json::to_vec(&json!({"version": version, "future_field": extra})).unwrap();
        prop_assert_eq!(super::super::decode_document::<Sample>(&document(future)).unwrap_err(), INCOMPATIBLE);
        prop_assert_eq!(super::super::decode_document::<Sample>(&document(1)).unwrap_err(), INVALID);
        let valid = super::super::decode_document::<Sample>(br#"{"version":1}"#).unwrap();
        prop_assert_eq!(valid.version, 1);
    }

    #[test]
    fn historical_compare_absent_presence_requires_complete_missing_side(
        complete in any::<bool>(),
        absent_first in any::<bool>(),
    ) {
        use crate::records::live::PresenceKind;

        let fixture = publication_fixture();
        let proof = ScopeEvidence::home(directory(&fixture.path().join("home")));
        let absent = snapshot(CONFIG, Some(CoverageStatus::Complete), Some(proof.clone()), vec![
            RawItem {
                at: CONFIG,
                class: ItemClass::Configuration,
                name: RawId::label("~/.config/starship.toml"),
                slot: None,
                state: LiveState::Presence { presence: PresenceKind::Absent },
            },
        ]);
        let missing_status = if complete { CoverageStatus::Complete } else { CoverageStatus::Partial };
        let missing = snapshot(CONFIG, Some(missing_status), Some(proof), vec![]);
        let (before, after) = if absent_first { (&absent, &missing) } else { (&missing, &absent) };
        let comparison = between(before, after).unwrap();
        if complete {
            prop_assert!(comparison.changes.is_empty());
        } else {
            prop_assert_eq!(comparison.changes.len(), 1);
            let change = &comparison.changes[0];
            prop_assert_eq!(change.kind, ChangeKind::Uncertain);
            prop_assert_eq!(change.reason, if absent_first { "incomplete-after" } else { "incomplete-before" });
        }
    }

    #[test]
    fn historical_compare_retained_labels_qualify_stable_populations(
        seconds in 1_u64..1_000_000,
        moved in any::<bool>(),
        home_label in any::<bool>(),
    ) {
        use std::time::{Duration, UNIX_EPOCH};

        let fixture = publication_fixture();
        let home = fixture.path().join("home");
        let anchor: &Path = if home_label { &home } else { fixture.path() };
        let root = anchor.join("project");
        fs::create_dir(&root).unwrap();
        let anchor_file = fs::File::open(anchor).unwrap();
        let proof = |time, label: &str| {
            anchor_file.set_times(fs::FileTimes::new().set_modified(
                UNIX_EPOCH + Duration::from_secs(time)
            )).unwrap();
            let mut roots = Vec::new();
            if !home_label {
                roots.push(ProjectRoot {
                    identity: directory(anchor),
                    parent: None,
                    home_label: false,
                    label: None,
                    label_namespace: None,
                });
            }
            let prefix = if home_label { "~" } else { "<root-1>" };
            roots.push(ProjectRoot {
                identity: directory(&root),
                parent: (!home_label).then_some(0),
                home_label,
                label: Some(format!("{prefix}/{label}")),
                label_namespace: Some(vec![DirectoryNamespace::from_metadata(&anchor_file.metadata().unwrap()).unwrap()]),
            });
            let observed = ScopeEvidence::projects(directory(&home), roots);
            let Stability::Proven(retained) = ScopeEvidence::settle(Some(observed.clone()), Some(observed)) else {
                panic!("matching observations should prove the population");
            };
            retained
        };
        let before = snapshot(PROJECTS, Some(CoverageStatus::Complete), Some(proof(seconds, "project")), vec![project_item()]);
        let after = snapshot(PROJECTS, Some(CoverageStatus::Complete), Some(proof(seconds + 1, if moved { "renamed" } else { "project" })), vec![]);
        let comparison = between(&before, &after).unwrap();
        prop_assert_eq!(comparison.changes.iter().any(|change| change.kind == ChangeKind::Removed), !moved);
    }

    #[test]
    fn historical_compare_generated_label_removals_require_unchanged_namespace(
        seconds in 1_u64..1_000_000,
        changed in any::<bool>(),
        complete in any::<bool>(),
        home_label in any::<bool>(),
    ) {
        use std::time::{Duration, UNIX_EPOCH};

        let fixture = publication_fixture();
        let home = fixture.path().join("home");
        let anchor: &Path = if home_label { &home } else { fixture.path() };
        let root = anchor.join("work");
        fs::create_dir(&root).unwrap();
        let observed_anchor = fs::File::open(anchor).unwrap();
        let set_generation = |seconds| {
            observed_anchor.set_times(fs::FileTimes::new().set_modified(
                UNIX_EPOCH + Duration::from_secs(seconds)
            )).unwrap();
        };
        let proof = |valid_anchor| {
            let witness = if valid_anchor {
                observed_anchor.metadata().unwrap()
            } else {
                fs::metadata(&root).unwrap()
            };
            let mut roots = Vec::new();
            if !home_label {
                roots.push(ProjectRoot {
                    identity: directory(anchor),
                    parent: None,
                    home_label: false,
                    label: None,
                    label_namespace: None,
                });
            }
            roots.push(ProjectRoot {
                identity: directory(&root),
                parent: (!home_label).then_some(0),
                home_label,
                label: None,
                label_namespace: Some(vec![
                    DirectoryNamespace::from_metadata(&witness).unwrap()
                ]),
            });
            ScopeEvidence::projects(directory(&home), roots)
        };
        set_generation(seconds);
        let before_proof = proof(true);
        prop_assert!(before_proof.valid());
        prop_assert!(!proof(false).valid());
        let before = snapshot(PROJECTS, Some(CoverageStatus::Complete), Some(before_proof), vec![project_item()]);
        if changed {
            set_generation(seconds + 1);
        }
        let status = if complete { CoverageStatus::Complete } else { CoverageStatus::Partial };
        let after = snapshot(PROJECTS, Some(status), Some(proof(true)), Vec::new());
        let comparison = between(&before, &after).unwrap();
        prop_assert_eq!(
            comparison.changes.iter().any(|change| change.kind == ChangeKind::Removed),
            complete && !changed,
        );
    }

    #[test]
    fn historical_compare_generated_removals_require_matching_population(
        complete in any::<bool>(),
        has_proof in any::<bool>(),
        same_root in any::<bool>(),
        same_target in any::<bool>(),
    ) {
        let a = publication_fixture();
        let b = publication_fixture();
        let old_proof = project_proof(a.path());
        let proof = has_proof.then(|| if same_root { old_proof.clone() } else { project_proof(b.path()) });
        let before = snapshot(PROJECTS, Some(CoverageStatus::Complete), Some(old_proof), vec![project_item()]);
        let mut after = snapshot(PROJECTS, Some(if complete { CoverageStatus::Complete } else { CoverageStatus::Partial }), proof, Vec::new());
        if !same_target {
            after.capture.target = Target::Declared { target_id: "other-host".into(), profile_id: "base".into(), revision_id: "r1".into() };
        }
        let compared = between(&before, &after).unwrap();
        prop_assert_eq!(
            compared.changes.iter().any(|change| change.kind == ChangeKind::Removed),
            complete && has_proof && same_root && same_target,
        );
    }
}
