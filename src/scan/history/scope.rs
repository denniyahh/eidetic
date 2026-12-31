//! Private population evidence independent of public item labels and digests.

use serde::{Deserialize, Serialize};
use std::fs::Metadata;

pub(crate) const MAX_PROJECT_ROOTS: usize = 128;
pub(crate) const MAX_LABEL_ANCESTORS: usize = 32;
const POLICY_VERSION: u16 = 1;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DirectoryIdentity {
    device: u64,
    inode: u64,
    birth: Option<Birth>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
struct Birth {
    seconds: u64,
    nanos: u32,
}

impl DirectoryIdentity {
    #[cfg(target_os = "linux")]
    pub(crate) fn from_metadata(metadata: &Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;
        use std::time::UNIX_EPOCH;

        if !metadata.is_dir() {
            return None;
        }
        let birth = metadata
            .created()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| Birth {
                seconds: duration.as_secs(),
                nanos: duration.subsec_nanos(),
            });
        Some(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            birth,
        })
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn from_metadata(_: &Metadata) -> Option<Self> {
        None
    }

    fn differs(self, other: Self) -> bool {
        (self.device, self.inode) != (other.device, other.inode)
            || self.birth.zip(other.birth).is_some_and(|(a, b)| a != b)
    }

    #[cfg(target_os = "linux")]
    fn valid(self) -> bool {
        self.birth.is_none_or(|birth| birth.nanos < 1_000_000_000)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProjectRoot {
    pub(crate) identity: DirectoryIdentity,
    pub(crate) parent: Option<usize>,
    pub(crate) home_label: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) label: Option<String>,
    // Optional on older retained bodies. An inode alone cannot prove the
    // same label below HOME or a selected outer root after a move.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) label_namespace: Option<Vec<DirectoryNamespace>>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DirectoryNamespace {
    identity: DirectoryIdentity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    modified: Option<(i64, i64)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    changed: Option<(i64, i64)>,
}

impl DirectoryNamespace {
    #[cfg(target_os = "linux")]
    pub(crate) fn from_metadata(metadata: &Metadata) -> Option<Self> {
        use std::os::unix::fs::MetadataExt;

        Some(Self {
            identity: DirectoryIdentity::from_metadata(metadata)?,
            modified: Some((metadata.mtime(), metadata.mtime_nsec())),
            changed: Some((metadata.ctime(), metadata.ctime_nsec())),
        })
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn from_metadata(_: &Metadata) -> Option<Self> {
        None
    }

    fn differs(self, other: Self) -> bool {
        self.identity.differs(other.identity)
            || self.modified != other.modified
            || self.changed != other.changed
    }

    #[cfg(target_os = "linux")]
    fn valid(self, stable_label: bool) -> bool {
        self.identity.valid()
            && match (self.modified, self.changed) {
                (None, None) => stable_label,
                (Some((_, modified)), Some((_, changed))) => {
                    !stable_label
                        && [modified, changed]
                            .into_iter()
                            .all(|nanos| (0..1_000_000_000).contains(&nanos))
                }
                _ => false,
            }
    }
}

/// The fixed source roles for one kind of provider. Directory observations are
/// recorded in role order, without any of the lookup paths or override values.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ProviderKind {
    Homebrew,
    Rustup,
    Mise,
    Flatpak,
    RpmOstree,
    Python,
    Node,
    UserServices,
}

impl ProviderKind {
    fn directory_roles(self, directories: &[DirectorySource]) -> bool {
        match (self, directories) {
            (Self::Homebrew, [prefix, _, _]) | (Self::Rustup | Self::Mise, [prefix, _]) => {
                prefix.is_present()
            }
            (Self::Flatpak, [installation, repo, apps, config, extra]) => {
                (installation.is_present() || (!repo.is_present() && !apps.is_present()))
                    && (config.is_present() || !extra.is_present())
            }
            (Self::RpmOstree, [root, program]) => root.is_present() && program.is_present(),
            (Self::Python | Self::Node, [program]) => program.is_present(),
            (Self::UserServices, [root, home, _, runtime, program]) => {
                root.is_present()
                    && home.is_present()
                    && runtime.is_present()
                    && program.is_present()
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum DirectorySource {
    Present {
        directory: DirectoryIdentity,
    },
    Absent {
        ancestor: DirectoryIdentity,
        levels: u8,
    },
}

impl DirectorySource {
    pub(crate) fn is_present(self) -> bool {
        matches!(self, Self::Present { .. })
    }

    fn differs(self, other: Self) -> bool {
        match (self, other) {
            (Self::Present { directory: a }, Self::Present { directory: b }) => a.differs(b),
            (
                Self::Absent {
                    ancestor: a,
                    levels: x,
                },
                Self::Absent {
                    ancestor: b,
                    levels: y,
                },
            ) => x != y || a.differs(b),
            _ => true,
        }
    }

    #[cfg(target_os = "linux")]
    fn valid(self) -> bool {
        match self {
            Self::Present { directory } => directory.valid(),
            Self::Absent { ancestor, levels } => ancestor.valid() && (1..=8).contains(&levels),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
enum Population {
    Home {
        directory: DirectoryIdentity,
    },
    Projects {
        home: DirectoryIdentity,
        roots: Vec<ProjectRoot>,
    },
    Provider {
        provider: ProviderKind,
        directories: Vec<DirectorySource>,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ScopeEvidence {
    policy: u16,
    population: Population,
}

pub(crate) enum Stability {
    Proven(ScopeEvidence),
    Unproven,
    Changed,
}

impl ScopeEvidence {
    pub(crate) fn home(directory: DirectoryIdentity) -> Self {
        Self {
            policy: POLICY_VERSION,
            population: Population::Home { directory },
        }
    }

    pub(crate) fn projects(home: DirectoryIdentity, roots: Vec<ProjectRoot>) -> Self {
        Self {
            policy: POLICY_VERSION,
            population: Population::Projects { home, roots },
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn is_home(&self) -> bool {
        matches!(self.population, Population::Home { .. })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn project_labels_are_valid(&self, check: impl Fn(&str, bool) -> bool) -> bool {
        let Population::Projects { roots, .. } = &self.population else {
            return false;
        };
        roots.iter().all(|root| {
            root.label
                .as_deref()
                .is_none_or(|label| check(label, root.home_label))
        })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn proves_labels(&self) -> bool {
        match &self.population {
            Population::Projects { roots, .. } => roots.iter().all(|root| {
                (!root.home_label && root.parent.is_none()) || root.label_namespace.is_some()
            }),
            _ => true,
        }
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn is_provider(&self, kind: ProviderKind) -> bool {
        matches!(self.population, Population::Provider { provider, .. } if provider == kind)
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn valid(&self) -> bool {
        self.policy == POLICY_VERSION
            && match &self.population {
                Population::Home { directory } => directory.valid(),
                Population::Projects { home, roots } => {
                    let mut outer_roots = Vec::with_capacity(roots.len().min(MAX_PROJECT_ROOTS));
                    home.valid()
                        && (1..=MAX_PROJECT_ROOTS).contains(&roots.len())
                        && roots.iter().enumerate().all(|(index, root)| {
                            let outer = match root.parent {
                                Some(parent)
                                    if parent < index
                                        && roots[parent].home_label == root.home_label =>
                                {
                                    outer_roots[parent]
                                }
                                Some(_) => return false,
                                None => root.identity,
                            };
                            outer_roots.push(outer);
                            let anchor = if root.home_label {
                                Some(*home)
                            } else {
                                root.parent.map(|_| outer)
                            };
                            root.identity.valid()
                                && (root.label.is_none() || root.label_namespace.is_some())
                                && root.label_namespace.as_ref().is_none_or(|ancestors| {
                                    (1..=MAX_LABEL_ANCESTORS).contains(&ancestors.len())
                                        && ancestors
                                            .iter()
                                            .all(|ancestor| ancestor.valid(root.label.is_some()))
                                        && ancestors
                                            .last()
                                            .is_some_and(|parent| Some(parent.identity) == anchor)
                                })
                        })
                }
                Population::Provider {
                    provider,
                    directories,
                } => {
                    provider.directory_roles(directories)
                        && directories.iter().all(|directory| directory.valid())
                }
            }
    }

    pub(crate) fn settle_provider<const N: usize>(
        provider: ProviderKind,
        before: [Option<DirectorySource>; N],
        after: [Option<DirectorySource>; N],
    ) -> Stability {
        // A known changed role is evidence even if some other role could not
        // be qualified. Every role is needed to prove unchanged scope.
        if before
            .into_iter()
            .zip(after)
            .any(|(a, b)| a.zip(b).is_some_and(|(a, b)| a.differs(b)))
        {
            return Stability::Changed;
        }
        if before == after
            && let Some(directories) = before.into_iter().collect::<Option<Vec<_>>>()
            && provider.directory_roles(&directories)
        {
            return Stability::Proven(Self {
                policy: POLICY_VERSION,
                population: Population::Provider {
                    provider,
                    directories,
                },
            });
        }
        Stability::Unproven
    }

    /// Losing an optional birth time does not prove that the source changed.
    pub(crate) fn settle(before: Option<Self>, after: Option<Self>) -> Stability {
        match (before, after) {
            (Some(mut a), Some(b)) if a == b => {
                // Directory timestamps also change when unrelated siblings
                // change. Use them during the walk, then retain the screened
                // label and directory identities for comparisons between scans.
                if let Population::Projects { roots, .. } = &mut a.population {
                    for root in roots.iter_mut().filter(|root| root.label.is_some()) {
                        for ancestor in root.label_namespace.iter_mut().flatten() {
                            ancestor.modified = None;
                            ancestor.changed = None;
                        }
                    }
                }
                Stability::Proven(a)
            }
            (Some(a), Some(b)) if a.differs(&b) => Stability::Changed,
            _ => Stability::Unproven,
        }
    }

    fn differs(&self, other: &Self) -> bool {
        match (&self.population, &other.population) {
            (Population::Home { directory: a }, Population::Home { directory: b }) => a.differs(*b),
            (
                Population::Projects { home: a, roots },
                Population::Projects {
                    home: b,
                    roots: other,
                },
            ) => {
                a.differs(*b)
                    || roots.len() != other.len()
                    || roots.iter().zip(other).any(|(a, b)| {
                        a.parent != b.parent
                            || a.home_label != b.home_label
                            || a.label != b.label
                            || a.identity.differs(b.identity)
                            || a.label_namespace
                                .as_ref()
                                .zip(b.label_namespace.as_ref())
                                .is_some_and(|(a, b)| {
                                    a.len() != b.len()
                                        || a.iter().zip(b).any(|(a, b)| a.differs(*b))
                                })
                    })
            }
            (
                Population::Provider {
                    provider: a,
                    directories,
                },
                Population::Provider {
                    provider: b,
                    directories: other,
                },
            ) => {
                a != b
                    || directories.len() != other.len()
                    || directories.iter().zip(other).any(|(a, b)| a.differs(*b))
            }
            _ => true,
        }
    }
}
