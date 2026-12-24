//! Which collectors a scan runs.
//!
//! Integration tests compile this file by path, so shared names come from `super` and it has
//! no test module.

use super::CollectorScope;

/// A collector, or one of its scopes, named on the command line.
#[derive(Clone, Debug)]
pub struct Selector;

pub(super) fn parse(_raw: &str, _known: &[CollectorScope]) -> Result<Selector, String> {
    Ok(Selector)
}
