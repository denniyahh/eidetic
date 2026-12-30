use super::*;
use crate::scan::coverage::scope::DirectoryIdentity;
use crate::scan::{Budget, ScanEnv, registry};
use std::time::Duration;

const CONFIG: CollectorScope = CollectorScope {
    collector: Collector::Config,
    scope: LiveScope::User,
};

fn project_proof(fixture: &Path, directory: &str) -> super::super::ScopeEvidence {
    let directory = fixture.join(directory);
    fs::create_dir_all(&directory).unwrap();
    let mut env = ScanEnv::for_tests(fixture);
    env.roots = Ok(vec![directory]);
    let spec = registry()
        .into_iter()
        .find(|spec| spec.at == PROJECTS)
        .unwrap();
    (spec.collect)(&env, &Budget::start(Duration::from_secs(5)))
        .take_evidence()
        .unwrap()
}

#[test]
fn lineage_uses_final_coverage_source_and_stable_target() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let proof_a = project_proof(root, "first-private-marker");
    let proof_b = project_proof(root, "second-private-marker");
    let home = DirectoryIdentity::from_metadata(&fs::metadata(root.join("home")).unwrap()).unwrap();
    let config = super::super::ScopeEvidence::home(home);
    let excluded = BTreeMap::from([(CONFIG, BTreeSet::from([CoverageReason::NotSelected]))]);
    let complete = CoverageStatus::Complete;
    let complete_project = project_scan(
        Vec::new(),
        BTreeMap::from([(PROJECTS, complete), (CONFIG, CoverageStatus::Excluded)]),
        42,
    )
    .unwrap();
    let publish = |projection: &ScanProjection,
                   reasons: &BTreeMap<CollectorScope, BTreeSet<CoverageReason>>,
                   evidence: ScopeProofs,
                   target: &str,
                   revision: &str| {
        Writer::open_at(store(root))
            .unwrap()
            .publish(
                projection,
                &Report::new(projection, reasons),
                &evidence,
                Target::Declared {
                    target_id: String::from(target),
                    profile_id: "default".to_owned(),
                    revision_id: String::from(revision),
                },
                None,
            )
            .unwrap()
    };
    let both = project_scan(
        Vec::new(),
        BTreeMap::from([(PROJECTS, complete), (CONFIG, complete)]),
        42,
    )
    .unwrap();
    let first = publish(
        &both,
        &BTreeMap::new(),
        ScopeProofs::from([(PROJECTS, proof_a.clone()), (CONFIG, config)]),
        "alpha",
        "r1",
    );
    let withheld = project_scan(
        vec![RawItem {
            at: PROJECTS,
            class: ItemClass::Projects,
            name: RawId::provider("!".to_owned(), IdRule::Path),
            slot: None,
            state: LiveState::Manifest {
                manifest: RawId::label("Cargo.toml"),
            },
        }],
        BTreeMap::from([
            (PROJECTS, complete),
            (CONFIG, CoverageStatus::Excluded),
            (FLATPAK, complete),
        ]),
        42,
    )
    .unwrap();
    assert_eq!(withheld.coverage[&PROJECTS].status, CoverageStatus::Partial);
    let partial = publish(
        &withheld,
        &excluded,
        ScopeProofs::from([(PROJECTS, proof_a.clone())]),
        "alpha",
        "r2",
    );
    let read = || Reader::open_at(store(root)).unwrap();
    let after_partial = read();
    assert_eq!(after_partial.catalog.last_complete.len(), 2);
    assert!(
        after_partial
            .catalog
            .last_complete
            .iter()
            .all(|entry| entry.id == first.id)
    );
    assert!(
        after_partial
            .read_capture(&partial.id)
            .unwrap()
            .evidence
            .contains_key(&PROJECTS)
    );
    let other_target = publish(
        &complete_project,
        &excluded,
        ScopeProofs::from([(PROJECTS, proof_a.clone())]),
        "beta",
        "r1",
    );
    let other_source = publish(
        &complete_project,
        &excluded,
        ScopeProofs::from([(PROJECTS, proof_b)]),
        "alpha",
        "r2",
    );
    let recovered = publish(
        &complete_project,
        &excluded,
        ScopeProofs::from([(PROJECTS, proof_a)]),
        "alpha",
        "r3",
    );
    let final_view = read();
    let refs = &final_view.catalog.last_complete;
    assert_eq!(
        refs.iter()
            .map(|entry| (entry.at, entry.id.as_str()))
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([
            (CONFIG, first.id.as_str()),
            (PROJECTS, other_target.id.as_str()),
            (PROJECTS, other_source.id.as_str()),
            (PROJECTS, recovered.id.as_str()),
        ])
    );
    assert_eq!(first.digest, partial.digest);
    assert_eq!(first.digest, recovered.digest);
    let listing = super::super::report::Listing::new(&final_view.catalog).unwrap();
    for format in [crate::cli::ScanFormat::Json, crate::cli::ScanFormat::Text] {
        let rendered = listing.render(format).unwrap();
        assert!(rendered.contains(&recovered.id));
        assert!(!rendered.contains("private-marker"));
        assert!(!rendered.contains("\"device\""));
        assert!(!rendered.contains("\"inode\""));
    }
}

#[test]
fn reader_rejects_bad_membership_and_checks_selected_body_evidence() {
    let fixture = publication_fixture();
    let root = fixture.path();
    let projection = project_scan(
        Vec::new(),
        BTreeMap::from([(PROJECTS, CoverageStatus::Complete)]),
        42,
    )
    .unwrap();
    let entry = Writer::open_at(store(root))
        .unwrap()
        .publish(
            &projection,
            &Report::new(&projection, &BTreeMap::new()),
            &ScopeProofs::from([(PROJECTS, project_proof(root, "work"))]),
            Target::LocalUnassigned {},
            None,
        )
        .unwrap();
    let catalog_path = history_path(root).join("catalog.json");
    let bytes = fs::read(&catalog_path).unwrap();
    let read = || Reader::open_at(store(root));
    for change in [
        |catalog: &mut Value| catalog["last_complete"][0]["id"] = json!("z".repeat(24)),
        |catalog: &mut Value| {
            catalog["last_complete"][0]["at"] = json!({"collector":"config", "scope":"user"});
        },
        |catalog: &mut Value| catalog["captures"][0]["complete_scopes"] = json!([]),
    ] {
        let mut invalid: Value = serde_json::from_slice(&bytes).unwrap();
        change(&mut invalid);
        fs::write(&catalog_path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert!(matches!(read(), Err(INVALID)));
    }
    fs::write(&catalog_path, bytes).unwrap();
    assert!(read().unwrap().read_capture(&entry.id).is_ok());
    let body = history_path(root).join(format!("bodies/{}.json", entry.id));
    let mut altered: Value = serde_json::from_slice(&fs::read(&body).unwrap()).unwrap();
    altered["coverage"][0]["evidence"]["policy"] = json!(99);
    fs::write(&body, serde_json::to_vec(&altered).unwrap()).unwrap();
    assert!(matches!(
        read().unwrap().read_capture(&entry.id),
        Err(INVALID)
    ));
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn complete_members_require_final_status_and_proof(
        project in 0..7u8,
        config in 0..7u8,
        has_project_proof in any::<bool>(),
        has_config_proof in any::<bool>(),
    ) {
        let status = |variant| match variant {
            0 => Some(CoverageStatus::Complete),
            1 => Some(CoverageStatus::Partial),
            2 => Some(CoverageStatus::Excluded),
            3 => Some(CoverageStatus::Unsupported),
            4 => Some(CoverageStatus::Failed),
            5 => Some(CoverageStatus::Unavailable),
            _ => None,
        };
        let projection = project_scan(
            Vec::new(),
            [(PROJECTS, status(project)), (CONFIG, status(config))]
                .into_iter()
                .filter_map(|(at, status)| status.map(|status| (at, status)))
                .collect(),
            42,
        ).unwrap();
        let fixture = publication_fixture();
        let home = DirectoryIdentity::from_metadata(
            &fs::metadata(fixture.path().join("home")).unwrap()
        ).unwrap();
        let mut evidence = ScopeProofs::new();
        if has_project_proof {
            evidence.insert(PROJECTS, project_proof(fixture.path(), "work"));
        }
        if has_config_proof {
            evidence.insert(CONFIG, super::super::ScopeEvidence::home(home));
        }
        let members = super::super::complete_scopes(&projection, &evidence);
        prop_assert_eq!(
            members.iter().map(|member| member.at).collect::<BTreeSet<_>>(),
            [
                (PROJECTS, has_project_proof && project == 0),
                (CONFIG, has_config_proof && config == 0),
            ].into_iter().filter_map(|(at, eligible)| eligible.then_some(at)).collect()
        );
    }
}
