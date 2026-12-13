use super::Evidence::{KnownAbsent, Observed, Unknown};
use super::classification::{Dimensions, InputToken, Observation, Outcome, SafeReference};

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

pub(super) fn batches() -> [Observation; 16] {
    [
        Observation {
            dimensions: Dimensions {
                scope: Observed("system"),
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
                scope: Observed("system"),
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
