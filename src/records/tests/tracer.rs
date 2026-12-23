#[test]
fn phase07_fixture_round_trip() {
    let capture = editor_capture();
    let mut retention = RetentionRequest {
        selected: [ArtifactId::EditorConfig].into(),
        policy: Some(RetentionPolicy::FixtureText),
    };
    let export = ExportRequest {
        intent: true,
        selected: [ExportField::Coverage, ExportField::Changes].into(),
        redacted: Default::default(),
    };
    let mut sink = Vec::new();
    let run = inspect_fixture(&capture, &capture, &retention, &export, &mut sink)
        .expect("supported capture fixture");
    assert_eq!(sink.len(), 1, "fixture emits one screened artifact");
    assert_eq!(sink[0].id, ArtifactId::EditorConfig);
    assert_eq!(sink[0].bytes, SYNTHETIC_ARTIFACT);
    assert_eq!(
        sink[0].digest,
        [
            0x31, 0x67, 0x33, 0x09, 0xe5, 0x56, 0x86, 0x62, 0x17, 0xc6, 0x32, 0x32, 0xf7, 0xe9,
            0xd0, 0x5f, 0xd1, 0x84, 0xe2, 0x81, 0x7f, 0x0d, 0x68, 0x7b, 0xd9, 0xc2, 0x2c, 0x6a,
            0xab, 0xf6, 0x79, 0x60,
        ],
    );
    assert!(!run.comparison.before.bytes.is_empty());
    assert_eq!(run.comparison.before, run.comparison.after);
    assert_eq!(run.comparison.changes, ChangeSummary::default());

    let preview = run.export.expect("explicit cover and change selection");
    assert!(preview.coverage.is_some());
    assert_eq!(
        preview.changes.as_ref().map(|changes| changes.keyed),
        Some(ChangeSummary::default()),
    );
    let json: serde_json::Value =
        serde_json::from_str(&render_json(&preview).expect("render JSON")).expect("parse JSON");
    assert_eq!(json["coverage"]["before"][0]["status"], "complete");
    assert_eq!(json["coverage"]["before"], json["coverage"]["after"]);
    assert_eq!(
        json["changes"],
        serde_json::json!({"added": 0, "modified": 0, "removed": 0, "uncertain": 0}),
    );
    let rendered = render_text(&preview);
    assert!(rendered.contains("Before: laptop user brew complete"));
    assert!(rendered.contains("After: laptop user brew complete"));
    assert!(rendered.contains("Added: 0, modified: 0, removed: 0, uncertain: 0"));

    retention.selected.clear();
    sink.clear();
    let omitted = inspect_fixture(&capture, &capture, &retention, &export, &mut sink).unwrap();
    assert!(sink.is_empty(), "unselected artifact leaves sink empty");
    assert_eq!(omitted.comparison.before, run.comparison.before);
    assert_eq!(omitted.comparison.after, run.comparison.after);
    retention.selected.insert(ArtifactId::EditorConfig);
    let repaired = inspect_fixture(&capture, &capture, &retention, &export, &mut sink).unwrap();
    assert_eq!(sink.len(), 1, "restoring selection restores one artifact");
    assert_eq!(sink[0].bytes, SYNTHETIC_ARTIFACT);
    assert_eq!(repaired.comparison.before, run.comparison.before);
    assert_eq!(repaired.comparison.after, run.comparison.after);
}
