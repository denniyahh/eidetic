//! Checked in-memory installation identity for the demonstration.

use super::classification::{Row, classify, safe_token};
use super::{Batch, Evidence, Sample, Scope};
use serde::Serialize;
use std::collections::BTreeSet;
use std::fmt::{self, Display, Write as _};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct ComponentId {
    class: &'static str,
    name: String,
}

impl Display for ComponentId {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{}/{}", self.class, self.name)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct TargetId(&'static str);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct ProviderId(&'static str);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct SlotId(&'static str);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum ScopeId {
    System,
}

impl Display for ScopeId {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System => output.write_str("system"),
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct InstallationKey {
    component: ComponentId,
    target: TargetId,
    scope: ScopeId,
    provider: ProviderId,
    slot: SlotId,
}

impl Display for InstallationKey {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "{}@{}/{}/{}/{}",
            self.component, self.target.0, self.scope, self.provider.0, self.slot.0
        )
    }
}

#[derive(Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct ReportRow {
    batch: &'static str,
    installation_key: Option<InstallationKey>,
    #[serde(flatten)]
    row: Row,
    component_id: ComponentId,
    version: Evidence<&'static str>,
    content_hash: Evidence<&'static str>,
    captured_at: Evidence<u64>,
}

impl ReportRow {
    pub(super) fn write_text(&self, output: &mut String) -> fmt::Result {
        self.row.write_text(output)?;
        write!(
            output,
            " | batch={} | component={} | version={} | content_hash={} | captured_at={} | installation=",
            self.batch, self.component_id, self.version, self.content_hash, self.captured_at,
        )?;
        match &self.installation_key {
            Some(key) => write!(output, "{key}"),
            None => output.write_str("unresolved"),
        }
    }
}

fn checked_id(raw: &str) -> Result<&str, &'static str> {
    safe_token(raw)
        .then_some(raw)
        .ok_or("taxonomy.invalid-identity")
}

fn checked_evidence(raw: Evidence<&str>) -> Result<Option<&str>, &'static str> {
    match raw {
        Evidence::Observed(value) => checked_id(value).map(Some),
        Evidence::Unknown | Evidence::KnownAbsent => Ok(None),
    }
}

fn checked_scope(scope: Evidence<Scope>) -> Option<ScopeId> {
    match scope {
        Evidence::Observed(Scope::System) => Some(ScopeId::System),
        Evidence::Unknown | Evidence::KnownAbsent => None,
    }
}

fn checked_row(
    batch: &'static str,
    target: Option<TargetId>,
    sample: Sample,
) -> Result<ReportRow, &'static str> {
    let row = classify(sample.observation)?;
    let component_id = ComponentId {
        class: row.class,
        name: row.name.clone(),
    };
    let scope = checked_scope(row.dimensions.scope);
    let slot = checked_evidence(sample.slot)?.map(SlotId);
    checked_evidence(sample.version)?;
    checked_evidence(sample.content_hash)?;
    let installation_key = match (target, scope, slot) {
        (Some(target), Some(scope), Some(slot)) => Some(InstallationKey {
            component: component_id.clone(),
            target,
            scope,
            provider: ProviderId(checked_id(row.source)?),
            slot,
        }),
        _ => None,
    };
    Ok(ReportRow {
        batch,
        installation_key,
        row,
        component_id,
        version: sample.version,
        content_hash: sample.content_hash,
        captured_at: sample.captured_at,
    })
}

pub(super) fn index_batch(batch: Batch) -> Result<Vec<ReportRow>, &'static str> {
    checked_id(batch.id)?;
    let target = checked_evidence(batch.target)?.map(TargetId);
    let mut keys = BTreeSet::new();
    let mut rows = Vec::with_capacity(batch.samples.len());
    for sample in batch.samples {
        let row = checked_row(batch.id, target, sample)?;
        if let Some(key) = &row.installation_key
            && !keys.insert(key.clone())
        {
            return Err("taxonomy.duplicate-installation");
        }
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taxonomy::{Evidence::Observed, fixtures};

    fn viewer() -> Sample {
        let [before, _] = fixtures::batches();
        before.samples[0]
    }

    #[test]
    fn changing_and_restoring_each_mutable_field_preserves_identity() {
        let sample = viewer();
        let row =
            |sample| checked_row("before", Some(TargetId("fedora-workstation")), sample).unwrap();
        let baseline = row(sample);
        let mut variant = Sample {
            version: Observed("2.0.0"),
            content_hash: Observed("fixture-changed"),
            captured_at: Observed(99),
            ..sample
        };
        variant.observation.dimensions.utilization = Observed(5);
        type CopyField = fn(&mut Sample, Sample);
        let variants: [(&str, CopyField); 4] = [
            ("version", |to, from| to.version = from.version),
            ("content_hash", |to, from| {
                to.content_hash = from.content_hash
            }),
            ("captured_at", |to, from| to.captured_at = from.captured_at),
            ("utilization", |to, from| {
                to.observation.dimensions.utilization = from.observation.dimensions.utilization
            }),
        ];
        let baseline_value = serde_json::to_value(&baseline).unwrap();
        for (field, copy_field) in variants {
            let mut input = sample;
            copy_field(&mut input, variant);
            let changed = row(input);
            assert_eq!(
                changed.installation_key, baseline.installation_key,
                "{field}"
            );
            assert_ne!(
                serde_json::to_value(&changed).unwrap()[field],
                baseline_value[field]
            );
            copy_field(&mut input, sample);
            assert_eq!(serde_json::to_value(row(input)).unwrap(), baseline_value);
        }
    }

    #[test]
    fn logical_component_is_independent_of_target() {
        let sample = viewer();
        let before = checked_row("before", Some(TargetId("fedora-workstation")), sample).unwrap();
        let other_target =
            checked_row("before", Some(TargetId("another-workstation")), sample).unwrap();
        assert_eq!(before.component_id, other_target.component_id);
        assert_ne!(before.installation_key, other_target.installation_key);

        let mut renamed = sample;
        renamed.observation.name =
            crate::taxonomy::classification::InputToken::Synthetic("org.example.Other");
        let renamed = checked_row("before", Some(TargetId("fedora-workstation")), renamed).unwrap();
        assert_ne!(renamed.component_id, before.component_id);
        assert_ne!(renamed.installation_key, before.installation_key);
    }
}
