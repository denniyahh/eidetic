//! Read-only demonstration using embedded synthetic observations.

mod fixtures;

use crate::cli::TaxonomyFormat;
use serde::Serialize;
use std::fmt::{self, Display, Write as _};
use std::io::{self, Write as _};

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "state", content = "value", rename_all = "kebab-case")]
enum Evidence<T> {
    Observed(T),
    Unknown,
}

impl<T: Display> Display for Evidence<T> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Observed(value) => write!(output, "{value}"),
            Self::Unknown => output.write_str("unknown"),
        }
    }
}

struct Observation {
    platform: &'static str,
    source: &'static str,
    name: &'static str,
    scope: Evidence<&'static str>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Row {
    platform: &'static str,
    class: &'static str,
    name: &'static str,
    source: &'static str,
    scope: Evidence<&'static str>,
    ownership: Evidence<&'static str>,
}

fn classify(observation: Observation) -> Result<Row, &'static str> {
    if observation.name.is_empty()
        || !observation
            .name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        return Err("taxonomy.invalid-name");
    }
    Ok(Row {
        platform: observation.platform,
        class: "applications",
        name: observation.name,
        source: observation.source,
        scope: observation.scope,
        ownership: Evidence::Unknown,
    })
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
                writeln!(
                    text,
                    "{} | {} | {} | scope={} | source={} | ownership={}",
                    row.platform, row.class, row.name, row.scope, row.source, row.ownership,
                )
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

pub(crate) fn run_demo(format: TaxonomyFormat) -> Result<(), &'static str> {
    let output = render(fixtures::batches(), format)?;
    io::stdout()
        .lock()
        .write_all(output.as_bytes())
        .map_err(|_| "taxonomy.write-failed")
}
