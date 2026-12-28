use crate::names;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Top-level Eidetic configuration manifest (.eidetic.toml or ~/.config/eidetic/config.toml).
///
/// Every table is optional: an omitted one takes its [`Default`] value. An unknown
/// key is an error, never ignored (D-19, D-20).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct EideticManifest {
    pub environment: EnvironmentConfig,
    pub matrix: MatrixConfig,
    pub sync: SyncConfig,
    /// User values templates read as `vars.<name>`; every value is a string (D-03).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub vars: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct EnvironmentConfig {
    pub version: String,
    pub profile: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct MatrixConfig {
    pub universal: UniversalConfig,
    pub project: ProjectConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct UniversalConfig {
    pub generic: bool,
    pub agents: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct ProjectConfig {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub project_type: Option<ProjectKind>,
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, default)]
pub struct SyncConfig {
    pub strategy: SyncStrategy,
    /// Reserved: parsed and type-checked, but no behaviour reads it yet (D-22).
    pub allow_overrides: bool,
    pub central_repo: Option<String>,
    pub branch: String,
    pub auto_pr: bool,
    pub exclude: Vec<String>,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            strategy: SyncStrategy::default(),
            allow_overrides: true,
            central_repo: None,
            branch: "main".to_string(),
            auto_pr: false,
            exclude: vec![
                "*.local.*".to_string(),
                format!("{}/**", names::OVERRIDE_DIRS[0]),
                format!("{}/**", names::OVERRIDE_DIRS[1]),
                "target/**".to_string(),
                "node_modules/**".to_string(),
            ],
        }
    }
}

impl SyncConfig {
    /// The `exclude` patterns compiled into one set, matched in one pass (D-21).
    ///
    /// An error names the entry as `sync.exclude[<index>]` with a fixed reason and
    /// never the pattern text (D-20).
    pub fn exclude_patterns(&self) -> Result<globset::GlobSet, String> {
        let mut builder = globset::GlobSetBuilder::new();
        for (index, pattern) in self.exclude.iter().enumerate() {
            let glob = compile_exclude(pattern).map_err(|reason| {
                format!("sync.exclude[{index}]: invalid glob pattern ({reason})")
            })?;
            builder.add(glob);
        }
        builder.build().map_err(|err| {
            format!(
                "sync.exclude: invalid glob pattern ({})",
                exclude_error_reason(err.kind())
            )
        })
    }
}

/// Compiles one `sync.exclude` pattern (D-21).
///
/// Every option is set explicitly, so a dependency default cannot widen what a
/// pattern matches: matching is case-sensitive; `*`, `?` and `[...]` never match
/// `/`, so only `**` crosses directories (a leading `**/` also matches zero
/// directories); `\` escapes the next character on every platform; `{a,}` is not
/// an empty alternative; and an unclosed `[` is an error, not a literal.
fn compile_exclude(pattern: &str) -> Result<globset::Glob, &'static str> {
    globset::GlobBuilder::new(pattern)
        .case_insensitive(false)
        .literal_separator(true)
        .backslash_escape(true)
        .empty_alternates(false)
        .allow_unclosed_class(false)
        .build()
        .map_err(|err| exclude_error_reason(err.kind()))
}

/// A fixed reason for a glob compile error. globset's own text can quote the pattern
/// (the error's Display, the range kind and the regex kind all do), and a configured
/// value is never printed (D-20).
fn exclude_error_reason(kind: &globset::ErrorKind) -> &'static str {
    use globset::ErrorKind;
    match kind {
        ErrorKind::UnclosedClass => "unclosed character class",
        ErrorKind::InvalidRange(..) => "invalid character range",
        ErrorKind::UnopenedAlternates => "unopened alternate group",
        ErrorKind::UnclosedAlternates => "unclosed alternate group",
        ErrorKind::TooManyNestedAlternates => "alternate groups nested too deeply",
        ErrorKind::DanglingEscape => "dangling escape",
        _ => "the pattern does not compile",
    }
}

/// The sync merge strategy. `three-way` is the only one (D-20).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SyncStrategy {
    #[default]
    ThreeWay,
}

/// A project archetype, spelled as `eidetic init --type` spells it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProjectKind {
    Rust,
    Node,
    Polyglot,
    Generic,
}

impl ProjectKind {
    /// The `--type` spelling of this kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Node => "node",
            Self::Polyglot => "polyglot",
            Self::Generic => "generic",
        }
    }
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
            project_type: None,
            features: vec![
                "mempalace".to_string(),
                "graphify".to_string(),
                "worktrees".to_string(),
                "container-parity".to_string(),
            ],
        }
    }
}

impl EideticManifest {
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
/// `<path>:<line>: <message>` that never echoes the offending source line. A
/// `sync.exclude` pattern that does not compile is
/// `<path>: sync.exclude[<index>]: invalid glob pattern (<reason>)`, without the pattern.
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
    let manifest =
        EideticManifest::parse_str(&text).map_err(|e| describe_toml_error(path, &text, &e))?;
    // Each layer's exclude patterns compile on their own, so the error names this file.
    manifest
        .sync
        .exclude_patterns()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let table = text
        .parse::<toml::Table>()
        .map_err(|e| describe_toml_error(path, &text, &e))?;
    Ok(Some(table))
}

/// The global layer file under `config_dir`: `<config_dir>/eidetic/config.toml`, or its
/// old name when only that exists.
pub fn global_config_path(config_dir: &Path) -> Result<PathBuf, String> {
    names::resolve(
        &config_dir.join(names::GLOBAL_CONFIG),
        &config_dir.join(names::LEGACY_GLOBAL_CONFIG),
    )
}

/// The project layer file: `<project_dir>/.eidetic.toml`, or its old name when only that
/// exists.
pub fn project_config_path(project_dir: &Path) -> Result<PathBuf, String> {
    names::resolve(
        &project_dir.join(names::PROJECT_CONFIG),
        &project_dir.join(names::LEGACY_PROJECT_CONFIG),
    )
}

/// A toml error message with every user value cut out.
///
/// The schema tail after the last `, expected ` is kept: serde builds it from type,
/// field and variant names, never from input. A head naming an unknown or missing
/// field is kept, because the diagnostic must name the key (D-20). Any other head is
/// cut at its first double quote or backtick and reduced to its first line, so
/// `invalid type: string "yes"` becomes `invalid type: string`. A message shape this
/// does not know loses detail but never prints a value. The split is at the last
/// occurrence because a quoted value can itself hold `, expected `.
fn redact_toml_message(message: &str) -> String {
    const TAIL: &str = ", expected ";
    let (head, tail) = match message.rfind(TAIL) {
        Some(at) => message.split_at(at),
        None => (message, ""),
    };
    let head = if head.starts_with("unknown field ") || head.starts_with("missing field ") {
        head
    } else {
        let cut = head.find(['"', '`']).map_or(head, |at| &head[..at]);
        cut.lines().next().unwrap_or("").trim()
    };
    format!("{head}{tail}").trim_end().to_string()
}

/// Overlays `over` on `base`: two tables merge key by key, recursively; any other
/// value, arrays included, replaces the base value wholesale (D-17).
fn merge_tables(base: &mut toml::Table, over: toml::Table) {
    for (key, value) in over {
        match value {
            toml::Value::Table(over_table) => match base.get_mut(&key) {
                Some(toml::Value::Table(base_table)) => merge_tables(base_table, over_table),
                _ => {
                    base.insert(key, toml::Value::Table(over_table));
                }
            },
            value => {
                base.insert(key, value);
            }
        }
    }
}

/// `<path>:<line>: <message>` for a toml error in `text`, read from `path`.
///
/// Built from `message()` and `span()`, never the error's Display, which prints the
/// offending source line.
fn describe_toml_error(path: &Path, text: &str, err: &toml::de::Error) -> String {
    let message = redact_toml_message(err.message());
    match err.span().and_then(|span| text.get(..span.start)) {
        Some(head) => format!(
            "{}:{}: {message}",
            path.display(),
            head.matches('\n').count() + 1
        ),
        None => format!("{}: {message}", path.display()),
    }
}

/// Loads the effective configuration for `project_dir`.
///
/// Layers, lowest first: the built-in defaults, the global
/// `<global_config_dir>/eidetic/config.toml` (when a directory is given), then
/// `<project_dir>/.eidetic.toml` (no upward search, D-18). Each file is validated alone, so
/// an error names the file at fault; tables merge key by key and every other value
/// replaces the lower layer's (D-17). Each file is also read under its old name, and a
/// pair that differs is an error ([`names::resolve`]). CLI flags, the top layer, are applied by the
/// caller. A missing file is skipped; an invalid one is an error, never a fallback to
/// the defaults (D-20).
pub fn load_effective_config(
    project_dir: &Path,
    global_config_dir: Option<&Path>,
) -> Result<EideticManifest, String> {
    let mut merged = toml::Table::try_from(EideticManifest::default())
        .map_err(|_| "the built-in default configuration could not be built".to_string())?;
    let global = global_config_dir.map(global_config_path).transpose()?;
    let project = project_config_path(project_dir)?;
    for path in global.iter().chain(std::iter::once(&project)) {
        if let Some(layer) = load_layer(path)? {
            merge_tables(&mut merged, layer);
        }
    }
    toml::Value::Table(merged)
        .try_into::<EideticManifest>()
        .map_err(|_| "the merged configuration layers are invalid".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_manifest_roundtrip() {
        let manifest = EideticManifest::default();
        let toml_str = manifest.to_toml_string().expect("serialize toml");
        let parsed: EideticManifest =
            EideticManifest::parse_str(&toml_str).expect("deserialize toml");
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
        let manifest: EideticManifest = EideticManifest::parse_str(raw).expect("parse custom");
        assert_eq!(manifest.environment.profile, "fedora-kinoite");
        assert_eq!(
            manifest.matrix.project.project_type,
            Some(ProjectKind::Node)
        );
        assert_eq!(manifest.matrix.universal.agents.len(), 2);
    }

    #[test]
    fn test_manifest_load_layer_reports_file_and_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".eidetic.toml");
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

    /// Writes `text` to a fresh `.eidetic.toml` and returns the layer error and its path.
    fn layer_error(text: &str) -> (String, String) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".eidetic.toml");
        std::fs::write(&path, text).unwrap();
        let err = load_layer(&path).expect_err(text);
        (err, path.display().to_string())
    }

    #[test]
    fn test_manifest_validation_rows() {
        // (text, line, must contain, must not contain)
        let rows: &[(&str, usize, &str, &str)] = &[
            (
                "[environment]\nversoin = \"1\"\n",
                2,
                "unknown field `versoin`",
                "",
            ),
            (
                "[matrix.universal]\ngenric = true\n",
                2,
                "unknown field `genric`",
                "",
            ),
            (
                "[matrix.project]\nfeature = []\n",
                2,
                "unknown field `feature`",
                "",
            ),
            ("[sync]\nautopr = true\n", 2, "unknown field `autopr`", ""),
            ("[sinc]\nbranch = \"x\"\n", 1, "unknown field `sinc`", ""),
            ("[sync]\nauto_pr = \"yes\"\n", 2, "invalid type", ""),
            (
                "[sync]\nstrategy = \"two-way\"\n",
                2,
                "unknown variant",
                "two-way",
            ),
            ("[vars]\nteam = 3\n", 2, "invalid type", ""),
            ("[vars]\nteam = 1.5\n", 2, "invalid type", ""),
            ("[vars]\nteam = true\n", 2, "invalid type", ""),
            ("[vars]\nteam = [\"a\"]\n", 2, "invalid type", ""),
            (
                "[matrix.project]\ntype = \"java\"\n",
                2,
                "unknown variant",
                "",
            ),
            ("[sync\n", 1, "", ""),
        ];
        for (text, line, needle, absent) in rows {
            let (err, path) = layer_error(text);
            assert!(err.contains(&format!("{path}:{line}:")), "{text:?}: {err}");
            assert!(err.contains(needle), "{text:?}: {err}");
            assert!(
                absent.is_empty() || !err.contains(absent),
                "{text:?}: {err}"
            );
        }

        // Positive controls: the push fixture shape and allow_overrides = false load.
        let dir = tempfile::tempdir().unwrap();
        for text in [
            "[environment]\nversion = \"1.0.0\"\nprofile = \"fixture\"\n\
             [matrix.universal]\ngeneric = true\n\
             [matrix.project]\ntype = \"rust\"\n\
             [sync]\ncentral_repo = \"file:///r.git\"\n",
            "[sync]\nallow_overrides = false\n",
        ] {
            let path = dir.path().join("valid.toml");
            std::fs::write(&path, text).unwrap();
            assert!(matches!(load_layer(&path), Ok(Some(_))), "{text:?}");
        }
    }

    #[test]
    fn test_manifest_optional_sections() {
        assert_eq!(
            EideticManifest::parse_str("").unwrap(),
            EideticManifest::default()
        );

        let only_sync = EideticManifest::parse_str("[sync]\ncentral_repo = \"x\"\n").unwrap();
        assert_eq!(only_sync.sync.central_repo.as_deref(), Some("x"));
        assert_eq!(only_sync.sync.exclude, SyncConfig::default().exclude);
        assert_eq!(only_sync.sync.exclude.len(), 5);

        let no_exclude = EideticManifest::parse_str("[sync]\nexclude = []\n").unwrap();
        assert!(no_exclude.sync.exclude.is_empty());

        assert_eq!(
            toml::from_str::<SyncConfig>("").unwrap(),
            SyncConfig::default()
        );

        let vars = EideticManifest::parse_str("[vars]\nupstream_repo = \"org/repo\"\n").unwrap();
        assert_eq!(
            vars.vars.get("upstream_repo").map(String::as_str),
            Some("org/repo")
        );

        let untyped = EideticManifest::parse_str("[matrix.project]\nfeatures = []\n").unwrap();
        assert_eq!(untyped.matrix.project.project_type, None);

        // A zero-byte project file and a missing one both give the defaults (D-18).
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            load_effective_config(dir.path(), None),
            Ok(EideticManifest::default())
        );
        std::fs::write(dir.path().join(".eidetic.toml"), "").unwrap();
        assert_eq!(
            load_effective_config(dir.path(), None),
            Ok(EideticManifest::default())
        );
    }

    #[test]
    fn test_manifest_precedence_layers() {
        let config = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();

        // Both layers missing: the built-in defaults.
        assert_eq!(
            load_effective_config(project.path(), Some(config.path())),
            Ok(EideticManifest::default())
        );

        let global = global_config_path(config.path()).unwrap();
        assert_eq!(global, config.path().join("eidetic").join("config.toml"));
        std::fs::create_dir_all(global.parent().unwrap()).unwrap();
        std::fs::write(
            &global,
            "[sync]\nbranch = \"develop\"\nexclude = [\"a/**\", \"b/**\"]\n\
             [vars]\nteam = \"g\"\nregion = \"eu\"\n",
        )
        .unwrap();
        let local = project.path().join(".eidetic.toml");
        std::fs::write(
            &local,
            "[sync]\ncentral_repo = \"file:///p.git\"\nexclude = [\"c/**\"]\n\
             [vars]\nteam = \"p\"\n",
        )
        .unwrap();

        let effective = load_effective_config(project.path(), Some(config.path())).unwrap();
        assert_eq!(effective.sync.branch, "develop");
        assert_eq!(
            effective.sync.central_repo.as_deref(),
            Some("file:///p.git")
        );
        assert_eq!(effective.sync.exclude, vec!["c/**".to_string()]);
        assert_eq!(effective.vars.get("team").map(String::as_str), Some("p"));
        assert_eq!(effective.vars.get("region").map(String::as_str), Some("eu"));
        assert_eq!(effective.vars.len(), 2);

        // Each layer is validated alone, so the error names the file at fault.
        std::fs::write(&local, "[sync]\nauto_pr = false\n").unwrap();
        std::fs::write(&global, "[sync\n").unwrap();
        let err = load_effective_config(project.path(), Some(config.path())).unwrap_err();
        assert!(err.contains(&format!("{}:1:", global.display())), "{err}");

        std::fs::write(&global, "[sync]\nbranch = \"develop\"\n").unwrap();
        std::fs::write(&local, "[sync\n").unwrap();
        let err = load_effective_config(project.path(), Some(config.path())).unwrap_err();
        assert!(err.contains(&format!("{}:1:", local.display())), "{err}");
        assert!(!err.contains(&global.display().to_string()), "{err}");
    }

    #[test]
    fn test_manifest_diagnostic_omits_source_line() {
        // (text, sentinel that must not appear, text that must appear)
        let rows: &[(&str, &str, &str)] = &[
            (
                "[sync]\nautopr = \"value_sentinel_z9\"\n",
                "value_sentinel_z9",
                "unknown field `autopr`",
            ),
            (
                "[sync]\nauto_pr = \"wrongtype_sentinel_q7\"\n",
                "wrongtype_sentinel_q7",
                "invalid type: string, expected a boolean",
            ),
            ("[vars]\nteam = 734911\n", "734911", "invalid type: integer"),
            (
                "[sync]\nstrategy = \"variant_sentinel_k4\"\n",
                "variant_sentinel_k4",
                "unknown variant, expected",
            ),
            (
                "[sync]\nstrategy = \"split_sentinel_v2, expected x\"\n",
                "split_sentinel_v2",
                "unknown variant",
            ),
        ];
        for (text, sentinel, needle) in rows {
            let (err, path) = layer_error(text);
            assert!(err.contains(&format!("{path}:2:")), "{text:?}: {err}");
            assert!(err.contains(needle), "{text:?}: {err}");
            assert!(!err.contains(sentinel), "{text:?} leaked its value: {err}");
        }

        // Negative controls: the parser itself echoes the values, so the redaction is
        // what removes them.
        let display = EideticManifest::parse_str(rows[0].0)
            .unwrap_err()
            .to_string();
        assert!(display.contains("value_sentinel_z9"), "{display}");
        let raw = EideticManifest::parse_str(rows[1].0).unwrap_err();
        assert!(
            raw.message().contains("wrongtype_sentinel_q7"),
            "{}",
            raw.message()
        );
    }

    #[test]
    fn test_manifest_rejects_invalid_exclude() {
        // The project layer: the error names the file, the key and the entry's index.
        let (err, path) = layer_error("[sync]\nexclude = [\"target/**\", \"a[\"]\n");
        assert!(err.contains(&path), "{err}");
        assert!(err.contains("sync.exclude[1]"), "{err}");
        assert!(err.contains("invalid glob pattern"), "{err}");

        // The same pattern in the global layer names the global file.
        let config = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let global = global_config_path(config.path()).unwrap();
        std::fs::create_dir_all(global.parent().unwrap()).unwrap();
        std::fs::write(&global, "[sync]\nexclude = [\"a[\"]\n").unwrap();
        let err = load_effective_config(project.path(), Some(config.path())).unwrap_err();
        assert!(err.contains(&global.display().to_string()), "{err}");
        assert!(err.contains("sync.exclude[0]"), "{err}");
        assert!(!err.contains(".eidetic.toml"), "{err}");

        // Negative control: a valid pattern loads and compiles.
        std::fs::write(&global, "[sync]\nexclude = [\"target/**\"]\n").unwrap();
        let loaded = load_effective_config(project.path(), Some(config.path())).unwrap();
        assert_eq!(loaded.sync.exclude, vec!["target/**".to_string()]);
        assert!(loaded.sync.exclude_patterns().is_ok());

        // Neither failure path prints the configured value. The glob compile path:
        let (err, _) = layer_error("[sync]\nexclude = [\"exclsentinel_p4[\"]\n");
        assert!(err.contains("sync.exclude[0]"), "{err}");
        assert!(
            !err.contains("exclsentinel_p4"),
            "leaked the pattern: {err}"
        );
        // a range error, whose globset message quotes two characters of the pattern:
        let (err, _) = layer_error("[sync]\nexclude = [\"exclsentinel_p4[q-b]\"]\n");
        assert!(err.contains("sync.exclude[0]"), "{err}");
        assert!(
            !err.contains("exclsentinel_p4"),
            "leaked the pattern: {err}"
        );
        assert!(!err.contains("'q'"), "leaked pattern characters: {err}");
        // and plan 04-01's type check, through redact_toml_message:
        let (err, path) = layer_error("[sync]\nexclude = \"exclsentinel_p4\"\n");
        assert!(err.contains("invalid type"), "{err}");
        assert!(err.contains(&format!("{path}:2:")), "{err}");
        assert!(!err.contains("exclsentinel_p4"), "leaked the value: {err}");

        // The merged-config accessor fails the same way, without the value.
        let merged = SyncConfig {
            exclude: vec!["exclsentinel_p4[".to_string()],
            ..SyncConfig::default()
        };
        let err = merged.exclude_patterns().unwrap_err();
        assert!(err.contains("sync.exclude[0]"), "{err}");
        assert!(
            !err.contains("exclsentinel_p4"),
            "leaked the pattern: {err}"
        );

        // Negative control: globset's own error text echoes the pattern, so the
        // fixed reason is what keeps it out.
        let raw = globset::Glob::new("exclsentinel_p4[")
            .unwrap_err()
            .to_string();
        assert!(raw.contains("exclsentinel_p4"), "{raw}");
    }

    #[test]
    fn test_exclude_error_reasons() {
        // Each globset error kind maps to its own fixed reason, never globset's text.
        let too_deep = "{".repeat(101) + "a" + &"}".repeat(101);
        let rows: &[(&str, &str)] = &[
            ("a[", "unclosed character class"),
            ("[q-b]", "invalid character range"),
            ("a}", "unopened alternate group"),
            ("{a", "unclosed alternate group"),
            (&too_deep, "alternate groups nested too deeply"),
            ("a\\", "dangling escape"),
        ];
        for (pattern, reason) in rows {
            assert_eq!(compile_exclude(pattern).err(), Some(*reason), "{pattern:?}");
        }
        // Negative control: the deepest nesting globset allows still compiles.
        let deepest = "{".repeat(100) + "a" + &"}".repeat(100);
        assert!(compile_exclude(&deepest).is_ok());
    }
}
