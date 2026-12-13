//! Checked in-memory installation identity for the demonstration.

use super::classification::{Row, classify, safe_token};
use super::{Batch, Evidence, Sample, Scope, ScopeKind};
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

impl Display for TargetId {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct ProviderId(&'static str);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct SlotId(&'static str);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct ScopeId {
    kind: ScopeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    principal: Option<&'static str>,
}

impl Display for ScopeId {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(self.kind.label())?;
        if let Some(principal) = self.principal {
            write!(output, "/{principal}")?;
        }
        Ok(())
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

impl InstallationKey {
    /// Address a known system installation in the embedded fixture.
    pub(super) fn system(
        class: &'static str,
        name: &str,
        target: &'static str,
        provider: &'static str,
        slot: &'static str,
    ) -> Self {
        Self {
            component: ComponentId {
                class,
                name: name.to_owned(),
            },
            target: TargetId(target),
            scope: ScopeId {
                kind: ScopeKind::System,
                principal: None,
            },
            provider: ProviderId(provider),
            slot: SlotId(slot),
        }
    }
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
    pub(super) installation_key: Option<InstallationKey>,
    identity_status: IdentityStatus,
    #[serde(flatten)]
    row: Row,
    component_id: ComponentId,
    target: Evidence<TargetId>,
    scope_principal: Evidence<&'static str>,
    installation_slot: Evidence<&'static str>,
    version: Evidence<String>,
    content_hash: Evidence<&'static str>,
    captured_at: Evidence<u64>,
}

#[derive(Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
enum IdentityStatus {
    Resolved,
    Unresolved,
}

impl ReportRow {
    pub(super) fn write_text(&self, output: &mut String) -> fmt::Result {
        self.row.write_text(output)?;
        write!(
            output,
            " | batch={} | component={} | target={} | scope_principal={} | installation_slot={}",
            self.batch,
            self.component_id,
            self.target,
            self.scope_principal,
            self.installation_slot,
        )?;
        write!(
            output,
            " | version={} | content_hash={} | captured_at={} | installation=",
            self.version, self.content_hash, self.captured_at,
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

fn checked_evidence(raw: Evidence<&str>) -> Result<Evidence<&str>, &'static str> {
    if let Evidence::Observed(value) = raw {
        checked_id(value)?;
    }
    Ok(raw)
}

fn checked_scope(scope: Evidence<Scope>) -> Result<Option<ScopeId>, &'static str> {
    let Evidence::Observed(scope) = scope else {
        return Ok(None);
    };
    let principal = match (scope.kind, scope.principal) {
        (ScopeKind::User, Evidence::Observed(principal)) => Some(checked_id(principal)?),
        (ScopeKind::System, Evidence::KnownAbsent) => None,
        (_, Evidence::Unknown) => return Ok(None),
        _ => return Err("taxonomy.invalid-identity"),
    };
    Ok(Some(ScopeId {
        kind: scope.kind,
        principal,
    }))
}

fn checked_row(
    batch: &'static str,
    target: Evidence<TargetId>,
    sample: Sample,
) -> Result<ReportRow, &'static str> {
    let mut row = classify(sample.observation)?;
    let component_id = ComponentId {
        class: row.class,
        name: row.name.clone(),
    };
    let scope = checked_scope(row.dimensions.scope)?;
    let scope_principal = match row.dimensions.scope {
        Evidence::Observed(scope) => scope.principal,
        Evidence::KnownAbsent => Evidence::KnownAbsent,
        Evidence::Unknown => Evidence::Unknown,
    };
    let slot = checked_evidence(sample.slot)?.map(SlotId);
    checked_evidence(sample.version)?;
    checked_evidence(sample.content_hash)?;
    let installation_key = match (target, scope, slot) {
        (Evidence::Observed(target), Some(scope), Evidence::Observed(slot)) => {
            Some(InstallationKey {
                component: component_id.clone(),
                target,
                scope,
                provider: ProviderId(checked_id(row.source)?),
                slot,
            })
        }
        _ => None,
    };
    let identity_status = if installation_key.is_some() {
        IdentityStatus::Resolved
    } else {
        IdentityStatus::Unresolved
    };
    let version = row.reconcile_version(sample.version)?;
    Ok(ReportRow {
        batch,
        installation_key,
        identity_status,
        row,
        component_id,
        target,
        scope_principal,
        installation_slot: sample.slot,
        version,
        content_hash: sample.content_hash,
        captured_at: sample.captured_at,
    })
}

pub(super) fn index_batch(batch: Batch) -> Result<Vec<ReportRow>, &'static str> {
    checked_id(batch.id)?;
    let target = checked_evidence(batch.target)?.map(TargetId);
    let mut keys = BTreeSet::new();
    let mut issues = BTreeSet::new();
    let mut rows = Vec::with_capacity(batch.samples.len());
    for sample in batch.samples {
        match checked_row(batch.id, target, sample) {
            Ok(row) => {
                if let Some(key) = &row.installation_key
                    && !keys.insert(key.clone())
                {
                    issues.insert("taxonomy.duplicate-installation");
                } else {
                    rows.push(row);
                }
            }
            Err(code) => {
                issues.insert(code);
            }
        }
    }
    match issues.first() {
        Some(code) => Err(code),
        None => Ok(rows),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::TaxonomyFormat;
    use crate::taxonomy::classification::InputToken::Synthetic;
    use crate::taxonomy::{
        Evidence::{KnownAbsent, Observed, Unknown},
        fixtures, render,
    };

    fn viewer() -> Sample {
        let [before, ..] = fixtures::batches();
        before.samples[0]
    }

    #[test]
    fn changing_and_restoring_each_mutable_field_preserves_identity() {
        let sample = viewer();
        let row = |sample| {
            checked_row("before", Observed(TargetId("fedora-workstation")), sample).unwrap()
        };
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
        let before =
            checked_row("before", Observed(TargetId("fedora-workstation")), sample).unwrap();
        let other_target =
            checked_row("before", Observed(TargetId("another-workstation")), sample).unwrap();
        assert_eq!(before.component_id, other_target.component_id);
        assert_ne!(before.installation_key, other_target.installation_key);

        let mut renamed = sample;
        renamed.observation.name = Synthetic("org.example.Other");
        let renamed =
            checked_row("before", Observed(TargetId("fedora-workstation")), renamed).unwrap();
        assert_ne!(renamed.component_id, before.component_id);
        assert_ne!(renamed.installation_key, before.installation_key);
    }

    fn fixture_batch(samples: Vec<Sample>) -> Batch {
        Batch {
            id: "fedora-check",
            target: Observed("fedora-workstation"),
            samples,
            relationships: Default::default(),
        }
    }

    #[test]
    fn scope_requires_consistent_principal_evidence() {
        for kind in [ScopeKind::System, ScopeKind::User] {
            let scope = |principal| checked_scope(Observed(Scope { kind, principal }));
            assert_eq!(scope(Unknown).unwrap(), None);
            let (bad, good) = match kind {
                ScopeKind::System => (Observed("demo-user"), KnownAbsent),
                ScopeKind::User => (KnownAbsent, Observed("demo-user")),
            };
            assert_eq!(scope(bad), Err("taxonomy.invalid-identity"));
            assert!(scope(good).unwrap().is_some());
        }
    }

    #[test]
    fn version_sources_must_agree() {
        use crate::taxonomy::classification::{InputToken::Reference, SafeReference};
        let check = |comparable_value, version| {
            let mut input = viewer();
            input.observation.kind = "package";
            input.observation.comparable_value = comparable_value;
            input.version = version;
            checked_row("versions", Unknown, input).map(|row| serde_json::to_value(row).unwrap())
        };
        let one = Observed(Synthetic("1"));
        for (comparison, version) in [
            (one, Observed("2")),
            (one, KnownAbsent),
            (KnownAbsent, Observed("1")),
            (Observed(Reference(SafeReference::Credential)), Unknown),
            (Unknown, Observed("ref.demo.developer-data")),
            (Observed(Synthetic("ref.demo.credential")), Unknown),
        ] {
            assert_eq!(check(comparison, version), Err("taxonomy.invalid-version"));
        }
        for (comparison, version, expected) in [
            (one, Observed("1"), Observed("1")),
            (one, Unknown, Observed("1")),
            (Unknown, Observed("1"), Observed("1")),
            (KnownAbsent, Unknown, KnownAbsent),
            (Unknown, KnownAbsent, KnownAbsent),
            (KnownAbsent, KnownAbsent, KnownAbsent),
            (Unknown, Unknown, Unknown),
        ] {
            let row = check(comparison, version).unwrap();
            assert_eq!(row["version"], serde_json::to_value(expected).unwrap());
            assert_eq!(row["comparison"]["value"], row["version"]);
        }
    }

    #[test]
    fn changing_each_identity_part_distinguishes_the_installation() {
        let mut original = viewer();
        let scope = Scope {
            kind: ScopeKind::User,
            principal: Observed("demo-user"),
        };
        original.observation.dimensions.scope = Observed(scope);
        let target = Observed(TargetId("fedora-workstation"));
        let baseline = checked_row("before", target, original)
            .unwrap()
            .installation_key;
        assert!(baseline.is_some());

        type CopyPart = fn(&mut Sample, &mut Evidence<TargetId>, Sample, Evidence<TargetId>);
        let changes: [(&str, CopyPart); 5] = [
            ("component", |to, _, from, _| {
                to.observation.name = from.observation.name
            }),
            ("target", |_, to, _, from| *to = from),
            ("scope", |to, _, from, _| {
                to.observation.dimensions.scope = from.observation.dimensions.scope;
            }),
            ("provider", |to, _, from, _| {
                to.observation.source = from.observation.source
            }),
            ("slot", |to, _, from, _| to.slot = from.slot),
        ];
        let mut other_user = original;
        other_user.observation.dimensions.scope = Observed(Scope {
            principal: Observed("other-user"),
            ..scope
        });
        let other_key = checked_row("before", target, other_user)
            .unwrap()
            .installation_key;
        assert!(other_key.is_some());
        assert_ne!(other_key, baseline);

        let mut variant = original;
        variant.observation.name = Synthetic("org.example.Other");
        variant.observation.source = "other-provider";
        variant.observation.dimensions.scope = Observed(Scope::SYSTEM);
        variant.slot = Observed("viewer-parallel");

        for (part, copy) in changes {
            let mut input = original;
            let mut input_target = target;
            copy(
                &mut input,
                &mut input_target,
                variant,
                Observed(TargetId("other-target")),
            );
            let key = checked_row("before", input_target, input)
                .unwrap()
                .installation_key;
            assert!(key.is_some(), "{part} made the installation unresolved");
            assert_ne!(key, baseline, "{part} did not change identity");
            copy(&mut input, &mut input_target, original, target);
            assert_eq!(
                checked_row("before", input_target, input)
                    .unwrap()
                    .installation_key,
                baseline,
                "{part} did not restore identity"
            );
        }
    }

    #[test]
    fn missing_identity_evidence_never_enters_the_index() {
        let complete = viewer();
        let mut missing_principal = complete;
        missing_principal.observation.dimensions.scope = Observed(Scope {
            kind: ScopeKind::User,
            principal: Unknown,
        });
        let mut missing_scope = complete;
        missing_scope.observation.dimensions.scope = Unknown;
        let samples = vec![
            complete,
            Sample {
                slot: Unknown,
                ..complete
            },
            Sample {
                slot: KnownAbsent,
                ..complete
            },
            missing_principal,
            missing_scope,
        ];
        let rows = index_batch(fixture_batch(samples)).unwrap();
        assert_eq!(rows.len(), 5);
        assert_eq!(
            rows.iter()
                .filter(|row| row.installation_key.is_some())
                .count(),
            1
        );
        assert_eq!(rows[1].installation_slot, Unknown);
        assert_eq!(rows[2].installation_slot, KnownAbsent);
        let mut no_target = fixture_batch(vec![complete]);
        no_target.target = Unknown;
        assert!(
            index_batch(no_target).unwrap()[0]
                .installation_key
                .is_none()
        );
    }

    #[test]
    fn duplicate_keys_fail_in_either_order_and_a_distinct_slot_repairs_the_batch() {
        let first = viewer();
        for replacement_version in [first.version, Observed("2.0.0")] {
            let second = Sample {
                version: replacement_version,
                ..first
            };
            for format in [TaxonomyFormat::Text, TaxonomyFormat::Json] {
                let failure = |samples| render([fixture_batch(samples)], format).unwrap_err();
                assert_eq!(
                    failure(vec![first, second]),
                    "taxonomy.duplicate-installation"
                );
                assert_eq!(
                    failure(vec![second, first]),
                    "taxonomy.duplicate-installation"
                );

                let second = Sample {
                    slot: Observed("viewer-parallel"),
                    ..second
                };
                let corrected = |samples| render([fixture_batch(samples)], format).unwrap();
                let report = corrected(vec![first, second]);
                assert_eq!(report, corrected(vec![second, first]));
                assert!(report.contains("viewer-primary"));
                assert!(report.contains("viewer-parallel"));
            }
        }
    }

    #[test]
    fn invalid_key_parts_are_redacted_and_issue_order_is_stable() {
        const MARKER: &str = "INERT-KEY-642";
        const INVALID: &str = "INERT-KEY-642 / raw spelling";
        let complete = viewer();
        let bad_slot = Sample {
            slot: Observed(INVALID),
            ..complete
        };
        let mut bad_principal = complete;
        bad_principal.observation.dimensions.scope = Observed(Scope {
            kind: ScopeKind::User,
            principal: Observed(INVALID),
        });
        let mut bad_provider = complete;
        bad_provider.observation.source = INVALID;
        for format in [TaxonomyFormat::Text, TaxonomyFormat::Json] {
            let failure = |samples| render([fixture_batch(samples)], format).unwrap_err();
            for sample in [bad_slot, bad_principal] {
                let first = failure(vec![complete, sample]);
                assert_eq!(first, "taxonomy.invalid-identity");
                assert_eq!(first.as_bytes(), failure(vec![sample, complete]).as_bytes());
                assert!(!first.contains(MARKER));
            }
            let multiple = failure(vec![bad_slot, bad_provider]);
            assert_eq!(multiple, failure(vec![bad_provider, bad_slot]));
            assert!(!multiple.contains(MARKER));

            let mut bad_target = fixture_batch(vec![complete]);
            bad_target.target = Observed(INVALID);
            assert_eq!(
                render([bad_target], format).unwrap_err(),
                "taxonomy.invalid-identity"
            );
            let mut bad_batch = fixture_batch(vec![complete]);
            bad_batch.id = INVALID;
            assert_eq!(
                render([bad_batch], format).unwrap_err(),
                "taxonomy.invalid-identity"
            );
            let duplicate_batch = [fixture_batch(vec![complete]), fixture_batch(vec![complete])];
            assert_eq!(
                render(duplicate_batch, format).unwrap_err(),
                "taxonomy.duplicate-batch"
            );
            assert!(
                !render([fixture_batch(vec![complete])], format)
                    .unwrap()
                    .contains(MARKER)
            );
        }
    }
}
