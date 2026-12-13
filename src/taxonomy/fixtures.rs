use super::Evidence::{KnownAbsent, Observed, Unknown};
use super::classification::{Dimensions, InputToken, Observation, Outcome, SafeReference};
use super::identity::InstallationKey;
use super::relationships::{AcceptanceCheck, Capability, CapabilityId, Edge, Inputs};
use super::{Batch, Sample, Scope, ScopeKind};

const FEDORA_TARGET: &str = "fedora-workstation";
const DOCUMENT_PREVIEW: CapabilityId = CapabilityId("document-preview");

fn sample(
    kind: &'static str,
    source: &'static str,
    name: &'static str,
    value: &'static str,
) -> Observation {
    observation(
        kind,
        source,
        InputToken::Synthetic(name),
        Observed(InputToken::Synthetic(value)),
    )
}

fn observation(
    kind: &'static str,
    source: &'static str,
    name: InputToken,
    comparable_value: super::Evidence<InputToken>,
) -> Observation {
    Observation {
        platform: "fedora",
        kind,
        name,
        source,
        outcome: Outcome::Captured,
        dimensions: Dimensions::default(),
        comparable_value,
        requested_package: Unknown,
        dependency_status: Unknown,
    }
}

fn reference(kind: &'static str, source: &'static str, reference: SafeReference) -> Observation {
    let token = InputToken::Reference(reference);
    Observation {
        dimensions: Dimensions {
            sensitivity: Observed("restricted"),
            reproduction_strategy: Observed("reference"),
            ..Dimensions::default()
        },
        ..observation(kind, source, token, Observed(token))
    }
}

fn fedora_classifications() -> [Observation; 16] {
    [
        Observation {
            dimensions: Dimensions {
                scope: Observed(Scope::SYSTEM),
                portability: Observed("cross-target"),
                lifecycle: Observed("installed"),
                ..Dimensions::default()
            },
            ..sample("application", "flatpak", "org.example.Viewer", "stable")
        },
        sample(
            "os-deployment",
            "rpm-ostree",
            " Fedora-Atomic ",
            "example-1",
        ),
        Observation {
            dimensions: Dimensions {
                utilization: KnownAbsent,
                ..Dimensions::default()
            },
            ..sample(
                "hardware-feature",
                "fixture-hardware",
                "Virtualization",
                "supported",
            )
        },
        Observation {
            dimensions: Dimensions {
                scope: Observed(Scope::SYSTEM),
                mutability: Observed("layered"),
                ..Dimensions::default()
            },
            requested_package: Observed(true),
            ..sample("package", "rpm-ostree", "example-overlay", "1.2.0")
        },
        sample("runtime", "fixture-runtimes", " ExampleRuntime ", "1.0.0"),
        Observation {
            dimensions: Dimensions {
                importance: Observed("high"),
                utilization: Observed(1),
                reproduction_strategy: Observed("install"),
                ..Dimensions::default()
            },
            ..sample("dev-tool", "fixture-tools", "recovery-tool", "2.0.0")
        },
        sample("config-file", "fixture-config", "Editor.toml", "default"),
        sample("shell-setting", "fixture-shell", "EDITOR", "example-editor"),
        reference(
            "credential-ref",
            "fixture-identity",
            SafeReference::Credential,
        ),
        sample(
            "agent-profile",
            "fixture-agents",
            "sample-agent",
            "example-harness",
        ),
        sample("service-unit", "fixture-services", "example.timer", "timer"),
        sample(
            "project-root",
            "fixture-projects",
            "example-project",
            "rust",
        ),
        reference(
            "developer-data",
            "fixture-data",
            SafeReference::DeveloperData,
        ),
        Observation {
            dimensions: Dimensions {
                utilization: Observed(0),
                ..Dimensions::default()
            },
            ..sample("preference", "fixture-preferences", "theme", "dark")
        },
        Observation {
            dimensions: Dimensions {
                importance: Observed("low"),
                utilization: Observed(100),
                lifecycle: Observed("temporary"),
                ..Dimensions::default()
            },
            ..sample("cache", "fixture-storage", "preview-cache", "preview")
        },
        Observation {
            outcome: Outcome::Partial,
            ..observation(
                "unsupported-kind",
                "fixture-unknown",
                InputToken::Synthetic("unknown-observation"),
                Unknown,
            )
        },
    ]
}

pub(super) fn batches() -> [Batch; 2] {
    let [viewer, rest @ ..] = fedora_classifications();
    let viewer = Sample {
        slot: Observed("viewer-primary"),
        version: Observed("1.0.0"),
        content_hash: Observed("fixture-viewer-v1"),
        captured_at: Observed(1),
        ..viewer.into()
    };
    let upgraded = Sample {
        version: Observed("1.1.0"),
        content_hash: Observed("fixture-viewer-v2"),
        captured_at: Observed(2),
        ..viewer
    };
    let mut user_viewer = viewer;
    user_viewer.observation.dimensions.scope = Observed(Scope {
        kind: ScopeKind::User,
        principal: Observed("demo-user"),
    });
    let side_by_side_viewer = Sample {
        slot: Observed("viewer-parallel"),
        ..user_viewer
    };
    let unresolved_viewer = Sample {
        slot: Unknown,
        ..user_viewer
    };
    let target = Observed(FEDORA_TARGET);
    let other_samples = rest.into_iter().map(|observation| {
        let mut sample = Sample::from(observation);
        if observation.kind == "package" {
            sample.slot = Observed("overlay");
        }
        sample
    });
    [
        Batch {
            id: "fedora-before",
            target,
            samples: [viewer, user_viewer, side_by_side_viewer, unresolved_viewer]
                .into_iter()
                .chain(other_samples)
                .collect(),
            relationships: fedora_relationships(),
        },
        Batch {
            id: "fedora-after",
            target,
            samples: vec![upgraded],
            relationships: Inputs::default(),
        },
    ]
}

fn fedora_relationships() -> Inputs {
    let viewer = InstallationKey::system(
        "applications",
        "org.example.Viewer",
        FEDORA_TARGET,
        "flatpak",
        "viewer-primary",
    );
    let overlay = InstallationKey::system(
        "packages",
        "example-overlay",
        FEDORA_TARGET,
        "rpm-ostree",
        "overlay",
    );
    let offline_index = CapabilityId("offline-index");
    Inputs {
        capabilities: vec![
            Capability {
                id: DOCUMENT_PREVIEW,
                acceptance_check: AcceptanceCheck::Named("preview-roundtrip"),
            },
            Capability {
                id: offline_index,
                acceptance_check: AcceptanceCheck::MissingCheck,
            },
        ],
        edges: vec![
            Edge::DependsOn {
                installation: viewer.clone(),
                dependency: overlay.clone(),
            },
            Edge::Requires {
                installation: viewer.clone(),
                capability: DOCUMENT_PREVIEW,
            },
            Edge::Requires {
                installation: viewer,
                capability: offline_index,
            },
            Edge::Provides {
                installation: overlay,
                capability: DOCUMENT_PREVIEW,
            },
        ],
    }
}
