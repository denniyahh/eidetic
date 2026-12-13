//! Read-only demonstration using embedded synthetic observations.

mod classification;
mod fixtures;

use crate::cli::TaxonomyFormat;
use classification::{Observation, Row, classify};
use serde::Serialize;
use std::fmt::{self, Display};
use std::io::{self, Write as _};

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "state", content = "value", rename_all = "kebab-case")]
enum Evidence<T> {
    Observed(T),
    KnownAbsent,
    #[default]
    Unknown,
}

impl<T: Display> Display for Evidence<T> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Observed(value) => write!(output, "{value}"),
            Self::KnownAbsent => output.write_str("known-absent"),
            Self::Unknown => output.write_str("unknown"),
        }
    }
}

#[derive(Serialize)]
struct Report {
    schema_revision: u8,
    rows: Vec<Row>,
}

fn render(
    observations: impl IntoIterator<Item = Observation>,
    format: TaxonomyFormat,
) -> Result<String, &'static str> {
    let mut rows = observations
        .into_iter()
        .map(classify)
        .collect::<Result<Vec<_>, _>>()?;
    rows.sort();
    let report = Report {
        schema_revision: 1,
        rows,
    };
    match format {
        TaxonomyFormat::Text => {
            let mut text = format!("Taxonomy demo (schema {})\n", report.schema_revision);
            for row in report.rows {
                row.write_text(&mut text)
                    .map_err(|_| "taxonomy.render-failed")?;
                text.push('\n');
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

pub(crate) fn run_demo(format: TaxonomyFormat) -> Result<(), &'static str> {
    let output = render(fixtures::batches(), format)?;
    io::stdout()
        .lock()
        .write_all(output.as_bytes())
        .map_err(|_| "taxonomy.write-failed")
}
