use super::super::input::{
    RevisionRef, named_object, named_objects, read_named_file, validate_token,
};
use crate::records::live::{Collector, IdRule, ItemClass, LiveKey, LiveScope, LiveTarget};
use crate::scan::history::Target;
use crate::scan::history::compare::{Observation, RetainedField};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

const INVALID: &str = "diff.invalid-mapping";
const TOO_LARGE: &str = "diff.mapping-too-large";
const MAX_EDGES: usize = 4096;

#[derive(Default, Deserialize)]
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

#[derive(Deserialize)]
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

#[derive(Deserialize)]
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UnmanagedEdge {
    capture_id: String,
    #[serde(deserialize_with = "named_object")]
    target: Target,
    #[serde(deserialize_with = "named_object")]
    revision: RevisionRef,
    #[serde(deserialize_with = "named_object")]
    observed: ObservedIdentity,
    #[serde(rename = "unmanaged")]
    _unmanaged: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DependencyEdge {
    #[serde(deserialize_with = "named_object")]
    from: Endpoint,
    #[serde(deserialize_with = "named_object")]
    to: Endpoint,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Endpoint {
    #[serde(deserialize_with = "named_object")]
    revision: RevisionRef,
    key: String,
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

    fn valid(&self, screen: &impl Fn(&str) -> bool) -> bool {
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

    pub(super) fn component(
        &self,
    ) -> (
        LiveTarget,
        Collector,
        LiveScope,
        ItemClass,
        &str,
        Option<&str>,
    ) {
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

pub(super) struct FieldBindings<'a> {
    by_observation: BTreeMap<&'a ObservedIdentity, Option<&'a str>>,
    by_key: BTreeMap<&'a str, usize>,
}

impl<'a> FieldBindings<'a> {
    pub(super) fn iter(&self) -> impl Iterator<Item = &'a ObservedIdentity> + '_ {
        self.by_observation.keys().copied()
    }

    pub(super) fn key(&self, observation: &ObservedIdentity) -> Result<Option<&'a str>, ()> {
        match self.by_observation.get(observation) {
            None => Ok(None),
            Some(Some(key)) if self.by_key[key] == 1 => Ok(Some(key)),
            Some(_) => Err(()),
        }
    }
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
            // Capture IDs are random store identifiers. Supplied IDs are only
            // used for lookup and are never rendered.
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

    pub(super) fn fields_for(
        &self,
        capture: &Observation<'_>,
        revision: &RevisionRef,
    ) -> FieldBindings<'_> {
        let mut bindings = FieldBindings {
            by_observation: BTreeMap::new(),
            by_key: BTreeMap::new(),
        };
        for edge in &self.fields {
            if edge.capture_id != capture.id
                || &edge.target != capture.target.as_ref()
                || &edge.revision != revision
            {
                continue;
            }
            bindings
                .by_observation
                .entry(&edge.observed)
                .and_modify(|key| *key = None)
                .or_insert(Some(edge.key.as_str()));
            *bindings.by_key.entry(edge.key.as_str()).or_default() += 1;
        }
        bindings
    }
}
