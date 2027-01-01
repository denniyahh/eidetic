use super::input::{LocalOperation, RevisionRef};
use super::resolve::{Catalog, EffectiveEntry, EntryState, ResolveReport, resolve_revision};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub(super) const PREVIEW_LIMIT: usize = 10_000;

#[derive(Serialize)]
pub(super) struct PreviewReport<'a> {
    pub pinned_parent: &'a RevisionRef,
    pub proposed_parent: &'a RevisionRef,
    pub children: Vec<ChildPreview<'a>>,
}

#[derive(Serialize)]
pub(super) struct ChildPreview<'a> {
    pub child: &'a RevisionRef,
    pub entries: Vec<PreviewEntry>,
    pub affected_targets: Vec<TargetImpact<'a>>,
}

#[derive(Serialize)]
pub(super) struct TargetImpact<'a> {
    pub target_id: &'a str,
    pub assignment: &'a RevisionRef,
    pub path: Vec<&'a RevisionRef>,
    pub requires_downstream_review: bool,
}

#[derive(Serialize)]
pub(super) struct PreviewEntry {
    pub key: String,
    pub base: PreviewState,
    pub proposed: PreviewState,
    pub local: PreviewState,
    pub candidate: Option<PreviewState>,
    pub disposition: PreviewDisposition,
    pub reason: &'static str,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(super) enum PreviewState {
    Absent,
    Omitted { origin: RevisionRef },
    Set { value: String, origin: RevisionRef },
}

impl PreviewState {
    pub(super) fn effective(entry: Option<&EffectiveEntry>) -> Self {
        match entry {
            None => Self::Absent,
            Some(entry) => match &entry.state {
                EntryState::Set { value } => Self::Set {
                    value: value.clone(),
                    origin: entry.origin.clone(),
                },
                EntryState::Omitted => Self::Omitted {
                    origin: entry.origin.clone(),
                },
            },
        }
    }

    pub(super) fn local(operation: Option<&LocalOperation>, child: &RevisionRef) -> Self {
        match operation {
            None => Self::Absent,
            Some(LocalOperation::Omit) => Self::Omitted {
                origin: child.clone(),
            },
            Some(LocalOperation::Set(value)) => Self::Set {
                value: value.clone(),
                origin: child.clone(),
            },
        }
    }

    pub(super) fn same_intent(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Absent, Self::Absent) | (Self::Omitted { .. }, Self::Omitted { .. }) => true,
            (Self::Set { value, .. }, Self::Set { value: other, .. }) => value == other,
            _ => false,
        }
    }

    fn value(&self) -> Option<&str> {
        match self {
            Self::Set { value, .. } => Some(value),
            Self::Absent | Self::Omitted { .. } => None,
        }
    }
}

impl fmt::Display for PreviewState {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absent => output.write_str("(absent)"),
            Self::Omitted { origin } => write!(output, "(omitted, origin {origin})"),
            Self::Set { value, origin } => write!(output, "{value} (origin {origin})"),
        }
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum PreviewDisposition {
    InheritedUnchanged,
    InheritProposed,
    RetainLocal,
    Agreement,
    Conflict,
}

impl PreviewDisposition {
    pub fn label(self) -> &'static str {
        match self {
            Self::InheritedUnchanged => "inherited_unchanged",
            Self::InheritProposed => "inherit_proposed",
            Self::RetainLocal => "retain_local",
            Self::Agreement => "agreement",
            Self::Conflict => "conflict",
        }
    }

    fn reason(self) -> &'static str {
        match self {
            Self::InheritedUnchanged => "parent_value_unchanged",
            Self::InheritProposed => "parent_value_changed",
            Self::RetainLocal => "local_preserved",
            Self::Agreement => "same_intent",
            Self::Conflict => "incompatible_intent",
        }
    }
}

pub(super) fn compare(
    key: &str,
    base: PreviewState,
    proposed: PreviewState,
    local: PreviewState,
    mode: Comparison,
) -> PreviewEntry {
    use PreviewDisposition::*;
    let same = |left: &PreviewState, right: &PreviewState| match mode {
        Comparison::Legacy => left.value() == right.value(),
        Comparison::FullState => left.same_intent(right),
    };
    let changed = !same(&base, &proposed);
    let (disposition, candidate) = match (&local, changed) {
        (PreviewState::Absent, false) => (InheritedUnchanged, Some(proposed.clone())),
        (PreviewState::Absent, true) => (InheritProposed, Some(proposed.clone())),
        (_, false) => (RetainLocal, Some(local.clone())),
        (_, true) if same(&local, &proposed) => (Agreement, Some(local.clone())),
        (_, true) => (Conflict, None),
    };
    PreviewEntry {
        key: key.to_owned(),
        base,
        proposed,
        local,
        candidate,
        disposition,
        reason: disposition.reason(),
    }
}

#[derive(Clone, Copy)]
pub(super) enum Comparison {
    Legacy,
    FullState,
}

pub(super) fn charge(remaining: &mut usize, units: usize) -> Result<(), &'static str> {
    *remaining = remaining
        .checked_sub(units)
        .ok_or("profiles.preview-too-large")?;
    Ok(())
}

pub(super) fn preview_report<'a>(
    catalog: &'a Catalog,
    pinned: &'a RevisionRef,
    proposed: &'a RevisionRef,
) -> Result<PreviewReport<'a>, &'static str> {
    let proposed_ancestry = catalog.ancestry(proposed)?;
    if !catalog.revisions.contains_key(pinned) {
        return Err("profiles.unknown-revision");
    }
    let mut report = PreviewReport {
        pinned_parent: pinned,
        proposed_parent: proposed,
        children: Vec::new(),
    };
    if pinned == proposed {
        return Ok(report);
    }

    let children: BTreeMap<_, _> = catalog
        .revisions
        .iter()
        .filter(|(_, revision)| revision.parent.as_ref() == Some(pinned))
        .collect();
    if proposed_ancestry
        .into_iter()
        .any(|revision| children.contains_key(revision))
    {
        return Err("profiles.preview-cycle");
    }
    if children.is_empty() {
        return Ok(report);
    }

    let base = resolve_revision(catalog, pinned)?;
    let proposal = resolve_revision(catalog, proposed)?;
    let mut remaining = PREVIEW_LIMIT;
    report.children = preview_updates(
        children.into_iter(),
        &base,
        &proposal,
        Comparison::Legacy,
        &mut remaining,
    )?;
    add_target_impact(catalog, &mut report.children, &mut remaining)?;
    Ok(report)
}

pub(super) fn preview_updates<'a>(
    children: impl Iterator<Item = (&'a RevisionRef, &'a super::input::ProfileRevision)>,
    base: &ResolveReport,
    proposal: &ResolveReport,
    mode: Comparison,
    remaining: &mut usize,
) -> Result<Vec<ChildPreview<'a>>, &'static str> {
    let base: BTreeMap<_, _> = base
        .entries
        .iter()
        .map(|entry| (entry.key.as_str(), entry))
        .collect();
    let proposal: BTreeMap<_, _> = proposal
        .entries
        .iter()
        .map(|entry| (entry.key.as_str(), entry))
        .collect();
    let parent_keys: BTreeSet<_> = base.keys().chain(proposal.keys()).copied().collect();
    let mut previews = Vec::new();
    for (child, revision) in children {
        let local: BTreeMap<_, _> = revision
            .entries
            .iter()
            .map(|entry| (entry.key.as_str(), &entry.operation))
            .collect();
        let extras = local
            .keys()
            .filter(|key| !parent_keys.contains(*key))
            .count();
        charge(remaining, parent_keys.len())?;
        charge(remaining, extras)?;
        let local_keys: BTreeSet<_> = local.keys().copied().collect();
        let entries = parent_keys
            .union(&local_keys)
            .map(|key| {
                compare(
                    key,
                    PreviewState::effective(base.get(key).copied()),
                    PreviewState::effective(proposal.get(key).copied()),
                    PreviewState::local(local.get(key).copied(), child),
                    mode,
                )
            })
            .collect();
        previews.push(ChildPreview {
            child,
            entries,
            affected_targets: Vec::new(),
        });
    }
    Ok(previews)
}

pub(super) fn descendant_index(catalog: &Catalog) -> BTreeMap<&RevisionRef, Vec<&RevisionRef>> {
    let mut descendants = BTreeMap::<_, Vec<_>>::new();
    for (revision, profile) in &catalog.revisions {
        if let Some(parent) = &profile.parent {
            descendants.entry(parent).or_default().push(revision);
        }
    }
    descendants
}

fn add_target_impact<'a>(
    catalog: &'a Catalog,
    children: &mut [ChildPreview<'a>],
    remaining: &mut usize,
) -> Result<(), &'static str> {
    if catalog.targets.is_empty() {
        return Ok(());
    }
    let descendants = descendant_index(catalog);

    // Each selected child has the same immediate parent, so the ancestry
    // validation guarantees their descendant trees are disjoint.
    let mut impact = BTreeMap::new();
    let mut pending: Vec<_> = children
        .iter()
        .enumerate()
        .map(|(index, child)| (child.child, index, 1_usize))
        .collect();
    while let Some((revision, index, length)) = pending.pop() {
        impact.insert(revision, (index, length));
        if let Some(next) = descendants.get(revision) {
            let next_length = length.checked_add(1).ok_or("profiles.preview-too-large")?;
            pending.extend(next.iter().map(|&child| (child, index, next_length)));
        }
    }

    for target in catalog.targets.values() {
        let Some(&(index, length)) = impact.get(&target.assignment) else {
            continue;
        };
        charge(remaining, length)?;
        let child = &mut children[index];
        let path = std::iter::successors(Some(&target.assignment), |revision| {
            catalog.revisions[*revision].parent.as_ref()
        })
        .take(length)
        .collect();
        child.affected_targets.push(TargetImpact {
            target_id: &target.target_id,
            assignment: &target.assignment,
            path,
            requires_downstream_review: length > 1,
        });
    }
    Ok(())
}
