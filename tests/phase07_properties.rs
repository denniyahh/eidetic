// The production fixture modules also serve the larger binary test harness.
#[allow(dead_code)]
#[path = "../src/records/model.rs"]
mod model;
#[allow(dead_code)]
#[path = "../src/records/report.rs"]
mod report;

use model::*;
use proptest::prelude::*;
use report::*;
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn installation_key(index: u8) -> InstallationKey {
    InstallationKey {
        component: Component::Editor,
        target: Target::Laptop,
        scope: [Scope::User, Scope::System][usize::from(index & 1)],
        provider: [Provider::Brew, Provider::Flatpak][usize::from((index >> 1) & 1)],
        slot: [Slot::Primary, Slot::Secondary][usize::from((index >> 2) & 1)],
    }
}

fn installation(key: InstallationKey) -> RawInstallation {
    RawInstallation {
        identity: IdentityEvidence::Approved(key),
        revision: RevisionEvidence::Observed(Revision::R1),
        steps: vec![Step::Install, Step::Configure],
        settings: Vec::new(),
    }
}

fn capture(keys: &[InstallationKey]) -> RawCapture {
    RawCapture {
        contract: CURRENT_CONTRACT,
        installations: keys.iter().copied().map(installation).collect(),
        artifacts: Vec::new(),
        captured_at: 0,
        usage: None,
        diagnostics: Vec::new(),
        raw_diagnostic: None,
        coverage: keys
            .iter()
            .map(|&key| (key.into(), CoverageStatus::Complete))
            .collect(),
    }
}

fn contract_with_axes(
    axes: u8,
    representation: u16,
    normalization: u16,
) -> (Contract, ContractAxes) {
    let changed = ContractAxes {
        representation: axes & 1 != 0,
        normalization: axes & 2 != 0,
    };
    let mut contract = CURRENT_CONTRACT;
    if changed.representation {
        contract.representation_version = representation;
    }
    if changed.normalization {
        contract.normalization_version = normalization;
    }
    (contract, changed)
}

#[derive(Clone, Copy)]
struct RetentionInputs {
    selected: bool,
    policy: Option<RetentionPolicy>,
    eligible_kind: bool,
    valid_text: bool,
    passes_screen: bool,
}

impl RetentionInputs {
    const ALLOWED: Self = Self {
        selected: true,
        policy: Some(RetentionPolicy::FixtureText),
        eligible_kind: true,
        valid_text: true,
        passes_screen: true,
    };

    fn request(self) -> RetentionRequest {
        let selected = self.selected.then_some(ArtifactId::EditorConfig);
        RetentionRequest {
            selected: selected.into_iter().collect(),
            policy: self.policy,
        }
    }

    fn outcome(self) -> RetentionDisposition {
        use RetentionDisposition::{Omitted, Retained};
        use RetentionOmission::*;

        match (
            self.selected,
            self.policy,
            self.eligible_kind,
            self.valid_text,
            self.passes_screen,
        ) {
            (false, ..) => Omitted(NotSelected),
            (_, None, ..) => Omitted(MissingPolicy),
            (_, Some(RetentionPolicy::MetadataOnly), ..) => Omitted(PolicyExcludesContent),
            (_, _, false, ..) => Omitted(Ineligible),
            (_, _, _, false, _) => Omitted(Unscreenable),
            (_, _, _, _, false) => Omitted(ScreeningRejected),
            _ => Retained,
        }
    }
}

const EXPORT_FIELDS: [ExportField; 5] = [
    ExportField::Coverage,
    ExportField::Changes,
    ExportField::References,
    ExportField::Diagnostics,
    ExportField::ArtifactMetadata,
];

fn export_fields(mask: u8) -> BTreeSet<ExportField> {
    EXPORT_FIELDS
        .into_iter()
        .enumerate()
        .filter_map(|(index, field)| (mask & (1 << index) != 0).then_some(field))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn phase07_prop_canonical_equivalence(
        first in 0u8..8,
        offset in 1u8..8,
        timestamp in 1u64..=u64::MAX,
        usage in any::<u64>(),
    ) {
        let before = capture(&[installation_key(first), installation_key((first + offset) % 8)]);
        let mut reordered = before.clone();
        reordered.installations.reverse();
        let permuted = compare_captures(&before, &reordered).unwrap();
        prop_assert_eq!(&permuted.before.bytes, &permuted.after.bytes,
            "permuted captures have identical preimages");
        prop_assert_eq!(permuted.before.digest, permuted.after.digest);
        prop_assert_eq!(permuted.changes, ChangeSummary::default());
        let payload: serde_json::Value = serde_json::from_slice(&permuted.before.bytes).unwrap();
        let keys: Vec<_> = payload["records"].as_array().unwrap().iter().map(|record| {
            ["component", "target", "scope", "provider", "slot"]
                .map(|field| record["key"][field].as_str().unwrap())
        }).collect();
        prop_assert_eq!(keys.len(), 2);
        prop_assert!(keys[0] < keys[1],
            "version 1 records follow normalized key identifiers");

        let different_time = RawCapture { captured_at: timestamp, ..before.clone() };
        let different_usage = RawCapture { usage: Some(usage), ..before.clone() };
        let different_notice = RawCapture { diagnostics: vec![DiagnosticCode::CollectorNotice], ..before.clone() };
        for variant in [different_time, different_usage, different_notice] {
            let observed = compare_captures(&before, &variant).unwrap();
            prop_assert_ne!(observed.before_evidence, observed.after_evidence);
            prop_assert_eq!(observed.before, observed.after, "volatile evidence leaves canonical content unchanged");
            prop_assert_eq!(observed.changes, ChangeSummary::default());
        }

        let mut changed_revision = before.clone();
        changed_revision.installations[0].revision = RevisionEvidence::Observed(Revision::R2);
        let mut reordered_steps = before.clone();
        reordered_steps.installations[0].steps.reverse();
        for variant in [changed_revision, reordered_steps] {
            let modified = compare_captures(&before, &variant).unwrap();
            prop_assert_ne!(modified.before, modified.after);
            prop_assert_eq!(modified.changes, ChangeSummary { modified: 1, ..ChangeSummary::default() },
                "reproducible changes modify the same installation");
        }
    }

    #[test]
    fn phase07_prop_contract_and_coverage(
        key_index in 0u8..8,
        before_axes in 0u8..4,
        after_axes in 0u8..4,
        before_representation in 2u16..=u16::MAX,
        before_normalization in 2u16..=u16::MAX,
        after_representation in 2u16..=u16::MAX,
        after_normalization in 2u16..=u16::MAX,
    ) {
        let key = installation_key(key_index);
        let before = capture(&[key]);
        let before_contract = |axes| contract_with_axes(axes, before_representation, before_normalization);
        let after_contract = |axes| contract_with_axes(axes, after_representation, after_normalization);
        let unknown = before_contract(3);
        let pairs = [
            (before_contract(before_axes), after_contract(after_axes)),
            (before_contract(1), after_contract(0)),
            (before_contract(0), after_contract(2)),
            (unknown, unknown),
        ];
        for ((left, left_axes), (right, right_axes)) in pairs {
            let left_capture = RawCapture { contract: left, ..before.clone() };
            let right_capture = RawCapture { contract: right, ..before.clone() };
            let comparison = compare_captures(&left_capture, &right_capture);
            if left == CURRENT_CONTRACT && right == CURRENT_CONTRACT {
                prop_assert_eq!(comparison.unwrap().changes, ChangeSummary::default());
            } else {
                prop_assert_eq!(comparison.err(), Some(RecordError::IncompatibleContract {
                    before: left,
                    after: right,
                    before_axes: left_axes,
                    after_axes: right_axes,
                }), "unsupported contracts report the exact versions and axes");
            }
        }

        let complete = BTreeMap::from([(key.into(), CoverageStatus::Complete)]);
        let removed = RawCapture { coverage: complete.clone(), ..capture(&[]) };
        prop_assert_eq!(compare_captures(&before, &removed).unwrap().changes,
            ChangeSummary { removed: 1, ..ChangeSummary::default() });

        let unavailable = [CoverageStatus::Partial, CoverageStatus::Failed, CoverageStatus::Excluded,
            CoverageStatus::Unsupported, CoverageStatus::Unavailable];
        let incomplete = unavailable.into_iter().map(|status| BTreeMap::from([(key.into(), status)]));
        for coverage in std::iter::once(BTreeMap::new()).chain(incomplete) {
            let missing = RawCapture { coverage, ..capture(&[]) };
            prop_assert_eq!(compare_captures(&before, &missing).unwrap().changes,
                ChangeSummary { uncertain: 1, ..ChangeSummary::default() },
                "incomplete coverage cannot confirm removal");
        }

        let mut undeclared = before.clone();
        undeclared.coverage.clear();
        let missing = capture(&[]);
        let comparison = compare_captures(&undeclared, &missing).unwrap();
        let preview = select_export(&comparison, &[], &ExportRequest {
            intent: true,
            selected: BTreeSet::from([ExportField::Coverage]),
            redacted: BTreeSet::new(),
        }).unwrap();
        let json = serde_json::to_value(preview).unwrap();
        let expected = serde_json::json!([{"key": CoverageKey::from(key), "status": "unavailable"}]);
        for side in ["before", "after"] {
            prop_assert_eq!(&json["coverage"][side], &expected,
                "an observed scope without a declaration is explicitly unavailable");
        }
        prop_assert_eq!(comparison.changes, ChangeSummary { uncertain: 1, ..ChangeSummary::default() },
            "an observed scope without a declaration cannot confirm removal");

        let mut unverified = before.clone();
        unverified.installations[0].revision = RevisionEvidence::Unknown;
        prop_assert_eq!(compare_captures(&before, &unverified).unwrap().changes,
            ChangeSummary { uncertain: 1, ..ChangeSummary::default() },
            "keyed unknown evidence cannot confirm removal");

        // The key must contribute to uncertainty even when neither side can
        // put it in the canonical payload.
        for empty in [removed, capture(&[])] {
            for (left, right) in [(&unverified, &empty), (&empty, &unverified)] {
                let compared = compare_captures(left, right).unwrap();
                prop_assert_eq!(&compared.before, &compared.after);
                prop_assert_eq!(compared.changes, ChangeSummary { uncertain: 1, ..ChangeSummary::default() },
                    "a keyed unknown remains visible when the other capture has no row");
            }
        }
        let both_unknown = compare_captures(&unverified, &unverified).unwrap();
        prop_assert_eq!(both_unknown.changes, ChangeSummary { uncertain: 1, ..ChangeSummary::default() },
            "a key with unknown revisions on both sides is counted once");
    }

    #[test]
    fn phase07_prop_retention_authorization(
        marker in any::<u16>(),
        selected in any::<bool>(),
        policy_index in 0usize..3,
        eligible_kind in any::<bool>(),
        valid_text in any::<bool>(),
        passes_screen in any::<bool>(),
    ) {
        let allowed = RetentionInputs::ALLOWED;
        let policy = [None, Some(RetentionPolicy::MetadataOnly), allowed.policy][policy_index];
        let cases = [
            RetentionInputs { selected, policy, eligible_kind, valid_text, passes_screen },
            allowed,
            RetentionInputs { selected: false, ..allowed },
            RetentionInputs { policy: None, ..allowed },
            RetentionInputs { policy: Some(RetentionPolicy::MetadataOnly), ..allowed },
            RetentionInputs { eligible_kind: false, ..allowed },
            RetentionInputs { valid_text: false, ..allowed },
            RetentionInputs { passes_screen: false, ..allowed },
        ];
        for permissions in cases {
            let bytes = if permissions.valid_text {
                format!("fixture artifact {marker:04x}\n").into_bytes()
            } else {
                vec![0]
            };
            let candidate = ArtifactCandidate {
                id: ArtifactId::EditorConfig,
                kind: if permissions.eligible_kind { ArtifactKind::FixtureText } else { ArtifactKind::Opaque },
                bytes: bytes.clone(),
            };
            let screen_calls = Cell::new(0);
            let outcome = retain_artifacts(&[candidate], &permissions.request(), &|seen, path| {
                assert_eq!(seen, bytes);
                assert_eq!(path, Path::new("fixtures/editor.conf"));
                screen_calls.set(screen_calls.get() + 1);
                permissions.passes_screen
            }).unwrap();

            let disposition = permissions.outcome();
            prop_assert_eq!(outcome.decisions, vec![RetentionDecision { id: ArtifactId::EditorConfig, disposition }],
                "retention requires each independent predicate");
            if disposition == RetentionDisposition::Retained {
                prop_assert_eq!(outcome.artifacts.len(), 1);
                let retained = &outcome.artifacts[0];
                let digest: [u8; 32] = Sha256::digest(&bytes).into();
                prop_assert_eq!(retained.id, ArtifactId::EditorConfig);
                prop_assert_eq!(&retained.bytes, &bytes);
                prop_assert_eq!(retained.digest, digest);
            } else {
                prop_assert!(outcome.artifacts.is_empty(), "denied retention has no bytes or digest");
            }
            let expects_screen = matches!(disposition, RetentionDisposition::Retained
                | RetentionDisposition::Omitted(RetentionOmission::ScreeningRejected));
            prop_assert_eq!(screen_calls.get(), usize::from(expects_screen));
        }
    }

    #[test]
    fn phase07_prop_changes_only_unresolved_observations(
        key_index in 0u8..8,
        before_count in 0usize..4,
        after_count in 0usize..4,
        marker in any::<u16>(),
    ) {
        let key = installation_key(key_index);
        let with_unresolved = |count, label: u16| {
            let mut observed = capture(&[key]);
            observed.installations.extend((0..count).map(|_| RawInstallation {
                identity: IdentityEvidence::Unresolved {
                    scope: key.into(),
                    _label: Some(format!("fixture-label-{label:04x}")),
                },
                ..installation(key)
            }));
            observed
        };
        let mut request = ExportRequest {
            intent: true,
            selected: BTreeSet::from([ExportField::Changes]),
            ..ExportRequest::default()
        };
        let comparison = compare_captures(
            &with_unresolved(before_count, marker),
            &with_unresolved(after_count, marker ^ 1),
        ).unwrap();
        prop_assert_eq!(comparison.changes, ChangeSummary::default());
        let preview = select_export(&comparison, &[], &request).unwrap();
        let mut expected = serde_json::json!({"changes": {
            "added": 0, "modified": 0, "removed": 0, "uncertain": 0
        }});
        if before_count != 0 || after_count != 0 {
            expected["changes"]["unresolved_observations"] = serde_json::json!({
                "before": before_count != 0, "after": after_count != 0,
            });
        }
        let decoded = serde_json::from_str::<serde_json::Value>(&render_json(&preview).unwrap()).unwrap();
        prop_assert_eq!(decoded, expected);

        request.redacted.insert(ExportField::Changes);
        let redacted = select_export(&comparison, &[], &request).unwrap();
        prop_assert_eq!(render_json(&redacted).unwrap(), "{}");
        prop_assert!(render_text(&redacted).is_empty());
    }

    #[test]
    fn phase07_prop_export_authorization(
        key_index in 0u8..8,
        marker in any::<u16>(),
        intent in any::<bool>(),
        selected_mask in 0u8..32,
        redacted_mask in 0u8..32,
    ) {
        let key = installation_key(key_index);
        let with_marker = |value: u16| {
            let mut observed = capture(&[key]);
            observed.installations[0].settings.push(OpaqueSetting::Sensitive {
                _value: format!("fixture-marker-{value:04x}"),
            });
            observed
        };
        let original = with_marker(marker);
        let same_metadata = with_marker(marker ^ 1);
        let comparison = compare_captures(&original, &original).unwrap();
        let marker_change = compare_captures(&original, &same_metadata).unwrap();
        prop_assert_eq!(&marker_change.before, &marker_change.after,
            "opaque marker changes leave preimage and digest unchanged");
        prop_assert_eq!(&marker_change.before_evidence, &marker_change.after_evidence);
        prop_assert_eq!(&marker_change.after_evidence.references, &vec![SafeReference::CredentialSetting(key)]);

        let candidate = [ArtifactCandidate {
            id: ArtifactId::EditorConfig,
            kind: ArtifactKind::FixtureText,
            bytes: b"fixture text".to_vec(),
        }];
        let retained = retain_artifacts(&candidate, &RetentionInputs::ALLOWED.request(), &|_, _| true).unwrap();
        let omitted = retain_artifacts(&candidate, &RetentionRequest::default(), &|_, _| true).unwrap();
        prop_assert_ne!(&retained.decisions, &omitted.decisions);

        let cases = [(intent, selected_mask, redacted_mask), (false, 1, 0), (true, 0, 0),
            (true, 0b00101, 0b00001), (true, 0b11111, 0), (true, 1, 1)];
        for (intent, selected, redacted) in cases {
            let request = ExportRequest { intent, selected: export_fields(selected), redacted: export_fields(redacted) };
            let authorized = select_export(&comparison, &retained.decisions, &request);
            let other_retention = select_export(&comparison, &omitted.decisions, &request);
            let changed_marker = select_export(&marker_change, &retained.decisions, &request);
            if !intent {
                for output in [authorized, other_retention, changed_marker] {
                    prop_assert!(matches!(output, Err(ExportDenied::MissingIntent)),
                        "export intent is required independently of retention");
                }
            } else if selected == 0 {
                for output in [authorized, other_retention, changed_marker] {
                    prop_assert!(matches!(output, Err(ExportDenied::EmptySelection)),
                        "export selection is required independently of retention");
                }
            } else {
                let preview = authorized.unwrap();
                let mut other_preview = other_retention.unwrap();
                prop_assert_eq!(&preview, &changed_marker.unwrap(), "opaque marker changes leave safe preview unchanged");
                let present = [preview.coverage.is_some(), preview.changes.is_some(), preview.references.is_some(),
                    preview.diagnostics.is_some(), preview.artifact_metadata.is_some()];
                for (field, is_present) in EXPORT_FIELDS.into_iter().zip(present) {
                    prop_assert_eq!(is_present, request.selected.contains(&field) && !request.redacted.contains(&field),
                        "preview contains exactly the selected fields minus redactions");
                }
                if preview.artifact_metadata.is_some() {
                    prop_assert_eq!(other_preview.artifact_metadata.as_deref(), Some(omitted.decisions.as_slice()));
                    other_preview.artifact_metadata.clone_from(&preview.artifact_metadata);
                }
                prop_assert_eq!(preview, other_preview, "retention affects only explicitly selected artifact metadata");
            }
        }
    }
}
