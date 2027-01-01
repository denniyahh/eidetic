use super::input::{RevisionRef, read_declaration, validate_token};
use super::resolve::{
    Catalog, EffectiveEntry, EntryState, ResolveReport, resolve_revision, resolve_target,
};
use crate::cli::DiffInputs;
#[cfg(target_os = "linux")]
use crate::scan::history::compare::{
    Fact as ObservedFact, Observation, ScopeFacts, Value as ObservedValue,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

#[cfg(target_os = "linux")]
#[path = "evidence.rs"]
pub(super) mod evidence;

#[cfg(target_os = "linux")]
use evidence::{FieldBindings, Mapping, ObservedIdentity};

const INVALID_SELECTOR: &str = "diff.invalid-selector";

pub(super) fn compare(
    inputs: &DiffInputs,
    before: &str,
    after: &str,
    screen: &impl Fn(&str) -> bool,
) -> Result<DiffReport, &'static str> {
    if [before, after].into_iter().any(saved_selector) {
        if before.starts_with("revision:")
            || before.starts_with("target:")
            || after.starts_with("target:")
        {
            return Err("diff.mixed-selectors");
        }
        #[cfg(target_os = "linux")]
        {
            return compare_observed(inputs, before, after, screen).map(DiffReport::Observed);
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
    DeclaredReport::new(&catalog, [before, after], &safe).map(DiffReport::Declared)
}

fn saved_selector(selector: &str) -> bool {
    selector.starts_with("id:") || selector.starts_with("baseline:")
}

#[derive(Serialize)]
#[serde(untagged)]
pub(super) enum DiffReport {
    Declared(DeclaredReport),
    #[cfg(target_os = "linux")]
    Observed(ObservedReport),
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
pub(super) struct ObservedReport {
    #[serde(flatten)]
    facts: crate::scan::history::RetainedReport,
    intent: ObservedIntent,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct ObservedIntent {
    before: IntentSide,
    after: Option<IntentSide>,
    hypothetical: Option<IntentSide>,
    observations: Vec<Explanation>,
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
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
enum ObservationSide {
    Before,
    After,
    Hypothetical,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct Explanation {
    side: ObservationSide,
    observed: ObservedIdentity,
    verdict: IntentVerdict,
    source: EvidenceSource,
    reason: IntentReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    declaration_key: Option<String>,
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
}

#[cfg(target_os = "linux")]
impl ObservedReport {
    fn render_text(&self) -> String {
        let mut text = self.facts.render_text();
        for (side, intent) in [
            ("Before", Some(&self.intent.before)),
            ("After", self.intent.after.as_ref()),
            ("Hypothetical", self.intent.hypothetical.as_ref()),
        ] {
            let Some(intent) = intent else { continue };
            if let Some(revision) = &intent.revision {
                let _ = writeln!(text, "{side} intent: {revision} ({})", intent.source);
            } else {
                let _ = writeln!(text, "{side} intent: {}", intent.source);
            }
            for (key, fact) in &intent.entries {
                let _ = writeln!(text, "  {key}: {fact}");
            }
            for gap in &intent.gaps {
                let _ = writeln!(text, "  Gap: {gap}");
            }
        }
        for row in &self.intent.observations {
            let side = serde_json::to_value(row.side).expect("side serializes");
            let verdict = serde_json::to_value(&row.verdict).expect("verdict serializes");
            let reason = serde_json::to_value(&row.reason).expect("reason serializes");
            let source = serde_json::to_value(&row.source).expect("source serializes");
            let field = serde_json::to_value(row.observed.field).expect("field serializes");
            let _ = write!(
                text,
                "{} {}/{}/{} slot {} {}: {} ({}, {})",
                side.as_str().unwrap(),
                row.observed.collector.name(),
                row.observed.scope.name(),
                row.observed.name,
                row.observed.slot.as_deref().unwrap_or("none"),
                field.as_str().unwrap(),
                verdict.as_str().unwrap(),
                reason.as_str().unwrap(),
                source.as_str().unwrap(),
            );
            if let Some(key) = &row.declaration_key {
                let _ = write!(text, " | {key}");
            }
            if let Some(origin) = &row.origin {
                let _ = write!(text, " (origin {origin})");
            }
            text.push('\n');
        }
        text
    }
}

#[cfg(target_os = "linux")]
fn compare_observed(
    inputs: &DiffInputs,
    before: &str,
    after: &str,
    screen: &impl Fn(&str) -> bool,
) -> Result<ObservedReport, &'static str> {
    use crate::scan::history::read_observations;

    let safe = |token: &str| validate_token(token).is_ok() && screen(token);
    let alternate = after
        .strip_prefix("revision:")
        .map(|pin| parse_pin(pin, &safe))
        .transpose()?;
    let second = (after != "desired" && alternate.is_none()).then_some(after);
    let facts = read_observations(before, second)?;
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
                gaps: BTreeSet::new(),
            })
        }
    };
    let mut intent = ObservedIntent {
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
    };
    for side in [
        ObservationSide::Before,
        ObservationSide::After,
        ObservationSide::Hypothetical,
    ] {
        let pair = match side {
            ObservationSide::Before => Some((&facts.before, &intent.before)),
            ObservationSide::After => facts.after.as_ref().zip(intent.after.as_ref()),
            ObservationSide::Hypothetical => {
                intent.hypothetical.as_ref().map(|pin| (&facts.before, pin))
            }
        };
        if let Some((capture, pin)) = pair {
            explain_observation(
                side,
                capture,
                pin,
                &facts,
                &mapping,
                &safe,
                &mut intent.observations,
            );
        }
    }
    Ok(ObservedReport { facts, intent })
}

#[cfg(target_os = "linux")]
fn explain_observation(
    side: ObservationSide,
    capture: &Observation<'_>,
    intent: &IntentSide,
    facts: &crate::scan::history::RetainedReport,
    mapping: &Mapping,
    safe: &impl Fn(&str) -> bool,
    explanations: &mut Vec<Explanation>,
) {
    let after = matches!(side, ObservationSide::After);
    let bindings = intent
        .revision
        .as_ref()
        .filter(|_| intent.source != "unknown")
        .map(|revision| mapping.fields_for(capture, revision));
    let observations: BTreeMap<_, _> = facts
        .rows
        .iter()
        .filter_map(|row| {
            let fact = if after { &row.after } else { &row.before };
            fact.as_ref()
                .map(|fact| (ObservedIdentity::new(&row.key, row.field), fact))
        })
        .collect();
    let keys: BTreeSet<_> = observations
        .keys()
        .map(ObservedIdentity::component)
        .collect();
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
    let missing = bindings
        .iter()
        .flat_map(FieldBindings::iter)
        .filter(|identity| !observations.contains_key(identity));
    for observed in observations.keys().chain(missing) {
        let fact = observations.get(observed).copied();
        let proven_absent = !keys.contains(&observed.component())
            && absence
                .get(&(observed.collector, observed.scope))
                .is_some_and(|scope| scope.absence_eligible);
        let mut row = Explanation {
            side,
            observed: observed.clone(),
            verdict: IntentVerdict::Unknown,
            source: EvidenceSource::Unknown,
            reason: IntentReason::HistoricalIntentUnavailable,
            declaration_key: None,
            origin: None,
        };
        if let Some(bindings) = &bindings {
            match bindings.key(observed) {
                Ok(Some(key)) => row.explain_field(key, &intent.entries, fact, proven_absent, safe),
                Ok(None) => row.reason = IntentReason::MappingMissing,
                Err(()) => row.reason = IntentReason::MappingAmbiguous,
            }
        }
        explanations.push(row);
    }
}

#[cfg(target_os = "linux")]
impl Explanation {
    fn explain_field(
        &mut self,
        key: &str,
        entries: &BTreeMap<String, Fact>,
        fact: Option<&ObservedFact>,
        proven_absent: bool,
        safe: &impl Fn(&str) -> bool,
    ) {
        self.source = EvidenceSource::SuppliedMapping;
        self.declaration_key = Some(key.into());
        let (verdict, reason, origin) = match entries.get(key) {
            Some(Fact::Omitted { detail }) => (
                IntentVerdict::Omitted,
                IntentReason::ExplicitOmission,
                Some(&detail.origin),
            ),
            Some(Fact::Set { value, detail }) => {
                let scalar = fact.and_then(|fact| observed_scalar(fact, &self.observed, safe));
                let (verdict, reason) = match scalar {
                    Some(observed) if observed == value => (
                        IntentVerdict::Intentional,
                        IntentReason::MatchesDeclaredValue,
                    ),
                    Some(_) => (IntentVerdict::Drift, IntentReason::ContradictsDeclaredValue),
                    None if proven_absent && self.observed.complete_slot() => (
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
fn observed_scalar<'a>(
    fact: &'a ObservedFact,
    observed: &ObservedIdentity,
    safe: &impl Fn(&str) -> bool,
) -> Option<&'a str> {
    if !observed.complete_slot() {
        return None;
    }
    let value = match fact {
        ObservedFact::Known(ObservedValue::Label(label)) => label,
        ObservedFact::Known(ObservedValue::Versions(versions)) => {
            let [one] = versions.as_slice() else {
                return None;
            };
            one
        }
        _ => return None,
    };
    safe(value.as_str()).then_some(value.as_str())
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
pub(super) struct DeclaredReport {
    schema_revision: u32,
    before: Side,
    after: Side,
    rows: Vec<Row>,
    coverage: &'static str,
    gaps: BTreeSet<&'static str>,
    counts: Counts,
}

#[derive(Serialize)]
struct Side {
    revision: RevisionRef,
    source: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_id: Option<String>,
}

#[derive(Serialize)]
struct Row {
    key: String,
    before: Fact,
    after: Fact,
    verdict: &'static str,
    reason: &'static str,
}

#[derive(Default, Serialize)]
struct Counts {
    equal: usize,
    value_changed: usize,
    provenance_changed: usize,
    unknown: usize,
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

impl DeclaredReport {
    fn new(
        catalog: &Catalog,
        [before, after]: [ResolvedSide; 2],
        safe: &impl Fn(&str) -> bool,
    ) -> Result<Self, &'static str> {
        let mut facts = BTreeMap::<String, [Fact; 2]>::new();
        let mut gaps = BTreeSet::new();
        for (index, report) in [&before.intent, &after.intent].into_iter().enumerate() {
            for (key, fact) in screened_entries(catalog, report, safe, &mut gaps)? {
                facts.entry(key).or_default()[index] = fact;
            }
        }

        let mut counts = Counts::default();
        let rows = facts
            .into_iter()
            .map(|(key, [before, after])| {
                let (verdict, reason) = compare_facts(&before, &after, &mut counts);
                Row {
                    key,
                    before,
                    after,
                    verdict,
                    reason,
                }
            })
            .collect();
        Ok(Self {
            schema_revision: 1,
            before: before.side,
            after: after.side,
            rows,
            coverage: if gaps.is_empty() {
                "complete"
            } else {
                "partial"
            },
            gaps,
            counts,
        })
    }

    pub fn render_text(&self) -> String {
        let mut text = format!("Declared intent diff (schema {})\n", self.schema_revision);
        let _ = writeln!(text, "Before: {}", self.before);
        let _ = writeln!(text, "After: {}", self.after);
        let _ = writeln!(text, "Coverage: {}", self.coverage);
        for gap in &self.gaps {
            let _ = writeln!(text, "Gap: {gap}");
        }
        for row in &self.rows {
            let _ = writeln!(
                text,
                "{}: {} ({}) | {} -> {}",
                row.key, row.verdict, row.reason, row.before, row.after
            );
        }
        let counts = &self.counts;
        let _ = writeln!(
            text,
            "Counts: {} equal, {} value-changed, {} provenance-changed, {} unknown",
            counts.equal, counts.value_changed, counts.provenance_changed, counts.unknown
        );
        text
    }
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

fn compare_facts(before: &Fact, after: &Fact, counts: &mut Counts) -> (&'static str, &'static str) {
    let matched = match (before, after) {
        (Fact::Withheld { .. }, _) | (_, Fact::Withheld { .. }) => {
            counts.unknown += 1;
            return ("unknown", "withheld-evidence");
        }
        (
            Fact::Set {
                value: left,
                detail: a,
            },
            Fact::Set {
                value: right,
                detail: b,
            },
        ) if left == right => Some(a.origin == b.origin),
        (Fact::Omitted { detail: a }, Fact::Omitted { detail: b }) => Some(a.origin == b.origin),
        // Every row starts with an entry on at least one side.
        _ => None,
    };
    match matched {
        Some(true) => {
            counts.equal += 1;
            ("equal", "same-state-and-origin")
        }
        Some(false) => {
            counts.provenance_changed += 1;
            ("provenance-changed", "different-origin")
        }
        None => {
            counts.value_changed += 1;
            ("value-changed", "different-declared-state")
        }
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
