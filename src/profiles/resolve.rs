use super::input::{
    Declaration, HistoryRecord, LocalOperation, ProfileRevision, RevisionRef, TargetKind,
    TargetRecord,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const UNKNOWN_REVISION: &str = "profiles.unknown-revision";

pub(super) struct Catalog {
    pub revisions: BTreeMap<RevisionRef, ProfileRevision>,
    pub targets: BTreeMap<String, TargetRecord>,
}

impl Catalog {
    pub fn new(declaration: Declaration) -> Result<Self, &'static str> {
        let mut revisions = BTreeMap::new();
        for profile in declaration.profiles {
            if revisions.insert(profile.reference(), profile).is_some() {
                return Err("profiles.duplicate-revision");
            }
        }
        let mut targets = BTreeMap::new();
        for target in declaration.targets {
            if targets.insert(target.target_id.clone(), target).is_some() {
                return Err("profiles.duplicate-target");
            }
        }
        let catalog = Self { revisions, targets };
        catalog.validate_ancestry()?;
        for target in catalog.targets.values() {
            let pins = std::iter::once(&target.assignment)
                .chain(target.history.iter().map(|record| &record.revision));
            for pin in pins {
                if !catalog.revisions.contains_key(pin) {
                    return Err(UNKNOWN_REVISION);
                }
            }
        }
        Ok(catalog)
    }

    fn validate_ancestry(&self) -> Result<(), &'static str> {
        let mut complete = BTreeSet::new();
        for start in self.revisions.keys() {
            let mut active = BTreeSet::new();
            let mut current = Some(start);
            while let Some(revision) = current {
                if complete.contains(revision) {
                    break;
                }
                if !active.insert(revision) {
                    return Err("profiles.cycle");
                }
                current = self
                    .revisions
                    .get(revision)
                    .ok_or(UNKNOWN_REVISION)?
                    .parent
                    .as_ref();
            }
            complete.extend(active);
        }
        Ok(())
    }

    pub fn ancestry<'a>(
        &'a self,
        revision: &'a RevisionRef,
    ) -> Result<Vec<&'a RevisionRef>, &'static str> {
        let mut path = Vec::new();
        let mut current = Some(revision);
        while let Some(revision) = current {
            let (reference, profile) = self
                .revisions
                .get_key_value(revision)
                .ok_or(UNKNOWN_REVISION)?;
            path.push(reference);
            current = profile.parent.as_ref();
        }
        Ok(path)
    }
}

#[derive(Serialize)]
pub(super) struct TargetMetadata<'a> {
    pub target_id: &'a str,
    pub kind: TargetKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<&'a str>,
}

#[derive(Serialize)]
pub(super) struct TargetReport<'a> {
    pub target: TargetMetadata<'a>,
    pub assignment: &'a RevisionRef,
    pub history: &'a [HistoryRecord],
    pub intent: ResolveReport,
}

pub(super) fn resolve_target<'a>(
    catalog: &'a Catalog,
    target_id: &str,
) -> Result<TargetReport<'a>, &'static str> {
    let target = catalog
        .targets
        .get(target_id)
        .ok_or("profiles.unknown-target")?;
    Ok(TargetReport {
        target: TargetMetadata {
            target_id: &target.target_id,
            kind: target.kind,
            label: target.label.as_deref(),
        },
        assignment: &target.assignment,
        history: &target.history,
        intent: resolve_revision(catalog, &target.assignment)?,
    })
}

#[derive(Clone, Serialize)]
pub(super) struct EffectiveEntry {
    pub key: String,
    #[serde(flatten)]
    pub state: EntryState,
    pub origin: RevisionRef,
}

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(super) enum EntryState {
    Set { value: String },
    Omitted,
}

#[derive(Serialize)]
pub(super) struct ResolveReport {
    pub revision: RevisionRef,
    pub entries: Vec<EffectiveEntry>,
}

pub(super) fn resolve_revision(
    catalog: &Catalog,
    revision: &RevisionRef,
) -> Result<ResolveReport, &'static str> {
    let ancestry = catalog.ancestry(revision)?;
    let mut effective = BTreeMap::new();
    for origin in ancestry.into_iter().rev() {
        for entry in &catalog.revisions[origin].entries {
            effective.insert(&entry.key, (&entry.operation, origin));
        }
    }
    let entries = effective
        .into_iter()
        .map(|(key, (operation, origin))| {
            let state = match operation {
                LocalOperation::Set(value) => EntryState::Set {
                    value: value.clone(),
                },
                LocalOperation::Omit => EntryState::Omitted,
            };
            EffectiveEntry {
                key: key.clone(),
                state,
                origin: origin.clone(),
            }
        })
        .collect();
    Ok(ResolveReport {
        revision: revision.clone(),
        entries,
    })
}
