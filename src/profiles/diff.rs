use super::input::{RevisionRef, read_declaration, validate_token};
use super::resolve::{Catalog, EffectiveEntry, EntryState, ResolveReport, resolve_revision};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::path::Path;

const INVALID_SELECTOR: &str = "diff.invalid-selector";

pub(super) fn compare(
    path: &Path,
    before: &str,
    after: &str,
    screen: &impl Fn(&str) -> bool,
) -> Result<DiffReport, &'static str> {
    let safe = |token: &str| validate_token(token).is_ok() && screen(token);
    let before = revision_selector(before, &safe)?;
    let after = revision_selector(after, &safe)?;
    let catalog = Catalog::new(read_declaration(path)?)?;
    let before = resolve_revision(&catalog, &before)?;
    let after = resolve_revision(&catalog, &after)?;
    DiffReport::new(&catalog, [before, after], &safe)
}

fn revision_selector(
    selector: &str,
    safe: &impl Fn(&str) -> bool,
) -> Result<RevisionRef, &'static str> {
    let (profile, revision) = selector
        .strip_prefix("revision:")
        .and_then(|pin| pin.split_once('/'))
        .ok_or(INVALID_SELECTOR)?;
    if !safe(profile) || !safe(revision) {
        return Err(INVALID_SELECTOR);
    }
    Ok(RevisionRef {
        profile_id: profile.into(),
        revision_id: revision.into(),
    })
}

#[derive(Serialize)]
pub(super) struct DiffReport {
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

impl DiffReport {
    fn new(
        catalog: &Catalog,
        [before, after]: [ResolveReport; 2],
        safe: &impl Fn(&str) -> bool,
    ) -> Result<Self, &'static str> {
        let mut facts = BTreeMap::<String, [Fact; 2]>::new();
        let mut gaps = BTreeSet::new();
        for (index, report) in [&before, &after].into_iter().enumerate() {
            let ancestry = catalog.ancestry(&report.revision)?;
            let ancestor_keys: BTreeSet<_> = ancestry
                .into_iter()
                .skip(1)
                .flat_map(|pin| {
                    catalog.revisions[pin]
                        .entries
                        .iter()
                        .map(|entry| &entry.key)
                })
                .collect();
            for entry in &report.entries {
                if !safe(&entry.key) {
                    gaps.insert("identity-withheld");
                    continue;
                }
                let fact = screen_entry(entry, &report.revision, &ancestor_keys, safe, &mut gaps);
                facts.entry(entry.key.clone()).or_default()[index] = fact;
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
        let [before, after] = [before, after].map(|report| Side {
            revision: report.revision,
            source: "profile-revision",
        });
        Ok(Self {
            schema_revision: 1,
            before,
            after,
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

fn screen_entry(
    entry: &EffectiveEntry,
    revision: &RevisionRef,
    ancestor_keys: &BTreeSet<&String>,
    safe: &impl Fn(&str) -> bool,
    gaps: &mut BTreeSet<&'static str>,
) -> Fact {
    if !safe(&entry.origin.profile_id) || !safe(&entry.origin.revision_id) {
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
        (Fact::Absent, Fact::Absent) => Some(true),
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
