use super::inspect_fixture;
use super::model::*;
use super::report::*;
use std::collections::BTreeMap;

const SYNTHETIC_ARTIFACT: &[u8] = b"theme = light\n";

fn editor_key() -> InstallationKey {
    InstallationKey {
        component: Component::Editor,
        target: Target::Laptop,
        scope: Scope::User,
        provider: Provider::Brew,
        slot: Slot::Primary,
    }
}

fn editor_capture() -> RawCapture {
    RawCapture {
        contract: CURRENT_CONTRACT,
        installations: vec![RawInstallation {
            key: editor_key(),
            revision: Revision::R1,
            steps: vec![Step::Install],
            sensitive_setting: None,
        }],
        artifacts: vec![ArtifactCandidate {
            id: ArtifactId::EditorConfig,
            kind: ArtifactKind::FixtureText,
            bytes: SYNTHETIC_ARTIFACT.to_vec(),
        }],
        captured_at: 1,
        usage: Some(4),
        diagnostics: vec![DiagnosticCode::CollectorNotice],
        coverage: BTreeMap::from([(
            CoverageKey {
                target: Target::Laptop,
                scope: Scope::User,
                provider: Provider::Brew,
            },
            CoverageStatus::Complete,
        )]),
    }
}

include!("tests/tracer.rs");
