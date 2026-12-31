//! Wire format for an immutable snapshot and the checks at its read boundary.

use super::super::{CoverageReason, packages, presence, projects, registry};
use super::{
    Capture, INCOMPATIBLE, INVALID, LIMIT, Report, ScanProjection, ScopeEvidence, ScopeProofs,
    VERSION, complete_scopes, valid_scope_proof,
};
use crate::records::CoverageStatus;
use crate::records::live::{
    Collector, CollectorScope, Field, IdRule, ItemClass, LiveKey, LiveScope, LiveState, LiveTarget,
    SafeId, ScanItem, ScopeOutcome, retained_digest,
};
use crate::sanitizer::Sanitizer;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const MAX_SCOPES: usize = 128;
const MAX_ITEMS: usize = 1_000_000;
const MAX_VERSIONS: usize = 20_000;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot<C, R, K, S> {
    version: u16,
    capture: C,
    coverage: Vec<Coverage<R>>,
    items: Vec<Item<K, S>>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Coverage<R> {
    at: CollectorScope,
    status: CoverageStatus,
    reasons: R,
    withheld_identities: usize,
    withheld_values: usize,
    duplicate_identities: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    evidence: Option<ScopeEvidence>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Item<K, S> {
    key: K,
    state: S,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredKey {
    target: LiveTarget,
    collector: Collector,
    scope: LiveScope,
    class: ItemClass,
    name: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    slot: Option<String>,
}

type StoredWire = Snapshot<Capture, Vec<CoverageReason>, StoredKey, LiveState<String>>;

pub(super) fn encode<'a>(
    capture: &'a Capture,
    scan: &'a ScanProjection,
    report: &'a Report<'_>,
    evidence: &'a ScopeProofs,
) -> impl Serialize + 'a {
    Snapshot {
        version: VERSION,
        capture,
        // Report rows follow projection order and include post-screening reason codes.
        coverage: scan
            .coverage
            .iter()
            .zip(&report.coverage)
            .map(|((&at, outcome), row)| Coverage {
                at,
                status: outcome.status,
                reasons: &row.reasons,
                withheld_identities: outcome.withheld_identities,
                withheld_values: outcome.withheld_values,
                duplicate_identities: outcome.duplicate_identities,
                evidence: evidence.get(&at).cloned(),
            })
            .collect(),
        items: scan
            .items
            .iter()
            .map(|item| Item {
                key: &item.key,
                state: &item.state,
            })
            .collect(),
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct StoredSnapshot {
    pub(super) capture: Capture,
    pub(super) projection: ScanProjection,
    pub(super) reasons: BTreeMap<CollectorScope, BTreeSet<CoverageReason>>,
    pub(super) evidence: ScopeProofs,
}

pub(super) fn decode(bytes: &[u8], entry: &Capture) -> Result<StoredSnapshot, &'static str> {
    let wire: StoredWire = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    if wire.version != VERSION {
        return Err(INCOMPATIBLE);
    }
    wire.capture.validate()?;
    if &wire.capture != entry {
        return Err(INVALID);
    }
    if wire.coverage.len() > MAX_SCOPES || wire.items.len() > MAX_ITEMS {
        return Err(LIMIT);
    }
    let known: BTreeSet<_> = registry().into_iter().map(|spec| spec.at).collect();
    let mut reasons = BTreeMap::new();
    let mut coverage = BTreeMap::new();
    let mut evidence = ScopeProofs::new();
    for row in wire.coverage {
        if !known.contains(&row.at)
            || coverage
                .last_key_value()
                .is_some_and(|(at, _)| *at >= row.at)
        {
            return Err(INVALID);
        }
        validate_coverage(&row)?;
        if let Some(proof) = row.evidence {
            if !observed(row.status)
                || row.reasons.contains(&CoverageReason::UnstableObservation)
                || row.reasons.contains(&CoverageReason::ExtraInstallations)
                || !valid_scope_proof(row.at, &proof)
            {
                return Err(INVALID);
            }
            evidence.insert(row.at, proof);
        }
        reasons.insert(row.at, row.reasons.into_iter().collect());
        coverage.insert(
            row.at,
            ScopeOutcome {
                status: row.status,
                withheld_identities: row.withheld_identities,
                withheld_values: row.withheld_values,
                duplicate_identities: row.duplicate_identities,
            },
        );
    }
    let sanitizer = Sanitizer::new();
    let screen = |bytes: &[u8]| {
        sanitizer
            .scan_bytes(bytes, Path::new("scan/identifier"))
            .is_none()
    };
    let mut items = Vec::<ScanItem>::with_capacity(wire.items.len());
    let mut withheld = BTreeMap::<CollectorScope, usize>::new();
    for item in wire.items {
        let at = CollectorScope {
            collector: item.key.collector,
            scope: item.key.scope,
        };
        if !coverage.get(&at).is_some_and(|row| observed(row.status)) {
            return Err(INVALID);
        }
        let item = checked_item(item, &screen)?;
        if items.last().is_some_and(|last| last.key >= item.key) {
            return Err(INVALID);
        }
        *withheld.entry(at).or_default() += item.state.withheld_values();
        items.push(item);
    }
    if coverage
        .iter()
        .any(|(at, row)| withheld.get(at).copied().unwrap_or_default() != row.withheld_values)
    {
        return Err(INVALID);
    }
    let projection = ScanProjection {
        representation_version: entry.representation_version,
        normalization_version: entry.normalization_version,
        captured_at: entry.captured_at,
        digest: retained_digest(&items).ok_or(INVALID)?,
        coverage,
        items,
    };
    let recomputed = Report::new(&projection, &reasons);
    if recomputed.digest != entry.digest || recomputed.summary != entry.summary {
        return Err(INVALID);
    }
    let snapshot = StoredSnapshot {
        capture: wire.capture,
        projection,
        reasons,
        evidence,
    };
    if complete_scopes(&snapshot.projection, &snapshot.evidence) != entry.complete_scopes {
        return Err(INVALID);
    }
    Ok(snapshot)
}

fn observed(status: CoverageStatus) -> bool {
    matches!(status, CoverageStatus::Complete | CoverageStatus::Partial)
}

fn validate_coverage(row: &Coverage<Vec<CoverageReason>>) -> Result<(), &'static str> {
    let counts_and_reasons = [
        (row.withheld_identities, CoverageReason::IdentifierWithheld),
        (row.withheld_values, CoverageReason::ValueWithheld),
        (row.duplicate_identities, CoverageReason::DuplicateIdentity),
    ];
    if row.reasons.windows(2).any(|pair| pair[0] >= pair[1])
        || (row.status == CoverageStatus::Complete) != row.reasons.is_empty()
        || counts_and_reasons.iter().any(|&(count, reason)| {
            count > MAX_ITEMS
                || (count > 0 && row.status != CoverageStatus::Partial)
                || (count > 0) != row.reasons.contains(&reason)
        })
    {
        return Err(INVALID);
    }
    let excluded = matches!(
        row.reasons.as_slice(),
        [CoverageReason::NotSelected | CoverageReason::ExcludedByRequest]
    );
    if (row.status == CoverageStatus::Excluded) != excluded
        || (!excluded
            && row.reasons.iter().any(|reason| {
                matches!(
                    reason,
                    CoverageReason::NotSelected | CoverageReason::ExcludedByRequest
                )
            }))
    {
        return Err(INVALID);
    }
    Ok(())
}

fn checked_item(
    item: Item<StoredKey, LiveState<String>>,
    screen: &dyn Fn(&[u8]) -> bool,
) -> Result<ScanItem, &'static str> {
    use Collector::*;
    use ItemClass::*;
    let StoredKey {
        target,
        collector,
        scope,
        class,
        name,
        slot,
    } = item.key;
    let id = |text, rule| SafeId::from_retained(text, rule, screen).ok_or(INVALID);
    let name_rule = match (collector, class, &item.state) {
        (RpmOstree, Packages, LiveState::Package { .. })
        | (Flatpak, Applications, LiveState::Package { .. })
        | (Homebrew, DevelopmentTools | Applications, LiveState::Package { .. })
        | (Rustup | Python | Node, LanguageRuntimes, LiveState::Package { .. })
        | (Mise, DevelopmentTools | LanguageRuntimes, LiveState::Package { .. }) => IdRule::Package,
        (UserServices, Services, LiveState::Unit { .. }) => IdRule::Unit,
        (Config, Configuration, LiveState::Presence { .. })
            if presence::CONFIG.contains(&name.as_str()) =>
        {
            IdRule::Label
        }
        (Directories, Unclassified, LiveState::Presence { .. })
            if presence::DIRECTORIES.contains(&name.as_str()) =>
        {
            IdRule::Label
        }
        (Collector::Projects, ItemClass::Projects, LiveState::Manifest { manifest })
            if projects::MANIFESTS.contains(&manifest.as_str())
                && project_label(&name, manifest) =>
        {
            IdRule::Path
        }
        _ => return Err(INVALID),
    };
    let slot = match (collector, slot, &item.state) {
        (RpmOstree, slot, LiveState::Package { origin, .. })
            if packages::retained_rpm_slot(slot.as_deref(), origin) =>
        {
            slot.map(|slot| id(slot, IdRule::Label)).transpose()?
        }
        // Older partial reads can carry a missing branch. Keep the same
        // checked reference grammar as the collector for retained slots.
        (Flatpak, Some(slot), _) if slot.contains('/') => Some(id(slot, IdRule::Reference)?),
        (_, None, _) if !matches!(collector, RpmOstree | Flatpak) => None,
        _ => return Err(INVALID),
    };
    let state = match item.state {
        LiveState::Presence { presence } => LiveState::Presence { presence },
        LiveState::Package {
            versions,
            requested,
            origin,
        } => LiveState::Package {
            versions: map_field(versions, |list| {
                if list.is_empty()
                    || list.len() > MAX_VERSIONS
                    || list.windows(2).any(|pair| pair[0] >= pair[1])
                {
                    return Err(INVALID);
                }
                list.into_iter()
                    .map(|text| id(text, IdRule::Version))
                    .collect()
            })?,
            requested,
            origin: map_field(origin, |text| id(text, IdRule::Reference))?,
        },
        LiveState::Unit {
            state,
            preset,
            local,
            instances_withheld,
        } => LiveState::Unit {
            state: map_field(state, |text| id(text, IdRule::Unit))?,
            preset: map_field(preset, |text| id(text, IdRule::Unit))?,
            local,
            instances_withheld,
        },
        LiveState::Manifest { manifest } => LiveState::Manifest {
            manifest: id(manifest, IdRule::Label)?,
        },
    };
    Ok(ScanItem {
        key: LiveKey {
            target,
            collector,
            scope,
            class,
            name: id(name, name_rule)?,
            slot,
        },
        state,
    })
}

fn map_field<T, U>(
    field: Field<T>,
    check: impl FnOnce(T) -> Result<U, &'static str>,
) -> Result<Field<U>, &'static str> {
    match field {
        Field::Known(value) => check(value).map(Field::Known),
        Field::Unknown => Ok(Field::Unknown),
        Field::Withheld => Ok(Field::Withheld),
    }
}

fn project_label(path: &str, manifest: &str) -> bool {
    let relative = path.strip_prefix("~/").or_else(|| {
        let (number, tail) = path.strip_prefix("<root-")?.split_once(">/")?;
        (!number.starts_with('0')
            && number.bytes().all(|byte| byte.is_ascii_digit())
            && number.parse::<usize>().is_ok())
        .then_some(tail)
    });
    relative.is_some_and(|path| {
        path.split('/')
            .all(|component| !matches!(component, "" | "." | ".."))
            && path.rsplit('/').next() == Some(manifest)
    })
}
