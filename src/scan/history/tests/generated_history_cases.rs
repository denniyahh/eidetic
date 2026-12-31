use super::*;
use crate::scan::coverage::scope::{DirectoryIdentity, ProjectRoot, ScopeEvidence};
use crate::scan::history::{Selector, compare::between, report::Listing};

const CONFIG: CollectorScope = CollectorScope {
    collector: Collector::Config,
    scope: LiveScope::User,
};

#[derive(Clone, Copy, Debug)]
struct Observation {
    source: usize,
    target: usize,
    present: bool,
    project_complete: bool,
    config_complete: bool,
    proven: bool,
}

fn directory(path: &Path) -> DirectoryIdentity {
    DirectoryIdentity::from_metadata(&fs::metadata(path).unwrap()).unwrap()
}

fn projection_for(observation: Observation) -> ScanProjection {
    let manifest = |name: &str| RawItem {
        at: PROJECTS,
        class: ItemClass::Projects,
        name: RawId::provider(name.to_owned(), IdRule::Path),
        slot: None,
        state: LiveState::Manifest {
            manifest: RawId::label("Cargo.toml"),
        },
    };
    let mut items = Vec::new();
    if observation.present {
        items.push(manifest("<root-1>/Cargo.toml"));
    }
    if !observation.project_complete {
        items.push(manifest("private-marker\n/Cargo.toml"));
    }
    project_scan(
        items,
        BTreeMap::from([
            (PROJECTS, CoverageStatus::Complete),
            (
                CONFIG,
                if observation.config_complete {
                    CoverageStatus::Complete
                } else {
                    CoverageStatus::Partial
                },
            ),
        ]),
        42,
    )
    .unwrap()
}

fn render_comparison(reader: &Reader, old_id: &str, new_id: &str) -> String {
    let old = reader.read_capture(old_id).unwrap();
    let new = reader.read_capture(new_id).unwrap();
    between(&old, &new)
        .unwrap()
        .render(crate::cli::ScanFormat::Json)
        .unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn generated_named_pinned_history_matches_scope_model(
        operations in prop::collection::vec(
            (0usize..2, 0usize..2, any::<bool>(), any::<bool>(), any::<bool>(), any::<bool>()),
            0..4,
        ),
    ) {
        let fixture = publication_fixture();
        let root = fixture.path();
        let home = directory(&root.join("home"));
        let sources = ["private-marker-a", "private-marker-b"].map(|name| {
            let directory_path = root.join(name);
            fs::create_dir(&directory_path).unwrap();
            ScopeEvidence::projects(home, vec![ProjectRoot {
                identity: directory(&directory_path),
                parent: None,
                home_label: false,
                label: None,
                label_namespace: None,
            }])
        });
        let first = Observation {
            source: 0, target: 0, present: true, project_complete: true,
            config_complete: true, proven: true,
        };
        let empty = Observation { present: false, ..first };
        let required = [
            first,
            empty,
            Observation { project_complete: false, config_complete: false, ..empty },
            Observation { source: 1, ..empty },
            Observation { proven: false, ..empty },
        ];
        let generated = operations.into_iter().map(|(
            source, target, present, project_complete, config_complete, proven,
        )| Observation { source, target, present, project_complete, config_complete, proven });
        let mut expected_references = BTreeMap::new();
        let mut expected_captures: Vec<(Capture, Observation)> = Vec::new();
        let mut stable = None;
        for (index, observation) in required.into_iter().chain(generated).enumerate() {
            let projection = projection_for(observation);
            prop_assert_eq!(
                projection.coverage[&PROJECTS].status == CoverageStatus::Complete,
                observation.project_complete,
            );
            let mut reasons = BTreeMap::new();
            if !observation.config_complete {
                reasons.insert(CONFIG, BTreeSet::from([CoverageReason::ItemsUnreadable]));
            }
            let report = Report::new(&projection, &reasons);
            let mut evidence = ScopeProofs::from([(CONFIG, ScopeEvidence::home(home))]);
            if observation.proven {
                evidence.insert(PROJECTS, sources[observation.source].clone());
            }
            let target = Target::Declared {
                target_id: format!("target{}", observation.target),
                profile_id: "workstation".to_owned(),
                revision_id: format!("rev{index}"),
            };
            let name = format!("capture{index}");
            let saved = Writer::open_at(store(root)).unwrap()
                .publish(&projection, &report, &evidence, target.clone(), Some(&name)).unwrap();
            prop_assert_eq!(saved.sequence, index as u64 + 1);
            prop_assert_eq!(&saved.target, &target);
            prop_assert!(!expected_captures.iter().any(|(capture, _)| capture.id == saved.id));
            if observation.project_complete && observation.proven {
                expected_references.insert((observation.target, PROJECTS, observation.source), saved.id.clone());
            }
            if observation.config_complete {
                expected_references.insert((observation.target, CONFIG, 0), saved.id.clone());
            }

            let reader = Reader::open_at(store(root)).unwrap();
            let selector = format!("baseline:{name}");
            prop_assert_eq!(Selector::parse(&selector).unwrap().resolve(&reader.catalog), Ok(saved.id.as_str()));
            let stored = reader.read_capture(&saved.id).unwrap();
            prop_assert_eq!(&stored.capture, &saved);
            prop_assert_eq!(&stored.evidence, &evidence);
            prop_assert_eq!(stored.projection.items.len(), usize::from(observation.present));
            let expected: BTreeSet<_> = expected_references.iter()
                .map(|(&(_, at, _), id)| (at, id.as_str()))
                .collect();
            let observed: BTreeSet<_> = reader.catalog.last_complete.iter()
                .map(|entry| (entry.at, entry.id.as_str()))
                .collect();
            prop_assert_eq!(observed, expected);
            prop_assert_eq!(reader.catalog.last_complete.len(), expected_references.len());
            if let Some((first, first_observation)) = expected_captures.first() {
                let text = render_comparison(&reader, &first.id, &saved.id);
                let report: Value = serde_json::from_str(&text).unwrap();
                let expected_kind = if observation.target != first_observation.target
                    || !observation.proven || observation.source != first_observation.source
                    || observation.present
                {
                    None
                } else if observation.project_complete {
                    Some("removed")
                } else {
                    Some("uncertain")
                };
                let changes = report["changes"].as_array().unwrap();
                prop_assert_eq!(changes.len(), usize::from(expected_kind.is_some()));
                prop_assert_eq!(changes.first().and_then(|row| row["kind"].as_str()), expected_kind);
                prop_assert_eq!(&report["after"]["target"], &serde_json::to_value(&target).unwrap());
                prop_assert!(!text.contains("private-marker"));
                if index == 1 {
                    stable = Some(text);
                }
            }
            expected_captures.push((saved, observation));
        }

        let last = &expected_captures.last().unwrap().0;
        let collision = Writer::open_at(store(root)).unwrap().name_baseline("capture0", &last.id);
        prop_assert_eq!(collision.unwrap_err(), "history.baseline-exists");
        let reader = Reader::open_at(store(root)).unwrap();
        prop_assert_eq!(reader.catalog.captures.len(), expected_captures.len());
        prop_assert_eq!(reader.catalog.baselines.len(), expected_captures.len());
        let first = Selector::parse("baseline:capture0").unwrap().resolve(&reader.catalog).unwrap();
        prop_assert_eq!(first, &expected_captures[0].0.id);
        prop_assert_eq!(
            render_comparison(&reader, first, &expected_captures[1].0.id),
            stable.unwrap(),
        );
        let listing = Listing::new(&reader.catalog).unwrap().render(crate::cli::ScanFormat::Json).unwrap();
        prop_assert!(!listing.contains("private-marker"));
        for (capture, _) in &expected_captures {
            let body = history_path(root).join("bodies").join(format!("{}.json", capture.id));
            let text = fs::read_to_string(body).unwrap();
            prop_assert!(!text.contains("private-marker"));
        }
    }
}
