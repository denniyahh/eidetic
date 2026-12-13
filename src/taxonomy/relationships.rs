//! Batch-local dependencies and provisional capability providers.

use super::classification::safe_token;
use super::identity::{InstallationKey, ReportRow};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) struct CapabilityId(pub(super) &'static str);

#[derive(Serialize)]
#[serde(tag = "status", content = "name", rename_all = "kebab-case")]
pub(super) enum AcceptanceCheck {
    Named(&'static str),
    MissingCheck,
}

impl AcceptanceCheck {
    fn label(&self) -> &'static str {
        match self {
            Self::Named("missing-check") => r#""missing-check""#,
            Self::Named(name) => name,
            Self::MissingCheck => "missing-check",
        }
    }
}

pub(super) struct Capability {
    pub(super) id: CapabilityId,
    pub(super) acceptance_check: AcceptanceCheck,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub(super) enum Edge {
    DependsOn {
        installation: InstallationKey,
        dependency: InstallationKey,
    },
    Requires {
        installation: InstallationKey,
        capability: CapabilityId,
    },
    Provides {
        installation: InstallationKey,
        capability: CapabilityId,
    },
}

impl Edge {
    fn write_text(&self, output: &mut String, batch: &str) -> fmt::Result {
        match self {
            Self::DependsOn {
                installation,
                dependency,
            } => writeln!(
                output,
                "edge | {batch} | depends-on | {installation} | {dependency}"
            ),
            Self::Requires {
                installation,
                capability,
            } => writeln!(
                output,
                "edge | {batch} | requires | {installation} | {}",
                capability.0
            ),
            Self::Provides {
                installation,
                capability,
            } => writeln!(
                output,
                "edge | {batch} | provides | {installation} | {}",
                capability.0
            ),
        }
    }
}

#[derive(Default)]
pub(super) struct Inputs {
    pub(super) capabilities: Vec<Capability>,
    pub(super) edges: Vec<Edge>,
}

#[derive(Serialize)]
struct Candidate {
    installation: InstallationKey,
    status: &'static str,
}

#[derive(Serialize)]
struct CapabilityReport {
    id: CapabilityId,
    acceptance_check: AcceptanceCheck,
    provider_status: &'static str,
    providers: Vec<Candidate>,
}

#[derive(Serialize)]
pub(super) struct BatchReport {
    pub(super) batch: &'static str,
    edges: BTreeSet<Edge>,
    capabilities: Vec<CapabilityReport>,
}

impl BatchReport {
    pub(super) fn write_text(&self, output: &mut String) -> fmt::Result {
        let batch = self.batch;
        for edge in &self.edges {
            edge.write_text(output, batch)?;
        }
        for capability in &self.capabilities {
            let id = capability.id.0;
            writeln!(
                output,
                "capability | {batch} | {id} | check={} | providers={}",
                capability.acceptance_check.label(),
                capability.provider_status
            )?;
            for provider in &capability.providers {
                writeln!(
                    output,
                    "provider | {batch} | {id} | {} | {}",
                    provider.installation, provider.status
                )?;
            }
        }
        Ok(())
    }
}

pub(super) fn validate(
    batch: &'static str,
    rows: &[ReportRow],
    inputs: Inputs,
) -> Result<Option<BatchReport>, &'static str> {
    if inputs.capabilities.is_empty() && inputs.edges.is_empty() {
        return Ok(None);
    }

    let installations: BTreeSet<&InstallationKey> = rows
        .iter()
        .filter_map(|row| row.installation_key.as_ref())
        .collect();
    let mut capabilities = BTreeMap::new();
    let mut issues = BTreeSet::new();
    for capability in inputs.capabilities {
        if !safe_token(capability.id.0) {
            issues.insert("taxonomy.invalid-capability");
        }
        if let AcceptanceCheck::Named(name) = capability.acceptance_check
            && !safe_token(name)
        {
            issues.insert("taxonomy.invalid-acceptance-check");
        }
        let report = CapabilityReport {
            id: capability.id,
            acceptance_check: capability.acceptance_check,
            provider_status: "missing-provider",
            providers: Vec::new(),
        };
        if capabilities.insert(capability.id, report).is_some() {
            issues.insert("taxonomy.duplicate-capability");
        }
    }

    let edges: BTreeSet<Edge> = inputs.edges.into_iter().collect();
    for edge in &edges {
        match edge {
            Edge::DependsOn {
                installation,
                dependency,
            } => {
                if !installations.contains(installation) || !installations.contains(dependency) {
                    issues.insert("taxonomy.dangling-installation");
                }
            }
            Edge::Requires {
                installation,
                capability,
            }
            | Edge::Provides {
                installation,
                capability,
            } => {
                if !installations.contains(installation) {
                    issues.insert("taxonomy.dangling-installation");
                }
                if let Some(report) = capabilities.get_mut(capability) {
                    if let Edge::Provides { .. } = edge {
                        report.provider_status = "unverified";
                        report.providers.push(Candidate {
                            installation: installation.clone(),
                            status: "unverified",
                        });
                    }
                } else {
                    issues.insert("taxonomy.dangling-capability");
                }
            }
        }
    }
    if let Some(code) = issues.first() {
        return Err(code);
    }

    Ok(Some(BatchReport {
        batch,
        edges,
        capabilities: capabilities.into_values().collect(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::TaxonomyFormat;
    use crate::taxonomy::{Batch, Evidence, fixtures, render, write_report};

    const FORMATS: [TaxonomyFormat; 2] = [TaxonomyFormat::Text, TaxonomyFormat::Json];

    fn fedora_before() -> Batch {
        fixtures::batches()
            .into_iter()
            .find(|batch| batch.id == "fedora-before")
            .unwrap()
    }

    fn one_edge(index: usize) -> Batch {
        let mut batch = fedora_before();
        batch.relationships.edges = vec![batch.relationships.edges.remove(index)];
        batch
    }

    fn output(batch: Batch, format: TaxonomyFormat) -> Vec<u8> {
        let mut result = Vec::new();
        write_report([batch], format, &mut result).unwrap();
        result
    }

    fn assert_refused(rejected: Batch, format: TaxonomyFormat, code: &str) {
        let mut stdout = Vec::new();
        let error = write_report([rejected], format, &mut stdout).unwrap_err();
        assert_eq!(error, code);
        assert!(stdout.is_empty(), "invalid batch wrote a partial report");
    }

    #[test]
    fn declared_capability_without_edges_reports_missing_provider() {
        let inputs = Inputs {
            capabilities: vec![Capability {
                id: CapabilityId("example-preview"),
                acceptance_check: AcceptanceCheck::MissingCheck,
            }],
            edges: Vec::new(),
        };
        let report = validate("declarations-only", &[], inputs)
            .unwrap()
            .expect("a declaration should produce a report");
        assert_eq!(report.capabilities.len(), 1);
        assert_eq!(report.capabilities[0].provider_status, "missing-provider");
        assert!(report.capabilities[0].providers.is_empty());
        assert!(report.edges.is_empty());
    }

    #[test]
    fn text_distinguishes_observed_labels_from_missing_evidence() {
        let control = |format| output(fedora_before(), format);
        let named = |format| {
            let mut batch = fedora_before();
            let capability = batch
                .relationships
                .capabilities
                .iter_mut()
                .find(|capability| {
                    matches!(capability.acceptance_check, AcceptanceCheck::MissingCheck)
                })
                .unwrap();
            capability.acceptance_check = AcceptanceCheck::Named("missing-check");
            output(batch, format)
        };
        let control_text = String::from_utf8(control(TaxonomyFormat::Text)).unwrap();
        let named_text = String::from_utf8(named(TaxonomyFormat::Text)).unwrap();
        assert_ne!(control_text, named_text);
        assert_ne!(control(TaxonomyFormat::Json), named(TaxonomyFormat::Json));

        for (missing, literal) in [
            (Evidence::<&str>::Unknown, "unknown"),
            (Evidence::KnownAbsent, "known-absent"),
        ] {
            let observed = Evidence::Observed(literal);
            assert_ne!(observed.to_string(), missing.to_string());
            assert_ne!(
                serde_json::to_value(observed).unwrap(),
                serde_json::to_value(missing).unwrap()
            );
        }
    }

    #[test]
    fn every_edge_requires_each_installation_in_the_same_batch() {
        for format in FORMATS {
            for (edge, slot) in [
                (0, "viewer-primary"),
                (0, "overlay"),
                (1, "viewer-primary"),
                (2, "viewer-primary"),
                (3, "overlay"),
            ] {
                let expected = output(one_edge(edge), format);
                let mut batch = one_edge(edge);
                let index = batch
                    .samples
                    .iter()
                    .position(|sample| sample.slot == Evidence::Observed(slot))
                    .unwrap();
                let removed = batch.samples.remove(index);
                let mut restored = one_edge(edge);
                restored.samples.remove(index);
                restored.samples.push(removed);
                assert_refused(batch, format, "taxonomy.dangling-installation");
                assert_eq!(output(restored, format), expected);

                let mut unresolved = one_edge(edge);
                unresolved.samples[index].slot = Evidence::Unknown;
                assert_refused(unresolved, format, "taxonomy.dangling-installation");
            }
        }
    }

    #[test]
    fn requires_and_provides_each_need_a_unique_declared_capability() {
        for format in FORMATS {
            for (edge, id) in [
                (1, "document-preview"),
                (2, "offline-index"),
                (3, "document-preview"),
            ] {
                let expected = output(one_edge(edge), format);
                let mut batch = one_edge(edge);
                let index = batch
                    .relationships
                    .capabilities
                    .iter()
                    .position(|capability| capability.id == CapabilityId(id))
                    .unwrap();
                let removed = batch.relationships.capabilities.remove(index);
                let mut restored = one_edge(edge);
                restored.relationships.capabilities.remove(index);
                restored.relationships.capabilities.push(removed);
                assert_refused(batch, format, "taxonomy.dangling-capability");
                assert_eq!(output(restored, format), expected);
            }
        }
    }

    #[test]
    fn declarations_edges_and_invalid_diagnostics_are_order_independent() {
        for format in FORMATS {
            let expected = output(fedora_before(), format);
            let mut batch = fedora_before();
            batch.relationships.capabilities.reverse();
            batch.relationships.edges.reverse();
            assert_eq!(output(batch, format), expected);

            for reverse in [false, true] {
                let mut invalid = fedora_before();
                invalid.relationships.capabilities.push(Capability {
                    id: CapabilityId("document-preview"),
                    acceptance_check: AcceptanceCheck::MissingCheck,
                });
                invalid.samples.remove(0);
                if reverse {
                    invalid.relationships.capabilities.reverse();
                    invalid.relationships.edges.reverse();
                }
                assert_refused(invalid, format, "taxonomy.dangling-installation");
            }

            let mut duplicate = fedora_before();
            duplicate.relationships.capabilities.push(Capability {
                id: CapabilityId("document-preview"),
                acceptance_check: AcceptanceCheck::MissingCheck,
            });
            assert_refused(duplicate, format, "taxonomy.duplicate-capability");
            assert_eq!(output(fedora_before(), format), expected);
        }
    }

    #[test]
    fn whole_demo_is_stable_when_all_inputs_are_reordered() {
        for format in FORMATS {
            let expected = render(fixtures::batches(), format).unwrap();
            let mut batches = fixtures::batches();
            batches.reverse();
            for batch in &mut batches {
                batch.samples.reverse();
                batch.relationships.capabilities.reverse();
                batch.relationships.edges.reverse();
            }
            assert_eq!(render(batches, format).unwrap(), expected);
        }
    }

    #[test]
    fn foreign_target_endpoints_stay_unresolved_even_when_present_elsewhere() {
        for format in FORMATS {
            let mut batches = fixtures::batches();
            let [fedora_before, _, macos] = &mut batches;
            let Edge::DependsOn { installation, .. } = &fedora_before.relationships.edges[0] else {
                panic!("expected the Fedora dependency fixture");
            };
            let Edge::DependsOn { dependency, .. } = &mut macos.relationships.edges[0] else {
                panic!("expected the macOS dependency fixture");
            };
            let original = std::mem::replace(dependency, installation.clone());
            let mut result = Vec::new();
            assert_eq!(
                write_report(batches, format, &mut result),
                Err("taxonomy.dangling-installation")
            );
            assert!(result.is_empty());

            let mut repaired = fixtures::batches();
            let Edge::DependsOn { dependency, .. } = &mut repaired[2].relationships.edges[0] else {
                panic!("expected the macOS dependency fixture");
            };
            *dependency = original;
            assert_eq!(
                render(repaired, format).unwrap(),
                render(fixtures::batches(), format).unwrap()
            );
        }
    }

    #[test]
    fn invalid_relationship_evidence_stays_out_of_both_formats() {
        let marker = concat!("inert", ":", "relationship-control");
        for format in FORMATS {
            let expected = output(fedora_before(), format);
            let mut invalid_check = fedora_before();
            invalid_check.relationships.capabilities[0].acceptance_check =
                AcceptanceCheck::Named(marker);
            assert_refused(invalid_check, format, "taxonomy.invalid-acceptance-check");

            let mut invalid_capability = fedora_before();
            invalid_capability.relationships.capabilities[0].id = CapabilityId(marker);
            assert_refused(invalid_capability, format, "taxonomy.dangling-capability");
            // A standalone declaration also reports its own invalid token.
            let mut invalid_declaration = fedora_before();
            invalid_declaration
                .relationships
                .capabilities
                .push(Capability {
                    id: CapabilityId(marker),
                    acceptance_check: AcceptanceCheck::MissingCheck,
                });
            assert_refused(invalid_declaration, format, "taxonomy.invalid-capability");
            assert_eq!(output(fedora_before(), format), expected);
            assert!(!String::from_utf8(expected).unwrap().contains(marker));
        }
    }
}
