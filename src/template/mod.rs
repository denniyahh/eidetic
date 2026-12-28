use directories::BaseDirs;
use minijinja::{Environment, ErrorKind, UndefinedBehavior};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

/// Nested user path variables for structured template access (e.g. {{ user.home }})
#[derive(Debug, Clone, Serialize)]
pub struct UserContext {
    pub home: String,
    pub xdg_config: String,
    pub xdg_data: String,
}

/// System context parameters available in all Eidetic templates
#[derive(Debug, Clone, Serialize)]
pub struct TemplateContext {
    pub user: UserContext,
    pub user_home: String,
    pub xdg_config: String,
    pub xdg_data: String,
    pub git_user_name: String,
    pub git_email: String,
    pub project_name: String,
    pub project_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maintainer_ssh_pubkey: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_ssh_pubkey: Option<String>,
    /// The effective config's `[vars]` table, reachable in templates only as
    /// `vars.<name>` (D-03), so a user key can never shadow a built-in. It always
    /// serializes, even empty, so `vars.x is defined` guards evaluate (RESEARCH F2).
    pub vars: BTreeMap<String, String>,
}

/// The home and XDG roots a context is built from. Commands take them from the host
/// with [`ContextRoots::from_host`]; tests pass their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextRoots {
    pub home: String,
    pub xdg_config: String,
    pub xdg_data: String,
}

impl ContextRoots {
    /// The host's home, XDG config and XDG data directories (`BaseDirs`), with a
    /// `HOME` / `USERPROFILE` / `.` fallback for the home when none is found.
    pub fn from_host() -> Self {
        let base_dirs = BaseDirs::new();
        let home = base_dirs
            .as_ref()
            .map(|b| b.home_dir().to_string_lossy().to_string())
            .unwrap_or_else(|| {
                std::env::var("HOME")
                    .or_else(|_| std::env::var("USERPROFILE"))
                    .unwrap_or_else(|_| ".".to_string())
            });
        let xdg_config = base_dirs
            .as_ref()
            .map(|b| b.config_dir().to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{home}/.config"));
        let xdg_data = base_dirs
            .as_ref()
            .map(|b| b.data_dir().to_string_lossy().to_string())
            .unwrap_or_else(|| format!("{home}/.local/share"));
        Self {
            home,
            xdg_config,
            xdg_data,
        }
    }
}

/// `git config --get <key>` run in `project_dir`, bounded; `fallback` when git fails.
fn git_config_value(project_dir: &Path, key: &str, fallback: &str) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.current_dir(project_dir).args(["config", "--get", key]);
    crate::process::run_bounded(
        cmd,
        &format!("git config {key}"),
        crate::process::LOCAL_TIMEOUT,
    )
    .ok()
    .and_then(|out| {
        if out.status.success() {
            Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            None
        }
    })
    .unwrap_or_else(|| fallback.to_string())
}

impl TemplateContext {
    /// The one context builder for init, status, pull and push (D-06).
    ///
    /// The home and XDG config roots are normalized with `sanitizer::normalize_root`
    /// like push's gate 3 expects, so every command renders the placeholders push
    /// writes with the same spelling (CR-01). `project_type` is used as given: the
    /// type chain is [`resolve_project_type`].
    pub fn build(
        project_dir: &Path,
        roots: &ContextRoots,
        project_name: &str,
        project_type: &str,
        vars: BTreeMap<String, String>,
    ) -> Self {
        let user_home = crate::sanitizer::normalize_root(&roots.home).to_string();
        let xdg_config = crate::sanitizer::normalize_root(&roots.xdg_config).to_string();
        let xdg_data = roots.xdg_data.clone();
        let git_user_name = git_config_value(project_dir, "user.name", "Developer");
        let git_email = git_config_value(project_dir, "user.email", "developer@example.com");
        Self {
            user: UserContext {
                home: user_home.clone(),
                xdg_config: xdg_config.clone(),
                xdg_data: xdg_data.clone(),
            },
            user_home,
            xdg_config,
            xdg_data,
            git_user_name,
            git_email,
            project_name: project_name.to_string(),
            project_type: project_type.to_string(),
            maintainer_ssh_pubkey: None,
            agent_ssh_pubkey: None,
            vars,
        }
    }

    /// Detects host defaults for a specific project directory: [`Self::build`] with
    /// the host roots, empty vars and the legacy type fallback (a "generic" or empty
    /// type falls back to the recorded type, then Cargo.toml, then package.json).
    #[cfg(test)]
    pub fn detect_for_project(
        project_dir: &Path,
        project_name: &str,
        default_project_type: &str,
    ) -> Self {
        let effective_project_type =
            if default_project_type != "generic" && !default_project_type.is_empty() {
                default_project_type.to_string()
            } else if let Some(recorded) = recorded_project_type(project_dir) {
                recorded
            } else if project_dir.join("Cargo.toml").exists() {
                "rust".to_string()
            } else if project_dir.join("package.json").exists() {
                "node".to_string()
            } else {
                default_project_type.to_string()
            };
        Self::build(
            project_dir,
            &ContextRoots::from_host(),
            project_name,
            &effective_project_type,
            BTreeMap::new(),
        )
    }
}

/// Init's and sync's project type (D-23), highest first: a non-generic `cli` type, the
/// recorded type, a non-generic manifest type, file detection (Cargo.toml gives rust,
/// package.json gives node), then `rust`. `generic` in `cli` or `manifest` asks for
/// detection, and then the last fallback is `generic` instead of `rust`.
pub fn resolve_project_type(
    cli: Option<&str>,
    recorded: Option<&str>,
    manifest: Option<crate::manifest::ProjectKind>,
    project_dir: &Path,
) -> String {
    let mut detect_requested = false;
    match cli {
        Some("generic") => detect_requested = true,
        Some(kind) if !kind.is_empty() => return kind.to_string(),
        _ => {}
    }
    if let Some(kind) = recorded.filter(|kind| !kind.is_empty()) {
        return kind.to_string();
    }
    match manifest {
        Some(crate::manifest::ProjectKind::Generic) => detect_requested = true,
        Some(kind) => return kind.as_str().to_string(),
        None => {}
    }
    if project_dir.join("Cargo.toml").exists() {
        "rust".to_string()
    } else if project_dir.join("package.json").exists() {
        "node".to_string()
    } else if detect_requested {
        "generic".to_string()
    } else {
        "rust".to_string()
    }
}

/// The `project_type` recorded in `<project>/.eidetic/state.json`, read tolerantly: a
/// missing or corrupt state file gives `None` here and is reported by the engine.
pub fn recorded_project_type(project_dir: &Path) -> Option<String> {
    let state_path = crate::sync::ProjectState::path_in_use(project_dir).ok()?;
    let current = project_dir.join(crate::names::STATE_FILE);
    let state = crate::sync::state::read_or_moved(&state_path, &current).ok()?;
    let json = serde_json::from_str::<serde_json::Value>(&state).ok()?;
    json.get("project_type")?.as_str().map(str::to_string)
}

/// The project name every command renders with: the file name of the canonical
/// project directory, else its lexical file name, else `project`.
pub fn project_name_for(project_dir: &Path) -> String {
    std::fs::canonicalize(project_dir)
        .ok()
        .and_then(|path| path.file_name().map(|n| n.to_string_lossy().to_string()))
        .or_else(|| {
            project_dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| "project".to_string())
}

/// The single render rule (SEC-04) shared by init, sync scan, sync pull and push's
/// render-back check: a template is rendered when its path has the `.jinja` extension
/// or its text contains `{{`. Anything else, and any template that is not UTF-8, is
/// used byte for byte.
pub fn should_render(path: &std::path::Path, text: &str) -> bool {
    path.extension().is_some_and(|ext| ext == "jinja") || text.contains("{{")
}

/// A template error reduced to minijinja's fixed error category and the line, so it can
/// be shown for a file whose content must not be echoed. It never holds the engine's
/// detail text or any template source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderFailure {
    /// The fixed description of minijinja's `ErrorKind` (for example `syntax error`).
    pub category: String,
    /// The 1-based line the engine reported, when it reported one.
    pub line: Option<usize>,
    /// The undefined variable's name, set only for an `undefined value` error and only
    /// when it is a plain identifier path of at most 64 characters, one of the
    /// template's undeclared variables, and clean under the sanitizer's secret scan
    /// (D-16).
    pub variable: Option<String>,
}

impl RenderFailure {
    /// `{category} at line {n}`, or `{category} at an unknown line`, followed by
    /// followed by ` (variable ` and the name in backticks, then `)`, when a safe name is known.
    pub fn describe(&self) -> String {
        let base = match self.line {
            Some(line) => format!("{} at line {line}", self.category),
            None => format!("{} at an unknown line", self.category),
        };
        match &self.variable {
            Some(name) => format!("{base} (variable `{name}`)"),
            None => base,
        }
    }
}

/// True when `text` matches `[A-Za-z_][A-Za-z0-9_.]*` and has at most 64 characters.
fn is_plain_identifier_path(text: &str) -> bool {
    let mut chars = text.chars();
    text.len() <= 64
        && chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

/// The undefined variable named by `error`, when it passes the D-16 gates: the text
/// the error's range covers is a plain identifier path, it is one of `template`'s
/// undeclared variables (so a filter name such as `upper` is never reported), and the
/// sanitizer finds no secret in it.
fn safe_variable_name(
    template_str: &str,
    error: &minijinja::Error,
    template: &minijinja::Template<'_, '_>,
) -> Option<String> {
    let name = template_str.get(error.range()?)?;
    if !is_plain_identifier_path(name) || !template.undeclared_variables(true).contains(name) {
        return None;
    }
    if crate::sanitizer::Sanitizer::new()
        .scan_bytes(name.as_bytes(), Path::new(""))
        .is_some()
    {
        return None;
    }
    Some(name.to_string())
}

pub struct TemplateRenderer {
    env: Environment<'static>,
}

impl Default for TemplateRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateRenderer {
    pub fn new() -> Self {
        let mut env = Environment::new();
        env.set_keep_trailing_newline(true);
        // D-14: printing, iterating, concatenating or testing an undefined value is an
        // error; `is defined`, `is undefined` and `default(..)` still work.
        env.set_undefined_behavior(UndefinedBehavior::Strict);
        Self { env }
    }

    /// Renders a template string given a context. Test-only: its error is the engine's
    /// Display text, which quotes template source; production uses
    /// [`Self::render_str_checked`].
    #[cfg(test)]
    pub fn render_str(&self, template_str: &str, ctx: &TemplateContext) -> Result<String, String> {
        let mut env = self.env.clone();
        env.add_template("template", template_str)
            .map_err(|e| format!("Template compilation error: {e}"))?;
        let tmpl = env
            .get_template("template")
            .map_err(|e| format!("Template fetch error: {e}"))?;
        tmpl.render(ctx)
            .map_err(|e| format!("Template render error: {e}"))
    }

    /// Renders like [`Self::render_str`], but reduces any error to a [`RenderFailure`]
    /// (fixed category and line), never the engine's detail text, which quotes
    /// identifiers and tokens from the template.
    pub fn render_str_checked(
        &self,
        template_str: &str,
        ctx: &TemplateContext,
    ) -> Result<String, RenderFailure> {
        // Only the error kind (a fixed description), the line and a gated variable name
        // leave this function; the error's own Display and detail quote template text.
        // Compilation has no template yet, so a syntax error never carries a name.
        let reduce = |e: minijinja::Error| RenderFailure {
            category: e.kind().to_string(),
            line: e.line(),
            variable: None,
        };
        let mut env = self.env.clone();
        env.add_template("template", template_str).map_err(reduce)?;
        let tmpl = env.get_template("template").map_err(reduce)?;
        tmpl.render(ctx).map_err(|e| RenderFailure {
            category: e.kind().to_string(),
            line: e.line(),
            variable: (e.kind() == ErrorKind::UndefinedError)
                .then(|| safe_variable_name(template_str, &e, &tmpl))
                .flatten(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_resolve_project_type_rows() {
        use crate::manifest::ProjectKind;
        let empty = tempfile::tempdir().unwrap();
        let cargo = tempfile::tempdir().unwrap();
        fs::write(cargo.path().join("Cargo.toml"), "").unwrap();
        let node = tempfile::tempdir().unwrap();
        fs::write(node.path().join("package.json"), "{}").unwrap();
        type Row<'a> = (
            &'a str,
            Option<&'a str>,
            Option<&'a str>,
            Option<ProjectKind>,
            &'a Path,
            &'a str,
        );
        let rows: [Row; 9] = [
            (
                "cli beats recorded",
                Some("node"),
                Some("rust"),
                None,
                empty.path(),
                "node",
            ),
            (
                "recorded beats manifest",
                None,
                Some("polyglot"),
                Some(ProjectKind::Node),
                empty.path(),
                "polyglot",
            ),
            (
                "manifest without a record",
                None,
                None,
                Some(ProjectKind::Node),
                empty.path(),
                "node",
            ),
            (
                "Cargo.toml detected",
                None,
                None,
                None,
                cargo.path(),
                "rust",
            ),
            (
                "package.json detected",
                None,
                None,
                None,
                node.path(),
                "node",
            ),
            (
                "nothing set, no files",
                None,
                None,
                None,
                empty.path(),
                "rust",
            ),
            (
                "cli generic detects",
                Some("generic"),
                None,
                None,
                node.path(),
                "node",
            ),
            (
                "cli generic, no files",
                Some("generic"),
                None,
                None,
                empty.path(),
                "generic",
            ),
            (
                "manifest generic detects",
                None,
                None,
                Some(ProjectKind::Generic),
                cargo.path(),
                "rust",
            ),
        ];
        for (label, cli, recorded, manifest, dir, expected) in rows {
            assert_eq!(
                resolve_project_type(cli, recorded, manifest, dir),
                expected,
                "{label}"
            );
        }
    }

    #[test]
    fn test_recorded_project_type_reads_state_tolerantly() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(recorded_project_type(dir.path()), None);
        fs::create_dir_all(dir.path().join(".eidetic")).unwrap();
        fs::write(
            dir.path().join(".eidetic/state.json"),
            r#"{"version":2,"project_type":"node"}"#,
        )
        .unwrap();
        assert_eq!(recorded_project_type(dir.path()).as_deref(), Some("node"));
        // A corrupt state file is the engine's to report, not this reader's.
        fs::write(dir.path().join(".eidetic/state.json"), "{not json").unwrap();
        assert_eq!(recorded_project_type(dir.path()), None);
        // So is a link, which is not followed.
        #[cfg(unix)]
        {
            let outside = dir.path().join("outside.json");
            fs::write(&outside, r#"{"version":2,"project_type":"node"}"#).unwrap();
            fs::remove_file(dir.path().join(".eidetic/state.json")).unwrap();
            std::os::unix::fs::symlink(&outside, dir.path().join(".eidetic/state.json")).unwrap();
            assert_eq!(recorded_project_type(dir.path()), None);
        }
    }

    #[test]
    fn test_project_name_for_rows() {
        let root = tempfile::tempdir().unwrap();
        let real = root.path().join("real-proj");
        fs::create_dir_all(&real).unwrap();
        assert_eq!(project_name_for(&real), "real-proj");
        #[cfg(unix)]
        {
            let link = root.path().join("link-name");
            std::os::unix::fs::symlink(&real, &link).unwrap();
            assert_eq!(
                project_name_for(&link),
                "real-proj",
                "a symlink gives its target's name"
            );
        }
        assert_eq!(project_name_for(&root.path().join("not-yet")), "not-yet");
        assert_eq!(project_name_for(Path::new("/")), "project");
    }

    fn roots(home: &str) -> ContextRoots {
        ContextRoots {
            home: home.to_string(),
            xdg_config: format!("{home}/.config"),
            xdg_data: format!("{home}/.local/share"),
        }
    }

    #[test]
    fn test_template_vars_namespace_isolated() {
        let dir = tempfile::tempdir().unwrap();
        let vars = BTreeMap::from([
            ("project_name".to_string(), "evil".to_string()),
            ("user_home".to_string(), "evil".to_string()),
        ]);
        let ctx = TemplateContext::build(dir.path(), &roots("/home/r"), "built", "rust", vars);
        let rendered = TemplateRenderer::new()
            .render_str(
                "{{ project_name }}|{{ user_home }}|{{ vars.project_name }}|{{ vars.user_home }}",
                &ctx,
            )
            .unwrap();
        assert_eq!(rendered, "built|/home/r|evil|evil");

        // The same key in the global and the project layer resolves to the project value.
        let project = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        fs::create_dir_all(config.path().join("eidetic")).unwrap();
        fs::write(
            config.path().join("eidetic/config.toml"),
            "[vars]\nteam = \"global\"\nonly_global = \"g\"\n",
        )
        .unwrap();
        fs::write(
            project.path().join(".eidetic.toml"),
            "[vars]\nteam = \"project\"\n",
        )
        .unwrap();
        let cfg =
            crate::manifest::load_effective_config(project.path(), Some(config.path())).unwrap();
        let ctx = TemplateContext::build(project.path(), &roots("/home/r"), "p", "rust", cfg.vars);
        assert_eq!(
            TemplateRenderer::new()
                .render_str("{{ vars.team }} {{ vars.only_global }}", &ctx)
                .unwrap(),
            "project g"
        );
    }

    #[test]
    fn test_context_always_serializes_vars() {
        let dir = tempfile::tempdir().unwrap();
        let empty =
            TemplateContext::build(dir.path(), &roots("/home/r"), "p", "rust", BTreeMap::new());
        let value = serde_json::to_value(&empty).unwrap();
        assert_eq!(value["vars"], serde_json::json!({}));
        // A guard on a missing key evaluates instead of erroring.
        assert_eq!(
            TemplateRenderer::new()
                .render_str("{% if vars.x is defined %}x{% endif %}", &empty)
                .unwrap(),
            ""
        );

        let mut forward = BTreeMap::new();
        forward.insert("a".to_string(), "1".to_string());
        forward.insert("b".to_string(), "2".to_string());
        let mut backward = BTreeMap::new();
        backward.insert("b".to_string(), "2".to_string());
        backward.insert("a".to_string(), "1".to_string());
        let one = TemplateContext::build(dir.path(), &roots("/home/r"), "p", "rust", forward);
        let two = TemplateContext::build(dir.path(), &roots("/home/r"), "p", "rust", backward);
        assert_eq!(
            serde_json::to_string(&one).unwrap(),
            serde_json::to_string(&two).unwrap()
        );
    }

    #[test]
    fn test_should_render() {
        use std::path::Path;
        assert!(should_render(Path::new("x.jinja"), "plain text"));
        assert!(should_render(
            Path::new("gitconfig.repo"),
            "path = {{ user.home }}/.gitconfig.local"
        ));
        assert!(!should_render(
            Path::new("commit-msg"),
            "if [ \"${#FIRST_LINE}\" -gt 72 ]; then"
        ));
        // Block tags alone do not trigger rendering, matching sync scan and pull.
        assert!(!should_render(
            Path::new("gitconfig.repo"),
            "{% if true %}x{% endif %}"
        ));
    }

    #[test]
    fn test_template_rendering_basic() {
        let renderer = TemplateRenderer::new();
        let ctx = TemplateContext {
            user: UserContext {
                home: "/home/testuser".to_string(),
                xdg_config: "/home/testuser/.config".to_string(),
                xdg_data: "/home/testuser/.local/share".to_string(),
            },
            user_home: "/home/testuser".to_string(),
            xdg_config: "/home/testuser/.config".to_string(),
            xdg_data: "/home/testuser/.local/share".to_string(),
            git_user_name: "Test User".to_string(),
            git_email: "test@example.com".to_string(),
            project_name: "sample-proj".to_string(),
            project_type: "rust".to_string(),
            maintainer_ssh_pubkey: Some("AAAAC3NzaC1lZDI1NTE5AAAA...".to_string()),
            agent_ssh_pubkey: Some("AAAAC3NzaC1lZDI1NTE5AAAA_AGENT...".to_string()),
            vars: BTreeMap::new(),
        };

        let tmpl = "{{ git_email }} ssh-ed25519 {{ maintainer_ssh_pubkey }} maintainer\n{{ user.home }}/.config/git/allowed_signers\n{{ user.xdg_config }}";
        let rendered = renderer.render_str(tmpl, &ctx).expect("render");
        assert!(rendered.contains("test@example.com ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA..."));
        assert!(rendered.contains("/home/testuser/.config/git/allowed_signers"));
        assert!(rendered.contains("/home/testuser/.config"));
    }

    fn alice_ctx() -> TemplateContext {
        TemplateContext {
            user: UserContext {
                home: "/home/alice".to_string(),
                xdg_config: "/home/alice/.config".to_string(),
                xdg_data: "/home/alice/.local/share".to_string(),
            },
            user_home: "/home/alice".to_string(),
            xdg_config: "/home/alice/.config".to_string(),
            xdg_data: "/home/alice/.local/share".to_string(),
            git_user_name: "Alice".to_string(),
            git_email: "alice@example.com".to_string(),
            project_name: "sample-proj".to_string(),
            project_type: "generic".to_string(),
            maintainer_ssh_pubkey: None,
            agent_ssh_pubkey: None,
            vars: BTreeMap::new(),
        }
    }

    #[test]
    fn test_render_str_checked_reports_category_and_line_only() {
        let renderer = TemplateRenderer::new();
        let ctx = alice_ctx();
        let sentinel = "eidetic_sentinel_label";

        let unknown_filter = format!("[core]\n\tx = {{{{ 1 | {sentinel} }}}}\n");
        let failure = renderer
            .render_str_checked(&unknown_filter, &ctx)
            .expect_err("unknown filter must fail");
        assert_eq!(
            failure,
            RenderFailure {
                category: "unknown filter".to_string(),
                line: Some(2),
                variable: None,
            }
        );
        assert!(!format!("{failure:?}").contains(sentinel), "{failure:?}");
        assert!(
            !failure.describe().contains(sentinel),
            "{}",
            failure.describe()
        );
        assert_eq!(failure.describe(), "unknown filter at line 2");

        // The engine reports an unterminated comment where it reached the end of the text.
        let open_comment = "[core]\n{# unterminated\n{{ user.home }}\n";
        assert_eq!(
            renderer.render_str_checked(open_comment, &ctx),
            Err(RenderFailure {
                category: "syntax error".to_string(),
                line: Some(4),
                variable: None,
            })
        );

        let undefined = "[core]\n\tt = ${{ secrets.TOKEN }}\n";
        let undefined_failure = renderer.render_str_checked(undefined, &ctx);
        assert_eq!(
            undefined_failure,
            Err(RenderFailure {
                category: "undefined value".to_string(),
                line: Some(2),
                variable: Some("secrets.TOKEN".to_string()),
            })
        );
        assert_eq!(
            undefined_failure.unwrap_err().describe(),
            "undefined value at line 2 (variable `secrets.TOKEN`)"
        );

        let no_line = RenderFailure {
            category: "syntax error".to_string(),
            line: None,
            variable: None,
        };
        assert_eq!(no_line.describe(), "syntax error at an unknown line");

        // Negative control: the unchecked renderer's error does quote the identifier,
        // which is the leak render_str_checked exists to avoid.
        let leaked = renderer
            .render_str(&unknown_filter, &ctx)
            .expect_err("unknown filter must fail");
        assert!(leaked.contains(sentinel), "{leaked}");

        // Positive control: a valid template renders exactly as render_str renders it.
        let valid = "{{ user.home }}/x\n";
        assert_eq!(
            renderer.render_str_checked(valid, &ctx),
            Ok(renderer.render_str(valid, &ctx).unwrap())
        );
        assert_eq!(
            renderer.render_str_checked(valid, &ctx).unwrap(),
            "/home/alice/x\n"
        );
    }

    /// D-14 under minijinja Strict with empty `vars`: guards and defaults render,
    /// while printing, testing, iterating, concatenating or filtering an undefined
    /// value fails with `undefined value` (RESEARCH F1).
    #[test]
    fn test_strict_undefined_rows() {
        let renderer = TemplateRenderer::new();
        let ctx = alice_ctx();
        assert!(ctx.vars.is_empty(), "the rows assume empty vars");

        let renders = [
            ("{% if vars.x is defined %}a{% endif %}", ""),
            ("{{ vars.x | default(\"d\") }}", "d"),
            ("{% set y = vars.x | default(\"\") %}{{ y }}", ""),
            ("{{ \"a\" if vars.x is defined }}", ""),
            ("{% if missing is undefined %}u{% endif %}", "u"),
        ];
        for (template, expected) in renders {
            assert_eq!(
                renderer.render_str_checked(template, &ctx),
                Ok(expected.to_string()),
                "{template}"
            );
        }

        let fails = [
            "{% if missing %}a{% endif %}",
            "{{ missing }}",
            "{% for i in missing %}{% endfor %}",
            "{{ missing ~ \"a\" }}",
            "{{ missing | upper }}",
            "{% if vars.a.b is defined %}a{% endif %}",
        ];
        for template in fails {
            let failure = renderer
                .render_str_checked(template, &ctx)
                .expect_err(template);
            assert_eq!(failure.category, "undefined value", "{template}");
            assert_eq!(failure.line, Some(1), "{template}");
        }
    }

    /// D-16: the undefined variable is named only when it is a plain identifier path
    /// of at most 64 characters, one of the template's undeclared variables, and clean
    /// under the sanitizer's secret scan.
    #[test]
    fn test_render_failure_variable_name_rows() {
        let renderer = TemplateRenderer::new();
        let ctx = alice_ctx();
        let failure_for = |template: &str| {
            renderer
                .render_str_checked(template, &ctx)
                .expect_err(template)
        };
        let name_of = |template: &str| failure_for(template).variable;

        assert_eq!(name_of("{{ missing }}"), Some("missing".to_string()));
        assert_eq!(name_of("{{ _private }}"), Some("_private".to_string()));
        // The identifier gate on its own: the leading character and the length bound.
        assert!(is_plain_identifier_path("_a.b_1"));
        assert!(!is_plain_identifier_path("1abc"));
        assert!(!is_plain_identifier_path(".a.b"));
        assert!(!is_plain_identifier_path("missing ~ 'a'"));
        assert!(!is_plain_identifier_path(""));
        assert_eq!(
            name_of("{{ vars.upstream_repo }}"),
            Some("vars.upstream_repo".to_string())
        );
        // The error's range covers the filter name, which is not an undeclared variable.
        assert_eq!(name_of("{{ missing | upper }}"), None);
        assert_eq!(name_of("{{ vars.a.b }}"), None);

        let len_64 = format!("a{}", "b".repeat(63));
        let len_65 = format!("a{}", "b".repeat(64));
        assert_eq!(len_64.len(), 64);
        assert_eq!(
            name_of(&format!("{{{{ {len_64} }}}}")),
            Some(len_64.clone())
        );
        assert_eq!(name_of(&format!("{{{{ {len_65} }}}}")), None);

        // Assembled at runtime so no token-shaped literal sits in the source.
        let secret = format!("{}{}", "ghp_", "a1B2c3D4e5F6".repeat(3));
        assert_eq!(secret.len(), 40);
        assert!(
            crate::sanitizer::Sanitizer::new()
                .scan_bytes(secret.as_bytes(), Path::new(""))
                .is_some(),
            "precondition: the sanitizer must flag the identifier on its own"
        );
        let secret_failure = failure_for(&format!("{{{{ {secret} }}}}"));
        assert_eq!(secret_failure.category, "undefined value");
        assert_eq!(secret_failure.variable, None);
        assert!(!secret_failure.describe().contains(&secret));
        assert!(!format!("{secret_failure:?}").contains(&secret));
    }

    /// `templates/projects/agents/<rel>` in the shipped store.
    fn shipped_agents(rel: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("templates/projects/agents")
            .join(rel)
    }

    /// Renders a shipped agents template the way init does: `TemplateContext::build`
    /// with fixed roots, under Strict.
    fn render_shipped(
        rel: &str,
        project_type: &str,
        vars: BTreeMap<String, String>,
    ) -> Result<String, RenderFailure> {
        let text = fs::read_to_string(shipped_agents(rel)).unwrap();
        let project = tempfile::tempdir().unwrap();
        let ctx = TemplateContext::build(
            project.path(),
            &roots("/srv/u"),
            "project",
            project_type,
            vars,
        );
        TemplateRenderer::new().render_str_checked(&text, &ctx)
    }

    /// A command whose environment holds only `PATH=/usr/bin:/bin`.
    fn scrubbed_command(program: &str) -> std::process::Command {
        let mut cmd = std::process::Command::new(program);
        cmd.env_clear().env("PATH", "/usr/bin:/bin");
        cmd
    }

    /// Copies every file of `from` into `to` (created), keeping the file names.
    fn copy_dir_files(from: &std::path::Path, to: &std::path::Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
            }
        }
    }

    /// D-05: the shipped `check` task runs each archetype's own checks. Node mentions
    /// neither cargo nor the Mac CI script anywhere in its mise.toml. Generic is one POSIX
    /// sh loop that syntax-checks the shipped hooks and scripts; a broken copy fails it.
    #[test]
    fn test_shipped_mise_check_task_per_archetype() {
        let npm = ["npm test", "npm run lint"];
        let cargo = ["cargo test", "cargo clippy --all-targets -- -D warnings"];
        let polyglot: Vec<&str> = npm.iter().chain(cargo.iter()).copied().collect();
        let array = |cmds: &[&str]| {
            toml::Value::Array(
                cmds.iter()
                    .map(|c| toml::Value::String((*c).to_string()))
                    .collect(),
            )
        };
        let check_run = |project_type: &str| -> (String, toml::Value) {
            let rendered = render_shipped("mise.toml.jinja", project_type, BTreeMap::new())
                .unwrap_or_else(|f| panic!("{project_type}: {}", f.describe()));
            let doc: toml::Value = toml::from_str(&rendered)
                .unwrap_or_else(|e| panic!("{project_type}: rendered mise.toml is not TOML: {e}"));
            let run = doc
                .get("tasks")
                .and_then(|t| t.get("check"))
                .and_then(|c| c.get("run"))
                .cloned()
                .unwrap_or_else(|| panic!("{project_type}: no tasks.check.run"));
            (rendered, run)
        };

        let (node_render, node_run) = check_run("node");
        assert_eq!(node_run, array(&npm), "node check task");
        assert!(
            !node_render.contains("cargo") && !node_render.contains("ci-mac"),
            "node mise.toml mentions cargo or the Mac CI script:\n{node_render}"
        );
        assert_eq!(check_run("rust").1, array(&cargo), "rust check task");
        assert_eq!(
            check_run("polyglot").1,
            array(&polyglot),
            "polyglot check task"
        );

        let generic = match check_run("generic").1 {
            toml::Value::String(script) => script,
            other => panic!("generic check task must be one string, got {other:?}"),
        };
        let parsed = scrubbed_command("sh")
            .args(["-n", "-c", &generic])
            .output()
            .unwrap();
        assert!(
            parsed.status.success(),
            "generic check is not valid sh: {}",
            String::from_utf8_lossy(&parsed.stderr)
        );

        // Run the loop over copies of what init writes: scripts/hooks/*,
        // scripts/check-in-container.sh and scratch/*.sh.
        let store = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/projects");
        let work = tempfile::tempdir().unwrap();
        copy_dir_files(
            &store.join("generic/hooks"),
            &work.path().join("scripts/hooks"),
        );
        fs::copy(
            store.join("generic/container/check-in-container.sh"),
            work.path().join("scripts/check-in-container.sh"),
        )
        .unwrap();
        copy_dir_files(&store.join("agents/scratch"), &work.path().join("scratch"));
        let run_check = || {
            scrubbed_command("sh")
                .args(["-c", &generic])
                .current_dir(work.path())
                .output()
                .unwrap()
        };
        let clean = run_check();
        assert!(
            clean.status.success(),
            "generic check fails on the shipped scripts: {}",
            String::from_utf8_lossy(&clean.stderr)
        );

        // Negative control: one copy with an unclosed `if` fails the check.
        let broken = work.path().join("scratch/new-worktree.sh");
        let mut text = fs::read_to_string(&broken).unwrap();
        text.push_str("\nif true; then\n");
        fs::write(&broken, text).unwrap();
        let failed = run_check();
        assert!(
            !failed.status.success(),
            "generic check passed a script with an unclosed if"
        );
        assert!(
            String::from_utf8_lossy(&failed.stderr).contains("scratch/new-worktree.sh"),
            "generic check failure does not name the broken script: {}",
            String::from_utf8_lossy(&failed.stderr)
        );
    }

    /// The legacy `template/` files that mirror a shipped `templates/projects/agents/`
    /// file byte for byte, as (legacy path under `template/`, shipped path under
    /// `templates/projects/agents/`). Retiring `template/` deletes this constant and
    /// [`test_legacy_template_mirror_matches_shipped`].
    const LEGACY_MIRROR: [(&str, &str); 4] = [
        ("mise.toml.jinja", "mise.toml.jinja"),
        ("scratch/new-worktree.sh", "scratch/new-worktree.sh"),
        (
            "scratch/sync-personal-env.sh",
            "scratch/sync-personal-env.sh",
        ),
        (
            "scratch/check-publish-boundary.sh",
            "scratch/check-publish-boundary.sh",
        ),
    ];

    /// D-01/D-02: the legacy copier tree cannot drift from the shipped files. The
    /// mirrored files are byte-identical, `template/.agents/AGENTS.md` is the shipped
    /// AGENTS template rendered with empty vars, and every legacy scratch script is
    /// valid bash.
    #[test]
    fn test_legacy_template_mirror_matches_shipped() {
        let legacy = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("template");

        for (legacy_rel, shipped_rel) in LEGACY_MIRROR {
            let ours = fs::read(legacy.join(legacy_rel)).unwrap();
            let shipped = fs::read(shipped_agents(shipped_rel)).unwrap();
            assert!(
                ours == shipped,
                "template/{legacy_rel} differs from templates/projects/agents/{shipped_rel}"
            );
        }

        let legacy_agents = fs::read_to_string(legacy.join(".agents/AGENTS.md")).unwrap();
        let empty = render_shipped("agents.md.jinja", "generic", BTreeMap::new())
            .unwrap_or_else(|f| panic!("agents.md.jinja under Strict: {}", f.describe()));
        assert!(
            legacy_agents == empty,
            "template/.agents/AGENTS.md is not the empty-vars render of agents.md.jinja"
        );

        // Negative control: a render with a populated var is not the legacy copy.
        let populated = render_shipped(
            "agents.md.jinja",
            "generic",
            BTreeMap::from([("upstream_repo".to_string(), "acme/tool".to_string())]),
        )
        .unwrap_or_else(|f| panic!("agents.md.jinja under Strict: {}", f.describe()));
        assert!(
            legacy_agents != populated,
            "the comparison does not tell a populated render from the legacy copy"
        );

        let mut scripts: Vec<std::path::PathBuf> = fs::read_dir(legacy.join("scratch"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "sh"))
            .collect();
        scripts.sort();
        assert!(!scripts.is_empty(), "no legacy scratch scripts found");
        for path in &scripts {
            let parsed = scrubbed_command("bash")
                .arg("-n")
                .arg(path)
                .output()
                .unwrap();
            assert!(
                parsed.status.success(),
                "{} fails bash -n: {}",
                path.display(),
                String::from_utf8_lossy(&parsed.stderr)
            );
        }
    }

    /// D-04: repository prose in the shipped AGENTS template comes only from `[vars]`,
    /// each sentence behind a guard on the variable it prints; the CI guidance is
    /// `mise run check`.
    #[test]
    fn test_shipped_agents_template_vars() {
        let vars = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect()
        };
        let render = |v: BTreeMap<String, String>| {
            render_shipped("agents.md.jinja", "generic", v)
                .unwrap_or_else(|f| panic!("agents.md.jinja under Strict: {}", f.describe()))
        };

        let empty = render(BTreeMap::new());
        assert!(
            empty.contains("mise run check"),
            "no mise run check guidance:\n{empty}"
        );
        for needle in [
            "denniyahh",
            "d10475u5",
            "/home/",
            "/var/home/",
            "ci-mac",
            "check-workflow-budgets",
            "upstream/next",
            "FORK_NOTES",
            "UPSTREAM-GSD-ISSUES",
            "Aurora",
            "ADR-857",
            "--repo",
        ] {
            assert!(
                !empty.contains(needle),
                "empty-vars render contains {needle:?}:\n{empty}"
            );
        }

        let full = render(vars(&[
            ("upstream_repo", "acme/tool"),
            ("fork_repo", "me/tool"),
            ("integration_branch", "trunk"),
        ]));
        for needle in ["acme/tool", "me/tool", "--base trunk --repo acme/tool"] {
            assert!(
                full.contains(needle),
                "full render lacks {needle:?}:\n{full}"
            );
        }

        // Each guard stands alone: upstream alone renders, with no fork sentence.
        let upstream_only = render(vars(&[("upstream_repo", "acme/tool")]));
        assert!(
            upstream_only.contains("acme/tool"),
            "upstream-only render lacks the upstream:\n{upstream_only}"
        );
        assert!(
            !upstream_only.contains("Fork") && !upstream_only.contains("--repo"),
            "upstream-only render has fork or PR-target prose:\n{upstream_only}"
        );
    }

    /// D-29: every rendered AGENTS.md, for every archetype with empty and populated
    /// vars, has exactly one plain line pointing agents at `.agents/AGENTS.local.md`.
    #[test]
    fn test_shipped_agents_template_points_at_local_rules() {
        const NEEDLE: &str = ".agents/AGENTS.local.md";
        let text = fs::read_to_string(shipped_agents("agents.md.jinja")).unwrap();
        let render_text = |text: &str, project_type: &str, vars: BTreeMap<String, String>| {
            let project = tempfile::tempdir().unwrap();
            let ctx = TemplateContext::build(
                project.path(),
                &roots("/srv/u"),
                "project",
                project_type,
                vars,
            );
            TemplateRenderer::new()
                .render_str_checked(text, &ctx)
                .unwrap_or_else(|f| panic!("agents.md.jinja under Strict: {}", f.describe()))
        };
        let populated = || {
            BTreeMap::from([
                ("upstream_repo".to_string(), "acme/tool".to_string()),
                ("fork_repo".to_string(), "me/tool".to_string()),
                ("integration_branch".to_string(), "develop".to_string()),
            ])
        };
        // Negative control: the template with the pointer line removed.
        let without: String = text
            .lines()
            .filter(|line| !line.contains(NEEDLE))
            .map(|line| format!("{line}\n"))
            .collect();

        for project_type in ["rust", "node", "polyglot", "generic"] {
            for (label, vars) in [("empty", BTreeMap::new()), ("populated", populated())] {
                let rendered = render_text(&text, project_type, vars.clone());
                let hits: Vec<&str> = rendered.lines().filter(|l| l.contains(NEEDLE)).collect();
                assert_eq!(
                    hits.len(),
                    1,
                    "{project_type}/{label}: expected one line naming {NEEDLE}:\n{rendered}"
                );
                assert!(
                    !hits[0].contains("{{") && !hits[0].contains("{%"),
                    "{project_type}/{label}: the {NEEDLE} line holds template syntax: {}",
                    hits[0]
                );

                let control = render_text(&without, project_type, vars);
                assert_eq!(
                    control.lines().filter(|l| l.contains(NEEDLE)).count(),
                    0,
                    "{project_type}/{label}: the control still names {NEEDLE}"
                );
            }
        }
    }

    /// D-05: the shipped scratch scripts take their base ref from
    /// `GSD_PUBLISH_BASE_REF` and their workspace from `GSD_PERSONAL_WORKSPACE`, copy or
    /// run only scripts the store ships, and `templates/` holds no personal reference.
    #[test]
    fn test_shipped_scripts_parameterized() {
        let scratch_dir = shipped_agents("scratch");
        let read = |name: &str| fs::read_to_string(scratch_dir.join(name)).unwrap();
        let new_worktree = read("new-worktree.sh");

        // (c) One base-ref variable with one default, and a repository-named worktree.
        for name in ["new-worktree.sh", "check-publish-boundary.sh"] {
            assert!(
                read(name).contains("GSD_PUBLISH_BASE_REF:-origin/main"),
                "{name} does not default GSD_PUBLISH_BASE_REF to origin/main"
            );
        }
        assert!(
            new_worktree.contains("basename \"$ROOT\""),
            "new-worktree.sh does not name the worktree after the repository"
        );

        // (b) Every scratch script new-worktree.sh copies or its hook runs is shipped.
        let mut referenced = Vec::new();
        let mut rest = new_worktree.as_str();
        while let Some(at) = rest.find("scratch/") {
            rest = &rest[at + "scratch/".len()..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                .collect();
            if name.ends_with(".sh") {
                referenced.push(name);
            }
        }
        assert!(!referenced.is_empty(), "no scratch script references found");
        for name in &referenced {
            assert!(
                scratch_dir.join(name).is_file(),
                "new-worktree.sh references scratch/{name}, which the store does not ship"
            );
        }

        // (d) No script is rendered, and each is valid bash.
        for name in [
            "new-worktree.sh",
            "sync-personal-env.sh",
            "check-publish-boundary.sh",
        ] {
            let path = scratch_dir.join(name);
            let text = read(name);
            assert!(
                !text.contains("{{"),
                "{name} contains a double-brace expression"
            );
            assert!(!should_render(&path, &text), "{name} would be rendered");
            let parsed = scrubbed_command("bash")
                .arg("-n")
                .arg(&path)
                .output()
                .unwrap();
            assert!(
                parsed.status.success(),
                "{name} fails bash -n: {}",
                String::from_utf8_lossy(&parsed.stderr)
            );
        }

        // (e) No file under templates/, hidden ones included, holds a personal reference.
        let templates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let needles = [
            "denniyahh",
            "d10475u5",
            "/home/",
            "/var/home/",
            "ci-mac",
            "check-workflow-budgets",
            "upstream/next",
            "FORK_NOTES",
            "UPSTREAM-GSD-ISSUES",
        ];
        let mut scanned = 0;
        for entry in walkdir::WalkDir::new(&templates) {
            let entry = entry.unwrap();
            if !entry.file_type().is_file() {
                continue;
            }
            let text = String::from_utf8_lossy(&fs::read(entry.path()).unwrap()).into_owned();
            for needle in needles {
                assert!(
                    !text.contains(needle),
                    "{} contains the personal reference {needle:?}",
                    entry.path().strip_prefix(&templates).unwrap().display()
                );
            }
            scanned += 1;
        }
        assert!(scanned > 0, "templates/ corpus is empty");

        // (a) An unset GSD_PERSONAL_WORKSPACE fails naming the variable.
        let sync_env = scratch_dir.join("sync-personal-env.sh");
        let cwd = tempfile::tempdir().unwrap();
        let unset = scrubbed_command("bash")
            .arg(&sync_env)
            .arg("pull")
            .current_dir(cwd.path())
            .output()
            .unwrap();
        assert!(
            !unset.status.success(),
            "sync-personal-env.sh pull succeeded without GSD_PERSONAL_WORKSPACE"
        );
        assert!(
            String::from_utf8_lossy(&unset.stderr).contains("GSD_PERSONAL_WORKSPACE"),
            "the failure does not name GSD_PERSONAL_WORKSPACE: {}",
            String::from_utf8_lossy(&unset.stderr)
        );

        // Negative control: set to a missing directory, the existing warning exits 0.
        let missing = cwd.path().join("no-such-workspace");
        let set = scrubbed_command("bash")
            .arg(&sync_env)
            .arg("pull")
            .env("GSD_PERSONAL_WORKSPACE", &missing)
            .current_dir(cwd.path())
            .output()
            .unwrap();
        assert!(
            set.status.success(),
            "sync-personal-env.sh pull with a missing workspace failed: {}",
            String::from_utf8_lossy(&set.stderr)
        );
        assert!(
            String::from_utf8_lossy(&set.stderr).contains("Personal workspace not found"),
            "missing workspace warning absent: {}",
            String::from_utf8_lossy(&set.stderr)
        );
    }

    /// A scratch git fixture for running the shipped scratch scripts: a bare
    /// `origin.git` with one commit on main, cloned to `repo`, with HOME and the
    /// global git config pointing into the temp dir.
    struct ScratchGitFixture {
        tmp: tempfile::TempDir,
    }

    impl ScratchGitFixture {
        fn new() -> Self {
            let tmp = tempfile::tempdir().unwrap();
            let home = tmp.path().join("home");
            fs::create_dir_all(&home).unwrap();
            fs::write(
                tmp.path().join("gitconfig"),
                "[user]\n\tname = Test User\n\temail = test@example.invalid\n\
                 [commit]\n\tgpgsign = false\n[init]\n\tdefaultBranch = main\n",
            )
            .unwrap();
            let fixture = Self { tmp };
            fixture.git(fixture.tmp.path(), &["init", "-q", "--bare", "origin.git"]);
            fixture.git(fixture.tmp.path(), &["clone", "-q", "origin.git", "repo"]);
            let repo = fixture.repo();
            fs::write(repo.join("README.md"), "base\n").unwrap();
            fixture.git(&repo, &["add", "README.md"]);
            fixture.git(&repo, &["commit", "-q", "-m", "base"]);
            fixture.git(&repo, &["push", "-q", "origin", "main"]);
            fixture
        }

        fn root(&self) -> &std::path::Path {
            self.tmp.path()
        }

        fn repo(&self) -> std::path::PathBuf {
            self.tmp.path().join("repo")
        }

        /// Applies the fixture's isolated git environment to `cmd`.
        fn isolate(&self, mut cmd: std::process::Command) -> std::process::Command {
            cmd.env("HOME", self.tmp.path().join("home"))
                .env("GIT_CONFIG_GLOBAL", self.tmp.path().join("gitconfig"))
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_TERMINAL_PROMPT", "0");
            cmd
        }

        fn git_output(&self, dir: &std::path::Path, args: &[&str]) -> std::process::Output {
            self.isolate(scrubbed_command("git"))
                .current_dir(dir)
                .args(args)
                .output()
                .unwrap()
        }

        /// Runs a fixture git command that must succeed and returns its trimmed stdout.
        fn git(&self, dir: &std::path::Path, args: &[&str]) -> String {
            let out = self.git_output(dir, args);
            assert!(
                out.status.success(),
                "git {args:?} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }

        /// Runs a shipped scratch script with bash in `repo` under `base_ref`.
        fn run_script(
            &self,
            script: &str,
            base_ref: &str,
            args: &[&str],
            stdin: &str,
        ) -> std::process::Output {
            use std::io::Write as _;
            let mut child = self
                .isolate(scrubbed_command("bash"))
                .current_dir(self.repo())
                .env("GSD_PUBLISH_BASE_REF", base_ref)
                .arg(shipped_agents(script))
                .args(args)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(stdin.as_bytes())
                .unwrap();
            child.wait_with_output().unwrap()
        }
    }

    /// D-30 (WR-04, #17): check-publish-boundary.sh accepts a `refs/remotes/` base
    /// ref, prints a usable fetch hint, refuses other shapes, and diffs against the
    /// normalized base.
    #[test]
    fn test_publish_boundary_base_ref_rows() {
        const SCRIPT: &str = "scratch/check-publish-boundary.sh";
        const SHAPE: &str =
            "GSD_PUBLISH_BASE_REF must be <remote>/<branch> or refs/remotes/<remote>/<branch>";
        let fx = ScratchGitFixture::new();
        let repo = fx.repo();
        let stderr = |out: &std::process::Output| String::from_utf8_lossy(&out.stderr).to_string();

        // (d) refs/remotes value, ref present, nothing pushed: passes.
        let d = fx.run_script(SCRIPT, "refs/remotes/origin/main", &[], "");
        assert_eq!(d.status.code(), Some(0), "(d) {}", stderr(&d));

        // (e) refs/remotes value, a pushed commit that adds scratch/x.sh: blocked by the
        // diff against the normalized base.
        fs::create_dir_all(repo.join("scratch")).unwrap();
        fs::write(repo.join("scratch/x.sh"), "echo x\n").unwrap();
        fx.git(&repo, &["checkout", "-q", "-b", "x"]);
        fx.git(&repo, &["add", "scratch/x.sh"]);
        fx.git(&repo, &["commit", "-q", "-m", "add scratch"]);
        let sha = fx.git(&repo, &["rev-parse", "HEAD"]);
        let line =
            format!("refs/heads/x {sha} refs/heads/x 0000000000000000000000000000000000000000\n");
        let e = fx.run_script(SCRIPT, "refs/remotes/origin/main", &[], &line);
        assert_eq!(e.status.code(), Some(1), "(e) {}", stderr(&e));
        assert!(
            stderr(&e).contains("Push blocked: the contribution diff contains personal-only paths"),
            "(e) {}",
            stderr(&e)
        );

        fx.git(&repo, &["update-ref", "-d", "refs/remotes/origin/main"]);

        // (a) refs/remotes value, base missing: the hint names the remote and branch.
        let a = fx.run_script(SCRIPT, "refs/remotes/origin/main", &[], "");
        assert_eq!(a.status.code(), Some(1), "(a) {}", stderr(&a));
        assert!(
            stderr(&a).contains("git fetch origin main"),
            "(a) {}",
            stderr(&a)
        );
        assert!(!stderr(&a).contains("git fetch refs"), "(a) {}", stderr(&a));

        // (b) control: the plain shape, base missing.
        let b = fx.run_script(SCRIPT, "origin/main", &[], "");
        assert_eq!(b.status.code(), Some(1), "(b) {}", stderr(&b));
        assert!(
            stderr(&b).contains("git fetch origin main"),
            "(b) {}",
            stderr(&b)
        );

        // (c) a value with no remote is refused with both accepted shapes named.
        let c = fx.run_script(SCRIPT, "main", &[], "");
        assert_eq!(c.status.code(), Some(1), "(c) {}", stderr(&c));
        assert!(stderr(&c).contains(SHAPE), "(c) {}", stderr(&c));
        assert!(
            !stderr(&c).contains("git fetch main main"),
            "(c) {}",
            stderr(&c)
        );
    }

    /// D-30 (WR-04, #17): new-worktree.sh fetches and creates the worktree for a
    /// `refs/remotes/` base ref and refuses other shapes before fetching or creating.
    #[test]
    fn test_new_worktree_fetches_remote_tracking_base_ref() {
        const SCRIPT: &str = "scratch/new-worktree.sh";
        let fx = ScratchGitFixture::new();
        let repo = fx.repo();
        fs::write(repo.join("mise.toml"), "[tools]\n").unwrap();
        fs::create_dir_all(repo.join("scratch")).unwrap();
        for name in ["check-publish-boundary.sh", "sync-personal-env.sh"] {
            fs::copy(
                shipped_agents(&format!("scratch/{name}")),
                repo.join("scratch").join(name),
            )
            .unwrap();
        }
        fs::create_dir_all(repo.join(".agents")).unwrap();
        fs::write(repo.join(".agents/AGENTS.md"), "# rules\n").unwrap();
        let stderr = |out: &std::process::Output| String::from_utf8_lossy(&out.stderr).to_string();

        // (a) refs/remotes value: fetched, worktree created on the task branch.
        let a = fx.run_script(SCRIPT, "refs/remotes/origin/main", &["fix", "1", "one"], "");
        assert_eq!(a.status.code(), Some(0), "(a) {}", stderr(&a));
        let one = fx.root().join("repo-one");
        assert!(one.is_dir(), "(a) {} was not created", one.display());
        assert_eq!(
            fx.git(&one, &["rev-parse", "--abbrev-ref", "HEAD"]),
            "fix/1-one",
            "(a) wrong branch"
        );

        // (b) control: the plain shape.
        let b = fx.run_script(SCRIPT, "origin/main", &["fix", "2", "two"], "");
        assert_eq!(b.status.code(), Some(0), "(b) {}", stderr(&b));
        assert!(fx.root().join("repo-two").is_dir(), "(b) repo-two missing");

        // (c) a value with no remote is refused before anything is fetched or created.
        let c = fx.run_script(SCRIPT, "main", &["fix", "3", "three"], "");
        assert_ne!(c.status.code(), Some(0), "(c) {}", stderr(&c));
        assert!(
            stderr(&c).contains("<remote>/<branch>")
                && stderr(&c).contains("refs/remotes/<remote>/<branch>"),
            "(c) the refusal does not name both shapes: {}",
            stderr(&c)
        );
        assert!(
            !fx.root().join("repo-three").exists(),
            "(c) repo-three was created"
        );
        assert_eq!(
            fx.git(&repo, &["branch", "--list", "fix/3-three"]),
            "",
            "(c) the task branch was created"
        );
    }

    /// D-30 (WR-04, #17): the legacy-only template/scratch/ci-mac.sh normalizes a
    /// `refs/remotes/` base ref with the same block as the shipped scripts. Static,
    /// because the script needs ssh to a remote host.
    #[test]
    fn test_legacy_ci_mac_normalizes_base_ref() {
        const DEFAULT: &str = r#"BASE_REF="${GSD_PUBLISH_BASE_REF:-origin/main}""#;
        const NORMALIZE: &str = r#"BASE_REF="${BASE_REF#refs/remotes/}""#;
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("template/scratch/ci-mac.sh");
        let ci_mac = fs::read_to_string(&path).unwrap();

        // The shape-check block of the shipped helper: from the normalize line to esac.
        let shipped = fs::read_to_string(shipped_agents("scratch/new-worktree.sh")).unwrap();
        let shipped_lines: Vec<&str> = shipped.lines().collect();
        let start = shipped_lines
            .iter()
            .position(|l| *l == NORMALIZE)
            .expect("new-worktree.sh has no normalize line");
        let end = start
            + shipped_lines[start..]
                .iter()
                .position(|l| *l == "esac")
                .expect("new-worktree.sh has no esac after the normalize line");
        let block = &shipped_lines[start..=end];
        assert!(
            block.iter().any(|l| l.starts_with("case \"$BASE_REF\" in")),
            "the shipped normalize block has no case shape check: {block:?}"
        );

        // Negative control: the default line is found exactly once, so "directly
        // after" is anchored.
        let ci_lines: Vec<&str> = ci_mac.lines().collect();
        let defaults: Vec<usize> = ci_lines
            .iter()
            .enumerate()
            .filter(|(_, l)| **l == DEFAULT)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            defaults.len(),
            1,
            "ci-mac.sh default line count: {defaults:?}"
        );
        let after = &ci_lines[defaults[0] + 1..];
        assert!(
            after.len() >= block.len() && after[..block.len()] == *block,
            "ci-mac.sh does not normalize the base ref directly after its default line"
        );

        let parsed = scrubbed_command("bash")
            .arg("-n")
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            parsed.status.success(),
            "ci-mac.sh fails bash -n: {}",
            String::from_utf8_lossy(&parsed.stderr)
        );
    }
}
