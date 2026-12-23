#[test]
fn phase07_canonical_permutation() {
    let mut before = editor_capture();
    let mut second = before.installations[0].clone();
    second.identity = IdentityEvidence::Approved(InstallationKey {
        slot: Slot::Secondary,
        ..editor_key()
    });
    before.installations.push(second);
    let mut reordered = before.clone();
    reordered.installations.reverse();
    let comparison = compare_captures(&before, &reordered).unwrap();
    assert_eq!(
        comparison.before.bytes, comparison.after.bytes,
        "fixture order leaves canonical bytes unchanged",
    );
    assert_eq!(comparison.before.digest, comparison.after.digest);
    assert_eq!(comparison.changes, ChangeSummary::default());

    let changed_time = RawCapture {
        captured_at: before.captured_at + 1,
        ..before.clone()
    };
    let changed_usage = RawCapture {
        usage: Some(22),
        ..before.clone()
    };
    let changed_diagnostic = RawCapture {
        diagnostics: Vec::new(),
        ..before.clone()
    };
    for (after, message) in [
        (
            changed_time,
            "capture time leaves canonical bytes unchanged",
        ),
        (changed_usage, "usage leaves canonical bytes unchanged"),
        (
            changed_diagnostic,
            "diagnostics leave canonical bytes unchanged",
        ),
    ] {
        let comparison = compare_captures(&before, &after).unwrap();
        assert_eq!(comparison.before.bytes, comparison.after.bytes, "{message}");
        assert_eq!(comparison.before.digest, comparison.after.digest);
        assert_eq!(comparison.changes, ChangeSummary::default());
        assert_ne!(comparison.before_evidence, comparison.after_evidence);
    }
}

#[test]
fn phase07_v1_canonical_record_order_is_pinned() {
    let mut capture = editor_capture();
    let key = editor_key();
    let template = capture.installations[0].clone();
    for key in [
        InstallationKey {
            provider: Provider::Flatpak,
            ..key
        },
        InstallationKey {
            slot: Slot::Secondary,
            ..key
        },
        InstallationKey {
            scope: Scope::System,
            provider: Provider::Flatpak,
            slot: Slot::Secondary,
            ..key
        },
    ] {
        let mut installation = template.clone();
        installation.identity = IdentityEvidence::Approved(key);
        capture.installations.push(installation);
    }

    let comparison = compare_captures(&capture, &capture).unwrap();
    let expected = concat!(
        r#"{"representation_version":1,"normalization_version":1,"records":["#,
        r#"{"key":{"component":"editor","target":"laptop","scope":"system","provider":"flatpak","slot":"secondary"},"revision":"r1","steps":["install"]},"#,
        r#"{"key":{"component":"editor","target":"laptop","scope":"user","provider":"brew","slot":"primary"},"revision":"r1","steps":["install"]},"#,
        r#"{"key":{"component":"editor","target":"laptop","scope":"user","provider":"brew","slot":"secondary"},"revision":"r1","steps":["install"]},"#,
        r#"{"key":{"component":"editor","target":"laptop","scope":"user","provider":"flatpak","slot":"primary"},"revision":"r1","steps":["install"]}]}"#,
    );
    let actual = std::str::from_utf8(&comparison.before.bytes).unwrap();
    assert_eq!(
        actual, expected,
        "version 1 canonical order for distinct records"
    );
}

#[test]
fn phase07_significant_change() {
    let baseline = editor_capture();
    let same = compare_captures(&baseline, &baseline).unwrap();
    let pinned = r#"{"representation_version":1,"normalization_version":1,"records":[{"key":{"component":"editor","target":"laptop","scope":"user","provider":"brew","slot":"primary"},"revision":"r1","steps":["install"]}]}"#;
    assert_eq!(
        same.before.bytes,
        pinned.as_bytes(),
        "exact canonical bytes"
    );
    assert_eq!(
        same.before.digest,
        [
            0xd9, 0xd4, 0x39, 0xe8, 0xdf, 0x5a, 0xa9, 0x81, 0x09, 0xb5, 0x1a, 0xe1, 0xed, 0x96,
            0x1b, 0xbd, 0xfb, 0x53, 0xc9, 0xa3, 0x8a, 0x76, 0xeb, 0xed, 0x4d, 0x4e, 0x85, 0x44,
            0x2f, 0xc6, 0x0b, 0xe4,
        ],
        "digest of exact canonical bytes",
    );

    let mut revised = baseline.clone();
    revised.installations[0].revision = RevisionEvidence::Observed(Revision::R2);
    assert_modification(&baseline, &revised, "revision modifies the same key");
    revised.installations[0].revision = baseline.installations[0].revision;
    assert_same_content(&baseline, &revised);

    let mut sequence = baseline.clone();
    sequence.installations[0].steps.push(Step::Configure);
    let mut reordered = sequence.clone();
    reordered.installations[0].steps.reverse();
    assert_modification(&sequence, &reordered, "declared step order is significant");
    reordered.installations[0].steps.reverse();
    assert_same_content(&sequence, &reordered);

    let key = editor_key();
    for (other, message) in [
        (
            InstallationKey {
                provider: Provider::Flatpak,
                ..key
            },
            "parallel providers retain distinct keys",
        ),
        (
            InstallationKey {
                scope: Scope::System,
                ..key
            },
            "parallel scopes retain distinct keys",
        ),
        (
            InstallationKey {
                slot: Slot::Secondary,
                ..key
            },
            "parallel slots retain distinct keys",
        ),
    ] {
        let mut parallel = baseline.clone();
        let mut installation = baseline.installations[0].clone();
        installation.identity = IdentityEvidence::Approved(other);
        parallel.installations.push(installation);
        let comparison =
            compare_captures(&parallel, &parallel).unwrap_or_else(|_| panic!("{message}"));
        let payload: serde_json::Value = serde_json::from_slice(&comparison.before.bytes).unwrap();
        let records = payload["records"].as_array().unwrap();
        assert_eq!(records.len(), 2, "{message}");
        assert_ne!(records[0]["key"], records[1]["key"], "{message}");
    }

    let mut duplicate = baseline.clone();
    duplicate
        .installations
        .push(baseline.installations[0].clone());
    for revision in [
        RevisionEvidence::Observed(Revision::R1),
        RevisionEvidence::Unknown,
    ] {
        duplicate.installations[1].revision = revision;
        assert!(
            matches!(
                compare_captures(&baseline, &duplicate),
                Err(RecordError::DuplicateInstallation)
            ),
            "duplicate approved key is rejected",
        );
    }

    let coverage = key.into();
    let mut missing = baseline.clone();
    missing.installations.clear();
    assert_eq!(
        compare_captures(&baseline, &missing).unwrap().changes,
        ChangeSummary {
            removed: 1,
            ..ChangeSummary::default()
        },
        "complete scope allows one verified removal",
    );
    assert_eq!(
        compare_captures(&missing, &baseline).unwrap().changes,
        ChangeSummary {
            added: 1,
            ..ChangeSummary::default()
        },
        "complete scope allows one verified addition",
    );
    let uncertainty = ChangeSummary {
        uncertain: 1,
        ..ChangeSummary::default()
    };
    for status in [
        Some(CoverageStatus::Partial),
        Some(CoverageStatus::Failed),
        Some(CoverageStatus::Excluded),
        Some(CoverageStatus::Unsupported),
        None,
    ] {
        let mut incomplete = missing.clone();
        incomplete.coverage.remove(&coverage);
        if let Some(status) = status {
            incomplete.coverage.insert(coverage, status);
        }
        assert_eq!(
            compare_captures(&baseline, &incomplete).unwrap().changes,
            uncertainty,
            "incomplete scope prevents verified removal",
        );
        assert_eq!(
            compare_captures(&incomplete, &baseline).unwrap().changes,
            uncertainty
        );
    }

    let mut unknown = baseline.clone();
    unknown.installations[0].revision = RevisionEvidence::Unknown;
    let comparison = compare_captures(&baseline, &unknown).unwrap();
    assert_eq!(
        comparison.changes, uncertainty,
        "keyed unknown prevents verified removal"
    );
    assert!(
        comparison
            .after_evidence
            .diagnostics
            .contains(&DiagnosticCode::UnknownRevision(key))
    );
    let unknown_payload: serde_json::Value =
        serde_json::from_slice(&comparison.after.bytes).unwrap();
    assert!(unknown_payload["records"].as_array().unwrap().is_empty());
    assert_eq!(
        compare_captures(&unknown, &baseline).unwrap().changes,
        uncertainty
    );

    let mut unresolved = baseline.clone();
    unresolved.installations[0].identity = IdentityEvidence::Unresolved {
        scope: coverage,
        _label: None,
    };
    let comparison = compare_captures(&baseline, &unresolved).unwrap();
    assert_eq!(
        comparison.changes, uncertainty,
        "unresolved identity limits scope coverage"
    );
    assert_eq!(
        comparison.after_evidence.coverage[&coverage],
        CoverageStatus::Partial
    );
    assert!(
        comparison
            .after_evidence
            .diagnostics
            .contains(&DiagnosticCode::UnresolvedIdentity(coverage))
    );

    let mut known_absent = baseline.clone();
    known_absent.installations[0].revision = RevisionEvidence::KnownAbsent;
    assert_modification(
        &baseline,
        &known_absent,
        "known absence modifies the same key",
    );
    let comparison = compare_captures(&baseline, &known_absent).unwrap();
    let before: serde_json::Value = serde_json::from_slice(&comparison.before.bytes).unwrap();
    let after: serde_json::Value = serde_json::from_slice(&comparison.after.bytes).unwrap();
    assert_eq!(before["records"][0]["key"], after["records"][0]["key"]);
    assert_eq!(
        after["records"][0].as_object().unwrap().get("revision"),
        Some(&serde_json::Value::Null)
    );
}

fn assert_modification(before: &RawCapture, after: &RawCapture, message: &str) {
    let comparison = compare_captures(before, after).unwrap();
    assert_eq!(
        comparison.changes,
        ChangeSummary {
            modified: 1,
            ..ChangeSummary::default()
        },
        "{message}",
    );
    assert_ne!(comparison.before, comparison.after);
}

fn assert_same_content(before: &RawCapture, after: &RawCapture) {
    let comparison = compare_captures(before, after).unwrap();
    assert_eq!(comparison.changes, ChangeSummary::default());
    assert_eq!(comparison.before, comparison.after);
}

#[test]
fn phase07_incompatible_contract() {
    let baseline = editor_capture();
    let retention = RetentionRequest {
        selected: [ArtifactId::EditorConfig].into(),
        policy: Some(RetentionPolicy::FixtureText),
    };
    let export = ExportRequest {
        intent: true,
        selected: [ExportField::Changes].into(),
        redacted: Default::default(),
    };
    let mut sink = Vec::new();
    for (unsupported, axes, message) in [
        (
            Contract {
                representation_version: 0,
                ..CURRENT_CONTRACT
            },
            ContractAxes {
                representation: true,
                normalization: false,
            },
            "representation axis is checked",
        ),
        (
            Contract {
                normalization_version: 0,
                ..CURRENT_CONTRACT
            },
            ContractAxes {
                representation: false,
                normalization: true,
            },
            "normalization axis is checked",
        ),
        (
            Contract {
                representation_version: 0,
                normalization_version: 0,
            },
            ContractAxes {
                representation: true,
                normalization: true,
            },
            "both incompatible axes are reported",
        ),
    ] {
        let mut incompatible = baseline.clone();
        incompatible.contract = unsupported;
        for (before, after, before_axes, after_axes) in [
            (&incompatible, &baseline, axes, ContractAxes::default()),
            (&baseline, &incompatible, ContractAxes::default(), axes),
            (&incompatible, &incompatible, axes, axes),
        ] {
            let result = inspect_fixture(before, after, &retention, &export, &mut sink);
            assert_eq!(
                result.err(),
                Some(RecordError::IncompatibleContract {
                    before: before.contract,
                    after: after.contract,
                    before_axes,
                    after_axes,
                }),
                "{message}",
            );
            assert!(
                sink.is_empty(),
                "unsupported pairs leave the sink untouched"
            );
        }

        incompatible.contract = CURRENT_CONTRACT;
        let repaired = inspect_fixture(&baseline, &incompatible, &retention, &export, &mut sink)
            .expect("restored supported version");
        assert_eq!(repaired.comparison.before, repaired.comparison.after);
        assert_eq!(repaired.comparison.changes, ChangeSummary::default());
        assert_eq!(sink.len(), 1);
        sink.clear();
    }
}
