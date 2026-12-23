const FIXTURE_ARTIFACT_DIGEST: [u8; 32] = [
    0x31, 0x67, 0x33, 0x09, 0xe5, 0x56, 0x86, 0x62, 0x17, 0xc6, 0x32, 0x32, 0xf7, 0xe9, 0xd0, 0x5f,
    0xd1, 0x84, 0xe2, 0x81, 0x7f, 0x0d, 0x68, 0x7b, 0xd9, 0xc2, 0x2c, 0x6a, 0xab, 0xf6, 0x79, 0x60,
];

fn screened_fixture_artifact() -> Vec<u8> {
    // A PEM boundary fixture with no encoded key material.
    format!("-----BEGIN {} {}-----\n", "PRIVATE", "KEY").into_bytes()
}

fn fixture_text_retention(selected: impl IntoIterator<Item = ArtifactId>) -> RetentionRequest {
    RetentionRequest {
        selected: selected.into_iter().collect(),
        policy: Some(RetentionPolicy::FixtureText),
    }
}

fn fixture_retention_case(
    current: &RawCapture,
    request: &RetentionRequest,
) -> (super::FixtureRun, Vec<RetainedArtifact>) {
    let mut sink = Vec::new();
    let run = inspect_fixture(
        &editor_capture(),
        current,
        request,
        &ExportRequest::default(),
        &mut sink,
    )
    .expect("retention fixture has distinct supported metadata");
    (run, sink)
}

fn retention_decision(id: ArtifactId, disposition: RetentionDisposition) -> RetentionDecision {
    RetentionDecision { id, disposition }
}

#[test]
fn phase07_artifact_consent() {
    use RetentionDisposition::{Omitted, Retained};
    use RetentionOmission::{
        Ineligible, MissingPolicy, NotSelected, PolicyExcludesContent, ScreeningRejected,
        Unscreenable,
    };

    let config = ArtifactId::EditorConfig;
    let notes = ArtifactId::EditorNotes;
    let mut capture = editor_capture();
    capture.artifacts[0].bytes = screened_fixture_artifact();
    let (screened, sink) = fixture_retention_case(&capture, &fixture_text_retention([config]));
    assert_eq!(
        screened.retention,
        [retention_decision(config, Omitted(ScreeningRejected))],
        "selected unsafe artifact reports a bounded screening reason",
    );
    assert!(sink.is_empty(), "screened artifact never reaches sink");

    capture.artifacts[0].bytes = SYNTHETIC_ARTIFACT.to_vec();
    for (request, omission, message) in [
        (
            RetentionRequest::default(),
            NotSelected,
            "default request withholds content",
        ),
        (
            RetentionRequest {
                selected: [config].into(),
                policy: None,
            },
            MissingPolicy,
            "artifact selection alone withholds content",
        ),
        (
            fixture_text_retention([]),
            NotSelected,
            "artifact policy alone withholds content",
        ),
        (
            RetentionRequest {
                selected: [config].into(),
                policy: Some(RetentionPolicy::MetadataOnly),
            },
            PolicyExcludesContent,
            "inapplicable retention policy withholds content",
        ),
    ] {
        let (run, sink) = fixture_retention_case(&capture, &request);
        assert_eq!(
            run.retention,
            [retention_decision(config, Omitted(omission))],
            "{message}"
        );
        assert!(sink.is_empty(), "{message}");
    }

    capture.artifacts.push(ArtifactCandidate {
        id: notes,
        kind: ArtifactKind::FixtureText,
        bytes: b"editor notes\n".to_vec(),
    });
    let request = fixture_text_retention([config]);
    let (allowed, sink) = fixture_retention_case(&capture, &request);
    assert_eq!(
        allowed.retention,
        [
            retention_decision(config, Retained),
            retention_decision(notes, Omitted(NotSelected)),
        ],
        "retention selects each artifact independently",
    );
    assert_eq!(sink.len(), 1, "approved fixture retained once");
    assert_eq!(sink[0].id, config);
    assert_eq!(sink[0].bytes, SYNTHETIC_ARTIFACT);
    assert_eq!(sink[0].digest, FIXTURE_ARTIFACT_DIGEST);

    let observed_screen_inputs = std::cell::RefCell::new(Vec::new());
    let sanitizer = crate::sanitizer::Sanitizer::new();
    let retained = retain_artifacts(&capture.artifacts, &request, &|bytes, path| {
        observed_screen_inputs
            .borrow_mut()
            .push((bytes.to_vec(), path.to_path_buf()));
        sanitizer.scan_bytes(bytes, path).is_none()
    })
    .unwrap();
    assert_eq!(
        observed_screen_inputs.into_inner(),
        [(SYNTHETIC_ARTIFACT.to_vec(), "fixtures/editor.conf".into())],
        "screen receives approved path and exact selected bytes",
    );
    assert_eq!(retained.artifacts.len(), 1);

    for (kind, bytes, reason, message) in [
        (
            ArtifactKind::Opaque,
            SYNTHETIC_ARTIFACT.to_vec(),
            Ineligible,
            "opaque artifact is ineligible",
        ),
        (
            ArtifactKind::FixtureText,
            vec![0xff],
            Unscreenable,
            "invalid UTF-8 is unscreenable",
        ),
        (
            ArtifactKind::FixtureText,
            b"sample\0data".to_vec(),
            Unscreenable,
            "NUL-containing text is unscreenable",
        ),
        (
            ArtifactKind::FixtureText,
            vec![b'x'; 4097],
            Unscreenable,
            "oversized artifact is unscreenable",
        ),
    ] {
        capture.artifacts[0].kind = kind;
        capture.artifacts[0].bytes = bytes;
        let (run, sink) = fixture_retention_case(&capture, &request);
        assert_eq!(
            run.retention,
            [
                retention_decision(config, Omitted(reason)),
                retention_decision(notes, Omitted(NotSelected)),
            ],
            "{message}",
        );
        assert!(sink.is_empty(), "{message}");
    }

    capture.artifacts[0].kind = ArtifactKind::FixtureText;
    capture.artifacts[0].bytes = vec![b'x'; 4096];
    let screen_count = std::cell::Cell::new(0);
    let boundary = retain_artifacts(&capture.artifacts, &request, &|bytes, _| {
        assert_eq!(bytes.len(), 4096);
        screen_count.set(screen_count.get() + 1);
        true
    })
    .unwrap();
    assert_eq!(
        boundary.artifacts.len(),
        1,
        "maximum size reaches screening"
    );
    assert_eq!(screen_count.get(), 1);

    capture.artifacts[0].bytes = SYNTHETIC_ARTIFACT.to_vec();
    capture.artifacts.push(capture.artifacts[0].clone());
    let mut sink = Vec::new();
    assert!(
        matches!(
            inspect_fixture(
                &editor_capture(),
                &capture,
                &request,
                &ExportRequest::default(),
                &mut sink,
            ),
            Err(RecordError::DuplicateArtifact)
        ),
        "duplicate artifact IDs reject the capture before retaining",
    );
    assert!(
        sink.is_empty(),
        "duplicate candidates leave the sink unchanged"
    );
}

const PRIVATE_MARKERS: [&str; 7] = [
    "sensitive-value-first",
    "sensitive-value-second",
    "opaque-field-name",
    "opaque-field-value",
    "unscreenable-value",
    "raw-identity-label",
    "raw-collector-diagnostic",
];

fn opaque_setting_capture(value: &str) -> RawCapture {
    let mut capture = editor_capture();
    capture.installations[0].settings = vec![
        OpaqueSetting::Sensitive {
            _value: value.into(),
        },
        OpaqueSetting::Unknown {
            _name: PRIVATE_MARKERS[2].into(),
            _value: PRIVATE_MARKERS[3].into(),
        },
        OpaqueSetting::Unscreenable {
            _value: PRIVATE_MARKERS[4].as_bytes().to_vec(),
        },
    ];
    let coverage = CoverageKey {
        provider: Provider::Flatpak,
        ..editor_key().into()
    };
    capture.installations.push(RawInstallation {
        identity: IdentityEvidence::Unresolved {
            scope: coverage,
            _label: Some(PRIVATE_MARKERS[5].into()),
        },
        revision: RevisionEvidence::Unknown,
        steps: Vec::new(),
        settings: vec![OpaqueSetting::Sensitive {
            _value: value.into(),
        }],
    });
    capture.raw_diagnostic = Some(PRIVATE_MARKERS[6].into());
    capture
}

fn assert_markers_absent(bytes: &[u8], boundary: &str) {
    for (index, marker) in PRIVATE_MARKERS.iter().enumerate() {
        assert!(
            !bytes
                .windows(marker.len())
                .any(|part| part == marker.as_bytes()),
            "{boundary} omits opaque marker {index}",
        );
    }
}

#[test]
fn phase07_sensitive_projection() {
    let left = opaque_setting_capture(PRIVATE_MARKERS[0]);
    let right = opaque_setting_capture(PRIVATE_MARKERS[1]);
    let retention = fixture_text_retention([ArtifactId::EditorConfig]);
    let mut sink = Vec::new();
    let run = inspect_fixture(
        &left,
        &right,
        &retention,
        &ExportRequest::default(),
        &mut sink,
    )
    .expect("opaque values do not prevent checked comparison");

    for capture in [&run.comparison.before, &run.comparison.after] {
        assert_markers_absent(&capture.bytes, "canonical preimage");
    }
    assert_eq!(run.comparison.before, run.comparison.after);
    assert_eq!(
        run.comparison.after,
        compare_captures(&editor_capture(), &editor_capture())
            .unwrap()
            .after,
        "approved installation and revision remain in exact canonical bytes",
    );
    let coverage = CoverageKey {
        provider: Provider::Flatpak,
        ..editor_key().into()
    };
    let expected_diagnostics = [
        DiagnosticCode::CollectorNotice,
        DiagnosticCode::Omitted(OmissionReason::UnknownField),
        DiagnosticCode::Omitted(OmissionReason::UnscreenableValue),
        DiagnosticCode::UnresolvedIdentity(coverage),
        DiagnosticCode::Omitted(OmissionReason::UnresolvedIdentity),
        DiagnosticCode::Omitted(OmissionReason::UntrustedDiagnostic),
    ];
    for envelope in [
        &run.comparison.before_evidence,
        &run.comparison.after_evidence,
    ] {
        assert_markers_absent(format!("{envelope:?}").as_bytes(), "safe evidence");
        assert_eq!(
            envelope.references,
            [SafeReference::CredentialSetting(editor_key())]
        );
        assert_eq!(envelope.diagnostics, expected_diagnostics);
    }
    assert_eq!(
        run.comparison.before_evidence,
        run.comparison.after_evidence
    );
    assert_eq!(sink.len(), 1, "approved artifact remains in sink");
    assert_markers_absent(&sink[0].bytes, "retention sink");
    assert_eq!(sink[0].bytes, SYNTHETIC_ARTIFACT);
    assert_eq!(sink[0].digest, FIXTURE_ARTIFACT_DIGEST);
}
