//! Which collectors a scan runs.
//!
//! Integration tests compile this file by path, so shared names come from `super` and it has
//! no test module.

use super::{Collector, CollectorScope, LiveScope};
use std::collections::BTreeMap;

/// A collector, or one of its scopes, named on the command line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selector {
    collector: Collector,
    /// `None` names every scope of the collector.
    scope: Option<LiveScope>,
}

impl Selector {
    fn matches(self, at: CollectorScope) -> bool {
        self.collector == at.collector && self.scope.is_none_or(|scope| scope == at.scope)
    }
}

/// What a scan does with one known pair.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Selection {
    Run,
    NotSelected,
    ExcludedByRequest,
}

/// Parses `NAME` or `NAME/SCOPE`. Only a known pair is accepted. The error lists the known
/// pairs, which are fixed names.
pub(super) fn parse(raw: &str, known: &[CollectorScope]) -> Result<Selector, String> {
    let (name, scope) = match raw.split_once('/') {
        Some((name, scope)) => (name, Some(scope)),
        None => (raw, None),
    };
    known
        .iter()
        .find(|at| {
            at.collector.name() == name && scope.is_none_or(|scope| at.scope.name() == scope)
        })
        .map(|at| Selector {
            collector: at.collector,
            scope: scope.map(|_| at.scope),
        })
        .ok_or_else(|| {
            let pairs: Vec<_> = known
                .iter()
                .map(|at| format!("{}/{}", at.collector.name(), at.scope.name()))
                .collect();
            format!("expected NAME or NAME/SCOPE from {}", pairs.join(", "))
        })
}

/// Decides every known pair. An empty include list selects all of them. Exclusion is checked
/// last, so it always wins.
pub(super) fn select(
    known: &[CollectorScope],
    include: &[Selector],
    exclude: &[Selector],
) -> BTreeMap<CollectorScope, Selection> {
    let named = |selectors: &[Selector], at| selectors.iter().any(|item| item.matches(at));
    known
        .iter()
        .map(|&at| {
            let mut selection = Selection::NotSelected;
            if include.is_empty() || named(include, at) {
                selection = Selection::Run;
            }
            if named(exclude, at) {
                selection = Selection::ExcludedByRequest;
            }
            (at, selection)
        })
        .collect()
}
