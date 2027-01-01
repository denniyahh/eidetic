use super::super::input::{LocalOperation, RevisionRef};
use super::super::preview::{self, Comparison, PreviewState, charge};
use super::super::resolve::{Catalog, EffectiveEntry, EntryState, ResolveReport};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;

#[derive(Serialize)]
pub(super) struct Impact {
    proposed_parent: RevisionRef,
    descendants: Vec<DescendantImpact>,
    targets: Vec<TargetImpact>,
}

#[derive(Clone, Serialize)]
struct Effect {
    disposition: &'static str,
    current: PreviewState,
    candidate: Option<PreviewState>,
    origin_only: bool,
}

#[derive(Serialize)]
struct DescendantImpact {
    revision: RevisionRef,
    path: Vec<RevisionRef>,
    local: PreviewState,
    parent_before: PreviewState,
    parent_after: Option<PreviewState>,
    #[serde(flatten)]
    effect: Effect,
}

#[derive(Serialize)]
struct TargetImpact {
    target_id: String,
    assignment: RevisionRef,
    path: Vec<RevisionRef>,
    #[serde(flatten)]
    effect: Effect,
}

/// Resolve from most specific to least specific and charge before scanning or
/// inserting entries. The catalog has already validated every parent link.
pub(super) fn resolve(
    catalog: &Catalog,
    revision: &RevisionRef,
    remaining: &mut usize,
) -> Result<ResolveReport, &'static str> {
    let mut values = BTreeMap::new();
    let mut next = Some(revision);
    while let Some(pin) = next {
        let profile = catalog
            .revisions
            .get(pin)
            .ok_or("profiles.unknown-revision")?;
        charge(remaining, 1 + profile.entries.len())?;
        for entry in &profile.entries {
            values.entry(&entry.key).or_insert((&entry.operation, pin));
        }
        next = profile.parent.as_ref();
    }
    let entries = values
        .into_iter()
        .map(|(key, (operation, origin))| EffectiveEntry {
            key: key.clone(),
            state: match operation {
                LocalOperation::Set(value) => EntryState::Set {
                    value: value.clone(),
                },
                LocalOperation::Omit => EntryState::Omitted,
            },
            origin: origin.clone(),
        })
        .collect();
    Ok(ResolveReport {
        revision: revision.clone(),
        entries,
    })
}

pub(super) fn analyze(
    catalog: &Catalog,
    base: &ResolveReport,
    proposal: &ResolveReport,
    key: &str,
    remaining: &mut usize,
) -> Result<Impact, &'static str> {
    let state = |report: &ResolveReport| {
        PreviewState::effective(report.entries.iter().find(|entry| entry.key == key))
    };
    let root = &base.revision;
    let children = preview::descendant_index(catalog);
    let links = |parent: &RevisionRef| children.get(parent).into_iter().flatten().copied();
    let immediate = preview::preview_updates(
        links(root).map(|child| (child, &catalog.revisions[child])),
        base,
        proposal,
        Comparison::FullState,
        remaining,
    )?;
    let mut immediate_entries: BTreeMap<_, _> = immediate
        .into_iter()
        .filter_map(|child| {
            let entry = child.entries.into_iter().find(|entry| entry.key == key)?;
            Some((child.child, entry))
        })
        .collect();

    let mut impact = Impact {
        proposed_parent: proposal.revision.clone(),
        descendants: Vec::new(),
        targets: Vec::new(),
    };
    let mut effects = BTreeMap::from([(
        root,
        (
            1usize,
            Effect::new("direct", state(base), Some(state(proposal))),
        ),
    )]);
    let mut pending = vec![root];
    while let Some(parent) = pending.pop() {
        let (length, previous) = effects[parent].clone();
        for child in links(parent).rev() {
            let child_length = length + 1;
            charge(remaining, child_length)?;
            let entries = &catalog.revisions[child].entries;
            // The shared immediate-child evaluation already charged these entries.
            let immediate_entry = immediate_entries.remove(child);
            if parent != root {
                charge(remaining, entries.len())?;
            }
            let local = PreviewState::local(
                entries
                    .iter()
                    .find(|entry| entry.key == key)
                    .map(|entry| &entry.operation),
                child,
            );
            let current = if local == PreviewState::Absent {
                previous.current.clone()
            } else {
                local.clone()
            };
            let effect = match &previous.candidate {
                None => Effect::new("blocked", current, None),
                Some(proposed) => {
                    let entry = immediate_entry.unwrap_or_else(|| {
                        preview::compare(
                            key,
                            previous.current.clone(),
                            proposed.clone(),
                            local.clone(),
                            Comparison::FullState,
                        )
                    });
                    Effect::new(entry.disposition.label(), current, entry.candidate)
                }
            };
            impact.descendants.push(DescendantImpact {
                revision: child.clone(),
                path: path(catalog, child, child_length),
                local,
                parent_before: previous.current.clone(),
                parent_after: previous.candidate.clone(),
                effect: effect.clone(),
            });
            effects.insert(child, (child_length, effect));
            pending.push(child);
        }
    }
    impact
        .descendants
        .sort_by(|left, right| left.revision.cmp(&right.revision));

    for target in catalog.targets.values() {
        if let Some((length, effect)) = effects.get(&target.assignment) {
            charge(remaining, *length)?;
            impact.targets.push(TargetImpact {
                target_id: target.target_id.clone(),
                assignment: target.assignment.clone(),
                path: path(catalog, &target.assignment, *length),
                effect: effect.clone(),
            });
        }
    }
    Ok(impact)
}

fn path(catalog: &Catalog, leaf: &RevisionRef, length: usize) -> Vec<RevisionRef> {
    let mut path: Vec<_> =
        std::iter::successors(Some(leaf), |pin| catalog.revisions[*pin].parent.as_ref())
            .take(length)
            .cloned()
            .collect();
    path.reverse();
    path
}

impl Effect {
    fn new(
        disposition: &'static str,
        current: PreviewState,
        candidate: Option<PreviewState>,
    ) -> Self {
        let origin_only = candidate
            .as_ref()
            .is_some_and(|proposed| proposed != &current && proposed.same_intent(&current));
        Self {
            disposition,
            current,
            candidate,
            origin_only,
        }
    }

    fn render(&self, text: &mut String, label: &str, path: &[RevisionRef]) {
        let _ = write!(text, "  {label} [{}]", self.disposition);
        for pin in path {
            let _ = write!(text, " / {pin}");
        }
        let _ = write!(text, ": current {}", self.current);
        if let Some(candidate) = &self.candidate {
            let _ = write!(text, " -> {candidate}");
        }
        if self.origin_only {
            text.push_str(" (origin only)");
        }
        text.push('\n');
    }
}

impl Impact {
    pub(super) fn render_text(&self, text: &mut String) {
        let _ = writeln!(text, "Hypothetical advances to {}:", self.proposed_parent);
        for item in &self.descendants {
            item.effect
                .render(text, &format!("revision {}", item.revision), &item.path);
            if let Some(proposed) = &item.parent_after
                && item.effect.candidate.is_none()
            {
                let _ = writeln!(
                    text,
                    "    parent {} -> {proposed}, local {}",
                    item.parent_before, item.local
                );
            }
        }
        for item in &self.targets {
            item.effect.render(
                text,
                &format!("target {} (assigned {})", item.target_id, item.assignment),
                &item.path,
            );
        }
    }
}
