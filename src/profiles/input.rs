use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeSet;
use std::fmt;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

pub(super) const INVALID_INPUT: &str = "profiles.invalid-input";
const INPUT_LIMIT: u64 = 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Declaration {
    pub profiles: Vec<ProfileRevision>,
    #[serde(default)]
    pub targets: Vec<TargetRecord>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TargetRecord {
    pub target_id: String,
    #[serde(default, deserialize_with = "present_string")]
    pub label: Option<String>,
    pub kind: TargetKind,
    pub assignment: RevisionRef,
    #[serde(default)]
    pub history: Vec<HistoryRecord>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum TargetKind {
    Workstation,
    Vm,
    Container,
    Other,
}

impl fmt::Display for TargetKind {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(match self {
            Self::Workstation => "workstation",
            Self::Vm => "vm",
            Self::Container => "container",
            Self::Other => "other",
        })
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HistoryRecord {
    pub record_id: String,
    pub revision: RevisionRef,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RevisionRef {
    pub profile_id: String,
    pub revision_id: String,
}

impl RevisionRef {
    pub fn validate(&self) -> Result<(), &'static str> {
        validate_token(&self.profile_id)?;
        validate_token(&self.revision_id)
    }
}

impl fmt::Display for RevisionRef {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(output, "{}/{}", self.profile_id, self.revision_id)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProfileRevision {
    pub profile_id: String,
    pub revision_id: String,
    pub parent: Option<RevisionRef>,
    pub entries: Vec<LocalEntry>,
}

impl ProfileRevision {
    pub fn reference(&self) -> RevisionRef {
        RevisionRef {
            profile_id: self.profile_id.clone(),
            revision_id: self.revision_id.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "LocalEntryInput")]
pub(super) struct LocalEntry {
    pub key: String,
    pub operation: LocalOperation,
}

#[derive(Debug)]
pub(super) enum LocalOperation {
    Set(String),
    Omit,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalEntryInput {
    key: String,
    op: OperationTag,
    // Missing is allowed here. A present value must deserialize as a string,
    // so explicit null cannot masquerade as a missing member.
    #[serde(default, deserialize_with = "present_string")]
    value: Option<String>,
}

fn present_string<'de, D: Deserializer<'de>>(input: D) -> Result<Option<String>, D::Error> {
    String::deserialize(input).map(Some)
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum OperationTag {
    Set,
    Omit,
}

impl TryFrom<LocalEntryInput> for LocalEntry {
    type Error = &'static str;

    fn try_from(entry: LocalEntryInput) -> Result<Self, Self::Error> {
        validate_token(&entry.key)?;
        let operation = match (entry.op, entry.value) {
            (OperationTag::Set, Some(value)) => {
                validate_token(&value)?;
                LocalOperation::Set(value)
            }
            (OperationTag::Omit, None) => LocalOperation::Omit,
            _ => return Err(INVALID_INPUT),
        };
        Ok(Self {
            key: entry.key,
            operation,
        })
    }
}

pub(super) fn validate_token(token: &str) -> Result<(), &'static str> {
    if (1..=64).contains(&token.len())
        && token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
    {
        Ok(())
    } else {
        Err(INVALID_INPUT)
    }
}

pub(super) fn read_declaration(path: &Path) -> Result<Declaration, &'static str> {
    if !fs::metadata(path).map_err(|_| INVALID_INPUT)?.is_file() {
        return Err(INVALID_INPUT);
    }
    let file = File::open(path).map_err(|_| INVALID_INPUT)?;
    if !file.metadata().map_err(|_| INVALID_INPUT)?.is_file() {
        return Err(INVALID_INPUT);
    }
    let mut bytes = Vec::new();
    file.take(INPUT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| INVALID_INPUT)?;
    if bytes.len() as u64 > INPUT_LIMIT {
        return Err("profiles.input-too-large");
    }
    let declaration: Declaration = serde_json::from_slice(&bytes).map_err(|_| INVALID_INPUT)?;
    for profile in &declaration.profiles {
        validate_token(&profile.profile_id)?;
        validate_token(&profile.revision_id)?;
        if let Some(parent) = &profile.parent {
            parent.validate()?;
        }
        let mut keys = BTreeSet::new();
        for entry in &profile.entries {
            if !keys.insert(&entry.key) {
                return Err("profiles.duplicate-key");
            }
        }
    }
    for target in &declaration.targets {
        validate_token(&target.target_id)?;
        if let Some(label) = &target.label {
            validate_token(label)?;
        }
        target.assignment.validate()?;
        let mut records = BTreeSet::new();
        for record in &target.history {
            validate_token(&record.record_id)?;
            record.revision.validate()?;
            if !records.insert(&record.record_id) {
                return Err("profiles.duplicate-history-record");
            }
        }
    }
    Ok(declaration)
}
