//! Private population evidence independent of public item labels and digests.

use serde::{Deserialize, Serialize};
use std::fs::Metadata;

pub(crate) const MAX_PROJECT_ROOTS: usize = 128;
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
    pub(crate) fn valid(&self) -> bool {
        self.policy == POLICY_VERSION
            && match &self.population {
                Population::Home { directory } => directory.valid(),
                Population::Projects { home, roots } => {
                    home.valid()
                        && (1..=MAX_PROJECT_ROOTS).contains(&roots.len())
                        && roots.iter().enumerate().all(|(index, root)| {
                            root.identity.valid()
                                && root.parent.is_none_or(|parent| {
                                    parent < index && roots[parent].home_label == root.home_label
                                })
                        })
                }
            }
    }

    /// Losing an optional birth time does not prove that the source changed.
    pub(crate) fn settle(before: Option<Self>, after: Option<Self>) -> Stability {
        match (before, after) {
            (Some(a), Some(b)) if a == b => Stability::Proven(a),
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
                            || a.identity.differs(b.identity)
                    })
            }
            _ => true,
        }
    }
}
