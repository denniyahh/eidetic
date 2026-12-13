use super::{Evidence, Observation};

pub(super) fn batches() -> [Observation; 1] {
    [Observation {
        platform: "fedora",
        source: "flatpak",
        name: "org.example.Viewer",
        scope: Evidence::Observed("system"),
    }]
}
