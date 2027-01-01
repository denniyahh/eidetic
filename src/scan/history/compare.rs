//! Compare only checked, retained observations. Private population evidence
//! controls alignment but never enters the public comparison model.

use super::super::CoverageReason;
use super::{Capture, INCOMPATIBLE, Target, VERSION, codec::StoredSnapshot};
use crate::records::live::{
    CollectorScope, Field, ItemClass, LiveKey, LiveState, Locality, PresenceKind, Requested, SafeId,
};
use crate::records::{
    CoverageStatus, RecordPair, align_records, can_compare_retained, confirms_absence,
};
use serde::Serialize;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

#[derive(Debug, Serialize)]
pub(super) struct Comparison<'a> {
    schema_revision: u16,
    pub(super) before: Observation<'a>,
    pub(super) after: Observation<'a>,
    pub(super) coverage: Vec<ScopeComparison>,
    pub(super) changes: Vec<Change<'a>>,
}

#[derive(Debug, Serialize)]
pub(crate) struct Observation<'a> {
    pub(crate) id: Cow<'a, str>,
    pub(crate) captured_at: u64,
    pub(crate) target: Cow<'a, Target>,
    pub(crate) representation_version: u16,
    pub(crate) normalization_version: u16,
}

impl<'a> From<&'a Capture> for Observation<'a> {
    fn from(capture: &'a Capture) -> Self {
        Self {
            id: Cow::Borrowed(&capture.id),
            captured_at: capture.captured_at,
            target: Cow::Borrowed(&capture.target),
            representation_version: capture.representation_version,
            normalization_version: capture.normalization_version,
        }
    }
}

impl Observation<'_> {
    fn into_owned(self) -> Observation<'static> {
        Observation {
            id: Cow::Owned(self.id.into_owned()),
            target: Cow::Owned(self.target.into_owned()),
            captured_at: self.captured_at,
            representation_version: self.representation_version,
            normalization_version: self.normalization_version,
        }
    }
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(crate) struct ObservedScope {
    pub(crate) status: CoverageStatus,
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
pub(crate) enum Gap {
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

    let same_target = before.capture.target.stable_id() == after.capture.target.stable_id();
    let coverage = scope_comparisons(before, after, same_target);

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

fn scope_comparisons(
    before: &StoredSnapshot,
    after: &StoredSnapshot,
    same_target: bool,
) -> BTreeMap<CollectorScope, ScopeComparison> {
    let scopes: BTreeSet<_> = before
        .projection
        .coverage
        .keys()
        .chain(after.projection.coverage.keys())
        .copied()
        .collect();
    scopes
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
        .collect()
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

/// Read-only, owned facts. Scope proofs never leave the checked reader.
#[derive(Serialize)]
pub(crate) struct RetainedReport {
    schema_revision: u16,
    pub(crate) before: Observation<'static>,
    pub(crate) after: Option<Observation<'static>>,
    pub(crate) coverage: Vec<RetainedScope>,
    pub(crate) rows: Vec<RetainedRow>,
    counts: RetainedCounts,
}

#[derive(Serialize)]
pub(crate) struct RetainedScope {
    #[serde(flatten)]
    pub(crate) at: CollectorScope,
    pub(crate) source: &'static str,
    pub(crate) before: Option<ScopeFacts>,
    pub(crate) after: Option<ScopeFacts>,
    pub(crate) gap: Option<Gap>,
    coverage_changed: Option<bool>,
}

impl RetainedScope {
    fn new(
        scope: ScopeComparison,
        before: &StoredSnapshot,
        after: Option<&StoredSnapshot>,
    ) -> Self {
        let at = scope.at;
        let gap = after.and(scope.gap);
        let old = scope
            .before
            .map(|observed| ScopeFacts::new(before, at, observed));
        let new = scope
            .after
            .zip(after)
            .map(|(observed, snapshot)| ScopeFacts::new(snapshot, at, observed));
        let coverage_changed = after
            .filter(|_| matches!(gap, None | Some(Gap::IncompleteCoverage)))
            .map(|_| old != new);
        Self {
            at,
            source: at.collector.evidence_source(),
            before: old,
            after: new,
            gap,
            coverage_changed,
        }
    }

    fn absence_eligibility(&self) -> [bool; 2] {
        [&self.before, &self.after]
            .map(|side| side.as_ref().is_some_and(|facts| facts.absence_eligible))
    }
}

#[derive(Eq, PartialEq, Serialize)]
pub(crate) struct ScopeFacts {
    #[serde(flatten)]
    pub(crate) observation: ObservedScope,
    pub(crate) withheld_identities: usize,
    pub(crate) withheld_values: usize,
    pub(crate) duplicate_identities: usize,
    pub(crate) absence_eligible: bool,
}

impl ScopeFacts {
    fn new(snapshot: &StoredSnapshot, at: CollectorScope, observation: ObservedScope) -> Self {
        let outcome = &snapshot.projection.coverage[&at];
        let proven = snapshot
            .evidence
            .get(&at)
            .is_some_and(|proof| proof.proves_labels());
        let unresolved = outcome.withheld_identities != 0 || outcome.duplicate_identities != 0;
        Self {
            observation,
            withheld_identities: outcome.withheld_identities,
            withheld_values: outcome.withheld_values,
            duplicate_identities: outcome.duplicate_identities,
            absence_eligible: proven && confirms_absence(Some(outcome.status), unresolved),
        }
    }
}

#[derive(Serialize)]
pub(crate) struct RetainedRow {
    // Screening can replace the verdict and reason, but must not turn a
    // split observation into a comparison with the other population.
    #[serde(skip)]
    pub(crate) split: bool,
    pub(crate) key: LiveKey,
    pub(crate) source: &'static str,
    pub(crate) field: RetainedField,
    pub(crate) before: Option<Fact>,
    pub(crate) after: Option<Fact>,
    pub(crate) verdict: Verdict,
    pub(crate) reason: &'static str,
}

#[derive(Clone, Copy, Ord, PartialOrd, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RetainedField {
    Presence,
    Manifest,
    Versions,
    Requested,
    Origin,
    State,
    Preset,
    Local,
    InstancesWithheld,
}

#[derive(Eq, PartialEq, Serialize)]
#[serde(tag = "state", content = "value", rename_all = "kebab-case")]
pub(crate) enum Fact {
    Known(Value),
    Unknown,
    Withheld,
}

#[derive(Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub(crate) enum Value {
    Present(bool),
    Presence(PresenceKind),
    Label(SafeId),
    Versions(Vec<SafeId>),
    Requested(Requested),
    Locality(Locality),
}

impl Fact {
    fn observed<T>(field: &Field<T>, known: impl FnOnce(&T) -> Value) -> Self {
        match field {
            Field::Known(value) => Self::Known(known(value)),
            Field::Unknown => Self::Unknown,
            Field::Withheld => Self::Withheld,
        }
    }

    fn present(&self) -> bool {
        matches!(self, Self::Known(Value::Present(true)))
            || matches!(self, Self::Known(Value::Presence(kind)) if *kind != PresenceKind::Absent)
    }
}

fn retained_fields(state: Option<&LiveState>) -> Vec<(RetainedField, Fact)> {
    use RetainedField as F;
    let Some(state) = state else {
        return Vec::new();
    };
    let presence = match state {
        LiveState::Presence { presence } => Value::Presence(*presence),
        _ => Value::Present(true),
    };
    let mut fields = vec![(F::Presence, Fact::Known(presence))];
    match state {
        LiveState::Presence { .. } => {}
        LiveState::Manifest { manifest } => {
            fields.push((F::Manifest, Fact::Known(Value::Label(manifest.clone()))));
        }
        LiveState::Package {
            versions,
            requested,
            origin,
        } => {
            let requested = match requested {
                Requested::Unknown => Fact::Unknown,
                known => Fact::Known(Value::Requested(*known)),
            };
            fields.extend([
                (
                    F::Versions,
                    Fact::observed(versions, |v| Value::Versions(v.clone())),
                ),
                (F::Requested, requested),
                (
                    F::Origin,
                    Fact::observed(origin, |v| Value::Label(v.clone())),
                ),
            ]);
        }
        LiveState::Unit {
            state,
            preset,
            local,
            instances_withheld,
        } => {
            let local = match local {
                Locality::Unknown => Fact::Unknown,
                known => Fact::Known(Value::Locality(*known)),
            };
            fields.extend([
                (F::State, Fact::observed(state, |v| Value::Label(v.clone()))),
                (
                    F::Preset,
                    Fact::observed(preset, |v| Value::Label(v.clone())),
                ),
                (F::Local, local),
                (
                    F::InstancesWithheld,
                    Fact::Known(Value::Present(*instances_withheld)),
                ),
            ]);
        }
    }
    fields
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Verdict {
    Equal,
    Changed,
    Added,
    Removed,
    Unknown,
    Unaligned,
}

#[derive(Default, Serialize)]
struct RetainedCounts {
    equal: usize,
    changed: usize,
    added: usize,
    removed: usize,
    unknown: usize,
    unaligned: usize,
}

pub(super) fn retained(
    before: &StoredSnapshot,
    after: Option<&StoredSnapshot>,
) -> Result<RetainedReport, &'static str> {
    let other = after.unwrap_or(before);
    if !can_compare_retained(&before.projection, &other.projection) {
        return Err(INCOMPATIBLE);
    }
    let same_target = before.capture.target.stable_id() == other.capture.target.stable_id();
    let scopes: BTreeMap<_, _> = scope_comparisons(before, other, same_target)
        .into_iter()
        .map(|(at, scope)| (at, RetainedScope::new(scope, before, after)))
        .collect();
    let mut rows = Vec::new();
    let is_pair = after.is_some();
    let new_items = after
        .into_iter()
        .flat_map(|snapshot| &snapshot.projection.items);
    for RecordPair { key, before, after } in align_records(
        before
            .projection
            .items
            .iter()
            .map(|item| (&item.key, &item.state)),
        new_items.map(|item| (&item.key, &item.state)),
    ) {
        let at = CollectorScope {
            collector: key.collector,
            scope: key.scope,
        };
        let scope = &scopes[&at];
        let unaligned = match scope.gap {
            _ if !is_pair => Some("single-observation"),
            None | Some(Gap::IncompleteCoverage) => None,
            Some(gap) => Some(gap.label()),
        };
        push_retained_rows(
            &mut rows,
            key,
            before,
            after,
            unaligned,
            scope.absence_eligibility(),
        );
    }
    let mut counts = RetainedCounts::default();
    for row in &rows {
        match row.verdict {
            Verdict::Equal => counts.equal += 1,
            Verdict::Changed => counts.changed += 1,
            Verdict::Added => counts.added += 1,
            Verdict::Removed => counts.removed += 1,
            Verdict::Unknown => counts.unknown += 1,
            Verdict::Unaligned => counts.unaligned += 1,
        }
    }
    Ok(RetainedReport {
        schema_revision: VERSION,
        before: Observation::from(&before.capture).into_owned(),
        after: after.map(|snapshot| Observation::from(&snapshot.capture).into_owned()),
        coverage: scopes.into_values().collect(),
        rows,
        counts,
    })
}

fn push_retained_rows(
    rows: &mut Vec<RetainedRow>,
    key: &LiveKey,
    before: Option<&LiveState>,
    after: Option<&LiveState>,
    unaligned: Option<&'static str>,
    absence_eligible: [bool; 2],
) {
    let mut facts = BTreeMap::<_, [Option<Fact>; 2]>::new();
    for (side, state) in [before, after].into_iter().enumerate() {
        for (field, fact) in retained_fields(state) {
            facts.entry(field).or_default()[side] = Some(fact);
        }
    }
    for (field, [old, new]) in facts {
        let mut push = |before, after, verdict, reason| {
            rows.push(RetainedRow {
                split: unaligned.is_some(),
                key: key.clone(),
                source: key.collector.evidence_source(),
                field,
                before,
                after,
                verdict,
                reason,
            });
        };
        if let Some(reason) = unaligned {
            if old.is_some() {
                push(old, None, Verdict::Unaligned, reason);
            }
            if new.is_some() {
                push(None, new, Verdict::Unaligned, reason);
            }
        } else {
            let (verdict, reason) =
                field_verdict(field, old.as_ref(), new.as_ref(), absence_eligible);
            push(old, new, verdict, reason);
        }
    }
}

fn field_verdict(
    field: RetainedField,
    before: Option<&Fact>,
    after: Option<&Fact>,
    [before_eligible, after_eligible]: [bool; 2],
) -> (Verdict, &'static str) {
    if field == RetainedField::Presence {
        if let Some(reason) = appearance(before, after, before_eligible) {
            return (Verdict::Added, reason);
        }
        if let Some(reason) = appearance(after, before, after_eligible) {
            return (Verdict::Removed, reason);
        }
    }
    match (before, after) {
        (Some(Fact::Known(a)), Some(Fact::Known(b))) if a == b => (Verdict::Equal, "same-value"),
        (Some(Fact::Known(_)), Some(Fact::Known(_))) => (Verdict::Changed, "known-values-differ"),
        (Some(Fact::Withheld), _) | (_, Some(Fact::Withheld)) => {
            (Verdict::Unknown, "value-withheld")
        }
        (None, _) | (_, None) => (Verdict::Unknown, "observation-missing"),
        _ => (Verdict::Unknown, "value-unavailable"),
    }
}

fn appearance(
    absent: Option<&Fact>,
    present: Option<&Fact>,
    eligible: bool,
) -> Option<&'static str> {
    if !present.is_some_and(Fact::present) {
        return None;
    }
    match absent {
        Some(Fact::Known(Value::Presence(PresenceKind::Absent))) => Some("explicit-absence"),
        None if eligible => Some("complete-comparable-coverage"),
        _ => None,
    }
}

impl RetainedReport {
    pub(crate) fn render_text(&self) -> String {
        fn value<T: Serialize>(fact: &T) -> String {
            serde_json::to_string(fact).expect("screened retained facts serialize")
        }

        let mut text = format!("Observed diff (schema {})\n", self.schema_revision);
        let _ = writeln!(
            text,
            "Before: id:{} ({})",
            self.before.id, self.before.target
        );
        if let Some(after) = &self.after {
            let _ = writeln!(text, "After: id:{} ({})", after.id, after.target);
        }
        for scope in &self.coverage {
            let _ = writeln!(
                text,
                "Coverage {}/{} ({}): {} -> {}",
                scope.at.collector.name(),
                scope.at.scope.name(),
                scope.source,
                value(&scope.before),
                value(&scope.after)
            );
            if let Some(gap) = scope.gap {
                let _ = writeln!(text, "Gap: {}", gap.label());
            }
            if scope.coverage_changed == Some(true) {
                let _ = writeln!(text, "Coverage changed");
            }
        }
        for row in &self.rows {
            let _ = writeln!(
                text,
                "{}/{}/{}/{} slot {} {} ({}): {} ({}) | {} -> {}",
                row.key.collector.name(),
                row.key.scope.name(),
                row.key.class.name(),
                row.key.name.as_str(),
                value(&row.key.slot),
                value(&row.field),
                row.source,
                value(&row.verdict),
                row.reason,
                value(&row.before),
                value(&row.after)
            );
        }
        let counts = &self.counts;
        let _ = writeln!(
            text,
            "Counts: {} equal, {} changed, {} added, {} removed, {} unknown, {} unaligned",
            counts.equal,
            counts.changed,
            counts.added,
            counts.removed,
            counts.unknown,
            counts.unaligned
        );
        text
    }
}
