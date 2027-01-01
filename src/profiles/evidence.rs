use super::super::edit::{Dependencies, Dependency, EditRequest, Effective, Review, Selection};
use super::super::input::{
    LocalOperation, RevisionRef, named_object, named_objects, read_named_file, validate_token,
};
use super::super::preview::{PREVIEW_LIMIT, charge};
use super::super::resolve::Catalog;
use crate::records::live::{
    Collector, IdRule, ItemClass, LiveKey, LiveScope, LiveTarget, PresenceKind,
};
use crate::scan::history::compare::{Fact, RetainedField, Value};
use crate::scan::history::{CaptureIds, RetainedReport, Target};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const INVALID: &str = "diff.invalid-mapping";
const TOO_LARGE: &str = "diff.mapping-too-large";
const MAX_EDGES: usize = 4096;

#[derive(Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::profiles) struct Mapping {
    schema_revision: u16,
    #[serde(default, deserialize_with = "named_objects")]
    fields: Vec<FieldEdge>,
    #[serde(default, deserialize_with = "named_objects")]
    alternatives: Vec<AlternativeEdge>,
    #[serde(default, deserialize_with = "named_objects")]
    unmanaged: Vec<UnmanagedEdge>,
    #[serde(default, deserialize_with = "named_objects")]
    dependencies: Vec<DependencyEdge>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FieldEdge {
    capture_id: String,
    #[serde(deserialize_with = "named_object")]
    target: Target,
    #[serde(deserialize_with = "named_object")]
    revision: RevisionRef,
    key: String,
    #[serde(deserialize_with = "named_object")]
    observed: ObservedIdentity,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct AlternativeEdge {
    capture_id: String,
    #[serde(deserialize_with = "named_object")]
    target: Target,
    #[serde(deserialize_with = "named_object")]
    revision: RevisionRef,
    key: String,
    #[serde(deserialize_with = "named_object")]
    expected: ObservedIdentity,
    #[serde(deserialize_with = "named_object")]
    alternative: ObservedIdentity,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct UnmanagedEdge {
    capture_id: String,
    #[serde(deserialize_with = "named_object")]
    target: Target,
    #[serde(deserialize_with = "named_object")]
    revision: RevisionRef,
    #[serde(deserialize_with = "named_object")]
    observed: ObservedIdentity,
    unmanaged: bool,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct DependencyEdge {
    #[serde(deserialize_with = "named_object")]
    from: Endpoint,
    #[serde(deserialize_with = "named_object")]
    to: Endpoint,
}

#[derive(Clone, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::profiles) struct Endpoint {
    #[serde(deserialize_with = "named_object")]
    pub(in crate::profiles) revision: RevisionRef,
    pub(in crate::profiles) key: String,
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ObservedIdentity {
    target: LiveTarget,
    pub(super) collector: Collector,
    pub(super) scope: LiveScope,
    class: ItemClass,
    pub(super) name: String,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub(super) slot: Option<String>,
    #[serde(with = "FieldWire")]
    pub(super) field: RetainedField,
}

#[derive(Deserialize, Serialize)]
#[serde(remote = "RetainedField", rename_all = "kebab-case")]
enum FieldWire {
    Presence,
    Manifest,
    Versions,
    Requested,
    Origin,
    State,
    Preset,
    Local,
    InstancesWithheld,
}

impl ObservedIdentity {
    pub(super) fn new(key: &LiveKey, field: RetainedField) -> Self {
        Self {
            target: key.target,
            collector: key.collector,
            scope: key.scope,
            class: key.class,
            name: key.name.as_str().into(),
            slot: key.slot.as_ref().map(|slot| slot.as_str().into()),
            field,
        }
    }

    pub(super) fn valid(&self, screen: &impl Fn(&str) -> bool) -> bool {
        use Collector::*;
        use ItemClass::*;
        use LiveScope::*;
        use RetainedField as F;

        let (name_rule, extra_fields): (_, &[_]) = match (self.collector, self.scope, self.class) {
            (RpmOstree, System, Packages)
            | (Flatpak, System | User, Applications)
            | (Homebrew, System, DevelopmentTools | Applications)
            | (Rustup, User, LanguageRuntimes)
            | (Python | Node, System, LanguageRuntimes)
            | (Mise, User, DevelopmentTools | LanguageRuntimes) => {
                (IdRule::Package, &[F::Versions, F::Requested, F::Origin])
            }
            (UserServices, User, Services) => (
                IdRule::Unit,
                &[F::State, F::Preset, F::Local, F::InstancesWithheld],
            ),
            (Config, User, Configuration) | (Directories, User, Unclassified) => {
                (IdRule::Label, &[])
            }
            (Collector::Projects, Project, ItemClass::Projects) => (IdRule::Path, &[F::Manifest]),
            _ => return false,
        };
        (self.field == F::Presence || extra_fields.contains(&self.field))
            && name_rule.accepts(&self.name)
            && match name_rule {
                IdRule::Label => self
                    .name
                    .strip_prefix("~/")
                    .is_some_and(relative_components),
                IdRule::Path => project_label(&self.name),
                _ => true,
            }
            && screen(&self.name)
            && self
                .slot
                .as_deref()
                .is_none_or(|slot| IdRule::Reference.accepts(slot) && screen(slot))
    }

    pub(super) fn complete_slot(&self) -> bool {
        match self.collector {
            Collector::Flatpak => self
                .slot
                .as_deref()
                .and_then(|slot| slot.split_once('/'))
                .is_some_and(|(arch, branch)| {
                    !arch.is_empty() && !branch.is_empty() && !branch.contains('/')
                }),
            Collector::RpmOstree => self.slot.as_deref().is_none_or(|slot| {
                matches!(
                    slot,
                    "local"
                        | "local-fileoverride"
                        | "base-local-replacement"
                        | "base-remote-replacement"
                        | "base-removal"
                )
            }),
            _ => self.slot.is_none(),
        }
    }

    pub(super) fn component(&self) -> Component<'_> {
        (
            self.target,
            self.collector,
            self.scope,
            self.class,
            &self.name,
            self.slot.as_deref(),
        )
    }
}

fn relative_components(path: &str) -> bool {
    path.split('/').all(|part| !matches!(part, "" | "." | ".."))
}

fn project_label(path: &str) -> bool {
    path.strip_prefix("~/")
        .or_else(|| {
            let (number, tail) = path.strip_prefix("<root-")?.split_once(">/")?;
            (!number.starts_with('0')
                && number.bytes().all(|byte| byte.is_ascii_digit())
                && number.parse::<usize>().is_ok())
            .then_some(tail)
        })
        .is_some_and(relative_components)
}

impl Mapping {
    pub(in crate::profiles) fn read(
        path: &Path,
        screen: &impl Fn(&str) -> bool,
    ) -> Result<Self, &'static str> {
        let mapping: Self = read_named_file(path, INVALID, TOO_LARGE)?;
        if mapping.schema_revision != 1 {
            return Err("diff.unsupported-mapping");
        }
        if mapping.fields.len()
            + mapping.alternatives.len()
            + mapping.unmanaged.len()
            + mapping.dependencies.len()
            > MAX_EDGES
        {
            return Err(TOO_LARGE);
        }
        let token = |text: &str| validate_token(text).is_ok() && screen(text);
        let revision = |pin: &RevisionRef| token(&pin.profile_id) && token(&pin.revision_id);
        let binding = |id: &str, target: &Target, pin: &RevisionRef| {
            // Supplied IDs are used only for lookup. Reports use the ID
            // returned by the checked history reader.
            id.len() == 24
                && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
                && revision(pin)
                && match target {
                    Target::Declared {
                        target_id,
                        profile_id,
                        revision_id,
                    } => token(target_id) && token(profile_id) && token(revision_id),
                    Target::LocalUnassigned {} => true,
                }
        };
        let valid_fields = mapping.fields.iter().all(|edge| {
            binding(&edge.capture_id, &edge.target, &edge.revision)
                && token(&edge.key)
                && edge.observed.valid(screen)
        });
        let valid_alternatives = mapping.alternatives.iter().all(|edge| {
            binding(&edge.capture_id, &edge.target, &edge.revision)
                && token(&edge.key)
                && edge.expected.valid(screen)
                && edge.alternative.valid(screen)
        });
        let valid_unmanaged = mapping.unmanaged.iter().all(|edge| {
            binding(&edge.capture_id, &edge.target, &edge.revision) && edge.observed.valid(screen)
        });
        let valid_dependencies = mapping.dependencies.iter().all(|edge| {
            [&edge.from, &edge.to]
                .into_iter()
                .all(|endpoint| revision(&endpoint.revision) && token(&endpoint.key))
        });
        if valid_fields && valid_alternatives && valid_unmanaged && valid_dependencies {
            Ok(mapping)
        } else {
            Err(INVALID)
        }
    }

    pub(in crate::profiles) fn for_observation<'a>(
        &'a self,
        report: &'a RetainedReport,
        after: bool,
        revision: Option<&RevisionRef>,
        dependencies_valid: bool,
    ) -> Option<SideEvidence<'a>> {
        let capture = if after {
            report.after.as_ref()?
        } else {
            &report.before
        };
        let applies = |id: &str, target: &Target, pin: &RevisionRef| {
            id == capture.id && target == capture.target.as_ref() && Some(pin) == revision
        };
        let mut evidence = SideEvidence {
            observations: report
                .rows
                .iter()
                .filter_map(|row| {
                    let fact = if after { &row.after } else { &row.before };
                    fact.as_ref()
                        .map(|fact| (ObservedIdentity::new(&row.key, row.field), fact))
                })
                .collect(),
            complete_scopes: report
                .coverage
                .iter()
                .filter(|scope| {
                    let facts = if after { &scope.after } else { &scope.before };
                    facts.as_ref().is_some_and(|facts| facts.absence_eligible)
                })
                .map(|scope| (scope.at.collector, scope.at.scope))
                .collect(),
            duplicate_scopes: report
                .coverage
                .iter()
                .filter(|scope| {
                    let facts = if after { &scope.after } else { &scope.before };
                    facts
                        .as_ref()
                        .is_some_and(|facts| facts.duplicate_identities != 0)
                })
                .map(|scope| (scope.at.collector, scope.at.scope))
                .collect(),
            fields: BTreeMap::new(),
            keys: BTreeMap::new(),
            relationships: BTreeMap::new(),
            relationship_keys: BTreeMap::new(),
            alternative_keys: BTreeMap::new(),
            managed: BTreeSet::new(),
            management_counts: BTreeMap::new(),
            invalid_dependencies: !dependencies_valid,
        };
        for edge in &self.fields {
            if applies(&edge.capture_id, &edge.target, &edge.revision) {
                evidence.managed.insert(edge.observed.component());
                evidence
                    .fields
                    .entry(&edge.observed)
                    .or_default()
                    .push(&edge.key);
                evidence
                    .keys
                    .entry(edge.key.as_str())
                    .and_modify(|identity| *identity = None)
                    .or_insert(Some(&edge.observed));
            }
        }
        for edge in &self.alternatives {
            if applies(&edge.capture_id, &edge.target, &edge.revision) {
                evidence
                    .managed
                    .extend([edge.expected.component(), edge.alternative.component()]);
                *evidence
                    .alternative_keys
                    .entry(edge.key.as_str())
                    .or_default() += 1;
                for identity in [&edge.expected, &edge.alternative] {
                    evidence
                        .relationship_keys
                        .entry(identity)
                        .or_default()
                        .push(&edge.key);
                }
                evidence.add(&edge.expected, Relation::Expected(edge));
                evidence.add(&edge.alternative, Relation::Alternative(edge));
            }
        }
        for edge in &self.unmanaged {
            if applies(&edge.capture_id, &edge.target, &edge.revision) {
                *evidence
                    .management_counts
                    .entry(edge.observed.component())
                    .or_default() += 1;
                evidence.add(&edge.observed, Relation::Unmanaged(edge.unmanaged));
            }
        }
        Some(evidence)
    }

    /// Unselected IDs also participate in confirmation. Only exempt opaque
    /// identifiers known to the catalog, never arbitrary high-entropy input.
    pub(in crate::profiles) fn ids_safe_for_edit(
        &self,
        checked: Option<&CaptureIds>,
        safe: &impl Fn(&str) -> bool,
    ) -> Result<bool, &'static str> {
        let ids = self
            .fields
            .iter()
            .map(|e| e.capture_id.as_str())
            .chain(self.alternatives.iter().map(|e| e.capture_id.as_str()))
            .chain(self.unmanaged.iter().map(|e| e.capture_id.as_str()))
            .collect::<BTreeSet<_>>();
        let mut blocked = ids.into_iter().filter(|id| !safe(id)).peekable();
        if blocked.peek().is_none() {
            return Ok(true);
        }
        let loaded;
        let catalog = match checked {
            Some(ids) => ids,
            None => {
                loaded = CaptureIds::load()?;
                &loaded
            }
        };
        Ok(blocked.all(|id| catalog.contains(id)))
    }

    pub(in crate::profiles) fn dependencies_for(
        &self,
        catalog: Option<&Catalog>,
        revision: Option<&RevisionRef>,
        safe: &impl Fn(&str) -> bool,
    ) -> Result<DependencyEvidence, &'static str> {
        let Some((catalog, revision)) = catalog.zip(revision) else {
            return Ok(DependencyEvidence::new(Vec::new(), false));
        };
        // A path can leave this revision and return via an edge entirely
        // within another revision. Validate complete connected components
        // before projecting just the incident edges for this side.
        let mut neighbors = BTreeMap::<_, Vec<_>>::new();
        for edge in &self.dependencies {
            neighbors.entry(&edge.from).or_default().push(&edge.to);
            neighbors.entry(&edge.to).or_default().push(&edge.from);
        }
        let mut pending: Vec<_> = neighbors
            .keys()
            .copied()
            .filter(|endpoint| &endpoint.revision == revision)
            .collect();
        let mut reached = BTreeSet::new();
        while let Some(endpoint) = pending.pop() {
            if reached.insert(endpoint) {
                pending.extend(&neighbors[endpoint]);
            }
        }
        let mut remaining = PREVIEW_LIMIT;
        let checked = self.check_dependencies(
            catalog,
            safe,
            self.dependencies
                .iter()
                .filter(|edge| reached.contains(&edge.from)),
            &mut remaining,
            false,
        );
        match checked {
            Ok(checked) => Ok(checked.evidence(revision)),
            Err(TOO_LARGE) => Ok(DependencyEvidence::new(Vec::new(), true)),
            Err(error) => Err(error),
        }
    }

    pub(in crate::profiles) fn dependencies_allow_copy(
        &self,
        catalog: &Catalog,
        safe: &impl Fn(&str) -> bool,
    ) -> bool {
        // Diff can still explain facts and report local dependencies if
        // mapping-wide validation fails or exceeds the edit work limit.
        let mut work = PREVIEW_LIMIT;
        self.check_edit_dependencies(catalog, safe, &mut work)
            .is_ok()
    }

    fn check_edit_dependencies(
        &self,
        catalog: &Catalog,
        safe: &impl Fn(&str) -> bool,
        work: &mut usize,
    ) -> Result<CheckedDependencies<'_>, &'static str> {
        let checked =
            self.check_dependencies(catalog, safe, self.dependencies.iter(), work, true)?;
        if checked.invalid {
            return Err("profiles.edit.invalid-dependencies");
        }
        Ok(checked)
    }

    fn check_dependencies<'a>(
        &'a self,
        catalog: &Catalog,
        safe: &impl Fn(&str) -> bool,
        candidates: impl Iterator<Item = &'a DependencyEdge>,
        work: &mut usize,
        edit: bool,
    ) -> Result<CheckedDependencies<'a>, &'static str> {
        let mut checked = CheckedDependencies::default();
        let mut pairs = BTreeSet::new();
        for edge in candidates {
            if edit {
                charge(work, 1)?;
            }
            for endpoint in [&edge.from, &edge.to] {
                if let std::collections::btree_map::Entry::Vacant(entry) =
                    checked.settings.entry(endpoint)
                {
                    let found = endpoint.lookup(catalog, safe, work, edit)?;
                    entry.insert(found);
                }
                checked.invalid |= checked.settings[endpoint].is_none();
            }
            checked.invalid |= !pairs.insert((&edge.from, &edge.to));
        }
        checked.invalid |= has_cycle(&pairs);
        checked.edges = pairs;
        Ok(checked)
    }
}

type Component<'a> = (
    LiveTarget,
    Collector,
    LiveScope,
    ItemClass,
    &'a str,
    Option<&'a str>,
);

#[derive(Clone, Copy)]
enum Relation<'a> {
    Expected(&'a AlternativeEdge),
    Alternative(&'a AlternativeEdge),
    Unmanaged(bool),
    Ambiguous,
}

pub(super) enum Binding<'a> {
    Field(&'a str),
    ExpectedAlternative(&'a str),
    Alternative(&'a str),
    Unmanaged,
    Missing,
    Ambiguous,
}

#[derive(Default)]
pub(in crate::profiles) struct SideEvidence<'a> {
    observations: BTreeMap<ObservedIdentity, &'a Fact>,
    complete_scopes: BTreeSet<(Collector, LiveScope)>,
    duplicate_scopes: BTreeSet<(Collector, LiveScope)>,
    fields: BTreeMap<&'a ObservedIdentity, Vec<&'a str>>,
    keys: BTreeMap<&'a str, Option<&'a ObservedIdentity>>,
    relationships: BTreeMap<&'a ObservedIdentity, Relation<'a>>,
    relationship_keys: BTreeMap<&'a ObservedIdentity, Vec<&'a str>>,
    alternative_keys: BTreeMap<&'a str, usize>,
    managed: BTreeSet<Component<'a>>,
    management_counts: BTreeMap<Component<'a>, usize>,
    invalid_dependencies: bool,
}

impl<'a> SideEvidence<'a> {
    fn add(&mut self, identity: &'a ObservedIdentity, relation: Relation<'a>) {
        self.relationships
            .entry(identity)
            .and_modify(|existing| *existing = Relation::Ambiguous)
            .or_insert(relation);
    }

    pub(super) fn identities(&self) -> impl Iterator<Item = &ObservedIdentity> {
        self.observations.keys().chain(
            self.fields
                .keys()
                .copied()
                .filter(|id| !self.observations.contains_key(id)),
        )
    }

    pub(super) fn proves_absence(&self, identity: &ObservedIdentity) -> bool {
        if !identity.complete_slot()
            || !self
                .complete_scopes
                .contains(&(identity.collector, identity.scope))
        {
            return false;
        }
        match self.presence(identity) {
            // The retained decoder checks fixed-path records against the
            // same label lists the collectors use.
            Some(Fact::Known(Value::Presence(PresenceKind::Absent))) => true,
            // Only enumerating collectors can certify an unrecorded
            // component. Runtime probes report one executable, and project
            // searches cover selected roots and supported manifests.
            None => match identity.collector {
                Collector::RpmOstree
                | Collector::Flatpak
                | Collector::Homebrew
                | Collector::Rustup => true,
                Collector::Mise => crate::scan::mise_class(&identity.name) == identity.class,
                Collector::UserServices => crate::scan::listed_unit(&identity.name),
                _ => false,
            },
            _ => false,
        }
    }

    pub(super) fn fact(&self, identity: &ObservedIdentity) -> Option<&'a Fact> {
        self.observations.get(identity).copied()
    }

    fn presence(&self, identity: &ObservedIdentity) -> Option<&'a Fact> {
        let mut presence = identity.clone();
        presence.field = RetainedField::Presence;
        self.fact(&presence)
    }

    fn is_present(&self, identity: &ObservedIdentity) -> bool {
        match self.presence(identity) {
            Some(Fact::Known(Value::Present(present))) => *present,
            Some(Fact::Known(Value::Presence(kind))) => *kind != PresenceKind::Absent,
            _ => false,
        }
    }

    pub(super) fn competing_keys(&self, observation: &ObservedIdentity) -> BTreeSet<String> {
        self.fields
            .get(observation)
            .into_iter()
            .chain(self.relationship_keys.get(observation))
            .flatten()
            .map(|key| (*key).to_owned())
            .collect()
    }

    fn field_key(&self, observation: &ObservedIdentity) -> Result<Option<&'a str>, ()> {
        match self.fields.get(observation).map(Vec::as_slice) {
            None => Ok(None),
            Some([key]) if self.keys[key] == Some(observation) => Ok(Some(key)),
            Some(_) => Err(()),
        }
    }

    fn valid_alternative(
        &self,
        edge: &AlternativeEdge,
        safe: &impl Fn(&str) -> bool,
    ) -> Result<bool, ()> {
        if self.alternative_keys[edge.key.as_str()] != 1
            || self.field_key(&edge.expected)? != Some(edge.key.as_str())
            || self.field_key(&edge.alternative)?.is_some()
            || self
                .management_counts
                .contains_key(&edge.expected.component())
            || self
                .management_counts
                .contains_key(&edge.alternative.component())
            || !matches!(
                self.relationships.get(&edge.expected),
                Some(Relation::Expected(_))
            )
            || !matches!(
                self.relationships.get(&edge.alternative),
                Some(Relation::Alternative(_))
            )
            || edge.expected.component() == edge.alternative.component()
            || edge.expected.field != edge.alternative.field
            || !edge.expected.complete_slot()
            || !edge.alternative.complete_slot()
        {
            return Err(());
        }
        if self.proves_absence(&edge.alternative) {
            return Ok(false);
        }
        if !self.is_present(&edge.alternative)
            || !self.proves_absence(&edge.expected)
            || self.unique_scalar(&edge.alternative, safe).is_none()
        {
            return Err(());
        }
        Ok(true)
    }

    pub(super) fn binding(
        &self,
        id: &ObservedIdentity,
        safe: &impl Fn(&str) -> bool,
    ) -> Binding<'a> {
        let Ok(key) = self.field_key(id) else {
            return Binding::Ambiguous;
        };
        if let Some(count) = self.management_counts.get(&id.component())
            && (*count != 1 || self.managed.contains(&id.component()))
        {
            return Binding::Ambiguous;
        }
        // A same-key alternative must name this exact field as its expected
        // provider. An edge attached to another identity cannot silently
        // leave the direct field eligible for adoption.
        if let Some(key) = key
            && self.alternative_keys.contains_key(key)
            && !matches!(self.relationships.get(id), Some(Relation::Expected(edge)) if edge.key == key)
        {
            return Binding::Ambiguous;
        }
        match self.relationships.get(id) {
            Some(Relation::Expected(edge) | Relation::Alternative(edge)) => {
                let expected = id == &edge.expected;
                match self.valid_alternative(edge, safe) {
                    Ok(true) if expected => Binding::ExpectedAlternative(&edge.key),
                    Ok(true) => Binding::Alternative(&edge.key),
                    Ok(false) => key.map_or(Binding::Missing, Binding::Field),
                    Err(()) => Binding::Ambiguous,
                }
            }
            Some(Relation::Unmanaged(true))
                if id.complete_slot()
                    && self.is_present(id)
                    && self
                        .fact(id)
                        .is_some_and(|fact| matches!(fact, Fact::Known(_))) =>
            {
                Binding::Unmanaged
            }
            Some(Relation::Ambiguous) => Binding::Ambiguous,
            _ => key.map_or(Binding::Missing, Binding::Field),
        }
    }

    /// A selectable key has one direct binding to one safe retained scalar.
    pub(in crate::profiles) fn select_scalar(
        &self,
        key: &str,
        safe: &impl Fn(&str) -> bool,
    ) -> Option<&'a str> {
        if self.invalid_dependencies || validate_token(key).is_err() || !safe(key) {
            return None;
        }
        let identity = *self.keys.get(key)?.as_ref()?;
        if !matches!(self.binding(identity, safe), Binding::Field(_)) {
            return None;
        }
        self.unique_scalar(identity, safe)
            .filter(|value| validate_token(value).is_ok())
    }

    /// Read a safe scalar independently of edit eligibility. The caller has
    /// already checked that the supplied mapping applies to this identity.
    pub(super) fn unique_scalar(
        &self,
        identity: &ObservedIdentity,
        safe: &impl Fn(&str) -> bool,
    ) -> Option<&'a str> {
        // Retention counts conflicts by scope and does not preserve which key
        // had competing rows. A retained singleton cannot prove uniqueness there.
        if self
            .duplicate_scopes
            .contains(&(identity.collector, identity.scope))
        {
            return None;
        }
        scalar(self.fact(identity)?, identity, safe)
    }
}

fn scalar<'a>(
    fact: &'a Fact,
    identity: &ObservedIdentity,
    safe: &impl Fn(&str) -> bool,
) -> Option<&'a str> {
    if !identity.complete_slot() || !identity.valid(safe) {
        return None;
    }
    let value = match fact {
        Fact::Known(Value::Label(label)) => label,
        Fact::Known(Value::Versions(versions)) => {
            let [one] = versions.as_slice() else {
                return None;
            };
            one
        }
        _ => return None,
    };
    let value = value.as_str();
    safe(value).then_some(value)
}

/// Return the public reason for a value that must be replaced by a withheld fact.
pub(super) fn retained_value_gap(
    fact: &Fact,
    screen: &impl Fn(&str) -> bool,
) -> Option<&'static str> {
    match fact {
        Fact::Known(Value::Versions(versions)) => match versions.as_slice() {
            [version] if screen(version.as_str()) => None,
            [_] => Some("value-withheld"),
            _ => Some("ambiguous-observation"),
        },
        Fact::Known(Value::Label(label)) if !screen(label.as_str()) => Some("value-withheld"),
        _ => None,
    }
}

#[derive(Serialize)]
pub(in crate::profiles) struct DependencyEvidence {
    pub(in crate::profiles) state: &'static str,
    pub(in crate::profiles) source: &'static str,
    edges: Vec<DependencyEdge>,
}

impl DependencyEvidence {
    fn new(edges: Vec<DependencyEdge>, invalid: bool) -> Self {
        let known = !invalid && !edges.is_empty();
        Self {
            state: if known { "known" } else { "unknown" },
            source: if known { "supplied-mapping" } else { "unknown" },
            edges,
        }
    }

    pub(in crate::profiles) fn edges(&self) -> impl Iterator<Item = (&Endpoint, &Endpoint)> {
        self.edges.iter().map(|edge| (&edge.from, &edge.to))
    }
}

#[derive(Default)]
struct CheckedDependencies<'a> {
    edges: BTreeSet<(&'a Endpoint, &'a Endpoint)>,
    settings: BTreeMap<&'a Endpoint, Option<Effective>>,
    invalid: bool,
}

// Remove roots iteratively so long chains cannot exhaust the stack.
// The mapping's edge limit bounds both maps and the number of visits.
fn has_cycle(edges: &BTreeSet<(&Endpoint, &Endpoint)>) -> bool {
    let mut outgoing = BTreeMap::<_, Vec<_>>::new();
    let mut incoming = BTreeMap::<_, usize>::new();
    for &(from, to) in edges {
        outgoing.entry(from).or_default().push(to);
        *incoming.entry(to).or_default() += 1;
    }
    let mut roots: Vec<_> = outgoing
        .keys()
        .copied()
        .filter(|key| !incoming.contains_key(key))
        .collect();
    while let Some(root) = roots.pop() {
        if let Some(children) = outgoing.remove(root) {
            for child in children {
                let count = incoming.get_mut(child).expect("each edge was counted");
                *count -= 1;
                if *count == 0 {
                    roots.push(child);
                }
            }
        }
    }
    !outgoing.is_empty()
}

impl CheckedDependencies<'_> {
    fn evidence(&self, revision: &RevisionRef) -> DependencyEvidence {
        let edges = self
            .edges
            .iter()
            .filter(|(from, to)| &from.revision == revision || &to.revision == revision)
            .map(|&(from, to)| DependencyEdge {
                from: from.clone(),
                to: to.clone(),
            });
        DependencyEvidence::new(
            if self.invalid {
                Vec::new()
            } else {
                edges.collect()
            },
            self.invalid,
        )
    }

    fn related(&self, start: &Endpoint, work: &mut usize) -> Result<Dependencies, &'static str> {
        let mut requirements = BTreeMap::<_, Vec<_>>::new();
        let mut dependents = BTreeMap::<_, Vec<_>>::new();
        for &(from, to) in &self.edges {
            requirements.entry(from).or_default().push(to);
            dependents.entry(to).or_default().push(from);
        }
        let reachable = |graph: BTreeMap<&Endpoint, Vec<&Endpoint>>,
                         work: &mut usize|
         -> Result<Vec<Dependency>, &'static str> {
            let mut visited = BTreeSet::from([start]);
            let mut pending = vec![start];
            while let Some(endpoint) = pending.pop() {
                for &next in graph.get(endpoint).into_iter().flatten() {
                    charge(work, 1)?;
                    if visited.insert(next) {
                        pending.push(next);
                    }
                }
            }
            visited.remove(start);
            Ok(visited
                .into_iter()
                .map(|endpoint| Dependency {
                    revision: endpoint.revision.clone(),
                    key: endpoint.key.clone(),
                    effective: self.settings[endpoint]
                        .as_ref()
                        .expect("validated endpoint")
                        .clone(),
                })
                .collect())
        };
        Ok(Dependencies {
            requirements: reachable(requirements, work)?,
            dependents: reachable(dependents, work)?,
        })
    }
}

impl Endpoint {
    fn lookup(
        &self,
        catalog: &Catalog,
        safe: &impl Fn(&str) -> bool,
        work: &mut usize,
        edit: bool,
    ) -> Result<Option<Effective>, &'static str> {
        let mut next = Some(&self.revision);
        while let Some(pin) = next {
            let Some(profile) = catalog.revisions.get(pin) else {
                break;
            };
            charge(work, 1 + profile.entries.len())
                .map_err(|error| if edit { error } else { TOO_LARGE })?;
            if let Some(entry) = profile.entries.iter().find(|entry| entry.key == self.key) {
                if !safe(&pin.profile_id) || !safe(&pin.revision_id) {
                    return Ok(None);
                }
                let origin = pin.clone();
                return Ok(match &entry.operation {
                    LocalOperation::Set(value) if safe(value) => Some(Effective::Set {
                        value: value.clone(),
                        origin,
                    }),
                    LocalOperation::Omit => Some(Effective::Omitted { origin }),
                    _ => None,
                });
            }
            next = profile.parent.as_ref();
        }
        Ok(None)
    }
}

pub(in crate::profiles) fn review_edit(
    catalog: &Catalog,
    request: &EditRequest<'_>,
    destination: &RevisionRef,
    safe: &impl Fn(&str) -> bool,
    work: &mut usize,
) -> Result<Review, &'static str> {
    let selector = request.observation_selector();
    let Some(path) = request.mapping else {
        return if selector.is_some() {
            Err("profiles.edit.mapping-required")
        } else {
            Ok(Review::default())
        };
    };
    let mapping = Mapping::read(path, safe)?;
    let checked = mapping.check_edit_dependencies(catalog, safe, work)?;
    let key = request.key.to_owned();
    let dependencies = checked.related(
        &Endpoint {
            revision: destination.clone(),
            key: key.clone(),
        },
        work,
    )?;
    let source = selector
        .map(|selector| crate::scan::history::read_observations(selector, None))
        .transpose()?;
    if !mapping.ids_safe_for_edit(source.as_ref().map(|(_, ids)| ids), safe)? {
        return Err("profiles.unsafe-input");
    }
    let selection = if let Some((report, _)) = source {
        let capture = &report.before;
        let Target::Declared {
            target_id,
            profile_id,
            revision_id,
        } = capture.target.as_ref()
        else {
            return Err("profiles.edit.unselectable");
        };
        let revision = RevisionRef {
            profile_id: profile_id.clone(),
            revision_id: revision_id.clone(),
        };
        let endpoint = Endpoint {
            revision: revision.clone(),
            key,
        };
        let Some(Effective::Set { origin, .. }) = endpoint.lookup(catalog, safe, work, true)?
        else {
            return Err("profiles.edit.unselectable");
        };
        let evidence = mapping
            .for_observation(&report, false, Some(&revision), true)
            .ok_or("profiles.edit.unselectable")?;
        let value = evidence
            .select_scalar(request.key, safe)
            .ok_or("profiles.edit.unselectable")?;
        if ![target_id, profile_id, revision_id]
            .into_iter()
            .all(|token| safe(token))
        {
            return Err("profiles.edit.unselectable");
        }
        // The history reader validates the store-generated ID against its
        // catalog. It is an opaque identifier, which can look like a secret.
        Some(Selection {
            revision,
            origin,
            value: value.into(),
            capture_id: Some(capture.id.to_string()),
            target_id: Some(target_id.clone()),
            evidence: Some("supplied-mapping"),
        })
    } else {
        None
    };
    Ok(Review {
        selection,
        dependencies,
        mapping_binding: Some(
            serde_json::to_string(&mapping).map_err(|_| "profiles.output-error")?,
        ),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::live::SafeId;
    use crate::sanitizer::Sanitizer;

    #[test]
    fn diff_screened_selection_issue39_absence_requires_coverage_and_collector_membership() {
        let mut evidence = SideEvidence::default();
        for (collector, class, name, eligible) in [
            (Collector::Mise, ItemClass::LanguageRuntimes, "go", true),
            (Collector::Mise, ItemClass::DevelopmentTools, "go", false),
            (Collector::Mise, ItemClass::DevelopmentTools, "tool", true),
            (
                Collector::UserServices,
                ItemClass::Services,
                "a.service",
                true,
            ),
            (
                Collector::UserServices,
                ItemClass::Services,
                "a@.service",
                true,
            ),
            (
                Collector::UserServices,
                ItemClass::Services,
                "a@instance.service",
                false,
            ),
            (
                Collector::UserServices,
                ItemClass::Services,
                "a.target",
                false,
            ),
        ] {
            let id = ObservedIdentity {
                target: LiveTarget::ThisMachine,
                collector,
                scope: LiveScope::User,
                class,
                name: name.into(),
                slot: None,
                field: RetainedField::Presence,
            };
            evidence.complete_scopes.clear();
            assert!(!evidence.proves_absence(&id));
            evidence
                .complete_scopes
                .insert((collector, LiveScope::User));
            assert_eq!(evidence.proves_absence(&id), eligible, "{name}");
        }
    }

    #[test]
    fn diff_screened_selection() {
        let marker = ["ghp_", "Aa0123456789Bb0123456789Cc0123456789"].concat();
        let label =
            |value: &str| SafeId::from_retained(value.into(), IdRule::Version, &|_| true).unwrap();
        let sanitizer = Sanitizer::new();
        let screen = |value: &str| {
            sanitizer
                .scan_bytes(value.as_bytes(), Path::new("profiles/diff"))
                .is_none()
        };
        let allowed = Fact::Known(Value::Versions(vec![label("1.2.0")]));
        let private = Fact::Known(Value::Versions(vec![label(&marker)]));
        let private_label = Fact::Known(Value::Label(label(&marker)));
        let ambiguous = Fact::Known(Value::Versions(vec![label("1.2.0"), label("1.3.0")]));
        let mut identity = ObservedIdentity {
            target: LiveTarget::ThisMachine,
            collector: Collector::Homebrew,
            scope: LiveScope::System,
            class: ItemClass::DevelopmentTools,
            name: "sample-tool".into(),
            slot: None,
            field: RetainedField::Versions,
        };
        let mut evidence = SideEvidence {
            observations: BTreeMap::from([(identity.clone(), &allowed)]),
            fields: BTreeMap::from([(&identity, vec!["compiler"])]),
            keys: BTreeMap::from([("compiler", Some(&identity))]),
            ..SideEvidence::default()
        };
        assert_eq!(evidence.select_scalar("compiler", &screen), Some("1.2.0"));
        assert_eq!(retained_value_gap(&allowed, &screen), None);
        let allowed_label = Fact::Known(Value::Label(label("stable")));
        assert_eq!(retained_value_gap(&allowed_label, &screen), None);

        // A synthetic unchecked value proves the marker assertions can fail.
        for fact in [&private, &private_label] {
            evidence.observations.insert(identity.clone(), fact);
            assert_eq!(
                evidence.select_scalar("compiler", &|_| true),
                Some(marker.as_str())
            );
            assert!(serde_json::to_string(fact).unwrap().contains(&marker));
            assert_eq!(retained_value_gap(fact, &|_| true), None);
            assert_eq!(retained_value_gap(fact, &screen), Some("value-withheld"));
            assert_eq!(evidence.select_scalar("compiler", &screen), None);
        }
        evidence.observations.insert(identity.clone(), &ambiguous);
        assert_eq!(
            retained_value_gap(&ambiguous, &screen),
            Some("ambiguous-observation")
        );
        assert_eq!(evidence.select_scalar("compiler", &|_| true), None);

        // An otherwise eligible scalar cannot make a private identity selectable.
        drop(evidence);
        identity.name = marker;
        let evidence = SideEvidence {
            observations: BTreeMap::from([(identity.clone(), &allowed)]),
            fields: BTreeMap::from([(&identity, vec!["compiler"])]),
            keys: BTreeMap::from([("compiler", Some(&identity))]),
            ..SideEvidence::default()
        };
        assert_eq!(evidence.select_scalar("compiler", &|_| true), Some("1.2.0"));
        assert_eq!(evidence.select_scalar("compiler", &screen), None);
    }
}
