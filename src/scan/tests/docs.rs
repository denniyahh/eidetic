//! Keeps the scan section of the specification in step with the lists in code.

use super::{Scan, registry};
use crate::records::live::Collector;
use crate::scan::coverage::CoverageReason;
use crate::scan::presence::{CONFIG, DIRECTORIES};
use crate::scan::projects::{MANIFESTS, SKIPPED};
use serde_json::Value;

const SPECIFICATION: &str = include_str!("../../../docs/SPECIFICATION.md");

/// The text of section 2.4, up to the next section.
fn scan_section() -> String {
    SPECIFICATION
        .lines()
        .skip_while(|line| !line.starts_with("### 2.4. "))
        .skip(1)
        .take_while(|line| !line.starts_with("## ") && !line.starts_with("### "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The reason declared after `reason`. A new reason does not compile until it has a place here.
fn next(reason: CoverageReason) -> Option<CoverageReason> {
    use CoverageReason as Reason;
    Some(match reason {
        Reason::ProviderMissing => Reason::AccessDenied,
        Reason::AccessDenied => Reason::TimedOut,
        Reason::TimedOut => Reason::ProviderError,
        Reason::ProviderError => Reason::ProviderUnreachable,
        Reason::ProviderUnreachable => Reason::OutputLimit,
        Reason::OutputLimit => Reason::MalformedOutput,
        Reason::MalformedOutput => Reason::ItemsUnreadable,
        Reason::ItemsUnreadable => Reason::IdentifierWithheld,
        Reason::IdentifierWithheld => Reason::ValueWithheld,
        Reason::ValueWithheld => Reason::InstanceWithheld,
        Reason::InstanceWithheld => Reason::DuplicateIdentity,
        Reason::DuplicateIdentity => Reason::LimitReached,
        Reason::LimitReached => Reason::CountMismatch,
        Reason::CountMismatch => Reason::VersionUnavailable,
        Reason::VersionUnavailable => Reason::ExtraInstallations,
        Reason::ExtraInstallations => Reason::RootTooBroad,
        Reason::RootTooBroad => Reason::HomeUnknown,
        Reason::HomeUnknown => Reason::UnstableObservation,
        Reason::UnstableObservation => Reason::CollectorError,
        Reason::CollectorError => Reason::ExcludedByRequest,
        Reason::ExcludedByRequest => Reason::NotSelected,
        Reason::NotSelected => return None,
    })
}

/// The entries that `section` does not contain as inline code.
fn undocumented<'a>(section: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    names
        .into_iter()
        .filter(|name| !section.contains(&format!("`{name}`")))
        .collect()
}

/// The entries without a table row of their own. The text around a table repeats some names.
fn without_row<'a>(section: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    names
        .into_iter()
        .filter(|name| {
            let row = format!("| `{name}` | ");
            !section.lines().any(|line| line.starts_with(&row))
        })
        .collect()
}

#[test]
fn specification_lists_what_the_scan_reads() {
    let section = scan_section();

    // A name alone can also appear in an example, so the whole start of the table row counts.
    let missing: Vec<_> = registry()
        .iter()
        .map(|spec| {
            format!(
                "| `{}` | {} | {} | {} s |",
                spec.at.collector.name(),
                spec.at.scope.name(),
                spec.at.collector.evidence_source(),
                spec.limit.as_secs()
            )
        })
        .filter(|row| !section.lines().any(|line| line.starts_with(row.as_str())))
        .collect();
    assert!(
        missing.is_empty(),
        "the specification names every collector: {missing:#?}"
    );

    for (list, names) in [
        ("configuration path", &CONFIG[..]),
        ("directory", &DIRECTORIES),
        ("manifest", &MANIFESTS),
        ("skipped directory", &SKIPPED),
    ] {
        let missing = undocumented(&section, names.iter().copied());
        assert!(
            missing.is_empty(),
            "the specification names every {list}: {missing:?}"
        );
    }

    let first = CoverageReason::ProviderMissing;
    let reasons = std::iter::successors(Some(first), |&reason| next(reason));
    let missing = without_row(&section, reasons.map(CoverageReason::label));
    assert!(
        missing.is_empty(),
        "the specification names every coverage reason: {missing:?}"
    );

    // The rows of this collector have every key, also the one of unclassified items.
    let root = tempfile::tempdir().expect("create isolated root");
    std::fs::create_dir(root.path().join("home")).unwrap();
    let report = Scan::below(root.path(), Collector::Directories).json;
    let keys = |object: &Value| -> Vec<String> {
        let object = object.as_object().expect("an object");
        object.keys().cloned().collect()
    };
    // The summary has two totals and one count for each coverage status.
    let (totals, statuses): (Vec<_>, Vec<_>) = keys(&report["summary"])
        .into_iter()
        .partition(|key| ["items", "withheld"].contains(&key.as_str()));
    assert_eq!(statuses.len(), 5, "the coverage statuses: {statuses:?}");
    let missing = without_row(&section, statuses.iter().map(String::as_str));
    assert!(
        missing.is_empty(),
        "the specification names every coverage status: {missing:?}"
    );
    let (coverage, item) = (&report["coverage"][0], &report["items"][0]);
    assert!(item["exclude"].is_string(), "an unclassified item");
    let keys = [keys(&report), totals, keys(coverage), keys(item)].concat();
    let missing = undocumented(&section, keys.iter().map(String::as_str));
    assert!(
        missing.is_empty(),
        "the specification names every report key: {missing:?}"
    );
}
