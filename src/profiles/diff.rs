use super::input::{RevisionRef, read_declaration, validate_token};
use super::resolve::{
    Catalog, EffectiveEntry, EntryState, ResolveReport, resolve_revision, resolve_target,
};
use crate::cli::DiffInputs;
#[cfg(target_os = "linux")]
use crate::scan::history::compare::{Observation, ScopeFacts};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

mod report;
#[cfg(target_os = "linux")]
use report::ObservedReport;
use report::{DeclaredReport, Filters};

#[cfg(target_os = "linux")]
#[path = "evidence.rs"]
pub(super) mod evidence;

#[cfg(target_os = "linux")]
use evidence::{Binding, DependencyEvidence, Mapping, ObservedIdentity};

const INVALID_SELECTOR: &str = "diff.invalid-selector";

pub(super) fn compare(
    inputs: &DiffInputs,
    before: &str,
    after: &str,
    screen: &impl Fn(&str) -> bool,
) -> Result<DiffReport, &'static str> {
    let filters = Filters::parse(inputs, screen)?;
    for path in [inputs.input.as_deref(), inputs.mapping.as_deref()]
        .into_iter()
        .flatten()
    {
        if !screen(&path.to_string_lossy()) {
            return Err("diff.invalid-path");
        }
    }
    if [before, after].into_iter().any(saved_selector) {
        if before.starts_with("revision:")
            || before.starts_with("target:")
            || after.starts_with("target:")
        {
            return Err("diff.mixed-selectors");
        }
        #[cfg(target_os = "linux")]
        {
            return compare_observed(inputs, before, after, screen, &filters)
                .map(|report| DiffReport::Observed(Box::new(report)));
        }
        #[cfg(not(target_os = "linux"))]
        return Err("history.unsupported");
    }
    if inputs.mapping.is_some() {
        return Err("diff.unexpected-mapping");
    }
    let path = inputs.input.as_deref().ok_or("diff.input-required")?;
    let safe = |token: &str| validate_token(token).is_ok() && screen(token);
    let before = Selector::parse(before, &safe)?;
    let after = Selector::parse(after, &safe)?;
    if std::mem::discriminant(&before) != std::mem::discriminant(&after) {
        return Err("diff.mixed-selectors");
    }
    let catalog = Catalog::new(read_declaration(path)?)?;
    let before = before.resolve(&catalog, &safe)?;
    let after = after.resolve(&catalog, &safe)?;
    DeclaredReport::new(&catalog, [before, after], &safe, &filters)
        .map(|report| DiffReport::Declared(Box::new(report)))
}

fn saved_selector(selector: &str) -> bool {
    selector.starts_with("id:") || selector.starts_with("baseline:")
}

#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum DiffReport {
    Declared(Box<DeclaredReport>),
    #[cfg(target_os = "linux")]
    Observed(Box<ObservedReport>),
}

impl DiffReport {
    pub(super) fn render_text(&self) -> String {
        match self {
            Self::Declared(report) => report.render_text(),
            #[cfg(target_os = "linux")]
            Self::Observed(report) => report.render_text(),
        }
    }
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct ObservedIntent {
    mapping_source: &'static str,
    before: IntentSide,
    after: Option<IntentSide>,
    hypothetical: Option<IntentSide>,
    observations: Vec<Explanation>,
    dependencies: Vec<SideDependencies>,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct IntentSide {
    source: &'static str,
    revision: Option<RevisionRef>,
    entries: BTreeMap<String, Fact>,
    gaps: BTreeSet<&'static str>,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ObservationSide {
    Before,
    After,
    Hypothetical,
}

#[cfg(target_os = "linux")]
impl ObservationSide {
    fn label(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::After => "after",
            Self::Hypothetical => "hypothetical",
        }
    }
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct SideDependencies {
    side: ObservationSide,
    #[serde(flatten)]
    evidence: DependencyEvidence,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct Explanation {
    side: ObservationSide,
    observed: ObservedIdentity,
    #[serde(serialize_with = "report::serialize_setting")]
    setting: report::ObservedSetting,
    verdict: IntentVerdict,
    source: EvidenceSource,
    reason: IntentReason,
    selectable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    declaration_key: Option<String>,
    #[serde(skip)]
    competing_keys: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    origin: Option<RevisionRef>,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum IntentVerdict {
    Intentional,
    Drift,
    Omitted,
    ProvisionalSubstitution,
    UnmanagedAddition,
    Unknown,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum EvidenceSource {
    SuppliedMapping,
    Unknown,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
enum IntentReason {
    HistoricalIntentUnavailable,
    MappingMissing,
    MappingAmbiguous,
    DeclarationKeyUnavailable,
    ObservationUnavailable,
    MatchesDeclaredValue,
    ContradictsDeclaredValue,
    RequiredObservationAbsent,
    ExplicitOmission,
    AlternativeCorrespondence,
    ExpectedProviderUnavailable,
    AffirmativeUnmanagedStatus,
}

#[cfg(target_os = "linux")]
impl IntentReason {
    fn label(&self) -> &'static str {
        match self {
            Self::HistoricalIntentUnavailable => "historical-intent-unavailable",
            Self::MappingMissing => "mapping-missing",
            Self::MappingAmbiguous => "mapping-ambiguous",
            Self::DeclarationKeyUnavailable => "declaration-key-unavailable",
            Self::ObservationUnavailable => "observation-unavailable",
            Self::MatchesDeclaredValue => "matches-declared-value",
            Self::ContradictsDeclaredValue => "contradicts-declared-value",
            Self::RequiredObservationAbsent => "required-observation-absent",
            Self::ExplicitOmission => "explicit-omission",
            Self::AlternativeCorrespondence => "alternative-correspondence",
            Self::ExpectedProviderUnavailable => "expected-provider-unavailable",
            Self::AffirmativeUnmanagedStatus => "affirmative-unmanaged-status",
        }
    }
}

#[cfg(target_os = "linux")]
fn compare_observed(
    inputs: &DiffInputs,
    before: &str,
    after: &str,
    screen: &impl Fn(&str) -> bool,
    filters: &Filters,
) -> Result<ObservedReport, &'static str> {
    use crate::scan::history::read_observations;

    let safe = |token: &str| validate_token(token).is_ok() && screen(token);
    let alternate = after
        .strip_prefix("revision:")
        .map(|pin| parse_pin(pin, &safe))
        .transpose()?;
    let second = (after != "desired" && alternate.is_none()).then_some(after);
    let mut facts = read_observations(before, second)?;
    let projection_gaps = report::screen_retained(&mut facts, screen);
    let catalog = inputs
        .input
        .as_deref()
        .map(|path| Catalog::new(read_declaration(path)?))
        .transpose()?;
    let mapping = inputs
        .mapping
        .as_deref()
        .map(|path| Mapping::read(path, screen))
        .transpose()?
        .unwrap_or_default();
    let historical = |observation: &Observation<'_>| {
        use crate::scan::history::Target;

        let revision = match observation.target.as_ref() {
            Target::Declared {
                profile_id,
                revision_id,
                ..
            } => Some(RevisionRef {
                profile_id: profile_id.clone(),
                revision_id: revision_id.clone(),
            }),
            Target::LocalUnassigned {} => None,
        };
        let matched = catalog
            .as_ref()
            .zip(revision.as_ref())
            .filter(|(catalog, pin)| catalog.revisions.contains_key(*pin));
        if let Some((catalog, pin)) = matched {
            resolved_intent(catalog, pin, "supplied-declaration", &safe)
        } else {
            Ok(IntentSide {
                source: "unknown",
                revision,
                entries: BTreeMap::new(),
                gaps: BTreeSet::from(["historical-intent-unavailable"]),
            })
        }
    };
    let mut intent = ObservedIntent {
        mapping_source: if inputs.mapping.is_some() {
            "supplied-mapping"
        } else {
            "none"
        },
        before: historical(&facts.before)?,
        after: facts.after.as_ref().map(historical).transpose()?,
        hypothetical: alternate
            .as_ref()
            .map(|pin| {
                let catalog = catalog.as_ref().ok_or("diff.input-required")?;
                resolved_intent(catalog, pin, "hypothetical", &safe)
            })
            .transpose()?,
        observations: Vec::new(),
        dependencies: Vec::new(),
    };
    let dependencies_valid = catalog
        .as_ref()
        .is_some_and(|catalog| mapping.dependencies_allow_copy(catalog, screen));
    for side in [
        ObservationSide::Before,
        ObservationSide::After,
        ObservationSide::Hypothetical,
    ] {
        let pin = match side {
            ObservationSide::Before => Some(&intent.before),
            ObservationSide::After => intent.after.as_ref(),
            ObservationSide::Hypothetical => intent.hypothetical.as_ref(),
        };
        if let Some(pin) = pin {
            let revision = pin.revision.as_ref().filter(|_| pin.source != "unknown");
            let dependencies = mapping.dependencies_for(catalog.as_ref(), revision, &safe)?;
            intent.observations.extend(explain_observation(
                side,
                pin,
                &facts,
                &mapping,
                dependencies_valid,
                match side {
                    ObservationSide::Before | ObservationSide::Hypothetical => &intent.before,
                    ObservationSide::After => intent.after.as_ref().expect("after intent exists"),
                },
                screen,
            ));
            intent.dependencies.push(SideDependencies {
                side,
                evidence: dependencies,
            });
        }
    }
    Ok(ObservedReport::new(facts, intent, filters, projection_gaps))
}

#[cfg(target_os = "linux")]
fn explain_observation(
    side: ObservationSide,
    intent: &IntentSide,
    facts: &crate::scan::history::RetainedReport,
    mapping: &Mapping,
    dependencies_valid: bool,
    historical: &IntentSide,
    safe: &impl Fn(&str) -> bool,
) -> Vec<Explanation> {
    let after = matches!(side, ObservationSide::After);
    let revision = intent
        .revision
        .as_ref()
        .filter(|_| intent.source != "unknown");
    let historically_bound =
        historical.source == "supplied-declaration" && revision == historical.revision.as_ref();
    let evidence = mapping
        .for_observation(facts, after, revision, dependencies_valid)
        .expect("intent side has a retained observation");
    let absence: BTreeMap<_, &ScopeFacts> = facts
        .coverage
        .iter()
        .filter_map(|scope| {
            let facts = if after { &scope.after } else { &scope.before };
            facts
                .as_ref()
                .map(|facts| ((scope.at.collector, scope.at.scope), facts))
        })
        .collect();
    evidence
        .identities()
        .map(|observed| {
            let mut row = Explanation {
                side,
                observed: observed.clone(),
                setting: report::ObservedSetting::new(
                    observed.clone(),
                    if after {
                        facts.after.as_ref().unwrap()
                    } else {
                        &facts.before
                    },
                ),
                verdict: IntentVerdict::Unknown,
                source: EvidenceSource::Unknown,
                reason: IntentReason::HistoricalIntentUnavailable,
                selectable: false,
                declaration_key: None,
                competing_keys: BTreeSet::new(),
                origin: None,
            };
            if revision.is_none() {
                return row;
            }
            let binding = evidence.binding(observed, safe);
            match binding {
                Binding::Field(key) => {
                    let proven_absent = evidence.proves_absence(observed)
                        && absence
                            .get(&(observed.collector, observed.scope))
                            .is_some_and(|scope| scope.absence_eligible);
                    let scalar = evidence.unique_scalar(observed, safe);
                    let selectable =
                        historically_bound && evidence.select_scalar(key, safe).is_some();
                    row.explain_field(
                        key,
                        intent.entries.get(key),
                        scalar,
                        proven_absent,
                        selectable,
                    );
                }
                Binding::ExpectedAlternative(key) | Binding::Alternative(key) => {
                    row.source = EvidenceSource::SuppliedMapping;
                    row.declaration_key = Some(key.into());
                    if let Some(Fact::Set { detail, .. }) = intent.entries.get(key) {
                        row.origin = Some(detail.origin.clone());
                        if matches!(binding, Binding::Alternative(_)) {
                            row.verdict = IntentVerdict::ProvisionalSubstitution;
                            row.reason = IntentReason::AlternativeCorrespondence;
                        } else {
                            row.reason = IntentReason::ExpectedProviderUnavailable;
                        }
                    } else {
                        row.reason = IntentReason::DeclarationKeyUnavailable;
                    }
                }
                Binding::Unmanaged => {
                    row.verdict = IntentVerdict::UnmanagedAddition;
                    row.source = EvidenceSource::SuppliedMapping;
                    row.reason = IntentReason::AffirmativeUnmanagedStatus;
                }
                Binding::Missing => row.reason = IntentReason::MappingMissing,
                Binding::Ambiguous => {
                    row.source = EvidenceSource::SuppliedMapping;
                    row.reason = IntentReason::MappingAmbiguous;
                    row.competing_keys = evidence.competing_keys(observed);
                }
            }
            row
        })
        .collect()
}

#[cfg(target_os = "linux")]
impl Explanation {
    fn explain_field(
        &mut self,
        key: &str,
        entry: Option<&Fact>,
        scalar: Option<&str>,
        proven_absent: bool,
        selectable: bool,
    ) {
        self.source = EvidenceSource::SuppliedMapping;
        self.declaration_key = Some(key.into());
        let (verdict, reason, origin) = match entry {
            Some(Fact::Omitted { detail }) => (
                IntentVerdict::Omitted,
                IntentReason::ExplicitOmission,
                Some(&detail.origin),
            ),
            Some(Fact::Set { value, detail }) => {
                self.selectable = selectable;
                let (verdict, reason) = match scalar {
                    Some(observed) if observed == value => (
                        IntentVerdict::Intentional,
                        IntentReason::MatchesDeclaredValue,
                    ),
                    Some(_) => (IntentVerdict::Drift, IntentReason::ContradictsDeclaredValue),
                    None if proven_absent => (
                        IntentVerdict::Drift,
                        IntentReason::RequiredObservationAbsent,
                    ),
                    None => (IntentVerdict::Unknown, IntentReason::ObservationUnavailable),
                };
                (verdict, reason, Some(&detail.origin))
            }
            _ => (
                IntentVerdict::Unknown,
                IntentReason::DeclarationKeyUnavailable,
                None,
            ),
        };
        self.verdict = verdict;
        self.reason = reason;
        self.origin = origin.cloned();
    }
}

#[cfg(target_os = "linux")]
fn resolved_intent(
    catalog: &Catalog,
    pin: &RevisionRef,
    source: &'static str,
    safe: &impl Fn(&str) -> bool,
) -> Result<IntentSide, &'static str> {
    let report = resolve_revision(catalog, pin)?;
    let mut gaps = BTreeSet::new();
    let entries = screened_entries(catalog, &report, safe, &mut gaps)?;
    Ok(IntentSide {
        source,
        revision: Some(pin.clone()),
        entries,
        gaps,
    })
}

enum Selector<'a> {
    Revision(RevisionRef),
    Target {
        id: &'a str,
        expected: Option<RevisionRef>,
    },
}

impl<'a> Selector<'a> {
    fn parse(selector: &'a str, safe: &impl Fn(&str) -> bool) -> Result<Self, &'static str> {
        if let Some(pin) = selector.strip_prefix("revision:") {
            return parse_pin(pin, safe).map(Self::Revision);
        }
        let target = selector.strip_prefix("target:").ok_or(INVALID_SELECTOR)?;
        let (id, pin) = target
            .split_once('@')
            .map_or((target, None), |(id, pin)| (id, Some(pin)));
        if !safe(id) {
            return Err(INVALID_SELECTOR);
        }
        let expected = pin.map(|pin| parse_pin(pin, safe)).transpose()?;
        Ok(Self::Target { id, expected })
    }

    fn resolve(
        self,
        catalog: &Catalog,
        safe: &impl Fn(&str) -> bool,
    ) -> Result<ResolvedSide, &'static str> {
        match self {
            Self::Revision(pin) => Ok(ResolvedSide {
                intent: resolve_revision(catalog, &pin)?,
                side: Side {
                    revision: pin,
                    source: "profile-revision",
                    target_id: None,
                },
            }),
            Self::Target { id, expected } => {
                let report = resolve_target(catalog, id)?;
                let assignment = report.assignment;
                if !safe_revision(assignment, safe) {
                    return Err("diff.assignment-withheld");
                }
                if expected.as_ref().is_some_and(|pin| pin != assignment) {
                    return Err("diff.pin-mismatch");
                }
                Ok(ResolvedSide {
                    intent: report.intent,
                    side: Side {
                        revision: assignment.clone(),
                        source: "target-assignment",
                        target_id: Some(id.into()),
                    },
                })
            }
        }
    }
}

fn parse_pin(pin: &str, safe: &impl Fn(&str) -> bool) -> Result<RevisionRef, &'static str> {
    let (profile, revision) = pin.split_once('/').ok_or(INVALID_SELECTOR)?;
    if !safe(profile) || !safe(revision) {
        return Err(INVALID_SELECTOR);
    }
    Ok(RevisionRef {
        profile_id: profile.into(),
        revision_id: revision.into(),
    })
}

fn safe_revision(revision: &RevisionRef, safe: &impl Fn(&str) -> bool) -> bool {
    safe(&revision.profile_id) && safe(&revision.revision_id)
}

struct ResolvedSide {
    side: Side,
    intent: ResolveReport,
}

#[derive(Serialize)]
struct Side {
    revision: RevisionRef,
    source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_id: Option<String>,
}

#[derive(Default, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
enum Fact {
    #[default]
    Absent,
    Omitted {
        #[serde(flatten)]
        detail: Detail,
    },
    Set {
        value: String,
        #[serde(flatten)]
        detail: Detail,
    },
    Withheld {
        #[serde(flatten)]
        detail: Option<Detail>,
    },
}

#[derive(Serialize)]
struct Detail {
    origin: RevisionRef,
    provenance: &'static str,
}

fn screened_entries(
    catalog: &Catalog,
    report: &ResolveReport,
    safe: &impl Fn(&str) -> bool,
    gaps: &mut BTreeSet<&'static str>,
) -> Result<BTreeMap<String, Fact>, &'static str> {
    let ancestor_keys: BTreeSet<_> = catalog
        .ancestry(&report.revision)?
        .into_iter()
        .skip(1)
        .flat_map(|pin| {
            catalog.revisions[pin]
                .entries
                .iter()
                .map(|entry| &entry.key)
        })
        .collect();
    let mut facts = BTreeMap::new();
    for entry in &report.entries {
        if !safe(&entry.key) {
            gaps.insert("identity-withheld");
            continue;
        }
        let fact = screen_entry(entry, &report.revision, &ancestor_keys, safe, gaps);
        facts.insert(entry.key.clone(), fact);
    }
    Ok(facts)
}

fn screen_entry(
    entry: &EffectiveEntry,
    revision: &RevisionRef,
    ancestor_keys: &BTreeSet<&String>,
    safe: &impl Fn(&str) -> bool,
    gaps: &mut BTreeSet<&'static str>,
) -> Fact {
    if !safe_revision(&entry.origin, safe) {
        gaps.insert("origin-withheld");
        return Fact::Withheld { detail: None };
    }
    let detail = Detail {
        origin: entry.origin.clone(),
        provenance: if &entry.origin != revision {
            "inherited"
        } else if ancestor_keys.contains(&entry.key) {
            "local-override"
        } else {
            "local"
        },
    };
    match &entry.state {
        EntryState::Set { value } if safe(value) => Fact::Set {
            value: value.clone(),
            detail,
        },
        EntryState::Set { .. } => {
            gaps.insert("value-withheld");
            Fact::Withheld {
                detail: Some(detail),
            }
        }
        EntryState::Omitted => Fact::Omitted { detail },
    }
}

impl fmt::Display for Side {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(id) = &self.target_id {
            write!(output, "target {id} assigned ")?;
        }
        write!(output, "{} ({})", self.revision, self.source)
    }
}

impl fmt::Display for Fact {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        let detail = match self {
            Self::Absent => return output.write_str("absent"),
            Self::Omitted { detail } => {
                output.write_str("omitted")?;
                Some(detail)
            }
            Self::Set { value, detail } => {
                write!(output, "set {value}")?;
                Some(detail)
            }
            Self::Withheld { detail } => {
                output.write_str("withheld")?;
                detail.as_ref()
            }
        };
        if let Some(detail) = detail {
            write!(output, " ({}, origin {})", detail.provenance, detail.origin)?;
        }
        Ok(())
    }
}
