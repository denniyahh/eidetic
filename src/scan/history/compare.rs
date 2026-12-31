//! Compare only checked, retained observations. Private population evidence
//! controls alignment but never enters the public comparison model.

use super::super::CoverageReason;
use super::{Capture, INCOMPATIBLE, Target, VERSION, codec::StoredSnapshot};
use crate::records::live::{
    CollectorScope, Field, ItemClass, LiveState, Locality, PresenceKind, Requested, SafeId,
};
use crate::records::{
    CoverageStatus, RecordPair, align_records, can_compare_retained, confirms_absence,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Serialize)]
pub(super) struct Comparison<'a> {
    schema_revision: u16,
    pub(super) before: Observation<'a>,
    pub(super) after: Observation<'a>,
    pub(super) coverage: Vec<ScopeComparison>,
    pub(super) changes: Vec<Change<'a>>,
}

#[derive(Debug, Serialize)]
pub(super) struct Observation<'a> {
    pub(super) id: &'a str,
    pub(super) captured_at: u64,
    pub(super) target: &'a Target,
    pub(super) representation_version: u16,
    pub(super) normalization_version: u16,
}

impl<'a> From<&'a Capture> for Observation<'a> {
    fn from(capture: &'a Capture) -> Self {
        Self {
            id: &capture.id,
            captured_at: capture.captured_at,
            target: &capture.target,
            representation_version: capture.representation_version,
            normalization_version: capture.normalization_version,
        }
    }
}

#[derive(Debug, Serialize)]
pub(super) struct ObservedScope {
    pub(super) status: CoverageStatus,
    pub(super) reasons: Vec<CoverageReason>,
}

#[derive(Debug, Serialize)]
pub(super) struct ScopeComparison {
    #[serde(flatten)]
    pub(super) at: CollectorScope,
    pub(super) before: Option<ObservedScope>,
    pub(super) after: Option<ObservedScope>,
    pub(super) gap: Option<Gap>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Gap {
    MissingScope,
    DifferentTarget,
    UnprovenPopulation,
    DifferentPopulation,
    IncompleteCoverage,
}

impl Gap {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::MissingScope => "missing-scope",
            Self::DifferentTarget => "different-target",
            Self::UnprovenPopulation => "unproven-population",
            Self::DifferentPopulation => "different-population",
            Self::IncompleteCoverage => "incomplete-coverage",
        }
    }
}

impl Serialize for Gap {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

#[derive(Debug, Serialize)]
pub(super) struct Change<'a> {
    #[serde(flatten)]
    pub(super) at: CollectorScope,
    pub(super) class: ItemClass,
    pub(super) name: &'a SafeId,
    pub(super) slot: Option<&'a SafeId>,
    pub(super) source: &'static str,
    pub(super) kind: ChangeKind,
    pub(super) reason: &'static str,
    pub(super) before: Option<&'a LiveState>,
    pub(super) after: Option<&'a LiveState>,
    pub(super) changed_fields: Vec<&'static str>,
    pub(super) uncertain_fields: Vec<&'static str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ChangeKind {
    Added,
    Removed,
    Modified,
    Uncertain,
}

impl ChangeKind {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Removed => "removed",
            Self::Modified => "modified",
            Self::Uncertain => "uncertain",
        }
    }
}

impl Serialize for ChangeKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.label())
    }
}

pub(super) fn between<'a>(
    before: &'a StoredSnapshot,
    after: &'a StoredSnapshot,
) -> Result<Comparison<'a>, &'static str> {
    if !can_compare_retained(&before.projection, &after.projection) {
        return Err(INCOMPATIBLE);
    }

    let scopes: BTreeSet<_> = before
        .projection
        .coverage
        .keys()
        .chain(after.projection.coverage.keys())
        .copied()
        .collect();
    let same_target = before.capture.target.stable_id() == after.capture.target.stable_id();
    let coverage: BTreeMap<_, _> = scopes
        .into_iter()
        .map(|at| {
            let old = scope(before, at);
            let new = scope(after, at);
            let gap = match (
                &old,
                &new,
                before
                    .evidence
                    .get(&at)
                    .filter(|proof| proof.proves_labels()),
                after
                    .evidence
                    .get(&at)
                    .filter(|proof| proof.proves_labels()),
            ) {
                (None, ..) | (_, None, ..) => Some(Gap::MissingScope),
                _ if !same_target => Some(Gap::DifferentTarget),
                (_, _, Some(a), Some(b)) if a != b => Some(Gap::DifferentPopulation),
                (_, _, None, _) | (_, _, _, None) => Some(Gap::UnprovenPopulation),
                (Some(a), Some(b), _, _)
                    if a.status != CoverageStatus::Complete
                        || b.status != CoverageStatus::Complete =>
                {
                    Some(Gap::IncompleteCoverage)
                }
                _ => None,
            };
            (
                at,
                ScopeComparison {
                    at,
                    before: old,
                    after: new,
                    gap,
                },
            )
        })
        .collect();

    let changes = align_records(
        before
            .projection
            .items
            .iter()
            .map(|item| (&item.key, &item.state)),
        after
            .projection
            .items
            .iter()
            .map(|item| (&item.key, &item.state)),
    )
    .filter_map(|RecordPair { key, before, after }| {
        let at = CollectorScope {
            collector: key.collector,
            scope: key.scope,
        };
        let scope = coverage.get(&at)?;
        if !matches!(scope.gap, None | Some(Gap::IncompleteCoverage)) {
            return None;
        }
        let mut fields = FieldChanges::default();
        let (kind, reason) = match (before, after) {
            (Some(a), Some(b)) if a != b => {
                fields = fields_between(a, b);
                if fields.changed.is_empty() {
                    (ChangeKind::Uncertain, "value-unavailable")
                } else {
                    (ChangeKind::Modified, "known-values-differ")
                }
            }
            (None, Some(state)) => {
                if confirms_absence(scope.before.as_ref().map(|side| side.status), false) {
                    if !present(state) {
                        return None;
                    }
                    (ChangeKind::Added, "complete-before")
                } else {
                    (ChangeKind::Uncertain, "incomplete-before")
                }
            }
            (Some(state), None) => {
                if confirms_absence(scope.after.as_ref().map(|side| side.status), false) {
                    if !present(state) {
                        return None;
                    }
                    (ChangeKind::Removed, "complete-after")
                } else {
                    (ChangeKind::Uncertain, "incomplete-after")
                }
            }
            _ => return None,
        };
        Some(Change {
            at,
            class: key.class,
            name: &key.name,
            slot: key.slot.as_ref(),
            source: at.collector.evidence_source(),
            kind,
            reason,
            before,
            after,
            changed_fields: fields.changed,
            uncertain_fields: fields.uncertain,
        })
    })
    .collect();

    Ok(Comparison {
        schema_revision: VERSION,
        before: (&before.capture).into(),
        after: (&after.capture).into(),
        coverage: coverage.into_values().collect(),
        changes,
    })
}

fn scope(snapshot: &StoredSnapshot, at: CollectorScope) -> Option<ObservedScope> {
    let outcome = snapshot.projection.coverage.get(&at)?;
    Some(ObservedScope {
        status: outcome.status,
        reasons: snapshot
            .reasons
            .get(&at)
            .into_iter()
            .flatten()
            .copied()
            .collect(),
    })
}

fn present(state: &LiveState) -> bool {
    !matches!(
        state,
        LiveState::Presence {
            presence: PresenceKind::Absent
        }
    )
}

#[derive(Default)]
struct FieldChanges {
    changed: Vec<&'static str>,
    uncertain: Vec<&'static str>,
}

impl FieldChanges {
    fn record(&mut self, label: &'static str, differs: bool, known: bool) {
        if differs {
            if known {
                self.changed.push(label);
            } else {
                self.uncertain.push(label);
            }
        }
    }

    fn observation<T: Eq>(&mut self, label: &'static str, before: &Field<T>, after: &Field<T>) {
        self.record(
            label,
            before != after,
            matches!((before, after), (Field::Known(_), Field::Known(_))),
        );
    }
}

fn fields_between(before: &LiveState, after: &LiveState) -> FieldChanges {
    use LiveState::{Manifest, Package, Presence, Unit};

    let mut delta = FieldChanges::default();
    match (before, after) {
        (Presence { presence: a }, Presence { presence: b }) => {
            delta.record("presence", a != b, true)
        }
        (Manifest { manifest: a }, Manifest { manifest: b }) => {
            delta.record("manifest", a != b, true)
        }
        (
            Package {
                versions: a,
                requested: ar,
                origin: ao,
            },
            Package {
                versions: b,
                requested: br,
                origin: bo,
            },
        ) => {
            delta.observation("versions", a, b);
            delta.record(
                "requested",
                ar != br,
                *ar != Requested::Unknown && *br != Requested::Unknown,
            );
            delta.observation("origin", ao, bo);
        }
        (
            Unit {
                state: a,
                preset: ap,
                local: al,
                instances_withheld: ai,
            },
            Unit {
                state: b,
                preset: bp,
                local: bl,
                instances_withheld: bi,
            },
        ) => {
            delta.observation("state", a, b);
            delta.observation("preset", ap, bp);
            delta.record(
                "local",
                al != bl,
                *al != Locality::Unknown && *bl != Locality::Unknown,
            );
            delta.record("instances", ai != bi, false);
        }
        _ => delta.uncertain.push("state"),
    }
    delta
}
