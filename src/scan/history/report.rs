//! List contract v1. Captures are in increasing sequence order. Explicit
//! public fields keep private evidence out of both renderings.
use super::{CollectorScope, INVALID, ScanFormat, Summary, Target, VERSION, store::Catalog};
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
