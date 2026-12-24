//! What a collector says about its own scope, and why that is less than everything.
//!
//! Integration tests compile this file by path, so shared names come from `super` and it has
//! no test module.

use super::{CoverageStatus, RawItem};
use std::collections::BTreeSet;

/// Why a scope is not complete. A reason is one fixed word, so it cannot carry a path or a
/// system message.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum CoverageReason {
    AccessDenied,
    ItemsUnreadable,
    RootTooBroad,
    HomeUnknown,
}

impl CoverageReason {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::AccessDenied => "access-denied",
            Self::ItemsUnreadable => "items-unreadable",
            Self::RootTooBroad => "root-too-broad",
            Self::HomeUnknown => "home-unknown",
        }
    }
}

/// The result of one collector. Only a complete or partial result can hold items, so a scope
/// that was not read never looks like a shorter list.
pub(super) struct Collected {
    status: CoverageStatus,
    reasons: BTreeSet<CoverageReason>,
    items: Vec<RawItem>,
}

impl Collected {
    pub(super) fn complete(items: Vec<RawItem>) -> Self {
        Self {
            status: CoverageStatus::Complete,
            reasons: BTreeSet::new(),
            items,
        }
    }

    pub(super) fn partial(
        items: Vec<RawItem>,
        reasons: impl IntoIterator<Item = CoverageReason>,
    ) -> Self {
        Self {
            status: CoverageStatus::Partial,
            reasons: reasons.into_iter().collect(),
            items,
        }
    }

    pub(super) fn failed(reason: CoverageReason) -> Self {
        Self::without_items(CoverageStatus::Failed, reason)
    }

    #[allow(dead_code)] // Plan 08-05 calls this first. Plan 08-08 removes the allowance.
    pub(super) fn unsupported(reason: CoverageReason) -> Self {
        Self::without_items(CoverageStatus::Unsupported, reason)
    }

    fn without_items(status: CoverageStatus, reason: CoverageReason) -> Self {
        Self {
            status,
            reasons: BTreeSet::from([reason]),
            items: Vec::new(),
        }
    }

    pub(super) fn into_parts(self) -> (CoverageStatus, BTreeSet<CoverageReason>, Vec<RawItem>) {
        (self.status, self.reasons, self.items)
    }
}
