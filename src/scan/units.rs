//! The parser for systemd unit listings, and the parts of a unit name.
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

/// What a unit name says about instances.
pub(super) enum UnitName {
    Plain,
    Template,
    /// The generated unit of a desktop autostart entry. Its name is the name of the application.
    Autostart,
    /// Any other instance. Its name can hold a path, an account or a host.
    Instance {
        /// The name without the instance.
        template: String,
    },
}

/// Splits a name at its first `@` and its type. `None` when it does not end in a listed type,
/// because then any part of it could be the instance.
pub(super) fn unit_name(unit_file: &str) -> Option<UnitName> {
    let (name, unit_type) = unit_file.rsplit_once('.')?;
    if !["service", "timer", "path", "socket"].contains(&unit_type) {
        return None;
    }
    Some(match name.split_once('@') {
        None => UnitName::Plain,
        Some((_, "")) => UnitName::Template,
        Some((_, "autostart")) => UnitName::Autostart,
        Some((prefix, _)) => UnitName::Instance {
            template: format!("{prefix}@.{unit_type}"),
        },
    })
}
