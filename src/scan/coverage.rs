//! What a collector says about its own scope, and why that is less than everything.
//!
//! Integration tests compile this file by path, so shared names come from `super` and it has
//! no test module.

use super::{CoverageStatus, RawItem};
use serde::{Serialize, Serializer};
use std::collections::BTreeSet;

#[path = "history/scope.rs"]
pub(super) mod scope;

/// Why a scope is not complete. A reason is one fixed word, so it cannot carry a path or a
/// system message. The declaration order is the order in a report.
#[derive(Clone, Copy, Debug, serde::Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "kebab-case")]
pub(super) enum CoverageReason {
    ProviderMissing,
    AccessDenied,
    TimedOut,
    ProviderError,
    ProviderUnreachable,
    OutputLimit,
    MalformedOutput,
    ItemsUnreadable,
    IdentifierWithheld,
    ValueWithheld,
    InstanceWithheld,
    DuplicateIdentity,
    LimitReached,
    CountMismatch,
    VersionUnavailable,
    ExtraInstallations,
    RootTooBroad,
    HomeUnknown,
    UnstableObservation,
    CollectorError,
    ExcludedByRequest,
    NotSelected,
}

impl CoverageReason {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::ProviderMissing => "provider-missing",
            Self::AccessDenied => "access-denied",
            Self::TimedOut => "timed-out",
            Self::ProviderError => "provider-error",
            Self::ProviderUnreachable => "provider-unreachable",
            Self::OutputLimit => "output-limit",
            Self::MalformedOutput => "malformed-output",
            Self::ItemsUnreadable => "items-unreadable",
            Self::IdentifierWithheld => "identifier-withheld",
            Self::ValueWithheld => "value-withheld",
            Self::InstanceWithheld => "instance-withheld",
            Self::DuplicateIdentity => "duplicate-identity",
            Self::LimitReached => "limit-reached",
            Self::CountMismatch => "count-mismatch",
            Self::VersionUnavailable => "version-unavailable",
            Self::ExtraInstallations => "extra-installations",
            Self::RootTooBroad => "root-too-broad",
            Self::HomeUnknown => "home-unknown",
            Self::UnstableObservation => "unstable-observation",
            Self::CollectorError => "collector-error",
            Self::ExcludedByRequest => "excluded-by-request",
            Self::NotSelected => "not-selected",
        }
    }

    /// What the user can do about it, for a reason that has fixed advice.
    pub(super) fn hint(self) -> Option<&'static str> {
        match self {
            Self::RootTooBroad => Some("choose a project folder with --root"),
            _ => None,
        }
    }
}

impl Serialize for CoverageReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

/// The result of one collector. Only a complete or partial result can hold items, so a scope
/// that was not read never looks like a shorter list.
pub(super) struct Collected {
    status: CoverageStatus,
    reasons: BTreeSet<CoverageReason>,
    items: Vec<RawItem>,
    evidence: Option<scope::ScopeEvidence>,
}

impl Collected {
    pub(super) fn complete(items: Vec<RawItem>) -> Self {
        Self {
            status: CoverageStatus::Complete,
            reasons: BTreeSet::new(),
            items,
            evidence: None,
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
            evidence: None,
        }
    }

    pub(super) fn failed(reason: CoverageReason) -> Self {
        Self::without_items(CoverageStatus::Failed, reason)
    }

    pub(super) fn unsupported(reason: CoverageReason) -> Self {
        Self::without_items(CoverageStatus::Unsupported, reason)
    }

    pub(super) fn excluded(reason: CoverageReason) -> Self {
        Self::without_items(CoverageStatus::Excluded, reason)
    }

    fn without_items(status: CoverageStatus, reason: CoverageReason) -> Self {
        Self {
            status,
            reasons: BTreeSet::from([reason]),
            items: Vec::new(),
            evidence: None,
        }
    }

    pub(super) fn with_evidence(mut self, evidence: scope::ScopeEvidence) -> Self {
        if matches!(
            self.status,
            CoverageStatus::Complete | CoverageStatus::Partial
        ) && !self.reasons.contains(&CoverageReason::UnstableObservation)
            && !self.reasons.contains(&CoverageReason::ExtraInstallations)
        {
            self.evidence = Some(evidence);
        }
        self
    }

    #[cfg(target_os = "linux")]
    pub(super) fn take_evidence(&mut self) -> Option<scope::ScopeEvidence> {
        self.evidence.take()
    }

    pub(super) fn unstable(mut self, keep_items: bool) -> Self {
        if !keep_items {
            self.items.clear();
        }
        self.status = CoverageStatus::Partial;
        self.reasons.insert(CoverageReason::UnstableObservation);
        self.evidence = None;
        self
    }

    pub(super) fn into_parts(self) -> (CoverageStatus, BTreeSet<CoverageReason>, Vec<RawItem>) {
        (self.status, self.reasons, self.items)
    }
}
