//! The vocabulary of a live scan: contract version 2 of the shared record model.
//!
//! Integration tests compile this file by path, so it has no `crate::` path and no test
//! module.

use super::model::{
    CanonicalCapture, Contract, CoverageStatus, DiagnosticCode, IdentityEvidence, RawCapture,
    RawInstallation, RecordError, RevisionEvidence, Schema, observe_capture,
};
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, BTreeSet};

/// Serializes a closed enum as the same fixed name the text report prints.
macro_rules! serialize_as_name {
    ($($name:ty),+ $(,)?) => {$(
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.name())
            }
        }
    )+};
}

serialize_as_name!(
    Collector,
    LiveScope,
    ItemClass,
    PresenceKind,
    Requested,
    Locality
);

/// One evidence source. The discriminants fix the record order of contract version 2.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Collector {
    RpmOstree = 0,
    Flatpak = 1,
    Homebrew = 2,
    Rustup = 3,
    Mise = 4,
    Python = 5,
    Node = 6,
    UserServices = 7,
    Config = 8,
    Directories = 9,
    Projects = 10,
}

impl Collector {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::RpmOstree => "rpm-ostree",
            Self::Flatpak => "flatpak",
            Self::Homebrew => "homebrew",
            Self::Rustup => "rustup",
            Self::Mise => "mise",
            Self::Python => "python",
            Self::Node => "node",
            Self::UserServices => "user-services",
            Self::Config => "config",
            Self::Directories => "directories",
            Self::Projects => "projects",
        }
    }

    /// Where the collector's facts come from. The label is fixed, so it cannot carry a
    /// path from the host.
    pub(crate) fn evidence_source(self) -> &'static str {
        match self {
            Self::RpmOstree => "rpm-ostree status",
            Self::Flatpak => "flatpak list",
            Self::Homebrew => "homebrew install receipts",
            Self::Rustup => "rustup toolchain directories",
            Self::Mise => "mise install directories",
            Self::Python => "python3 --version",
            Self::Node => "node --version",
            Self::UserServices => "systemctl list-unit-files",
            Self::Config | Self::Directories => "path metadata",
            Self::Projects => "manifest file names",
        }
    }
}

/// The discriminants fix the record order of contract version 2.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum LiveScope {
    System = 0,
    User = 1,
    Project = 2,
}

impl LiveScope {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Project => "project",
        }
    }
}

/// The unit of selection and coverage.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CollectorScope {
    pub(crate) collector: Collector,
    pub(crate) scope: LiveScope,
}

/// The taxonomy class of an item, under the taxonomy's own names. The discriminants fix the
/// record order of contract version 2.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ItemClass {
    Packages = 0,
    Applications = 1,
    LanguageRuntimes = 2,
    DevelopmentTools = 3,
    Configuration = 4,
    Services = 5,
    Projects = 6,
    Unclassified = 7,
}

impl ItemClass {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Packages => "packages",
            Self::Applications => "applications",
            Self::LanguageRuntimes => "language-runtimes",
            Self::DevelopmentTools => "development-tools",
            Self::Configuration => "configuration",
            Self::Services => "services",
            Self::Projects => "projects",
            Self::Unclassified => "unclassified",
        }
    }
}

/// The characters an identifier may contain besides ASCII letters and digits.
#[derive(Clone, Copy)]
pub(crate) enum IdRule {
    /// Text compiled into the program, such as `~/.config`.
    Label,
    /// A package or tool name, such as `example-tool@1.2`.
    Package,
    /// A branch, architecture or repository, such as `x86_64/stable`.
    Reference,
    /// A systemd unit name, state or preset.
    Unit,
    /// A version, such as `1:2.3~rc1-4`.
    Version,
    /// A path relative to a home or project token.
    Path,
}

impl IdRule {
    fn max_bytes(self) -> usize {
        match self {
            Self::Path => 1024,
            _ => 255,
        }
    }

    fn allows(self, byte: u8) -> bool {
        byte.is_ascii_alphanumeric()
            || match self {
                Self::Label => b"~/._-".contains(&byte),
                Self::Package => b"._-+@".contains(&byte),
                Self::Reference => b"._-+@/".contains(&byte),
                Self::Unit => br":-_.@\".contains(&byte),
                Self::Version => b"._+-:~^@,".contains(&byte),
                Self::Path => byte == b' ' || byte.is_ascii_graphic(),
            }
    }

    /// A package name cannot start like a command-line flag or a hidden file, and a reference
    /// is no absolute path.
    fn allows_first(self, byte: u8) -> bool {
        match self {
            Self::Package => byte.is_ascii_alphanumeric() || byte == b'_',
            Self::Reference => byte != b'/',
            _ => true,
        }
    }

    /// Whether `text` has the length and characters of this kind of identifier.
    pub(crate) fn accepts(self, text: &str) -> bool {
        let bytes = text.as_bytes();
        bytes.len() <= self.max_bytes()
            && bytes.first().is_some_and(|&byte| self.allows_first(byte))
            && bytes.iter().any(u8::is_ascii_alphanumeric)
            && bytes.iter().all(|&byte| self.allows(byte))
            && !(matches!(self, Self::Reference) && text.split('/').any(|part| part == ".."))
    }
}

/// An unchecked identifier. It has no `Debug`, so raw text cannot reach a message.
pub(crate) struct RawId {
    text: String,
    rule: IdRule,
    /// Text from a provider can hold a secret. Text compiled into the program cannot.
    from_provider: bool,
}

impl RawId {
    pub(crate) fn label(text: &'static str) -> Self {
        Self {
            text: text.into(),
            rule: IdRule::Label,
            from_provider: false,
        }
    }

    /// Text that came from a tool or a directory.
    pub(crate) fn provider(text: String, rule: IdRule) -> Self {
        Self {
            text,
            rule,
            from_provider: true,
        }
    }
}

/// An identifier that may be stored, hashed and printed.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) struct SafeId(String);

impl SafeId {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// The only constructor. `screen` returns whether the bytes are free of secrets.
    fn checked(raw: &RawId, screen: &dyn Fn(&[u8]) -> bool) -> Option<Self> {
        let accepted =
            raw.rule.accepts(&raw.text) && (!raw.from_provider || screen(raw.text.as_bytes()));
        accepted.then(|| Self(raw.text.clone()))
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn from_retained(
        text: String,
        rule: IdRule,
        screen: &dyn Fn(&[u8]) -> bool,
    ) -> Option<Self> {
        Self::checked(&RawId::provider(text, rule), screen)
    }
}

/// What a path is, without following links.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum PresenceKind {
    Absent,
    File,
    Directory,
    Symlink,
    Other,
}

impl PresenceKind {
    fn name(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::File => "file",
            Self::Directory => "directory",
            Self::Symlink => "symlink",
            Self::Other => "other",
        }
    }
}

/// One fact from a provider.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Field<T> {
    Known(T),
    /// The provider did not state it.
    Unknown,
    /// The provider stated it, but the text is unsafe to store or print.
    Withheld,
}

impl<T> Field<T> {
    fn checked<U>(&self, check: impl FnOnce(&T) -> Option<U>) -> Field<U> {
        match self {
            Self::Known(value) => check(value).map_or(Field::Withheld, Field::Known),
            Self::Unknown => Field::Unknown,
            Self::Withheld => Field::Withheld,
        }
    }

    fn withheld(&self) -> usize {
        usize::from(matches!(self, Self::Withheld))
    }

    fn describe(&self, known: impl FnOnce(&T) -> String) -> String {
        match self {
            Self::Known(value) => known(value),
            Self::Unknown => "unknown".into(),
            Self::Withheld => "withheld".into(),
        }
    }
}

/// Whether the user asked for an item, only as its provider states it.
#[allow(clippy::enum_variant_names)] // `NotRequested` says more than `No` where it is used.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Requested {
    ByUser,
    Dependency,
    NotRequested,
    Unknown,
}

impl Requested {
    fn name(self) -> &'static str {
        match self {
            Self::ByUser => "by-user",
            Self::Dependency => "dependency",
            Self::NotRequested => "not-requested",
            Self::Unknown => "unknown",
        }
    }
}

/// Whether a unit is defined by a file of this user.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Locality {
    LocalFile,
    Unknown,
}

impl Locality {
    fn name(self) -> &'static str {
        match self {
            Self::LocalFile => "local-file",
            Self::Unknown => "unknown",
        }
    }
}

/// The facts about an item that can change without changing its identity. Collectors build
/// it with `RawId`. Only a state with `SafeId` can be stored or printed.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum LiveState<T = SafeId> {
    Presence {
        presence: PresenceKind,
    },
    Package {
        versions: Field<Vec<T>>,
        requested: Requested,
        origin: Field<T>,
    },
    Unit {
        state: Field<T>,
        preset: Field<T>,
        local: Locality,
        /// Whether names of running instances were left out.
        instances_withheld: bool,
    },
    Manifest {
        manifest: T,
    },
}

impl LiveState<RawId> {
    /// `None` when the manifest name is unsafe, because that state has no other fact.
    fn checked(&self, screen: &dyn Fn(&[u8]) -> bool) -> Option<LiveState> {
        let one = |raw: &RawId| SafeId::checked(raw, screen);
        Some(match self {
            Self::Presence { presence } => LiveState::Presence {
                presence: *presence,
            },
            Self::Package {
                versions,
                requested,
                origin,
            } => LiveState::Package {
                versions: checked_versions(versions, screen),
                requested: *requested,
                origin: origin.checked(one),
            },
            Self::Unit {
                state,
                preset,
                local,
                instances_withheld,
            } => LiveState::Unit {
                state: state.checked(one),
                preset: preset.checked(one),
                local: *local,
                instances_withheld: *instances_withheld,
            },
            Self::Manifest { manifest } => LiveState::Manifest {
                manifest: one(manifest)?,
            },
        })
    }
}

/// Sorts the versions and drops repeats. One unsafe version withholds the whole list,
/// because a shorter list would look like a removal. An empty list states no version.
fn checked_versions(
    versions: &Field<Vec<RawId>>,
    screen: &dyn Fn(&[u8]) -> bool,
) -> Field<Vec<SafeId>> {
    if matches!(versions, Field::Known(list) if list.is_empty()) {
        return Field::Unknown;
    }
    versions.checked(|list| {
        let safe: Option<BTreeSet<_>> = list
            .iter()
            .map(|raw| SafeId::checked(raw, screen))
            .collect();
        Some(safe?.into_iter().collect())
    })
}

impl LiveState {
    /// The state as one line of text. It uses only fixed words and checked identifiers, so
    /// text shows nothing that JSON withholds.
    pub(crate) fn describe(&self) -> String {
        match self {
            Self::Presence { presence } => presence.name().into(),
            Self::Package {
                versions,
                requested,
                origin,
            } => format!(
                "version {}; requested {}; origin {}",
                versions.describe(|list| {
                    let list: Vec<_> = list.iter().map(SafeId::as_str).collect();
                    list.join(", ")
                }),
                requested.name(),
                origin.describe(|origin| origin.0.clone()),
            ),
            Self::Unit {
                state,
                preset,
                local,
                instances_withheld,
            } => format!(
                "state {}; preset {}; definition {}{}",
                state.describe(|state| state.0.clone()),
                preset.describe(|preset| preset.0.clone()),
                local.name(),
                if *instances_withheld {
                    "; instances withheld"
                } else {
                    ""
                },
            ),
            Self::Manifest { manifest } => format!("manifest {}", manifest.as_str()),
        }
    }

    pub(crate) fn withheld_values(&self) -> usize {
        match self {
            Self::Presence { .. } | Self::Manifest { .. } => 0,
            Self::Package {
                versions, origin, ..
            } => versions.withheld() + origin.withheld(),
            Self::Unit { state, preset, .. } => state.withheld() + preset.withheld(),
        }
    }
}

/// One observation from a collector, before any check.
pub(crate) struct RawItem {
    pub(crate) at: CollectorScope,
    pub(crate) class: ItemClass,
    pub(crate) name: RawId,
    pub(crate) slot: Option<RawId>,
    pub(crate) state: LiveState<RawId>,
}

/// The scanned machine. Its host name is never recorded.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum LiveTarget {
    ThisMachine,
}

/// The identity of a live item. The field order is part of contract version 2.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) struct LiveKey {
    pub(crate) target: LiveTarget,
    pub(crate) collector: Collector,
    pub(crate) scope: LiveScope,
    pub(crate) class: ItemClass,
    pub(crate) name: SafeId,
    pub(crate) slot: Option<SafeId>,
}

impl From<LiveKey> for CollectorScope {
    fn from(key: LiveKey) -> Self {
        Self {
            collector: key.collector,
            scope: key.scope,
        }
    }
}

/// Live records have no ordered steps.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) enum LiveStep {}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Live {}

impl Schema for Live {
    const CONTRACT: Contract = Contract {
        representation_version: 2,
        normalization_version: 2,
    };
    type Key = LiveKey;
    type Coverage = CollectorScope;
    type Revision = LiveState;
    type Step = LiveStep;
}

/// Checked collector output that is ready for the shared projection.
pub(crate) struct LiveCapture {
    raw: RawCapture<Live>,
    omissions: BTreeMap<CollectorScope, Omissions>,
}

/// What a scope lost besides whole items with an unsafe identity.
#[derive(Default)]
struct Omissions {
    values: usize,
    duplicates: usize,
}

#[cfg(test)]
impl LiveCapture {
    /// The input of the shared projection and comparison.
    pub(super) fn raw(&self) -> &RawCapture<Live> {
        &self.raw
    }
}

/// The coverage of one scope after projection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ScopeOutcome {
    pub(crate) status: CoverageStatus,
    /// Items left out because their name or slot is unsafe.
    pub(crate) withheld_identities: usize,
    /// Unsafe values left out of items that are still reported.
    pub(crate) withheld_values: usize,
    /// States left out because another item in the scope had the same identity.
    pub(crate) duplicate_identities: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ScanItem {
    pub(crate) key: LiveKey,
    pub(crate) state: LiveState,
}

/// Reuse the live canonical representation after persisted items pass validation.
#[cfg(target_os = "linux")]
pub(crate) fn retained_digest(items: &[ScanItem]) -> Option<[u8; 32]> {
    let installations = items
        .iter()
        .map(|item| {
            installation(
                IdentityEvidence::Approved(item.key.clone()),
                RevisionEvidence::Observed(item.state.clone()),
            )
        })
        .collect();
    let capture = RawCapture::<Live> {
        contract: Live::CONTRACT,
        installations,
        artifacts: Vec::new(),
        captured_at: 0,
        usage: None,
        diagnostics: Vec::new(),
        raw_diagnostic: None,
        coverage: BTreeMap::new(),
    };
    Some(observe_capture(&capture).ok()?.canonical.digest)
}

/// Everything a report may show. It holds no unchecked text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ScanProjection {
    pub(crate) representation_version: u16,
    pub(crate) normalization_version: u16,
    pub(crate) captured_at: u64,
    pub(crate) digest: [u8; 32],
    pub(crate) coverage: BTreeMap<CollectorScope, ScopeOutcome>,
    /// Sorted by key, in the order of the canonical records.
    pub(crate) items: Vec<ScanItem>,
}

/// Checks every identifier and resolves repeated ones. An item with an unsafe name or slot
/// keeps only its scope, and the shared projection then lowers that scope from complete to
/// partial. A withheld value or a dropped duplicate lowers it here.
pub(crate) fn live_capture(
    items: Vec<RawItem>,
    mut coverage: BTreeMap<CollectorScope, CoverageStatus>,
    captured_at: u64,
    screen: &dyn Fn(&[u8]) -> bool,
) -> LiveCapture {
    let mut installations = Vec::with_capacity(items.len());
    // The states of one identity, sorted by their encoding, so that input order cannot
    // choose which one is kept. Equal states collapse.
    let mut observed: BTreeMap<LiveKey, BTreeMap<Vec<u8>, LiveState>> = BTreeMap::new();
    for item in items {
        if let Some((key, state)) = checked_key(&item, screen).zip(item.state.checked(screen)) {
            let encoded = serde_json::to_vec(&state).expect("a state has only string keys");
            observed.entry(key).or_default().insert(encoded, state);
        } else {
            let identity = IdentityEvidence::Unresolved {
                scope: item.at,
                _label: None,
            };
            installations.push(installation(identity, RevisionEvidence::Unknown));
        }
    }
    let mut omissions: BTreeMap<CollectorScope, Omissions> = BTreeMap::new();
    for (key, mut states) in observed {
        let Some((_, state)) = states.pop_first() else {
            continue;
        };
        let omitted = omissions.entry(key.clone().into()).or_default();
        omitted.values += state.withheld_values();
        omitted.duplicates += states.len();
        installations.push(installation(
            IdentityEvidence::Approved(key),
            RevisionEvidence::Observed(state),
        ));
    }
    for (at, omitted) in &omissions {
        if omitted.values + omitted.duplicates > 0
            && let Some(status) = coverage.get_mut(at)
            && *status == CoverageStatus::Complete
        {
            *status = CoverageStatus::Partial;
        }
    }
    LiveCapture {
        raw: RawCapture {
            contract: Live::CONTRACT,
            installations,
            artifacts: Vec::new(),
            captured_at,
            usage: None,
            diagnostics: Vec::new(),
            raw_diagnostic: None,
            coverage,
        },
        omissions,
    }
}

fn installation(
    identity: IdentityEvidence<Live>,
    revision: RevisionEvidence<Live>,
) -> RawInstallation<Live> {
    RawInstallation {
        identity,
        revision,
        steps: Vec::new(),
        settings: Vec::new(),
    }
}

fn checked_key(item: &RawItem, screen: &dyn Fn(&[u8]) -> bool) -> Option<LiveKey> {
    let slot = match &item.slot {
        Some(raw) => Some(SafeId::checked(raw, screen)?),
        None => None,
    };
    Some(LiveKey {
        target: LiveTarget::ThisMachine,
        collector: item.at.collector,
        scope: item.at.scope,
        class: item.class,
        name: SafeId::checked(&item.name, screen)?,
        slot,
    })
}

pub(super) fn project_live(capture: &LiveCapture) -> Result<ScanProjection, RecordError> {
    let LiveCapture { raw, omissions } = capture;
    let observed = observe_capture(raw)?;
    let CanonicalCapture { digest, .. } = observed.canonical;
    let mut coverage: BTreeMap<_, _> = observed
        .envelope
        .coverage
        .iter()
        .map(|(&at, &status)| {
            let omitted = omissions.get(&at);
            let outcome = ScopeOutcome {
                status,
                withheld_identities: 0,
                withheld_values: omitted.map_or(0, |omitted| omitted.values),
                duplicate_identities: omitted.map_or(0, |omitted| omitted.duplicates),
            };
            (at, outcome)
        })
        .collect();
    for diagnostic in &observed.envelope.diagnostics {
        if let DiagnosticCode::UnresolvedIdentity(at) = diagnostic
            && let Some(outcome) = coverage.get_mut(at)
        {
            outcome.withheld_identities += 1;
        }
    }
    let items = observed
        .records
        .iter()
        .filter_map(|record| {
            Some(ScanItem {
                key: record.key().clone(),
                state: record.revision()?.clone(),
            })
        })
        .collect();
    Ok(ScanProjection {
        representation_version: raw.contract.representation_version,
        normalization_version: raw.contract.normalization_version,
        captured_at: observed.envelope.captured_at,
        digest,
        coverage,
        items,
    })
}
