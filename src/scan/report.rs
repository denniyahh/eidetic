//! One report value with a text and a JSON form.
//!
//! It is built only from the safe projection and typed reasons, never from collector output.
//! Integration tests compile this file by path, so shared names come from `super`.

use super::{
    Collector, CollectorScope, CoverageReason, CoverageStatus, ItemClass, LiveScope, LiveState,
    SafeId, ScanProjection,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

#[derive(Serialize)]
pub(super) struct Report<'a> {
    schema_revision: u8,
    stability: &'static str,
    contract: ContractVersions,
    captured_at: u64,
    incomplete: bool,
    pub(super) digest: String,
    pub(super) summary: Summary,
    pub(super) coverage: Vec<CoverageRow>,
    items: Vec<ItemRow<'a>>,
}

#[derive(Serialize)]
struct ContractVersions {
    representation_version: u16,
    normalization_version: u16,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Summary {
    pub(super) items: usize,
    pub(super) withheld: usize,
    pub(super) complete: usize,
    pub(super) partial: usize,
    pub(super) unsupported: usize,
    pub(super) excluded: usize,
    pub(super) failed: usize,
}

#[derive(Serialize)]
pub(super) struct CoverageRow {
    collector: Collector,
    scope: LiveScope,
    source: &'static str,
    status: &'static str,
    pub(super) reasons: BTreeSet<CoverageReason>,
    items: usize,
    withheld: usize,
    exclude: String,
}

impl CoverageRow {
    /// Writes each reason with its hint.
    fn write_reasons(&self, text: &mut String) -> std::fmt::Result {
        for (index, reason) in self.reasons.iter().enumerate() {
            let separator = if index == 0 { "" } else { ", " };
            write!(text, "{separator}{}", reason.label())?;
            if let Some(hint) = reason.hint() {
                write!(text, " ({hint})")?;
            }
        }
        Ok(())
    }
}

#[derive(Serialize)]
struct ItemRow<'a> {
    collector: Collector,
    scope: LiveScope,
    source: &'static str,
    class: ItemClass,
    name: &'a SafeId,
    slot: Option<&'a SafeId>,
    state: &'a LiveState,
    #[serde(skip_serializing_if = "Option::is_none")]
    exclude: Option<String>,
}

impl<'a> Report<'a> {
    pub(super) fn new(
        projection: &'a ScanProjection,
        reasons: &BTreeMap<CollectorScope, BTreeSet<CoverageReason>>,
    ) -> Self {
        let items: Vec<_> = projection
            .items
            .iter()
            .map(|item| ItemRow {
                collector: item.key.collector,
                scope: item.key.scope,
                source: item.key.collector.evidence_source(),
                class: item.key.class,
                name: &item.key.name,
                slot: item.key.slot.as_ref(),
                state: &item.state,
                exclude: (item.key.class == ItemClass::Unclassified)
                    .then(|| format!("--exclude {}", item.key.collector.name())),
            })
            .collect();
        let mut summary = Summary {
            items: items.len(),
            ..Summary::default()
        };
        let mut coverage = Vec::with_capacity(projection.coverage.len());
        for (at, outcome) in &projection.coverage {
            let CollectorScope { collector, scope } = *at;
            let (status, total) = match outcome.status {
                CoverageStatus::Complete => ("complete", &mut summary.complete),
                CoverageStatus::Partial => ("partial", &mut summary.partial),
                CoverageStatus::Unsupported => ("unsupported", &mut summary.unsupported),
                CoverageStatus::Excluded => ("excluded", &mut summary.excluded),
                // A scope that no collector declared was not read.
                CoverageStatus::Failed | CoverageStatus::Unavailable => {
                    ("failed", &mut summary.failed)
                }
            };
            *total += 1;
            let withheld = outcome.withheld_identities + outcome.withheld_values;
            summary.withheld += withheld;
            let mut reasons = reasons.get(at).cloned().unwrap_or_default();
            for (count, reason) in [
                (
                    outcome.withheld_identities,
                    CoverageReason::IdentifierWithheld,
                ),
                (outcome.withheld_values, CoverageReason::ValueWithheld),
                (
                    outcome.duplicate_identities,
                    CoverageReason::DuplicateIdentity,
                ),
            ] {
                if count > 0 {
                    reasons.insert(reason);
                }
            }
            // A partial or failed row always says why.
            if outcome.status == CoverageStatus::Unavailable
                || (reasons.is_empty() && matches!(status, "partial" | "failed"))
            {
                reasons.insert(CoverageReason::CollectorError);
            }
            coverage.push(CoverageRow {
                collector,
                scope,
                source: collector.evidence_source(),
                status,
                reasons,
                items: items
                    .iter()
                    .filter(|item| item.collector == collector && item.scope == scope)
                    .count(),
                withheld,
                exclude: format!("--exclude {}/{}", collector.name(), scope.name()),
            });
        }
        Self {
            schema_revision: 1,
            stability: "provisional",
            contract: ContractVersions {
                representation_version: projection.representation_version,
                normalization_version: projection.normalization_version,
            },
            captured_at: projection.captured_at,
            incomplete: summary.partial + summary.failed > 0,
            digest: projection
                .digest
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect(),
            summary,
            coverage,
            items,
        }
    }

    pub(super) fn json(&self) -> Result<String, &'static str> {
        let mut json = serde_json::to_string(self).map_err(|_| "scan.output-error")?;
        json.push('\n');
        Ok(json)
    }

    pub(super) fn text(&self) -> String {
        let mut text = String::new();
        self.write_text(&mut text)
            .expect("writing to String is infallible");
        text
    }

    fn write_text(&self, text: &mut String) -> std::fmt::Result {
        let Summary {
            complete,
            partial,
            unsupported,
            excluded,
            failed,
            ..
        } = self.summary;
        writeln!(
            text,
            "Eidetic scan (schema {}, {})",
            self.schema_revision, self.stability
        )?;
        writeln!(
            text,
            "{}: {complete} complete, {partial} partial, {unsupported} unsupported, {excluded} excluded, {failed} failed",
            if self.incomplete {
                "Incomplete"
            } else {
                "Complete"
            },
        )?;
        // What is missing comes first, so a long report does not hide it.
        for row in &self.coverage {
            if matches!(row.status, "partial" | "failed") {
                write!(
                    text,
                    "  {} {} {}: ",
                    row.collector.name(),
                    row.scope.name(),
                    row.status
                )?;
                row.write_reasons(text)?;
                writeln!(text)?;
            }
        }
        writeln!(text, "Digest: {}", self.digest)?;
        writeln!(text, "\nCoverage")?;
        for row in &self.coverage {
            write!(
                text,
                "  {} {} {}, {} items",
                row.collector.name(),
                row.scope.name(),
                row.status,
                row.items
            )?;
            if row.withheld > 0 {
                write!(text, ", {} withheld", row.withheld)?;
            }
            write!(text, ", source {}", row.source)?;
            if !row.reasons.is_empty() {
                write!(text, ", reasons: ")?;
                row.write_reasons(text)?;
            }
            writeln!(text)?;
        }
        writeln!(text, "\nItems ({})", self.summary.items)?;
        for row in &self.items {
            write!(
                text,
                "  {} {} {} {}",
                row.collector.name(),
                row.scope.name(),
                row.class.name(),
                row.name.as_str()
            )?;
            if let Some(slot) = row.slot {
                write!(text, " [{}]", slot.as_str())?;
            }
            write!(text, ": {}", row.state.describe())?;
            if let Some(hint) = &row.exclude {
                write!(text, " (exclude with {hint})")?;
            }
            writeln!(text)?;
        }
        Ok(())
    }
}
