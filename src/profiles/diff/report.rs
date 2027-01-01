//! Final screened comparison shared by the text and JSON renderers.

use super::*;
use std::fmt::Write as _;

const INVALID_FILTER: &str = "diff.invalid-filter";

const DECLARED_REASONS: &[&str] = &[
    "withheld-evidence",
    "same-state-and-origin",
    "different-origin",
    "different-declared-state",
];

#[cfg(target_os = "linux")]
const OBSERVED_REASONS: &[&str] = &[
    "single-observation",
    "missing-scope",
    "different-target",
    "unproven-population",
    "different-population",
    "incomplete-coverage",
    "same-value",
    "known-values-differ",
    "value-withheld",
    "ambiguous-observation",
    "identity-withheld",
    "observation-missing",
    "value-unavailable",
    "explicit-absence",
    "complete-comparable-coverage",
    "historical-intent-unavailable",
    "mapping-missing",
    "mapping-ambiguous",
    "declaration-key-unavailable",
    "observation-unavailable",
    "matches-declared-value",
    "contradicts-declared-value",
    "required-observation-absent",
    "explicit-omission",
    "alternative-correspondence",
    "expected-provider-unavailable",
    "affirmative-unmanaged-status",
];

pub(super) struct Filters {
    setting: Option<Setting>,
    reason: Option<String>,
}

enum Setting {
    Declared(String),
    #[cfg(target_os = "linux")]
    Observed(ObservedSetting),
}

impl Filters {
    pub(super) fn parse(
        inputs: &DiffInputs,
        screen: &impl Fn(&str) -> bool,
    ) -> Result<Self, &'static str> {
        let setting = inputs
            .setting
            .as_deref()
            .map(|arg| {
                #[cfg(target_os = "linux")]
                if arg.starts_with(ObservedSetting::PREFIX) {
                    return ObservedSetting::decode(arg, screen).map(Setting::Observed);
                }
                if validate_token(arg).is_ok() && screen(arg) {
                    Ok(Setting::Declared(arg.into()))
                } else {
                    Err(INVALID_FILTER)
                }
            })
            .transpose()?;
        if let Some(reason) = inputs.reason.as_deref() {
            let known = DECLARED_REASONS.contains(&reason);
            #[cfg(target_os = "linux")]
            let known = known || OBSERVED_REASONS.contains(&reason);
            if !known {
                return Err(INVALID_FILTER);
            }
        }
        Ok(Self {
            setting,
            reason: inputs.reason.clone(),
        })
    }

    fn declared_matches(&self, key: &str, reason: &str) -> bool {
        self.setting_matches(None, Some(key)) && self.reason_matches(reason)
    }

    fn reason_matches(&self, reason: &str) -> bool {
        self.reason
            .as_deref()
            .is_none_or(|expected| expected == reason)
    }

    #[cfg(target_os = "linux")]
    fn explanation_setting_matches(&self, row: &super::Explanation) -> bool {
        self.setting_matches(Some(&row.setting), row.declaration_key.as_deref())
            || matches!(&self.setting, Some(Setting::Declared(key)) if row.competing_keys.contains(key))
    }

    fn setting_matches(
        &self,
        #[cfg(target_os = "linux")] observed: Option<&ObservedSetting>,
        #[cfg(not(target_os = "linux"))] _observed: Option<()>,
        declared: Option<&str>,
    ) -> bool {
        match &self.setting {
            None => true,
            Some(Setting::Declared(expected)) => declared == Some(expected),
            #[cfg(target_os = "linux")]
            Some(Setting::Observed(expected)) => observed == Some(expected),
        }
    }
}

fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("screened comparison serializes")
}

impl Counts {
    fn add(&mut self, verdict: &str) {
        match verdict {
            "equal" => self.equal += 1,
            "value-changed" => self.value_changed += 1,
            "provenance-changed" => self.provenance_changed += 1,
            "unknown" => self.unknown += 1,
            _ => unreachable!("closed declaration verdict"),
        }
    }
}

#[derive(Serialize)]
pub(in crate::profiles) struct DeclaredReport {
    schema_revision: u32,
    before: Side,
    after: Side,
    rows: Vec<Row>,
    coverage: &'static str,
    gaps: BTreeSet<&'static str>,
    counts: Counts,
    reason_counts: BTreeMap<&'static str, usize>,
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

impl DeclaredReport {
    pub(super) fn new(
        catalog: &Catalog,
        [before, after]: [ResolvedSide; 2],
        safe: &impl Fn(&str) -> bool,
        filters: &Filters,
    ) -> Result<Self, &'static str> {
        let mut facts = BTreeMap::<String, [Fact; 2]>::new();
        let mut gaps = BTreeSet::new();
        for (index, report) in [&before.intent, &after.intent].into_iter().enumerate() {
            for (key, fact) in screened_entries(catalog, report, safe, &mut gaps)? {
                facts.entry(key).or_default()[index] = fact;
            }
        }

        let mut counts = Counts::default();
        let mut reason_counts = BTreeMap::new();
        let rows = facts
            .into_iter()
            .filter_map(|(key, [before, after])| {
                let (verdict, reason) = compare_facts(&before, &after);
                if !filters.declared_matches(&key, reason) {
                    return None;
                }
                counts.add(verdict);
                *reason_counts.entry(reason).or_default() += 1;
                Some(Row {
                    key,
                    before,
                    after,
                    verdict,
                    reason,
                })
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
            reason_counts,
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
        let _ = writeln!(text, "Reasons: {}", json(&self.reason_counts));
        text
    }
}

fn compare_facts(before: &Fact, after: &Fact) -> (&'static str, &'static str) {
    let matched = match (before, after) {
        (Fact::Withheld { .. }, _) | (_, Fact::Withheld { .. }) => {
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
        Some(true) => ("equal", "same-state-and-origin"),
        Some(false) => ("provenance-changed", "different-origin"),
        None => ("value-changed", "different-declared-state"),
    }
}

#[cfg(target_os = "linux")]
impl ObservedReport {
    pub(super) fn render_text(&self) -> String {
        let mut text = self.render_facts();
        let _ = writeln!(text, "Mapping: {}", self.intent.mapping_source);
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
            let _ = writeln!(
                text,
                " | selectable {} | setting {}",
                row.selectable,
                row.setting.encode()
            );
        }
        for dependencies in &self.intent.dependencies {
            let side = serde_json::to_value(dependencies.side).expect("side serializes");
            let _ = writeln!(
                text,
                "{} dependencies: {} ({})",
                side.as_str().unwrap(),
                dependencies.evidence.state,
                dependencies.evidence.source,
            );
            for (from, to) in dependencies.evidence.edges() {
                let _ = writeln!(
                    text,
                    "  {}/{} -> {}/{}",
                    from.revision, from.key, to.revision, to.key
                );
            }
        }
        let _ = writeln!(text, "Intent reasons: {}", json(&self.intent_reason_counts));
        text
    }
}

#[cfg(target_os = "linux")]
use crate::scan::history::{
    Target,
    compare::{RetainedReport, RetainedRow, RetainedScope, Verdict},
};

#[cfg(target_os = "linux")]
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd, serde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ObservedSetting {
    observed: ObservedIdentity,
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    target_id: Option<String>,
}

#[cfg(target_os = "linux")]
impl ObservedSetting {
    const PREFIX: &str = "observed:";

    pub(super) fn new(observed: ObservedIdentity, capture: &Observation<'_>) -> Self {
        let target_id = match capture.target.as_ref() {
            Target::Declared { target_id, .. } => Some(target_id.clone()),
            Target::LocalUnassigned {} => None,
        };
        Self {
            observed,
            target_id,
        }
    }

    fn decode(input: &str, screen: &impl Fn(&str) -> bool) -> Result<Self, &'static str> {
        let payload = input.strip_prefix(Self::PREFIX).ok_or(INVALID_FILTER)?;
        if payload.len() > 4096 {
            return Err(INVALID_FILTER);
        }
        let setting: Self = serde_json::from_str(payload).map_err(|_| INVALID_FILTER)?;
        if setting.observed.valid(screen)
            && setting
                .target_id
                .as_deref()
                .is_none_or(|id| validate_token(id).is_ok() && screen(id))
            && setting.encode() == input
        {
            Ok(setting)
        } else {
            Err(INVALID_FILTER)
        }
    }

    fn encode(&self) -> String {
        format!("{}{}", Self::PREFIX, json(self))
    }
}

#[cfg(target_os = "linux")]
pub(super) fn serialize_setting<S: serde::Serializer>(
    setting: &ObservedSetting,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&setting.encode())
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
pub(in crate::profiles) struct ObservedReport {
    schema_revision: u16,
    before: Observation<'static>,
    after: Option<Observation<'static>>,
    coverage: Vec<RetainedScope>,
    gaps: BTreeSet<&'static str>,
    rows: Vec<ObservedRow>,
    counts: ObservedCounts,
    reason_counts: BTreeMap<&'static str, usize>,
    intent: ObservedIntent,
    intent_reason_counts: BTreeMap<String, usize>,
    #[serde(skip)]
    coverage_text: String,
}

#[cfg(target_os = "linux")]
#[derive(Serialize)]
struct ObservedRow {
    #[serde(flatten)]
    fact: RetainedRow,
    #[serde(serialize_with = "serialize_setting")]
    setting: ObservedSetting,
}

#[cfg(target_os = "linux")]
#[derive(Default, Serialize)]
struct ObservedCounts {
    equal: usize,
    changed: usize,
    added: usize,
    removed: usize,
    unknown: usize,
    unaligned: usize,
}

#[cfg(target_os = "linux")]
impl ObservedCounts {
    fn add(&mut self, verdict: Verdict) {
        match verdict {
            Verdict::Equal => self.equal += 1,
            Verdict::Changed => self.changed += 1,
            Verdict::Added => self.added += 1,
            Verdict::Removed => self.removed += 1,
            Verdict::Unknown => self.unknown += 1,
            Verdict::Unaligned => self.unaligned += 1,
        }
    }
}

#[cfg(target_os = "linux")]
fn covers_side(fact: &RetainedRow, side: ObservationSide) -> bool {
    // Aligned rows can explain an absence on either side. Split rows
    // represent just one capture, even if both have the same target ID.
    !fact.split
        || match side {
            ObservationSide::Before | ObservationSide::Hypothetical => fact.before.is_some(),
            ObservationSide::After => fact.after.is_some(),
        }
}

#[cfg(target_os = "linux")]
impl ObservedReport {
    pub(super) fn new(
        mut facts: RetainedReport,
        mut intent: ObservedIntent,
        filters: &Filters,
        gaps: BTreeSet<&'static str>,
    ) -> Self {
        let mut explanations = BTreeMap::<_, Vec<_>>::new();
        for row in &intent.observations {
            explanations.entry(&row.setting).or_default().push(row);
        }
        let mut counts = ObservedCounts::default();
        let mut reason_counts = BTreeMap::new();
        let retained_rows = std::mem::take(&mut facts.rows);
        // With the rows removed, the history formatter supplies only the
        // screened side and scope preamble. This projection owns all totals.
        let mut coverage_text = facts.render_text();
        let counts_start = coverage_text
            .rfind("Counts: ")
            .expect("history text ends with counts");
        coverage_text.truncate(counts_start);
        let mut rows: Vec<_> = retained_rows
            .into_iter()
            .filter_map(|fact| {
                let capture = if fact.before.is_some() {
                    &facts.before
                } else {
                    facts.after.as_ref().expect("after fact has an observation")
                };
                let setting =
                    ObservedSetting::new(ObservedIdentity::new(&fact.key, fact.field), capture);
                let factual_reason = filters.reason_matches(fact.reason);
                let direct_match = filters.setting_matches(Some(&setting), None) && factual_reason;
                let explanation_match = explanations.get(&setting).is_some_and(|matches| {
                    matches.iter().any(|row| {
                        covers_side(&fact, row.side)
                            && filters.explanation_setting_matches(row)
                            && (factual_reason || filters.reason_matches(row.reason.label()))
                    })
                });
                if !direct_match && !explanation_match {
                    return None;
                }
                counts.add(fact.verdict);
                *reason_counts.entry(fact.reason).or_default() += 1;
                Some(ObservedRow { fact, setting })
            })
            .collect();
        rows.sort_by(|a, b| a.setting.cmp(&b.setting));
        let matching_facts: BTreeSet<_> = rows
            .iter()
            .filter(|row| filters.reason_matches(row.fact.reason))
            .flat_map(|row| {
                [
                    ObservationSide::Before,
                    ObservationSide::After,
                    ObservationSide::Hypothetical,
                ]
                .into_iter()
                .filter(move |&side| covers_side(&row.fact, side))
                .map(move |side| (&row.setting, side))
            })
            .collect();
        intent.observations.retain(|row| {
            filters.explanation_setting_matches(row)
                && (filters.reason_matches(row.reason.label())
                    || matching_facts.contains(&(&row.setting, row.side)))
        });
        intent
            .observations
            .sort_by(|a, b| a.setting.cmp(&b.setting).then_with(|| a.side.cmp(&b.side)));
        if filters.setting.is_some() || filters.reason.is_some() {
            for (side, intent_side) in [
                (ObservationSide::Before, Some(&mut intent.before)),
                (ObservationSide::After, intent.after.as_mut()),
                (ObservationSide::Hypothetical, intent.hypothetical.as_mut()),
            ] {
                let Some(intent_side) = intent_side else {
                    continue;
                };
                let referenced: BTreeSet<_> = intent
                    .observations
                    .iter()
                    .filter(|row| row.side == side)
                    .flat_map(|row| {
                        row.declaration_key.iter().chain(&row.competing_keys)
                    })
                    .filter(|key| {
                        !matches!(&filters.setting, Some(Setting::Declared(expected)) if *key != expected)
                    })
                    .map(String::as_str)
                    .collect();
                intent_side.entries.retain(|key, _| {
                    referenced.contains(key.as_str())
                        || (filters.reason.is_none() && matches!(&filters.setting, Some(Setting::Declared(expected)) if key == expected))
                });
            }
        }
        let mut intent_reason_counts = BTreeMap::new();
        for row in &intent.observations {
            *intent_reason_counts
                .entry(format!("{}/{}", row.side.label(), row.reason.label()))
                .or_default() += 1;
        }
        Self {
            schema_revision: 1,
            before: facts.before,
            after: facts.after,
            coverage: facts.coverage,
            gaps,
            rows,
            counts,
            reason_counts,
            intent,
            intent_reason_counts,
            coverage_text,
        }
    }

    fn render_facts(&self) -> String {
        let mut text = self.coverage_text.clone();
        for gap in &self.gaps {
            let _ = writeln!(text, "Gap: {gap}");
        }
        for row in &self.rows {
            let fact = &row.fact;
            let _ = writeln!(
                text,
                "{}/{}/{}/{} slot {} {} ({}): {} ({}) | {} -> {} | setting {}",
                fact.key.collector.name(),
                fact.key.scope.name(),
                fact.key.class.name(),
                fact.key.name.as_str(),
                json(&fact.key.slot),
                json(&fact.field),
                fact.source,
                json(&fact.verdict),
                fact.reason,
                json(&fact.before),
                json(&fact.after),
                row.setting.encode()
            );
        }
        let counts = &self.counts;
        let _ = writeln!(
            text,
            "Counts: {} equal, {} changed, {} added, {} removed, {} unknown, {} unaligned",
            counts.equal,
            counts.changed,
            counts.added,
            counts.removed,
            counts.unknown,
            counts.unaligned
        );
        let _ = writeln!(text, "Reasons: {}", json(&self.reason_counts));
        text
    }
}

/// Scrub retained facts before constructing either the explanations or the report.
#[cfg(target_os = "linux")]
pub(super) fn screen_retained(
    facts: &mut RetainedReport,
    screen: &impl Fn(&str) -> bool,
) -> BTreeSet<&'static str> {
    let mut gaps = BTreeSet::new();
    facts.rows.retain_mut(|row| {
        if !ObservedIdentity::new(&row.key, row.field).valid(screen) {
            gaps.insert("identity-withheld");
            return false;
        }
        for fact in [&mut row.before, &mut row.after].into_iter().flatten() {
            if let Some(reason) = evidence::retained_value_gap(fact, screen) {
                *fact = crate::scan::history::compare::Fact::Withheld;
                gaps.insert(reason);
                row.verdict = Verdict::Unknown;
                row.reason = reason;
            }
        }
        true
    });
    gaps
}
