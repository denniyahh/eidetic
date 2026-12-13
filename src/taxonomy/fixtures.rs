use super::Evidence::{KnownAbsent, Observed, Unknown};
use super::classification::{Dimensions, InputToken, Observation, Outcome, SafeReference};
use super::identity::InstallationKey;
use super::relationships::{AcceptanceCheck, Capability, CapabilityId, Edge, Inputs};
use super::{Batch, Sample, Scope, ScopeKind};

const FEDORA_TARGET: &str = "fedora-workstation";
const MACOS_TARGET: &str = "macos-workstation";
const DOCUMENT_PREVIEW: CapabilityId = CapabilityId("document-preview");
const WORKSPACE_SEARCH: CapabilityId = CapabilityId("workspace-search");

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

pub(super) fn batches() -> [Batch; 3] {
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
        macos_batch(),
    ]
}

fn macos_observation(
    kind: &'static str,
    source: &'static str,
    name: &'static str,
    value: &'static str,
    slot: super::Evidence<&'static str>,
) -> Sample {
    let mut observation = sample(kind, source, name, value);
    observation.platform = "macos";
    observation.dimensions.scope = Observed(Scope::SYSTEM);
    Sample {
        slot,
        ..observation.into()
    }
}

fn macos_batch() -> Batch {
    let mut viewer = macos_observation(
        "application",
        "native-app",
        "org.example.Viewer",
        "stable",
        Observed("viewer-primary"),
    );
    viewer.observation.dimensions.portability = Observed("cross-target");
    viewer.observation.dimensions.lifecycle = Observed("installed");
    viewer.version = Observed("1.0.0");

    Batch {
        id: "macos-current",
        target: Observed(MACOS_TARGET),
        samples: vec![
            viewer,
            macos_observation(
                "dev-tool",
                "homebrew",
                "brew-preview",
                "2.0.0",
                Observed("preview-brew"),
            ),
            macos_observation(
                "dev-tool",
                "native-tool",
                "native-preview",
                "1.0.0",
                Observed("preview-native"),
            ),
            macos_observation("os-deployment", "fixture-os", "macOS", "example-1", Unknown),
        ],
        relationships: macos_relationships(),
    }
}

fn macos_relationships() -> Inputs {
    let viewer = InstallationKey::system(
        "applications",
        "org.example.Viewer",
        MACOS_TARGET,
        "native-app",
        "viewer-primary",
    );
    let brew = InstallationKey::system(
        "development-tools",
        "brew-preview",
        MACOS_TARGET,
        "homebrew",
        "preview-brew",
    );
    let native = InstallationKey::system(
        "development-tools",
        "native-preview",
        MACOS_TARGET,
        "native-tool",
        "preview-native",
    );
    Inputs {
        capabilities: vec![
            Capability {
                id: DOCUMENT_PREVIEW,
                acceptance_check: AcceptanceCheck::Named("preview-roundtrip"),
            },
            Capability {
                id: WORKSPACE_SEARCH,
                acceptance_check: AcceptanceCheck::MissingCheck,
            },
        ],
        edges: vec![
            Edge::DependsOn {
                installation: viewer.clone(),
                dependency: native.clone(),
            },
            Edge::Requires {
                installation: viewer.clone(),
                capability: DOCUMENT_PREVIEW,
            },
            Edge::Requires {
                installation: viewer,
                capability: WORKSPACE_SEARCH,
            },
            Edge::Provides {
                installation: brew,
                capability: DOCUMENT_PREVIEW,
            },
            Edge::Provides {
                installation: native.clone(),
                capability: DOCUMENT_PREVIEW,
            },
            Edge::Provides {
                installation: native,
                capability: WORKSPACE_SEARCH,
            },
        ],
    }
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
