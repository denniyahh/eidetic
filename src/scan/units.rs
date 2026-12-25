//! The parser for systemd unit listings.
//!
//! Integration tests compile this file by path, so it uses nothing from this crate and has no
//! test module.

use serde::Deserialize;

/// The approved fields of one unit file.
#[derive(Deserialize)]
pub(super) struct UnitRow {
    pub(super) unit_file: String,
    pub(super) state: String,
    pub(super) preset: Option<String>,
}

/// Parses `systemctl --output=json list-unit-files`. `None` when the input is something else.
pub(super) fn unit_rows(bytes: &[u8]) -> Option<Vec<UnitRow>> {
    serde_json::from_slice(bytes).ok()
}
