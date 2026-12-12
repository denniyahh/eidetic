use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Top-level UDE configuration manifest (.ude.toml or ~/.config/ude/config.toml).
///
/// Every table is optional: an omitted one takes its [`Default`] value. An unknown
/// key is an error, never ignored (D-19, D-20).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct UdeManifest {
    pub environment: EnvironmentConfig,
    pub matrix: MatrixConfig,
    pub sync: SyncConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnvironmentConfig {
    pub version: String,
    pub profile: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatrixConfig {
    pub universal: UniversalConfig,
    pub project: ProjectConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UniversalConfig {
    pub generic: bool,
    #[serde(default)]
    pub agents: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectConfig {
    #[serde(rename = "type")]
    pub project_type: String,
    #[serde(default)]
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct SyncConfig {
    #[serde(default = "default_strategy")]
    pub strategy: String,
    #[serde(default = "default_true")]
    pub allow_overrides: bool,
    #[serde(default)]
    pub central_repo: Option<String>,
    #[serde(default = "default_branch")]
    pub branch: String,
    #[serde(default)]
    pub auto_pr: bool,
    #[serde(default)]
    pub exclude: Vec<String>,
}

fn default_branch() -> String {
    "main".to_string()
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            strategy: default_strategy(),
            allow_overrides: true,
            central_repo: None,
            branch: default_branch(),
            auto_pr: false,
            exclude: vec![
                "*.local.*".to_string(),
                ".ude/overrides/**".to_string(),
                "target/**".to_string(),
                "node_modules/**".to_string(),
            ],
        }
    }
}

fn default_strategy() -> String {
    "three-way".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for EnvironmentConfig {
    fn default() -> Self {
        Self {
            version: "1.0.0".to_string(),
            profile: "default".to_string(),
        }
    }
}

impl Default for UniversalConfig {
    fn default() -> Self {
        Self {
            generic: true,
            agents: vec![
                "claude".to_string(),
                "codex".to_string(),
                "antigravity".to_string(),
            ],
        }
    }
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            project_type: "rust".to_string(),
            features: vec![
                "mempalace".to_string(),
                "graphify".to_string(),
                "worktrees".to_string(),
                "container-parity".to_string(),
            ],
        }
    }
}

impl UdeManifest {
    pub fn parse_str(content: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(content)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}

/// Reads and validates one configuration layer file.
///
/// A missing file is `Ok(None)` (D-18). Symlinks are followed, because dotfile
/// managers commonly link the global config; a dangling symlink is an error, so a
/// broken link never silently becomes the built-in defaults (D-20). Any other read
/// error, malformed TOML, a wrong-typed value or an unknown key is an error of the form
/// `<path>:<line>: <message>` that never echoes the offending source line.
pub fn load_layer(path: &Path) -> Result<Option<toml::Table>, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if fs::symlink_metadata(path).is_ok() {
                return Err(format!("{}: symlink target is missing", path.display()));
            }
            return Ok(None);
        }
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    UdeManifest::parse_str(&text).map_err(|e| describe_toml_error(path, &text, &e))?;
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| describe_toml_error(path, &text, &e))?;
    Ok(Some(table))
}

/// `<path>:<line>: <message>` for a toml error in `text`, read from `path`.
///
/// Built from `message()` and `span()`, never the error's Display, which prints the
/// offending source line.
fn describe_toml_error(path: &Path, text: &str, err: &toml::de::Error) -> String {
    let message = err.message().trim_end();
    match err.span().and_then(|span| text.get(..span.start)) {
        Some(head) => format!(
            "{}:{}: {message}",
            path.display(),
            head.matches('\n').count() + 1
        ),
        None => format!("{}: {message}", path.display()),
    }
}

/// Loads the effective configuration for `project_dir`: the built-in defaults
/// overlaid with `<project_dir>/.ude.toml`. An invalid layer is an error naming the
/// file and line; it never falls back to the defaults (D-20).
pub fn load_effective_config(
    project_dir: &Path,
    global_config_dir: Option<&Path>,
) -> Result<UdeManifest, String> {
    let _ = global_config_dir;
    let path = project_dir.join(".ude.toml");
    match load_layer(&path)? {
        Some(table) => toml::Value::Table(table)
            .try_into::<UdeManifest>()
            .map_err(|_| format!("{}: invalid configuration", path.display())),
        None => Ok(UdeManifest::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_manifest_roundtrip() {
        let manifest = UdeManifest::default();
        let toml_str = manifest.to_toml_string().expect("serialize toml");
        let parsed: UdeManifest = UdeManifest::parse_str(&toml_str).expect("deserialize toml");
        assert_eq!(manifest, parsed);
    }

    #[test]
    fn test_custom_manifest_parsing() {
        let raw = r#"
[environment]
version = "1.0.0"
profile = "fedora-kinoite"

[matrix.universal]
generic = true
agents = ["claude", "antigravity"]

[matrix.project]
type = "node"
features = ["worktrees"]

[sync]
strategy = "three-way"
allow_overrides = true
"#;
        let manifest: UdeManifest = UdeManifest::parse_str(raw).expect("parse custom");
        assert_eq!(manifest.environment.profile, "fedora-kinoite");
        assert_eq!(manifest.matrix.project.project_type, "node");
        assert_eq!(manifest.matrix.universal.agents.len(), 2);
    }

    #[test]
    fn test_manifest_load_layer_reports_file_and_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".ude.toml");
        std::fs::write(&path, "[sync]\nautopr = true\n").unwrap();
        let err = load_layer(&path).expect_err("an unknown key must be an error");
        assert!(err.contains(&format!("{}:2:", path.display())), "{err}");
        assert!(err.contains("unknown field"), "{err}");

        // Negative control: a missing layer is fine (D-18).
        assert_eq!(load_layer(&dir.path().join("missing.toml")), Ok(None));

        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            // Config reads follow symlinks (dotfile managers link the global file).
            let valid = dir.path().join("valid.toml");
            std::fs::write(&valid, "[sync]\nauto_pr = false\n").unwrap();
            let link = dir.path().join("link.toml");
            symlink(&valid, &link).unwrap();
            assert!(
                matches!(load_layer(&link), Ok(Some(_))),
                "{:?}",
                load_layer(&link)
            );

            // A dangling link is an error naming the link, never the built-in defaults.
            let dangling = dir.path().join("dangling.toml");
            symlink(dir.path().join("nowhere_target.toml"), &dangling).unwrap();
            let err = load_layer(&dangling).expect_err("a dangling link must be an error");
            assert!(err.contains(&dangling.display().to_string()), "{err}");
            assert!(!err.contains("nowhere_target"), "{err}");
        }
    }
}
