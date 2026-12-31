//! List contract v1. Captures are in increasing sequence order. Explicit
//! public fields keep private evidence out of both renderings.
use super::{
    CollectorScope, CoverageStatus, INVALID, ScanFormat, Summary, Target, VERSION,
    compare::{Comparison, Observation, ObservedScope},
    store::Catalog,
};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Serialize)]
pub(super) struct Listing<'a> {
    schema_revision: u16,
    captures: Vec<Row<'a>>,
    baselines: Vec<Named<'a>>,
    last_complete: Vec<Complete<'a>>,
}

impl Comparison<'_> {
    pub(super) fn render(&self, format: ScanFormat) -> Result<String, &'static str> {
        if matches!(format, ScanFormat::Json) {
            return Ok(serde_json::to_string(self).map_err(|_| "history.output-error")? + "\n");
        }
        self.text().map_err(|_| "history.output-error")
    }

    fn text(&self) -> Result<String, std::fmt::Error> {
        let mut text = String::new();
        observation_line(&mut text, "Before", &self.before)?;
        observation_line(&mut text, "After", &self.after)?;
        writeln!(text, "Coverage: {}", self.coverage.len())?;
        for scope in &self.coverage {
            write!(
                text,
                "  {}/{}",
                scope.at.collector.name(),
                scope.at.scope.name()
            )?;
            scope_status(&mut text, "before", scope.before.as_ref())?;
            scope_status(&mut text, "after", scope.after.as_ref())?;
            if let Some(gap) = scope.gap {
                write!(text, " gap={}", gap.label())?;
            }
            text.push('\n');
        }
        writeln!(text, "Changes: {}", self.changes.len())?;
        for change in &self.changes {
            write!(
                text,
                "  {} {}/{} {} {}",
                change.kind.label(),
                change.at.collector.name(),
                change.at.scope.name(),
                change.class.name(),
                change.name.as_str(),
            )?;
            if let Some(slot) = change.slot {
                write!(text, " [{}]", slot.as_str())?;
            }
            writeln!(text, " source={} reason={}", change.source, change.reason)?;
            if let Some(state) = change.before {
                writeln!(text, "    before: {}", state.describe())?;
            }
            if let Some(state) = change.after {
                writeln!(text, "    after: {}", state.describe())?;
            }
            if !change.changed_fields.is_empty() {
                writeln!(
                    text,
                    "    changed-fields: {}",
                    change.changed_fields.join(", ")
                )?;
            }
            if !change.uncertain_fields.is_empty() {
                writeln!(
                    text,
                    "    uncertain-fields: {}",
                    change.uncertain_fields.join(", ")
                )?;
            }
        }
        Ok(text)
    }
}

fn observation_line(
    text: &mut String,
    side: &str,
    observation: &Observation<'_>,
) -> std::fmt::Result {
    writeln!(
        text,
        "{side} id:{} captured_at={} target={} representation={} normalization={}",
        observation.id,
        observation.captured_at,
        observation.target,
        observation.representation_version,
        observation.normalization_version,
    )
}

fn scope_status(text: &mut String, side: &str, scope: Option<&ObservedScope>) -> std::fmt::Result {
    let Some(scope) = scope else {
        return write!(text, " {side}=missing");
    };
    let label = match scope.status {
        CoverageStatus::Complete => "complete",
        CoverageStatus::Excluded => "excluded",
        CoverageStatus::Failed => "failed",
        CoverageStatus::Partial => "partial",
        CoverageStatus::Unsupported => "unsupported",
        CoverageStatus::Unavailable => "unavailable",
    };
    write!(text, " {side}={label}")?;
    if !scope.reasons.is_empty() {
        write!(text, "[")?;
        for (index, reason) in scope.reasons.iter().enumerate() {
            if index > 0 {
                write!(text, ", ")?;
            }
            write!(text, "{}", reason.label())?;
        }
        write!(text, "]")?;
    }
    Ok(())
}

#[derive(Serialize)]
struct Row<'a> {
    id: &'a str,
    reference: String,
    sequence: u64,
    captured_at: u64,
    target: &'a Target,
    digest: &'a str,
    summary: &'a Summary,
}

#[derive(Serialize)]
struct Named<'a> {
    name: &'a str,
    reference: String,
    id: &'a str,
}

#[derive(Serialize)]
struct Complete<'a> {
    reference: String,
    target: &'a Target,
    #[serde(flatten)]
    at: CollectorScope,
}

impl<'a> Listing<'a> {
    pub(super) fn new(catalog: &'a Catalog) -> Result<Self, &'static str> {
        let captures = catalog
            .captures
            .iter()
            .map(|c| Row {
                id: &c.id,
                reference: format!("id:{}", c.id),
                sequence: c.sequence,
                captured_at: c.captured_at,
                target: &c.target,
                digest: &c.digest,
                summary: &c.summary,
            })
            .collect();
        let targets: BTreeMap<_, _> = catalog
            .captures
            .iter()
            .map(|entry| (entry.id.as_str(), &entry.target))
            .collect();
        let last_complete = catalog
            .last_complete
            .iter()
            .map(|entry| {
                Ok(Complete {
                    reference: format!("id:{}", entry.id),
                    target: *targets.get(entry.id.as_str()).ok_or(INVALID)?,
                    at: entry.at,
                })
            })
            .collect::<Result<_, &'static str>>()?;
        Ok(Self {
            schema_revision: VERSION,
            captures,
            baselines: catalog
                .baselines
                .iter()
                .map(|entry| Named {
                    name: &entry.name,
                    reference: format!("baseline:{}", entry.name),
                    id: &entry.id,
                })
                .collect(),
            last_complete,
        })
    }

    pub(super) fn render(&self, format: ScanFormat) -> Result<String, &'static str> {
        if matches!(format, ScanFormat::Json) {
            return Ok(serde_json::to_string(self).map_err(|_| "history.output-error")? + "\n");
        }
        let mut text = format!("Saved captures: {}\n", self.captures.len());
        for row in &self.captures {
            let s = row.summary;
            writeln!(
                text,
                "#{} {} captured_at={} target={} digest={}",
                row.sequence, row.reference, row.captured_at, row.target, row.digest
            )
            .expect("writing to String is infallible");
            writeln!(text, "  items={} withheld={} complete={} partial={} failed={} unsupported={} excluded={}",
                s.items, s.withheld, s.complete, s.partial, s.failed, s.unsupported, s.excluded)
                .expect("writing to String is infallible");
        }
        for named in &self.baselines {
            writeln!(text, "{} id:{}", named.reference, named.id)
                .expect("writing to String is infallible");
        }
        for complete in &self.last_complete {
            writeln!(
                text,
                "Last complete {}/{} target={} {}",
                complete.at.collector.name(),
                complete.at.scope.name(),
                complete.target,
                complete.reference
            )
            .expect("writing to String is infallible");
        }
        Ok(text)
    }
}
