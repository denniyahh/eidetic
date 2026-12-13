//! Read-only demonstration using embedded synthetic observations.

mod classification;
mod fixtures;
mod identity;
mod relationships;

use crate::cli::TaxonomyFormat;
use classification::Observation;
use identity::ReportRow;
use serde::{Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt::{self, Display};
use std::io;

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "state", content = "value", rename_all = "kebab-case")]
enum Evidence<T> {
    Observed(T),
    KnownAbsent,
    #[default]
    Unknown,
}

impl<T> Evidence<T> {
    fn map<U>(self, transform: impl FnOnce(T) -> U) -> Evidence<U> {
        match self {
            Self::Observed(value) => Evidence::Observed(transform(value)),
            Self::KnownAbsent => Evidence::KnownAbsent,
            Self::Unknown => Evidence::Unknown,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ScopeKind {
    System,
    User,
}

impl ScopeKind {
    fn label(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Scope {
    kind: ScopeKind,
    principal: Evidence<&'static str>,
}

impl Scope {
    const SYSTEM: Self = Self {
        kind: ScopeKind::System,
        principal: Evidence::KnownAbsent,
    };
}

impl Display for Scope {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(self.kind.label())
    }
}

fn serialize_scope<S: Serializer>(
    scope: &Evidence<Scope>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    scope.map(|scope| scope.kind.label()).serialize(serializer)
}

impl<T: Display> Display for Evidence<T> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Observed(value) => match value.to_string().as_str() {
                label @ ("known-absent" | "unknown") => write!(output, "\"{label}\""),
                label => output.write_str(label),
            },
            Self::KnownAbsent => output.write_str("known-absent"),
            Self::Unknown => output.write_str("unknown"),
        }
    }
}

#[derive(Clone, Copy)]
struct Sample {
    observation: Observation,
    slot: Evidence<&'static str>,
    version: Evidence<&'static str>,
    content_hash: Evidence<&'static str>,
    captured_at: Evidence<u64>,
}

impl From<Observation> for Sample {
    fn from(observation: Observation) -> Self {
        Self {
            observation,
            slot: Evidence::Unknown,
            version: Evidence::Unknown,
            content_hash: Evidence::Unknown,
            captured_at: Evidence::Unknown,
        }
    }
}

struct Batch {
    id: &'static str,
    target: Evidence<&'static str>,
    samples: Vec<Sample>,
    relationships: relationships::Inputs,
}

#[derive(Serialize)]
struct Report {
    schema_revision: u8,
    rows: Vec<ReportRow>,
    relationships: Vec<relationships::BatchReport>,
}

fn render(
    batches: impl IntoIterator<Item = Batch>,
    format: TaxonomyFormat,
) -> Result<String, &'static str> {
    let mut rows = Vec::new();
    let mut relationships = Vec::new();
    let mut batch_ids = BTreeSet::new();
    let mut issues = BTreeSet::new();
    for mut batch in batches {
        if !batch_ids.insert(batch.id) {
            issues.insert("taxonomy.duplicate-batch");
        }
        let id = batch.id;
        let inputs = std::mem::take(&mut batch.relationships);
        match identity::index_batch(batch) {
            Ok(batch_rows) => {
                match relationships::validate(id, &batch_rows, inputs) {
                    Ok(Some(report)) => relationships.push(report),
                    Ok(None) => {}
                    Err(code) => {
                        issues.insert(code);
                    }
                }
                rows.extend(batch_rows);
            }
            Err(code) => {
                issues.insert(code);
            }
        }
    }
    if let Some(code) = issues.first() {
        return Err(code);
    }
    rows.sort();
    relationships.sort_by_key(|report| report.batch);
    let report = Report {
        schema_revision: 1,
        rows,
        relationships,
    };
    match format {
        TaxonomyFormat::Text => {
            let mut text = format!("Taxonomy demo (schema {})\n", report.schema_revision);
            for row in report.rows {
                row.write_text(&mut text)
                    .map_err(|_| "taxonomy.render-failed")?;
                text.push('\n');
            }
            for relationships in report.relationships {
                relationships
                    .write_text(&mut text)
                    .map_err(|_| "taxonomy.render-failed")?;
            }
            Ok(text)
        }
        TaxonomyFormat::Json => {
            let mut json = serde_json::to_string(&report).map_err(|_| "taxonomy.render-failed")?;
            json.push('\n');
            Ok(json)
        }
    }
}

fn write_report(
    batches: impl IntoIterator<Item = Batch>,
    format: TaxonomyFormat,
    mut writer: impl io::Write,
) -> Result<(), &'static str> {
    let output = render(batches, format)?;
    writer
        .write_all(output.as_bytes())
        .map_err(|_| "taxonomy.write-failed")
}

pub(crate) fn run_demo(format: TaxonomyFormat) -> Result<(), &'static str> {
    write_report(fixtures::batches(), format, io::stdout().lock())
}
