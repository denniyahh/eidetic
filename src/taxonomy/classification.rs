use super::{Evidence, Scope, serialize_scope};
use serde::Serialize;
use std::fmt::{self, Write as _};

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct Dimensions {
    #[serde(serialize_with = "serialize_scope")]
    pub(super) scope: Evidence<Scope>,
    pub(super) ownership: Evidence<&'static str>,
    pub(super) portability: Evidence<&'static str>,
    pub(super) mutability: Evidence<&'static str>,
    pub(super) sensitivity: Evidence<&'static str>,
    pub(super) reproduction_strategy: Evidence<&'static str>,
    pub(super) importance: Evidence<&'static str>,
    pub(super) utilization: Evidence<u64>,
    pub(super) lifecycle: Evidence<&'static str>,
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Outcome {
    Captured,
    Partial,
}

impl fmt::Display for Outcome {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::Captured => "captured",
            Self::Partial => "partial",
        })
    }
}

/// Labels for embedded samples that stand in for sensitive values.
#[derive(Clone, Copy)]
pub(super) enum SafeReference {
    Credential,
    DeveloperData,
}

impl SafeReference {
    fn label(self) -> &'static str {
        match self {
            Self::Credential => "ref.demo.credential",
            Self::DeveloperData => "ref.demo.developer-data",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum InputToken {
    Synthetic(&'static str),
    Reference(SafeReference),
}

#[derive(Clone, Copy)]
pub(super) struct Observation {
    pub(super) platform: &'static str,
    /// The collector's reported kind within its scope.
    pub(super) kind: &'static str,
    pub(super) name: InputToken,
    pub(super) source: &'static str,
    pub(super) outcome: Outcome,
    pub(super) dimensions: Dimensions,
    pub(super) comparable_value: Evidence<InputToken>,
    pub(super) requested_package: Evidence<bool>,
    pub(super) dependency_status: Evidence<&'static str>,
}

#[derive(Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Comparison {
    field: &'static str,
    value: Evidence<String>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct Row {
    pub(super) platform: &'static str,
    pub(super) class: &'static str,
    pub(super) name: String,
    pub(super) source: &'static str,
    outcome: Outcome,
    #[serde(flatten)]
    pub(super) dimensions: Dimensions,
    requested_package: Evidence<bool>,
    dependency_status: Evidence<&'static str>,
    removal_authority: Evidence<&'static str>,
    comparison: Comparison,
}

impl Row {
    /// Unknown contributes no evidence. Explicit absence must agree with any other claim.
    pub(super) fn reconcile_version(
        &mut self,
        version: Evidence<&str>,
    ) -> Result<Evidence<String>, &'static str> {
        use Evidence::{Observed, Unknown};
        let version = version.map(str::to_owned);
        let authoritative = if self.comparison.field == "version" {
            match (&self.comparison.value, version) {
                (Unknown, supplied) => supplied,
                (value, Unknown) => value.clone(),
                (value, supplied) if *value == supplied => supplied,
                _ => return Err("taxonomy.invalid-version"),
            }
        } else {
            version
        };
        if let Observed(value) = &authoritative
            && [SafeReference::Credential, SafeReference::DeveloperData]
                .iter()
                .any(|reference| reference.label() == value)
        {
            return Err("taxonomy.invalid-version");
        }
        if self.comparison.field == "version" {
            self.comparison.value = authoritative.clone();
        }
        Ok(authoritative)
    }

    pub(super) fn write_text(&self, output: &mut String) -> fmt::Result {
        let dims = &self.dimensions;
        write!(
            output,
            "{} | {} | {} | scope={} | source={} | ownership={} | outcome={}",
            self.platform,
            self.class,
            self.name,
            dims.scope,
            self.source,
            dims.ownership,
            self.outcome,
        )?;
        write!(
            output,
            " | portability={} | mutability={} | sensitivity={} | reproduction_strategy={} | importance={} | utilization={} | lifecycle={}",
            dims.portability,
            dims.mutability,
            dims.sensitivity,
            dims.reproduction_strategy,
            dims.importance,
            dims.utilization,
            dims.lifecycle,
        )?;
        write!(
            output,
            " | requested_package={} | dependency_status={} | removal_authority={} | compare.{}={}",
            self.requested_package,
            self.dependency_status,
            self.removal_authority,
            self.comparison.field,
            self.comparison.value,
        )
    }
}

#[derive(Clone, Copy)]
enum NameCase {
    Exact,
    AsciiLower,
}

#[derive(Clone, Copy)]
struct Rule {
    class: &'static str,
    comparison: &'static str,
    name_case: NameCase,
    reference_only: bool,
}

impl Rule {
    const fn new(class: &'static str, comparison: &'static str, name_case: NameCase) -> Self {
        Self {
            class,
            comparison,
            name_case,
            reference_only: false,
        }
    }

    const fn protected(class: &'static str) -> Self {
        Self {
            reference_only: true,
            ..Self::new(class, "reference", NameCase::Exact)
        }
    }
}

use NameCase::{AsciiLower, Exact};

// An observed kind selects canonical spelling and the stable property to compare.
// Package names, file references and environment names retain case.
const RULES: [(&str, Rule); 15] = [
    (
        "os-deployment",
        Rule::new("system-foundation", "release", AsciiLower),
    ),
    (
        "hardware-feature",
        Rule::new("hardware-capabilities", "support", AsciiLower),
    ),
    ("package", Rule::new("packages", "version", Exact)),
    ("runtime", Rule::new("language-runtimes", "version", Exact)),
    ("dev-tool", Rule::new("development-tools", "version", Exact)),
    ("application", Rule::new("applications", "channel", Exact)),
    ("config-file", Rule::new("configuration", "profile", Exact)),
    (
        "shell-setting",
        Rule::new("shell-environment", "setting", Exact),
    ),
    ("credential-ref", Rule::protected("identity-references")),
    (
        "agent-profile",
        Rule::new("agent-infrastructure", "harness", Exact),
    ),
    ("service-unit", Rule::new("services", "unit-kind", Exact)),
    ("project-root", Rule::new("projects", "ecosystem", Exact)),
    ("developer-data", Rule::protected("developer-data")),
    ("preference", Rule::new("preferences", "choice", Exact)),
    ("cache", Rule::new("ephemeral-state", "purpose", Exact)),
];
const UNCLASSIFIED: Rule = Rule::new("unclassified", "observation-ref", Exact);

pub(super) fn safe_token(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().any(|byte| byte.is_ascii_alphanumeric())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn normalize_identifier(value: &str, name_case: NameCase) -> Result<String, &'static str> {
    let value = value.trim();
    if !safe_token(value) {
        return Err("taxonomy.invalid-token");
    }
    Ok(match name_case {
        Exact => value.to_owned(),
        AsciiLower => value.to_ascii_lowercase(),
    })
}

fn normalize(
    token: InputToken,
    name_case: NameCase,
    reference_only: bool,
) -> Result<String, &'static str> {
    match token {
        InputToken::Reference(reference) => Ok(reference.label().to_owned()),
        InputToken::Synthetic(_) if reference_only => Err("taxonomy.unsafe-reference"),
        InputToken::Synthetic(value) => normalize_identifier(value, name_case),
    }
}

pub(super) fn classify(observation: Observation) -> Result<Row, &'static str> {
    let rule = RULES
        .iter()
        .find(|(kind, _)| *kind == observation.kind)
        .map_or(UNCLASSIFIED, |(_, rule)| *rule);
    let dimensions = observation.dimensions;
    let reference_only = match dimensions.sensitivity {
        Evidence::Observed("restricted") => true,
        Evidence::Observed(_) => return Err("taxonomy.invalid-token"),
        Evidence::Unknown | Evidence::KnownAbsent => rule.reference_only,
    };
    let name = normalize(observation.name, rule.name_case, reference_only)?;
    let value = match observation.comparable_value {
        Evidence::Observed(value) => Evidence::Observed(normalize(value, Exact, reference_only)?),
        Evidence::KnownAbsent => Evidence::KnownAbsent,
        Evidence::Unknown => Evidence::Unknown,
    };
    let labels = [
        dimensions.ownership,
        dimensions.portability,
        dimensions.mutability,
        dimensions.reproduction_strategy,
        dimensions.importance,
        dimensions.lifecycle,
        observation.dependency_status,
    ];
    if !safe_token(observation.platform)
        || !safe_token(observation.source)
        || labels
            .iter()
            .any(|label| matches!(label, Evidence::Observed(value) if !safe_token(value)))
    {
        return Err("taxonomy.invalid-token");
    }

    Ok(Row {
        platform: observation.platform,
        class: rule.class,
        name,
        source: observation.source,
        outcome: observation.outcome,
        dimensions,
        requested_package: observation.requested_package,
        dependency_status: observation.dependency_status,
        removal_authority: Evidence::Unknown,
        comparison: Comparison {
            field: rule.comparison,
            value,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::TaxonomyFormat;
    use Evidence::{KnownAbsent, Observed, Unknown};
    use InputToken::{Reference, Synthetic};

    fn sample() -> Observation {
        Observation {
            platform: "fedora",
            kind: "preference",
            name: Synthetic("  Example  "),
            source: "fixture-test",
            outcome: Outcome::Captured,
            dimensions: Dimensions::default(),
            comparable_value: Observed(Synthetic("  Stable  ")),
            requested_package: Unknown,
            dependency_status: Unknown,
        }
    }

    fn protected_sample(kind: &'static str, reference: SafeReference) -> Observation {
        Observation {
            kind,
            name: Reference(reference),
            comparable_value: Observed(Reference(reference)),
            ..sample()
        }
    }

    #[test]
    fn sensitivity_is_closed() {
        let mut input = sample();
        for label in ["Restricted", "restricted-typo", "other"] {
            input.dimensions.sensitivity = Observed(label);
            assert!(matches!(classify(input), Err("taxonomy.invalid-token")));
        }
        input.dimensions.sensitivity = Observed("restricted");
        assert!(matches!(classify(input), Err("taxonomy.unsafe-reference")));
        for sensitivity in [Unknown, KnownAbsent] {
            input.dimensions.sensitivity = sensitivity;
            assert_eq!(classify(input).unwrap().dimensions.sensitivity, sensitivity);
        }
    }

    #[test]
    fn version_comparisons_preserve_missing_evidence() {
        for (comparable_value, expected) in [(Unknown, Unknown), (KnownAbsent, KnownAbsent)] {
            let mut row = classify(Observation {
                kind: "package",
                comparable_value,
                ..sample()
            })
            .unwrap();
            assert_eq!(row.reconcile_version(Unknown).unwrap(), expected);
        }
    }

    #[test]
    fn class_rules_recognize_normalize_and_compare_each_kind() {
        let cases = [
            ("os-deployment", "system-foundation", "release", "example"),
            (
                "hardware-feature",
                "hardware-capabilities",
                "support",
                "example",
            ),
            ("package", "packages", "version", "Example"),
            ("runtime", "language-runtimes", "version", "Example"),
            ("dev-tool", "development-tools", "version", "Example"),
            ("application", "applications", "channel", "Example"),
            ("config-file", "configuration", "profile", "Example"),
            ("shell-setting", "shell-environment", "setting", "Example"),
            (
                "agent-profile",
                "agent-infrastructure",
                "harness",
                "Example",
            ),
            ("service-unit", "services", "unit-kind", "Example"),
            ("project-root", "projects", "ecosystem", "Example"),
            ("preference", "preferences", "choice", "Example"),
            ("cache", "ephemeral-state", "purpose", "Example"),
            ("uncatalogued", "unclassified", "observation-ref", "Example"),
        ];
        for (kind, class, field, normalized) in cases {
            let observation = Observation { kind, ..sample() };
            let row = classify(observation).unwrap();
            assert_eq!(row.class, class);
            assert_eq!(row.name, normalized);
            let rule = RULES
                .iter()
                .find(|(candidate, _)| *candidate == kind)
                .map_or(UNCLASSIFIED, |(_, rule)| *rule);
            assert_eq!(
                normalize_identifier(&row.name, rule.name_case),
                Ok(row.name.clone())
            );
            assert_eq!(row.comparison.field, field);
            assert_eq!(row.comparison.value, Observed("Stable".to_owned()));

            let encoded = serde_json::to_string(&row).unwrap();
            let decoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();
            assert_eq!(decoded["class"], class);
            assert_eq!(decoded["name"], normalized);
            assert_eq!(decoded["comparison"]["field"], field);
            assert_eq!(decoded["comparison"]["value"]["value"], "Stable");
        }
        for (kind, class, reference, name) in [
            (
                "credential-ref",
                "identity-references",
                SafeReference::Credential,
                "ref.demo.credential",
            ),
            (
                "developer-data",
                "developer-data",
                SafeReference::DeveloperData,
                "ref.demo.developer-data",
            ),
        ] {
            let row = classify(protected_sample(kind, reference)).unwrap();
            assert_eq!(row.class, class);
            assert_eq!(row.name, name);
            assert_eq!(row.comparison.field, "reference");
            assert_eq!(row.comparison.value, Observed(name.to_owned()));
        }
    }

    #[test]
    fn each_dimension_changes_only_its_own_evidence() {
        type ChangeDimension = fn(&mut Dimensions);

        let base = Observation {
            dimensions: Dimensions {
                importance: Observed("high"),
                ..Dimensions::default()
            },
            ..protected_sample("credential-ref", SafeReference::Credential)
        };
        let dims = base.dimensions;
        let baseline = serde_json::to_value(classify(base).unwrap()).unwrap();
        let changes: [(&str, ChangeDimension); 10] = [
            ("scope", |dims| dims.scope = Observed(Scope::SYSTEM)),
            ("ownership", |dims| dims.ownership = Observed("user")),
            ("portability", |dims| dims.portability = Observed("target")),
            ("mutability", |dims| dims.mutability = Observed("editable")),
            ("sensitivity", |dims| {
                dims.sensitivity = Observed("restricted")
            }),
            ("reproduction_strategy", |dims| {
                dims.reproduction_strategy = Observed("reference")
            }),
            ("importance", |dims| dims.importance = Observed("low")),
            ("utilization", |dims| dims.utilization = Observed(0)),
            ("utilization", |dims| dims.utilization = KnownAbsent),
            ("lifecycle", |dims| dims.lifecycle = Observed("installed")),
        ];
        for (field, change) in changes {
            let mut input = base;
            change(&mut input.dimensions);
            let mut changed = serde_json::to_value(classify(input).unwrap()).unwrap();
            assert_ne!(changed[field], baseline[field], "{field}");
            changed[field] = baseline[field].clone();
            assert_eq!(changed, baseline, "{field} altered other evidence");
            input.dimensions = dims;
            assert_eq!(
                serde_json::to_value(classify(input).unwrap()).unwrap(),
                baseline
            );
        }
    }

    #[test]
    fn package_request_does_not_imply_dependency_or_ownership() {
        let mut package = Observation {
            kind: "package",
            ..sample()
        };
        let baseline = serde_json::to_value(classify(package).unwrap()).unwrap();
        package.requested_package = Observed(true);
        let mut requested = serde_json::to_value(classify(package).unwrap()).unwrap();
        assert_eq!(requested["requested_package"]["value"], true);
        assert_eq!(requested["dependency_status"]["state"], "unknown");
        assert_eq!(requested["ownership"]["state"], "unknown");
        requested["requested_package"] = baseline["requested_package"].clone();
        assert_eq!(requested, baseline);
    }

    #[test]
    fn invalid_evidence_withholds_the_entire_report_and_marker() {
        const MARKER: &str = "INERT-DEMO-566";
        let valid = sample();
        let cases = [
            (
                Observation {
                    name: Synthetic("Alternate"),
                    ..valid
                },
                Synthetic("INERT-DEMO-566 / raw value"),
                "taxonomy.invalid-token",
            ),
            (
                protected_sample("credential-ref", SafeReference::Credential),
                Synthetic(MARKER),
                "taxonomy.unsafe-reference",
            ),
        ];
        for format in [TaxonomyFormat::Text, TaxonomyFormat::Json] {
            for (original, invalid_name, error) in cases {
                let mut input = Observation {
                    name: invalid_name,
                    ..original
                };
                let batch = |input| super::super::Batch {
                    id: "invalid-evidence-control",
                    target: Unknown,
                    samples: vec![valid.into(), input],
                    relationships: Default::default(),
                };
                let diagnostic = super::super::render([batch(input.into())], format)
                    .expect_err("invalid evidence must withhold the report");
                assert_eq!(diagnostic, error);
                assert!(!diagnostic.contains(MARKER));
                input.name = original.name;
                let repaired = super::super::render([batch(input.into())], format).unwrap();
                assert!(repaired.contains(&classify(original).unwrap().name));
                assert!(!repaired.contains(MARKER));
            }
        }
    }
}
