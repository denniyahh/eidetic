fn fixture_export_request(selected: impl IntoIterator<Item = ExportField>) -> ExportRequest {
    ExportRequest {
        intent: true,
        selected: selected.into_iter().collect(),
        redacted: Default::default(),
    }
}

fn compare_export_fixture() -> (RawCapture, RawCapture) {
    let mut before = opaque_setting_capture(PRIVATE_MARKERS[0]);
    let mut after = before.clone();
    after.installations[0].revision = RevisionEvidence::Observed(Revision::R2);
    let fixture_installation = |key| RawInstallation {
        identity: IdentityEvidence::Approved(key),
        revision: RevisionEvidence::Observed(Revision::R1),
        steps: vec![Step::Install],
        settings: Vec::new(),
    };
    let removed = InstallationKey {
        slot: Slot::Secondary,
        ..editor_key()
    };
    before.installations.push(fixture_installation(removed));
    let uncertain = InstallationKey {
        scope: Scope::System,
        ..editor_key()
    };
    before.installations.push(fixture_installation(uncertain));
    before
        .coverage
        .insert(uncertain.into(), CoverageStatus::Complete);
    let added = InstallationKey {
        scope: Scope::System,
        provider: Provider::Flatpak,
        ..editor_key()
    };
    before
        .coverage
        .insert(added.into(), CoverageStatus::Complete);
    after
        .coverage
        .insert(added.into(), CoverageStatus::Complete);
    after.installations.push(fixture_installation(added));
    (before, after)
}

#[test]
fn phase07_export_selection() {
    use ExportField::{ArtifactMetadata, Changes, Coverage, Diagnostics, References};
    let (before, after) = compare_export_fixture();
    let retention = fixture_text_retention([ArtifactId::EditorConfig]);
    let no_retention = RetentionRequest::default();

    let mut request = fixture_export_request([References]);
    request.intent = false;
    let mut sink = Vec::new();
    let run = inspect_fixture(&before, &after, &retention, &request, &mut sink).unwrap();
    assert_eq!(
        sink.len(),
        1,
        "intent control has consent and retained content"
    );
    assert!(
        matches!(run.export, Err(ExportDenied::MissingIntent)),
        "retention consent alone cannot grant export",
    );

    request.intent = true;
    request.selected.clear();
    sink.clear();
    let run = inspect_fixture(&before, &after, &retention, &request, &mut sink).unwrap();
    assert_eq!(sink.len(), 1);
    assert!(
        matches!(run.export, Err(ExportDenied::EmptySelection)),
        "export intent alone cannot grant export",
    );

    let mut request = fixture_export_request([References, Diagnostics]);
    request.redacted.insert(Diagnostics);
    sink.clear();
    let run = inspect_fixture(&before, &after, &no_retention, &request, &mut sink).unwrap();
    assert!(sink.is_empty(), "valid export needs no retention");
    let preview = run.export.unwrap();
    assert_eq!(
        preview.references,
        Some(ObservationPair {
            before: vec![SafeReference::CredentialSetting(editor_key())],
            after: vec![SafeReference::CredentialSetting(editor_key())],
        }),
        "selected safe reference appears in the preview",
    );
    assert!(
        preview.diagnostics.is_none(),
        "extra redaction removes selected diagnostics"
    );
    assert!(
        preview.artifact_metadata.is_none(),
        "unselected artifact metadata stays absent"
    );
    assert!(
        preview.coverage.is_none(),
        "unselected coverage stays absent"
    );
    assert!(preview.changes.is_none(), "unselected changes stay absent");
    let json: serde_json::Value = serde_json::from_str(&render_json(&preview).unwrap()).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 1);
    assert_eq!(
        json["references"]["after"][0]["credential_setting"]["component"],
        "editor"
    );
    assert_eq!(
        render_text(&preview),
        "Before reference: credential setting editor laptop user brew primary\nAfter reference: credential setting editor laptop user brew primary\n",
    );

    request.redacted.insert(References);
    let completely_redacted = select_export(&run.comparison, &run.retention, &request).unwrap();
    assert_eq!(render_json(&completely_redacted).unwrap(), "{}");
    assert!(render_text(&completely_redacted).is_empty());

    let request = fixture_export_request([Coverage, Changes, ArtifactMetadata]);
    let selected = inspect_fixture(&before, &after, &retention, &request, &mut sink).unwrap();
    let preview = selected.export.unwrap();
    assert!(preview.references.is_none());
    assert_eq!(preview.artifact_metadata, Some(selected.retention.clone()));
    assert_eq!(
        preview.coverage.as_ref().unwrap().after[0].status,
        CoverageStatus::Unavailable
    );
    let json: serde_json::Value = serde_json::from_str(&render_json(&preview).unwrap()).unwrap();
    assert_eq!(
        json["coverage"]["after"][0],
        serde_json::json!({"key": {"target": "laptop", "scope": "system", "provider": "brew"}, "status": "unavailable"}),
    );
    assert_eq!(
        json["artifact_metadata"],
        serde_json::json!([{"id": "editor_config", "disposition": "retained"}]),
    );
    let text = render_text(&preview);
    assert!(text.contains("Before: laptop system brew complete"));
    assert!(text.contains("After: laptop system brew unavailable"));
    assert!(text.contains("Artifact editor_config: retained"));
    assert!(!text.contains("theme"));
    assert_fixture_change_counts(&preview, &json, &text);
}

fn assert_fixture_change_counts(preview: &ExportPreview, json: &serde_json::Value, text: &str) {
    assert_eq!(
        preview.changes.as_ref().map(|changes| changes.keyed),
        Some(ChangeSummary {
            added: 1,
            modified: 1,
            removed: 1,
            uncertain: 1,
        }),
    );
    assert_eq!(
        json["changes"],
        serde_json::json!({
            "added": 1, "modified": 1, "removed": 1, "uncertain": 1,
            "unresolved_observations": {"before": true, "after": true}
        }),
    );
    assert!(text.contains("Added: 1, modified: 1, removed: 1, uncertain: 1"));
    assert!(text.contains("Unresolved observations: before yes, after yes"));
}

#[test]
fn phase07_changes_only_reports_unresolved_observations() {
    let before = editor_capture();
    let mut after = before.clone();
    let marker = PRIVATE_MARKERS[0];
    after.installations.push(RawInstallation {
        identity: IdentityEvidence::Unresolved {
            scope: editor_key().into(),
            _label: Some(marker.into()),
        },
        revision: RevisionEvidence::Unknown,
        steps: Vec::new(),
        settings: Vec::new(),
    });
    let request = fixture_export_request([ExportField::Changes]);
    let run = inspect_fixture(
        &before,
        &after,
        &RetentionRequest::default(),
        &request,
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(run.comparison.changes, ChangeSummary::default());

    let preview = run.export.unwrap();
    let json = render_json(&preview).unwrap();
    let text = render_text(&preview);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&json).unwrap(),
        serde_json::json!({"changes": {
            "added": 0, "modified": 0, "removed": 0, "uncertain": 0,
            "unresolved_observations": {"before": false, "after": true}
        }}),
    );
    assert_eq!(
        text,
        "Added: 0, modified: 0, removed: 0, uncertain: 0\nUnresolved observations: before no, after yes\n",
    );
    assert_markers_absent(json.as_bytes(), "changes-only JSON");
    assert_markers_absent(text.as_bytes(), "changes-only text");

    let mut redacted = request;
    redacted.redacted.insert(ExportField::Changes);
    let preview = select_export(&run.comparison, &run.retention, &redacted).unwrap();
    assert_eq!(render_json(&preview).unwrap(), "{}");
    assert!(render_text(&preview).is_empty());
}

#[test]
fn phase07_export_includes_undeclared_observed_scope() {
    let (mut before, after) = compare_export_fixture();
    let key = CoverageKey {
        target: Target::Laptop,
        scope: Scope::System,
        provider: Provider::Brew,
    };
    assert_eq!(before.coverage.remove(&key), Some(CoverageStatus::Complete));
    assert!(!after.coverage.contains_key(&key));

    let request = fixture_export_request([ExportField::Coverage, ExportField::Changes]);
    let run = inspect_fixture(
        &before,
        &after,
        &RetentionRequest::default(),
        &request,
        &mut Vec::new(),
    )
    .unwrap();
    let preview = run.export.unwrap();
    let json: serde_json::Value = serde_json::from_str(&render_json(&preview).unwrap()).unwrap();
    let expected = serde_json::json!({
        "key": {"target": "laptop", "scope": "system", "provider": "brew"},
        "status": "unavailable"
    });
    for side in ["before", "after"] {
        assert!(
            json["coverage"][side]
                .as_array()
                .unwrap()
                .contains(&expected),
            "observed scope without a declaration must be explicitly unavailable ({side})"
        );
    }
    let text = render_text(&preview);
    assert!(text.contains("Before: laptop system brew unavailable"));
    assert!(text.contains("After: laptop system brew unavailable"));
    assert_fixture_change_counts(&preview, &json, &text);
}

#[test]
fn phase07_a9_safe_outputs() {
    use ExportField::{ArtifactMetadata, Changes, Coverage, Diagnostics, References};
    let (before, mut after) = compare_export_fixture();
    let mut screened_bytes = screened_fixture_artifact();
    let screened_value = b"screened-fixture-content";
    screened_bytes.extend_from_slice(screened_value);
    after.artifacts.push(ArtifactCandidate {
        id: ArtifactId::EditorNotes,
        kind: ArtifactKind::FixtureText,
        bytes: screened_bytes,
    });
    let mut variant = after.clone();
    variant.installations[0].settings[0] = OpaqueSetting::Sensitive {
        _value: PRIVATE_MARKERS[1].into(),
    };
    let retention = fixture_text_retention([ArtifactId::EditorConfig, ArtifactId::EditorNotes]);
    let request =
        fixture_export_request([Coverage, Changes, References, Diagnostics, ArtifactMetadata]);
    let witness = |current| {
        let mut sink = Vec::new();
        let run = inspect_fixture(&before, current, &retention, &request, &mut sink)
            .expect("A9 fixture traverses the private adapter");
        assert_eq!(
            run.retention,
            [
                retention_decision(ArtifactId::EditorConfig, RetentionDisposition::Retained),
                retention_decision(
                    ArtifactId::EditorNotes,
                    RetentionDisposition::Omitted(RetentionOmission::ScreeningRejected),
                ),
            ],
        );
        assert_eq!(sink.len(), 1, "one approved artifact reaches the sink");
        assert_eq!(sink[0].id, ArtifactId::EditorConfig);
        assert_eq!(sink[0].bytes, SYNTHETIC_ARTIFACT);
        assert_eq!(sink[0].digest, FIXTURE_ARTIFACT_DIGEST);
        let preview = run.export.as_ref().unwrap();
        let coverage = preview.coverage.as_ref().expect("selected safe coverage");
        let references = preview
            .references
            .as_ref()
            .expect("selected safe references");
        let diagnostics = preview
            .diagnostics
            .as_ref()
            .expect("selected safe diagnostics");
        assert_eq!(
            references.before,
            [SafeReference::CredentialSetting(editor_key())]
        );
        assert_eq!(references.after, references.before);
        assert!(
            diagnostics
                .after
                .contains(&DiagnosticCode::Omitted(OmissionReason::UnknownField))
        );
        assert_eq!(coverage.after[0].status, CoverageStatus::Unavailable);
        let json = render_json(preview).unwrap();
        let text = render_text(preview);
        let evidence = format!(
            "{:?} {:?}",
            run.comparison.before_evidence, run.comparison.after_evidence,
        );
        for (boundary, bytes) in [
            (
                "before canonical preimage",
                run.comparison.before.bytes.as_slice(),
            ),
            (
                "after canonical preimage",
                run.comparison.after.bytes.as_slice(),
            ),
            ("bounded diagnostic evidence", evidence.as_bytes()),
            ("retention sink", sink[0].bytes.as_slice()),
            ("JSON witness", json.as_bytes()),
            ("text witness", text.as_bytes()),
        ] {
            assert_markers_absent(bytes, boundary);
            assert!(
                !bytes
                    .windows(screened_value.len())
                    .any(|part| part == screened_value),
                "{boundary} omits screened artifact content",
            );
        }
        let decoded: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_fixture_change_counts(preview, &decoded, &text);
        assert_eq!(decoded["coverage"], serde_json::to_value(coverage).unwrap());
        assert_eq!(
            decoded["references"],
            serde_json::to_value(references).unwrap()
        );
        assert_eq!(
            decoded["diagnostics"],
            serde_json::to_value(diagnostics).unwrap()
        );
        assert_eq!(
            decoded["artifact_metadata"],
            serde_json::to_value(&run.retention).unwrap()
        );
        assert!(
            text.contains("After reference: credential setting editor laptop user brew primary")
        );
        assert!(text.contains("After diagnostic: omitted unknown_field"));
        assert!(text.contains("After: laptop system brew unavailable"));
        assert!(text.contains("Artifact editor_notes: omitted screening_rejected"));
        (run, json, text)
    };
    let (original, original_json, original_text) = witness(&after);
    let (changed, changed_json, changed_text) = witness(&variant);
    assert_eq!(original.comparison.before, changed.comparison.before);
    assert_eq!(original.comparison.after, changed.comparison.after);
    assert_eq!(
        original.comparison.before_evidence,
        changed.comparison.before_evidence
    );
    assert_eq!(
        original.comparison.after_evidence,
        changed.comparison.after_evidence
    );
    assert_eq!(original.retention, changed.retention);
    assert_eq!(original.export.unwrap(), changed.export.unwrap());
    assert_eq!(original_json, changed_json);
    assert_eq!(original_text, changed_text);
}
