pub mod audit;
pub mod cli;
pub mod init;
pub mod manifest;
mod names;
pub mod process;
mod profiles;
mod records;
pub mod sanitizer;
mod scan;
pub mod semantic;
pub mod sync;
mod taxonomy;
pub mod template;

use clap::Parser;
use colored::Colorize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Exit code for drift, conflicts or skipped files.
const EXIT_DRIFT: i32 = 1;
/// Exit code for hard failures (I/O, state, remote).
const EXIT_HARD_FAILURE: i32 = 2;

fn typesafe_not_authorised_line(reason: &str, force: bool) -> String {
    if force {
        format!(
            "  {} TypeSafe check did not authorise the agent rules: {reason}; advisory only under --force",
            "!".yellow()
        )
    } else {
        format!(
            "  {} TypeSafe check failed closed: {reason}; .agents/AGENTS.md is not published",
            "✗".red()
        )
    }
}

/// Fail or Critical gives exit 2, Warning gives exit 1, and Info or Pass leaves it unchanged.
fn doctor_exit_code<'a>(reports: impl IntoIterator<Item = &'a audit::AuditReport>) -> i32 {
    let mut code = 0;
    for report in reports {
        if report.is_fail() {
            return EXIT_HARD_FAILURE;
        }
        if report.is_warning() {
            code = EXIT_DRIFT;
        }
    }
    code
}

/// Changes, deletions and conflicts need attention. Stable statuses are informational.
fn status_needs_attention(status: &sync::SyncStatus) -> bool {
    use sync::SyncStatus::*;
    match status {
        LocallyModified | UpstreamModified | Merged | Conflicted | LocalDeleted
        | UpstreamDeleted | BothDeleted | ConflictPending => true,
        InSync | Overridden | MissingUpstream | Unmanaged | Absent => false,
    }
}

fn missing_proposal_remote(pr: bool, remote: Option<&str>) -> bool {
    pr && remote.is_none_or(str::is_empty)
}

fn parse_cli() -> cli::Cli {
    let mut arguments = std::env::args_os().skip(1);
    let first = arguments.next();
    let command = if first.as_deref().is_some_and(|arg| arg == "help") {
        arguments.next()
    } else {
        first
    };
    let private_args = match command.as_deref() {
        Some(arg) if arg == "diff" => Some("diff.invalid-arguments"),
        Some(arg)
            if arg == "profiles"
                && arguments.next().as_deref().is_some_and(|arg| arg == "edit") =>
        {
            Some("profiles.edit.invalid-arguments")
        }
        _ => None,
    };
    match cli::Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            if let Some(diagnostic) = private_args
                && error.use_stderr()
            {
                eprintln!("{diagnostic}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
            error.exit()
        }
    }
}

fn main() {
    let args = parse_cli();

    match args.command {
        cli::Commands::History(command) => {
            if let Err(error) = scan::run_history(command.action) {
                eprintln!("{error}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
        }
        cli::Commands::Profiles(command) => {
            if let Err(error) = profiles::run(command.action) {
                eprintln!("{error}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
        }
        cli::Commands::Diff(args) => {
            if let Err(error) = profiles::run_diff(args) {
                eprintln!("{error}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
        }
        cli::Commands::Taxonomy(cli::TaxonomyCommands {
            action: cli::TaxonomyAction::Demo { format },
        }) => {
            if let Err(error) = taxonomy::run_demo(format) {
                eprintln!("{error}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
        }
        cli::Commands::Scan(args) => {
            if let Err(error) = scan::run(&args) {
                eprintln!("{error}");
                std::process::exit(EXIT_HARD_FAILURE);
            }
        }
        cli::Commands::Doctor(doctor_args) => {
            let auditor = audit::Auditor::new();
            let host_reports = auditor.audit_host();

            let repo_reports = if !doctor_args.host_only {
                let target_repo = doctor_args.repo.unwrap_or_else(|| PathBuf::from("."));
                Some((target_repo.clone(), auditor.audit_repo(&target_repo)))
            } else {
                None
            };

            let mut reports = host_reports
                .iter()
                .chain(repo_reports.iter().flat_map(|(_, reports)| reports));
            let code = doctor_exit_code(reports.clone());

            if doctor_args.format == "json" {
                #[derive(serde::Serialize)]
                struct JsonDoctorReport {
                    host: Vec<audit::AuditReport>,
                    #[serde(skip_serializing_if = "Option::is_none")]
                    repo: Option<Vec<audit::AuditReport>>,
                }

                let json_data = JsonDoctorReport {
                    host: host_reports,
                    repo: repo_reports.map(|(_, reports)| reports),
                };

                let json = match serde_json::to_string_pretty(&json_data) {
                    Ok(json) => json,
                    Err(error) => {
                        eprintln!("  ✗ Doctor could not serialise its JSON report: {error}");
                        std::process::exit(EXIT_HARD_FAILURE);
                    }
                };
                println!("{json}");
                if code != 0 {
                    std::process::exit(code);
                }
                return;
            }

            let has_critical = reports.any(audit::AuditReport::is_critical);
            println!("{}", "==> Running Eidetic Environment Doctor...".bold());

            // Run host audit
            println!("\n{}", "--- Host Machine Environment ---".cyan());
            for r in &host_reports {
                match &r.status {
                    audit::CheckStatus::Pass => {
                        println!("  {} [{}] {}", "✓".green(), r.category, r.name);
                    }
                    audit::CheckStatus::Info(message) => {
                        println!("  {} [{}] {}: {}", "ℹ".blue(), r.category, r.name, message);
                    }
                    audit::CheckStatus::Warning(w) => {
                        println!("  {} [{}] {}: {}", "!".yellow(), r.category, r.name, w);
                    }
                    audit::CheckStatus::Fail(f) => {
                        println!("  {} [{}] {}: {}", "✗".red(), r.category, r.name, f);
                    }
                    audit::CheckStatus::Critical(c) => {
                        println!(
                            "  {} [{}] {}: {}",
                            "CRITICAL".red().bold(),
                            r.category,
                            r.name,
                            c
                        );
                    }
                }
            }

            if let Some((target_repo, reports)) = repo_reports {
                println!(
                    "\n{}",
                    format!("--- Repository Baseline ({}) ---", target_repo.display()).cyan()
                );
                for r in &reports {
                    match &r.status {
                        audit::CheckStatus::Pass => {
                            println!("  {} [{}] {}", "✓".green(), r.category, r.name);
                        }
                        audit::CheckStatus::Info(message) => {
                            println!("  {} [{}] {}: {}", "ℹ".blue(), r.category, r.name, message);
                        }
                        audit::CheckStatus::Warning(w) => {
                            println!("  {} [{}] {}: {}", "!".yellow(), r.category, r.name, w);
                        }
                        audit::CheckStatus::Fail(f) => {
                            println!("  {} [{}] {}: {}", "✗".red(), r.category, r.name, f);
                        }
                        audit::CheckStatus::Critical(c) => {
                            println!(
                                "  {} [{}] {}: {}",
                                "CRITICAL".red().bold(),
                                r.category,
                                r.name,
                                c
                            );
                        }
                    }
                }
            }

            if code == EXIT_HARD_FAILURE {
                let message = if has_critical {
                    "Doctor detected critical security invariant failure(s). Exit code 2."
                } else {
                    "Doctor detected failing checks. Exit code 2."
                };
                eprintln!("{}", message.red().bold());
            } else if code == EXIT_DRIFT {
                eprintln!(
                    "{}",
                    "Doctor found warnings that need attention. Exit code 1."
                        .yellow()
                        .bold()
                );
            }
            if code != 0 {
                std::process::exit(code);
            }
            println!(
                "\n{}",
                "==> Doctor check completed. All required baselines verified.".bold()
            );
        }
        cli::Commands::Init(init_args)
        | cli::Commands::Project(cli::ProjectCommands {
            action: cli::ProjectAction::Init(init_args),
        }) => {
            let project_path = init_args.resolved_path();
            if project_path.is_file() {
                eprintln!(
                    "  {} Cannot initialize project: '{}' is an existing regular file, not a directory.",
                    "✗".red(),
                    project_path.display()
                );
                std::process::exit(EXIT_HARD_FAILURE);
            }

            // An invalid config stops init before its first write (D-20). Its vars
            // reach the render context below; plan 04-10 consumes central_repo.
            let effective_config =
                match manifest::load_effective_config(&project_path, Some(&user_config_dir())) {
                    Ok(config) => config,
                    Err(e) => {
                        eprintln!("  {} Initialization failed: {e}", "✗".red());
                        std::process::exit(EXIT_HARD_FAILURE);
                    }
                };

            // Records of an earlier `eidetic init` or sync. Unreadable state is never reset
            // (D-06), so init stops before touching any file.
            let prior_state = match sync::ProjectState::load_from_dir(&project_path) {
                Ok(state) => state,
                Err(e) => {
                    eprintln!("  {} Initialization failed: {e}", "✗".red());
                    std::process::exit(EXIT_HARD_FAILURE);
                }
            };
            // The D-23 type chain: --type, the recorded type, the manifest type, file
            // detection, then rust. A re-run without --type keeps the recorded type, so
            // the next pull does not rewrite mise.toml for another type.
            let manifest_type = effective_config.matrix.project.project_type;
            let project_type = template::resolve_project_type(
                init_args.project_type.as_deref(),
                prior_state.project_type.as_deref(),
                manifest_type,
                &project_path,
            );
            let manifest_type_notice = match (
                init_args.project_type.as_deref(),
                prior_state.project_type.as_deref(),
                manifest_type,
            ) {
                (None, Some(recorded), Some(manifest)) if recorded != manifest.as_str() => {
                    // The config loaded, so its path resolves; name the file in use.
                    let config = manifest::project_config_path(&project_path)
                        .ok()
                        .and_then(|path| Some(path.file_name()?.to_string_lossy().into_owned()))
                        .unwrap_or_else(|| names::PROJECT_CONFIG.to_string());
                    Some(format!(
                        "  {} {config} sets matrix.project.type = {}; keeping the recorded type {recorded} (pass --type to change it)",
                        "ℹ".blue(),
                        manifest.as_str()
                    ))
                }
                _ => None,
            };
            let project_name = template::project_name_for(&project_path);

            println!(
                "{}",
                format!(
                    "==> Initializing portable project baseline at '{}' (type: {})...",
                    project_path.display(),
                    project_type
                )
                .bold()
            );
            if let Some(notice) = &manifest_type_notice {
                println!("{notice}");
            }

            // Git identity comes from the project's git config. The project directory
            // may not exist before the write phase; git resolves the same config from
            // its nearest existing ancestor.
            let ctx = template::TemplateContext::build(
                &init::nearest_existing_dir(&project_path),
                &template::ContextRoots::from_host(),
                &project_name,
                &project_type,
                effective_config.vars.clone(),
            );
            let renderer = template::TemplateRenderer::new();

            // With central_repo set, init reads the remote cache sync reads, under the
            // same lock, held until init returns (D-24): two roots could disagree about
            // which managed files have a shared template, and a file kept for want of
            // one would read Conflicted on the first status. Without central_repo, the
            // local templates directory: without one init would write nothing yet
            // record the user's files as managed, and the next pull would delete them.
            let (root_template_dir, _remote_cache) =
                match effective_config.sync.central_repo.as_deref() {
                    Some(url) => {
                        let engine = sync::SyncEngine::new();
                        let opened = try_open_sync_templates(
                            &engine,
                            Some(url),
                            &effective_config.sync.branch,
                            &eidetic_cache_dir(),
                        );
                        match opened {
                            Ok((templates, _checkout, cache)) => (templates, cache),
                            // Before plan_init and before the project directory
                            // exists (D-10); the message already redacts userinfo.
                            Err(e) => {
                                eprintln!("  {} Initialization failed: {e}", "✗".red());
                                std::process::exit(EXIT_HARD_FAILURE);
                            }
                        }
                    }
                    None => {
                        let Some(templates) = find_templates_dir() else {
                            eprintln!(
                                "  {} Initialization failed: no eidetic templates directory found",
                                "✗".red()
                            );
                            std::process::exit(EXIT_HARD_FAILURE);
                        };
                        (templates, None)
                    }
                };

            // Two phases (D-10): every read, render and refusal first, with no write;
            // only a complete plan is applied. A managed file with any record belongs
            // to sync and is never written (D-07); a differing unrecorded, uncommitted
            // one is backed up before it is replaced (D-08). One stamp per run.
            let backup_stamp = init::utc_backup_stamp(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_secs()),
            );
            let plan = match init::plan_init(&init::InitInputs {
                project: &project_path,
                prior_state: &prior_state,
                ctx: &ctx,
                renderer: &renderer,
                template_root: &root_template_dir,
                mempalace: init_args.mempalace,
                graphify: init_args.graphify,
                backup_stamp: &backup_stamp,
                explicit_type: init_args.project_type.as_deref(),
            }) {
                Ok(plan) => plan,
                Err(e) => {
                    eprintln!("  {} Initialization failed: {e}", "✗".red());
                    std::process::exit(EXIT_HARD_FAILURE);
                }
            };
            let applied = match init::apply_init_plan(&project_path, &plan) {
                Ok(applied) => applied,
                Err(e) => {
                    eprintln!("  {} Initialization failed: {e}", "✗".red());
                    std::process::exit(EXIT_HARD_FAILURE);
                }
            };

            for (rel, backup) in &applied.backups {
                println!(
                    "  {} Backed up {} to {}",
                    "✓".green(),
                    rel.display(),
                    backup.display()
                );
            }
            println!(
                "  {} Recorded baseline ancestor state in .eidetic/state.json",
                "✓".green()
            );
            let report = &plan.report;
            for rel in &report.kept_committed {
                if report.unmanaged_kept.contains(rel) {
                    println!(
                        "  {} Kept committed {} (not overwritten); no shared template, so sync leaves it unmanaged until one is published",
                        "✓".green(),
                        rel.display()
                    );
                } else {
                    println!(
                        "  {} Kept committed {} (not overwritten); sync status compares it with the template",
                        "✓".green(),
                        rel.display()
                    );
                }
            }
            for rel in &report.cleared_overrides {
                println!(
                    "  {} {}: matches the shared template again; no longer a project-only override",
                    "✓".green(),
                    rel.display()
                );
            }
            for rel in &report.unmanaged_local {
                println!(
                    "  {} Kept existing {} (not overwritten); no shared template, so sync leaves it unmanaged until one is published",
                    "✓".green(),
                    rel.display()
                );
            }

            // A tracked file that is missing stays missing (D-15). Say so, and what
            // push will do with it, instead of reporting it as set up.
            for (rel, status) in &report.missing {
                print_missing_tracked_warning(Some(&root_template_dir), rel, status.as_ref());
            }
            let missing: Vec<&PathBuf> = report.missing.iter().map(|(rel, _)| rel).collect();
            // (line when every file is present, label when some are missing, which
            // managed paths the line covers)
            type InitStep = (&'static str, &'static str, fn(&str) -> bool);
            let steps: [InitStep; 3] = [
                (
                    "Created project directories and scaffolding",
                    "Project scaffolding",
                    |rel| {
                        matches!(
                            rel,
                            ".gitignore" | "scripts/check-in-container.sh" | ".agents/AGENTS.md"
                        )
                    },
                ),
                (
                    "Configured tracked .gitconfig & chained scripts/hooks",
                    ".gitconfig & scripts/hooks",
                    |rel| rel == ".gitconfig" || rel.starts_with("scripts/hooks/"),
                ),
                (
                    "Initialized workflow tasks (mise.toml, scratch/)",
                    "Workflow tasks (mise.toml, scratch/)",
                    |rel| rel == "mise.toml" || rel.starts_with("scratch/"),
                ),
            ];
            for (done, label, covers) in steps {
                let absent = missing
                    .iter()
                    .filter(|rel| covers(&rel.to_string_lossy()))
                    .count();
                if absent == 0 {
                    println!("  {} {done}", "✓".green());
                } else {
                    println!(
                        "  {} {label}: {absent} tracked file(s) missing, see warnings above",
                        "!".yellow()
                    );
                }
            }
            let type_change = plan
                .type_change
                .as_ref()
                .filter(|change| !change.files.is_empty());
            if missing.is_empty() {
                println!("{}", "==> Project initialization complete.".bold());
            } else {
                println!(
                    "{}",
                    format!(
                        "==> Project initialization complete; {} tracked file(s) missing.",
                        missing.len()
                    )
                    .bold()
                );
            }
            // Recorded files keep the old type until pull applies the new one (D-07), so
            // a type change needs attention rather than plain success (D-12 WR-02).
            if let Some(change) = type_change {
                let files: Vec<String> = change
                    .files
                    .iter()
                    .map(|rel| rel.display().to_string())
                    .collect();
                println!(
                    "  {} Project type changed from {} to {}; these files change: {}; run `eidetic sync pull` to apply.",
                    "!".yellow(),
                    change.from,
                    change.to,
                    files.join(", ")
                );
                std::process::exit(EXIT_DRIFT);
            }
        }
        cli::Commands::Sync(sync_args) => {
            let cache_dir = eidetic_cache_dir();

            // Every action, Resolve included, validates the config before any work: an
            // invalid file exits 2 instead of falling back to defaults (D-20). The
            // loader reads local files only, so Resolve stays offline.
            // The project file is ./.eidetic.toml: no upward search (D-18).
            let cfg =
                match manifest::load_effective_config(Path::new("."), Some(&user_config_dir())) {
                    Ok(cfg) => cfg,
                    Err(e) => {
                        eprintln!("  {} Invalid configuration: {e}", "✗".red());
                        std::process::exit(EXIT_HARD_FAILURE);
                    }
                };
            // sync.exclude filters every scan: status, pull and push (D-21).
            let exclude = match cfg.sync.exclude_patterns() {
                Ok(exclude) => exclude,
                Err(e) => {
                    eprintln!("  {} Invalid configuration: {e}", "✗".red());
                    std::process::exit(EXIT_HARD_FAILURE);
                }
            };
            let engine = sync::SyncEngine::new().with_exclude(exclude);

            // CLI flags are the top layer (D-17).
            let remote_url = sync_args.remote.or_else(|| cfg.sync.central_repo.clone());
            let branch = sync_args.branch.unwrap_or_else(|| cfg.sync.branch.clone());

            let local_project = PathBuf::from(".");

            // State files that conflict stop every action before it opens the template
            // store, which can change the remote cache or take the local push lock.
            if let Err(e) = sync::ProjectState::path_in_use(&local_project) {
                eprintln!("  {} Cannot use the sync state: {e}", "✗".red());
                std::process::exit(EXIT_HARD_FAILURE);
            }

            match sync_args.action {
                // Resolve is offline: it reads only state.json and the local file, so it
                // runs before (and without) any remote cache access or lock. Only
                // --take-template opens the template store, as status does, and before
                // anything local is touched: an unreachable store writes nothing.
                cli::SyncAction::Resolve {
                    file,
                    project_only,
                    publish,
                    take_template,
                } => {
                    if take_template {
                        let (root_template_dir, _remote_checkout_root, remote_cache) =
                            open_sync_templates(
                                &engine,
                                remote_url.as_deref(),
                                &branch,
                                &cache_dir,
                            );
                        let engine = match &remote_cache {
                            Some(cache) => {
                                engine.with_deletion_history(cache.checkout_dir.clone(), &branch)
                            }
                            None => engine,
                        };
                        let sync_ctx = sync_context(&local_project, &cfg);
                        run_sync_take_template(
                            &engine,
                            &local_project,
                            &root_template_dir,
                            &file,
                            &sync_ctx,
                        );
                    } else if project_only || publish {
                        run_sync_mark(&engine, &local_project, &file, project_only);
                    } else {
                        run_sync_resolve(&engine, &local_project, &file);
                    }
                }
                cli::SyncAction::Status => {
                    let (root_template_dir, _remote_checkout_root, remote_cache) =
                        open_sync_templates(&engine, remote_url.as_deref(), &branch, &cache_dir);
                    // A remote's history must show a template's deletion before pull acts.
                    let engine = match &remote_cache {
                        Some(cache) => {
                            engine.with_deletion_history(cache.checkout_dir.clone(), &branch)
                        }
                        None => engine,
                    };
                    println!(
                        "{}",
                        "==> Checking Eidetic environment sync status...".bold()
                    );
                    if let Some(ref r_url) = remote_url {
                        println!(
                            "  {} Remote Upstream: {} ({})",
                            "ℹ".blue(),
                            process::redact_userinfo(r_url),
                            branch
                        );
                    }
                    let sync_ctx = sync_context(&local_project, &cfg);
                    let states = match engine.scan_project(
                        &local_project,
                        &root_template_dir,
                        Some(&sync_ctx),
                    ) {
                        Ok(states) => states,
                        Err(e) => {
                            eprintln!(
                                "  {} Status failed: could not compare the project with upstream: {e}",
                                "✗".red()
                            );
                            std::process::exit(EXIT_HARD_FAILURE);
                        }
                    };
                    let mut attention_count = 0;
                    for s in states {
                        attention_count += usize::from(status_needs_attention(&s.status));
                        match s.status {
                            sync::SyncStatus::InSync => {
                                println!(
                                    "  {} {}: In Sync",
                                    "✓".green(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::LocallyModified => {
                                let hint = locally_modified_hint(
                                    &root_template_dir,
                                    &s.relative_path,
                                    s.project_override,
                                );
                                println!(
                                    "  {} {}: Locally Modified ({hint})",
                                    "!".yellow(),
                                    s.relative_path.display()
                                );
                                if s.project_override {
                                    for route in override_route_lines(&s.relative_path, false) {
                                        println!("      {route}");
                                    }
                                }
                            }
                            sync::SyncStatus::UpstreamModified => {
                                println!(
                                    "  {} {}: Upstream Updated (ready to pull)",
                                    "↓".cyan(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::Merged => {
                                println!(
                                    "  {} {}: Merged Cleanly (3-way text merge ready to pull)",
                                    "⚡".magenta(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::Conflicted => {
                                println!(
                                    "  {} {}: Conflicted (requires manual resolution)",
                                    "✗".red(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::Overridden => {
                                println!(
                                    "  {} {}: Layered Override Active (*.local)",
                                    "ℹ".blue(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::LocalDeleted => {
                                let logic_template =
                                    logic_template(&root_template_dir, &s.relative_path);
                                let hint = match (push_boundary(&s.relative_path), logic_template) {
                                    // Push checks the mark before the boundary and logic gates.
                                    _ if s.project_override => {
                                        "project-only override, deletion not published".to_string()
                                    }
                                    (PushBoundary::Never, _) => {
                                        "local-only path, push never publishes it; restore it to clear".to_string()
                                    }
                                    (_, Some(template)) => format!(
                                        "push skips it: its template has logic; {}",
                                        deletion_logic_remedy(&root_template_dir, &template)
                                    ),
                                    (PushBoundary::Publishable, None) => {
                                        "push to propagate; push deletes the shared template, restore the file to keep it".to_string()
                                    }
                                    (PushBoundary::ForceOnly, None) => {
                                        "push with --force to propagate; that deletes the shared template, restore the file to keep it".to_string()
                                    }
                                };
                                println!(
                                    "  {} {}: Deleted locally ({hint})",
                                    "!".yellow(),
                                    s.relative_path.display()
                                );
                                if s.project_override {
                                    for route in override_route_lines(&s.relative_path, true) {
                                        println!("      {route}");
                                    }
                                }
                            }
                            sync::SyncStatus::UpstreamDeleted => {
                                println!(
                                    "  {} {}: Deleted upstream (pull to remove)",
                                    "↓".cyan(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::MissingUpstream => {
                                println!(
                                    "  {} {}: Missing upstream (this remote never had its template; pull keeps it, push never publishes it)",
                                    "ℹ".blue(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::BothDeleted => {
                                println!(
                                    "  {} {}: Deleted on both sides (pull to drop tracking)",
                                    "↓".cyan(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::Unmanaged => {
                                println!(
                                    "  {} {}: Unmanaged (no shared template; kept locally, never published)",
                                    "ℹ".blue(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::Absent => {
                                println!(
                                    "  {} {}: Not present locally or upstream (not tracked)",
                                    "ℹ".blue(),
                                    s.relative_path.display()
                                );
                            }
                            sync::SyncStatus::ConflictPending => {
                                println!(
                                    "  {} {}: Unresolved conflict (see {}.conflict; run eidetic sync resolve {})",
                                    "✗".red(),
                                    s.relative_path.display(),
                                    s.relative_path.display(),
                                    s.relative_path.display()
                                );
                            }
                        }
                    }
                    if attention_count > 0 {
                        eprintln!(
                            "  {} {attention_count} managed file(s) need attention; see the lines above",
                            "!".yellow()
                        );
                        std::process::exit(EXIT_DRIFT);
                    }
                }
                cli::SyncAction::Pull => {
                    let (root_template_dir, _remote_checkout_root, remote_cache) =
                        open_sync_templates(&engine, remote_url.as_deref(), &branch, &cache_dir);
                    // A remote's history must show a template's deletion before pull acts.
                    let engine = match &remote_cache {
                        Some(cache) => {
                            engine.with_deletion_history(cache.checkout_dir.clone(), &branch)
                        }
                        None => engine,
                    };
                    println!(
                        "{}",
                        "==> Pulling updates from central configuration store...".bold()
                    );
                    if let Some(ref r_url) = remote_url {
                        println!(
                            "  {} Remote Upstream: {} ({})",
                            "ℹ".blue(),
                            process::redact_userinfo(r_url),
                            branch
                        );
                    }
                    let sync_ctx = sync_context(&local_project, &cfg);
                    match engine.pull_updates(&local_project, &root_template_dir, &sync_ctx) {
                        sync::PullResult::Success(report) => {
                            if report.applied.is_empty()
                                && report.deleted.is_empty()
                                && report.conflicts.is_empty()
                                && report.converged.is_empty()
                            {
                                println!("  {} No pending upstream updates to apply.", "✓".green());
                            } else if !report.applied.is_empty() {
                                println!(
                                    "  {} Successfully pulled and materialized {} upstream update(s).",
                                    "✓".green(),
                                    report.applied.len()
                                );
                            }
                            for file in &report.cleared_overrides {
                                println!(
                                    "  {} {}: matches the shared template again; no longer a project-only override",
                                    "✓".green(),
                                    file.display()
                                );
                            }
                            for file in &report.deleted {
                                println!(
                                    "  {} Removed {} (deleted upstream)",
                                    "✓".green(),
                                    file.display()
                                );
                            }
                            for file in &report.missing_upstream {
                                println!(
                                    "  {} Kept {}: its template is missing from this remote, whose history never deleted it",
                                    "ℹ".blue(),
                                    file.display()
                                );
                            }
                            // A state that cannot be read leaves the advice as it was.
                            let pull_state = if report.locally_deleted_pending.is_empty() {
                                None
                            } else {
                                sync::ProjectState::load_from_dir(&local_project).ok()
                            };
                            for file in &report.locally_deleted_pending {
                                if pull_state
                                    .as_ref()
                                    .is_some_and(|state| state.is_project_override(file))
                                {
                                    println!(
                                        "  {} {}: deleted locally — a project-only override, deletion not published",
                                        "!".yellow(),
                                        file.display()
                                    );
                                    for route in override_route_lines(file, true) {
                                        println!("      {route}");
                                    }
                                    continue;
                                }
                                let logic = logic_template(&root_template_dir, file);
                                let advice = match push_boundary(file) {
                                    PushBoundary::Publishable | PushBoundary::ForceOnly
                                        if logic.is_some() =>
                                    {
                                        format!(
                                            "push skips it: its template has logic; {}",
                                            deletion_logic_remedy(
                                                &root_template_dir,
                                                logic.as_deref().unwrap_or(file)
                                            )
                                        )
                                    }
                                    PushBoundary::Publishable => "push to propagate".to_string(),
                                    PushBoundary::ForceOnly => {
                                        "push with --force to propagate".to_string()
                                    }
                                    PushBoundary::Never => format!(
                                        "a local-only path, push never publishes it; {}",
                                        boundary_restore_hint(&root_template_dir, file)
                                    ),
                                };
                                println!(
                                    "  {} {}: deleted locally — {advice}",
                                    "!".yellow(),
                                    file.display()
                                );
                            }
                            for file in &report.converged {
                                println!(
                                    "  {} {}: conflict resolved by convergence",
                                    "✓".green(),
                                    file.display()
                                );
                            }
                            for file in &report.conflicts {
                                eprintln!(
                                    "  {} {}: conflicting local and upstream changes; wrote {}.conflict",
                                    "✗".red(),
                                    file.display(),
                                    file.display()
                                );
                                eprintln!(
                                    "    resolve with: eidetic sync resolve {}",
                                    file.display()
                                );
                            }
                            if !report.conflicts.is_empty() {
                                std::process::exit(EXIT_DRIFT);
                            }
                        }
                        sync::PullResult::ScanFailed { reason } => {
                            eprintln!(
                                "  {} Pull failed: could not compare the project with upstream: {reason}",
                                "✗".red()
                            );
                            std::process::exit(EXIT_HARD_FAILURE);
                        }
                        sync::PullResult::IoFailed { path, reason } => {
                            eprintln!(
                                "  {} Pull failed due to I/O error on {}: {}",
                                "✗".red(),
                                path.display(),
                                reason
                            );
                            std::process::exit(EXIT_HARD_FAILURE);
                        }
                    }
                }
                cli::SyncAction::Push { force, pr: pr_flag } => {
                    // sync.auto_pr makes a plain push open a pull request, exactly as --pr
                    // does; folded in before the remote guard so it can never skip the
                    // refusal (D-21). There is no --no-pr flag.
                    let pr = pr_flag || cfg.sync.auto_pr;
                    if missing_proposal_remote(pr, remote_url.as_deref()) {
                        let config = names::in_use(
                            &local_project,
                            names::PROJECT_CONFIG,
                            names::LEGACY_PROJECT_CONFIG,
                        );
                        if pr_flag {
                            eprintln!(
                                "  {} sync push --pr requires a remote. Pass --remote or set sync.central_repo in {config}.",
                                "✗".red()
                            );
                        } else {
                            eprintln!(
                                "  {} sync push opens a pull request (sync.auto_pr = true in the effective config) and requires a remote. Pass --remote or set sync.central_repo in {config}.",
                                "✗".red()
                            );
                        }
                        std::process::exit(EXIT_HARD_FAILURE);
                    }
                    let (templates, _remote_checkout_root, remote_cache) =
                        open_push_templates(&engine, remote_url.as_deref(), &branch, &cache_dir);
                    let push_ctx = sync_context(&local_project, &cfg);
                    let push = |root_template_dir: &Path| {
                        // The same deletion check as status and pull, so push agrees with them.
                        let engine = match &remote_cache {
                            Some(cache) => {
                                engine.with_deletion_history(cache.checkout_dir.clone(), &branch)
                            }
                            None => engine,
                        };
                        println!("{}", "==> Running Sanitization Gate & Sync Push...".bold());

                        let typesafe = semantic::TypeSafeClient::new();
                        let typesafe_configured = typesafe.is_available();
                        let agent_rules = if typesafe_configured {
                            typesafe_push_approval(
                                &typesafe,
                                &engine,
                                &local_project,
                                root_template_dir,
                                &push_ctx,
                                force,
                            )
                        } else if force {
                            sync::AgentRules::Forced
                        } else {
                            sync::AgentRules::Withheld
                        };

                        let persist_immediately = remote_cache.is_none();
                        match engine.push_updates(
                            &local_project,
                            root_template_dir,
                            &push_ctx,
                            agent_rules,
                            persist_immediately,
                        ) {
                            sync::PushResult::Success {
                                synced_files,
                                staged_files,
                                updated_records,
                                deleted,
                                skipped_conflicts,
                                skipped_merged,
                                skipped_boundary,
                                skipped_changed,
                                skipped_templates,
                                skipped_missing_upstream,
                                skipped_overrides,
                                validated_blobs,
                            } => {
                                let completion = describe_push_completion(
                                    synced_files,
                                    &skipped_changed,
                                    !skipped_conflicts.is_empty()
                                        || !skipped_merged.is_empty()
                                        || !skipped_boundary.is_empty()
                                        || !skipped_templates.is_empty()
                                        || !skipped_overrides.is_empty(),
                                );
                                let agent_path = Path::new(TYPESAFE_AGENTS);
                                let agents_outcome =
                                    if deleted.iter().any(|path| path == agent_path) {
                                        AgentsOutcome::PublishedDeletion
                                    } else if updated_records
                                        .iter()
                                        .any(|(path, _, _)| path == agent_path)
                                    {
                                        AgentsOutcome::PublishedEdit
                                    } else if skipped_boundary.iter().any(|path| path == agent_path)
                                        && local_project.join(agent_path).symlink_metadata().is_ok()
                                    {
                                        AgentsOutcome::WithheldEdit
                                    } else {
                                        AgentsOutcome::Other
                                    };
                                if let Some(count) = completion.synchronized_files {
                                    println!(
                                        "  {} Sanitization gate passed: clean of secrets & parameters applied.",
                                        "✓".green()
                                    );
                                    println!(
                                        "  {} Successfully synchronized {} file(s) into upstream template store.",
                                        "✓".green(),
                                        count
                                    );
                                }
                                for file in &deleted {
                                    println!(
                                        "  {} Deleted upstream template for {}",
                                        "✓".green(),
                                        file.display()
                                    );
                                }
                                for file in &skipped_conflicts {
                                    eprintln!(
                                        "  {} {}: unresolved conflict, skipped (run eidetic sync resolve {})",
                                        "✗".red(),
                                        file.display(),
                                        file.display()
                                    );
                                }
                                for file in &skipped_merged {
                                    eprintln!(
                                        "  {} {}: merged with upstream changes, skipped (run eidetic sync pull first)",
                                        "✗".red(),
                                        file.display()
                                    );
                                }
                                for file in &skipped_boundary {
                                    let change =
                                        if local_project.join(file).symlink_metadata().is_ok() {
                                            "edited locally"
                                        } else {
                                            "deleted locally"
                                        };
                                    let reason = match push_boundary(file) {
                                    PushBoundary::ForceOnly => {
                                        "agent rules are published only with --force; skipped (re-run with --force)".to_string()
                                    }
                                    _ => format!(
                                        "but it is a local-only path that push never publishes; skipped ({})",
                                        boundary_restore_hint(root_template_dir, file)
                                    ),
                                };
                                    eprintln!(
                                        "  {} {}: {change}, {reason}",
                                        "✗".red(),
                                        file.display()
                                    );
                                }
                                for line in completion.stale_lines {
                                    eprintln!("  {} {line}", "✗".red());
                                }
                                for file in &skipped_overrides {
                                    eprintln!(
                                        "  {} {}: project-only override, not published",
                                        "!".yellow(),
                                        file.display()
                                    );
                                    let deleted =
                                        fs::symlink_metadata(local_project.join(file)).is_err();
                                    for route in override_route_lines(file, deleted) {
                                        eprintln!("      {route}");
                                    }
                                }
                                for file in &skipped_missing_upstream {
                                    println!(
                                        "  {} {}: its template is missing from this remote, so push never publishes it",
                                        "ℹ".blue(),
                                        file.display()
                                    );
                                }
                                for file in &skipped_templates {
                                    let template = sync::map_to_upstream(root_template_dir, file)
                                        .unwrap_or_else(|| file.clone());
                                    if fs::symlink_metadata(local_project.join(file)).is_err() {
                                        eprintln!(
                                            "  {} {}: upstream template {} contains template logic; deleting it would remove it for every project; skipped ({})",
                                            "✗".red(),
                                            file.display(),
                                            shared_template_path(root_template_dir, &template)
                                                .display(),
                                            deletion_logic_remedy(root_template_dir, &template)
                                        );
                                        continue;
                                    }
                                    eprintln!(
                                        "  {} {}: upstream template {} contains template logic that a push of the rendered file would erase; skipped ({})",
                                        "✗".red(),
                                        file.display(),
                                        shared_template_path(root_template_dir, &template)
                                            .display(),
                                        template_logic_remedy(file, root_template_dir, &template)
                                    );
                                }

                                if completion.synchronized_files.is_some()
                                    && let Some(ref cache) = remote_cache
                                {
                                    println!(
                                        "  {} Pushing synchronized templates to remote repository...",
                                        "==>".cyan()
                                    );
                                    match engine.push_to_remote(
                                        &cache.publish_target(&branch),
                                        pr,
                                        &staged_files,
                                        &validated_blobs,
                                    ) {
                                        Ok(msg) => {
                                            println!("  {} {msg}", "✓".green());
                                            if !pr
                                                && (!updated_records.is_empty()
                                                    || !deleted.is_empty())
                                            {
                                                let mut project_state =
                                                    match sync::ProjectState::load_from_dir(
                                                        &local_project,
                                                    ) {
                                                        Ok(state) => state,
                                                        Err(e) => {
                                                            eprintln!(
                                                                "  {} Failed to read sync state: {e}",
                                                                "✗".red()
                                                            );
                                                            std::process::exit(EXIT_HARD_FAILURE);
                                                        }
                                                    };
                                                for (rel, hash, content) in updated_records {
                                                    project_state.record_file(&rel, hash, content);
                                                }
                                                for rel in &deleted {
                                                    project_state.remove_file(rel);
                                                }
                                                if let Err(e) =
                                                    project_state.save_to_dir(&local_project)
                                                {
                                                    eprintln!(
                                                        "  {} The push finished, but the sync state could not be saved: {e}; run eidetic sync status before the next push",
                                                        "✗".red()
                                                    );
                                                    std::process::exit(EXIT_HARD_FAILURE);
                                                }
                                            } else if pr {
                                                println!(
                                                    "  {} Proposed changes pushed to branch. Canonical ancestor state preserves tracking '{}' until PR is merged.",
                                                    "ℹ".cyan(),
                                                    branch
                                                );
                                            }
                                        }
                                        Err(sync::PushRemoteError::Failed(err)) => {
                                            eprintln!(
                                                "  {} Failed to push to remote: {err}",
                                                "✗".red()
                                            );
                                            std::process::exit(EXIT_HARD_FAILURE);
                                        }
                                        // D-18: nothing was published and the cache commit
                                        // was undone; ancestors are not advanced.
                                        Err(sync::PushRemoteError::UpstreamMoved { branch }) => {
                                            eprintln!(
                                                "  {} Upstream branch {branch} moved since Eidetic fetched it; nothing was published.",
                                                "✗".red()
                                            );
                                            eprintln!("  upstream changed, run eidetic sync pull");
                                            std::process::exit(EXIT_DRIFT);
                                        }
                                    }
                                }
                                if let Some(line) = typesafe_after_push_line(
                                    agents_outcome,
                                    typesafe_configured,
                                    force,
                                    pr,
                                ) {
                                    eprintln!("{line}");
                                }
                                // Published what was eligible; skipped files still need the
                                // developer (D-10, D-17).
                                if completion.exit_code == Some(EXIT_DRIFT) {
                                    std::process::exit(EXIT_DRIFT);
                                }
                            }
                            sync::PushResult::SecretBlocked { path, reason } => {
                                eprintln!(
                                    "  {} Push rejected on {}: {}",
                                    "✗".red(),
                                    path.display(),
                                    reason
                                );
                                std::process::exit(EXIT_DRIFT);
                            }
                            sync::PushResult::ReversibilityBlocked { path, reason } => {
                                let path = path.display();
                                eprintln!("  {} Push rejected on {path}: {reason}", "✗".red());
                                std::process::exit(EXIT_DRIFT);
                            }
                            sync::PushResult::ScanFailed { reason } => {
                                eprintln!(
                                    "  {} Push failed: could not compare the project with upstream: {reason}",
                                    "✗".red()
                                );
                                std::process::exit(EXIT_HARD_FAILURE);
                            }
                            sync::PushResult::IoFailed { path, reason } => {
                                eprintln!(
                                    "  {} Push failed due to I/O error on {}: {}",
                                    "✗".red(),
                                    path.display(),
                                    reason
                                );
                                std::process::exit(EXIT_HARD_FAILURE);
                            }
                            sync::PushResult::GitRemoteFailed { reason } => {
                                eprintln!("  {} Remote sync failed: {}", "✗".red(), reason);
                                std::process::exit(EXIT_HARD_FAILURE);
                            }
                        }
                    };
                    if remote_url.is_none() {
                        if let Err(reason) = sync::with_local_template_push(&templates, push) {
                            eprintln!(
                                "  {} Could not acquire local template push lock: {reason}",
                                "✗".red()
                            );
                            std::process::exit(EXIT_HARD_FAILURE);
                        }
                    } else {
                        push(&templates);
                    }
                }
            }
        }
    }
}

const TYPESAFE_AGENTS: &str = sync::AGENT_RULE_PATH;

struct PushCompletion {
    synchronized_files: Option<usize>,
    stale_lines: Vec<String>,
    exit_code: Option<i32>,
}

fn describe_push_completion(
    synced_files: usize,
    skipped_changed: &[PathBuf],
    other_skips: bool,
) -> PushCompletion {
    PushCompletion {
        synchronized_files: (synced_files != 0 || skipped_changed.is_empty())
            .then_some(synced_files),
        stale_lines: skipped_changed
            .iter()
            .map(|file| {
                format!(
                    "{}: changed after the TypeSafe check; skipped (re-run eidetic sync push)",
                    file.display()
                )
            })
            .collect(),
        exit_code: (!skipped_changed.is_empty() || other_skips).then_some(EXIT_DRIFT),
    }
}

/// Returns the first publication gate that makes this path ineligible for TypeSafe.
fn typesafe_send_refusal(
    rel: &Path,
    status: &sync::SyncStatus,
    template_has_logic: bool,
) -> Option<String> {
    if matches!(push_boundary(rel), PushBoundary::Never) {
        return Some(format!("{} is a local-only path", rel.display()));
    }
    let path = rel.display();
    match status {
        sync::SyncStatus::Overridden => Some(format!("{path} is overridden by a local override")),
        sync::SyncStatus::LocallyModified | sync::SyncStatus::LocalDeleted
            if template_has_logic =>
        {
            Some(format!(
                "the upstream template of {path} has template logic, which push never overwrites or deletes"
            ))
        }
        sync::SyncStatus::LocalDeleted => Some(format!(
            "{path} is deleted locally; a deletion is never sent"
        )),
        sync::SyncStatus::LocallyModified => None,
        _ => Some(format!("{path} is not a publish candidate ({status:?})")),
    }
}

/// The render context every sync action builds (D-06): the host roots, the canonical
/// project directory name, the D-23 type chain with no CLI type, and the effective
/// config's vars. Status, pull, push and the TypeSafe approval all call it, so they
/// cannot drift apart.
fn sync_context(project: &Path, cfg: &manifest::EideticManifest) -> template::TemplateContext {
    template::TemplateContext::build(
        project,
        &template::ContextRoots::from_host(),
        &template::project_name_for(project),
        &template::resolve_project_type(
            None,
            template::recorded_project_type(project).as_deref(),
            cfg.matrix.project.project_type,
            project,
        ),
        cfg.vars.clone(),
    )
}

fn typesafe_push_approval(
    typesafe: &semantic::TypeSafeClient,
    engine: &sync::SyncEngine,
    local_project: &Path,
    root_template_dir: &Path,
    ctx: &template::TemplateContext,
    force: bool,
) -> sync::AgentRules {
    let fallback = if force {
        sync::AgentRules::Forced
    } else {
        sync::AgentRules::Withheld
    };
    let rel = Path::new(TYPESAFE_AGENTS);
    // An excluded agent-rule file is never scanned or published, so nothing is sent.
    if engine.excludes(rel) {
        return fallback;
    }
    // A project-only override is never published, so nothing is sent and neither a
    // verdict nor a secret finding in it can stop the push (D-28, WR-03). An unreadable
    // state cannot tell whether the file is an override, so nothing is sent either.
    match sync::ProjectState::load_from_dir(local_project) {
        Err(e) => {
            eprintln!(
                "  {} TypeSafe check skipped: could not read {}: {e}",
                "!".yellow(),
                names::in_use(local_project, names::STATE_FILE, names::LEGACY_STATE_FILE)
            );
            return fallback;
        }
        Ok(state) if state.is_project_override(rel) => {
            println!(
                "  {} TypeSafe check not needed: {TYPESAFE_AGENTS} is a project-only override; push never publishes it",
                "ℹ".blue()
            );
            return fallback;
        }
        Ok(_) => {}
    }
    let candidate_rules = local_project.join(rel);
    let Some(upstream_rules) = sync::map_to_upstream(root_template_dir, rel) else {
        return fallback;
    };
    let safe_paths = sync::refuse_symlink_under(local_project, &candidate_rules)
        .and_then(|()| sync::refuse_symlink_under(root_template_dir, &upstream_rules));
    if let Err(error) = safe_paths {
        println!(
            "  {} TypeSafe semantic evaluation skipped: {error}",
            "!".yellow()
        );
        return fallback;
    }

    let snapshot = match engine.scan_agent_rule_snapshot(local_project, root_template_dir, ctx) {
        Ok(snapshot) => snapshot,
        Err(error) => {
            eprintln!(
                "  {} TypeSafe check skipped: could not classify {TYPESAFE_AGENTS}: {error}",
                "!".yellow()
            );
            return fallback;
        }
    };
    let Ok(publish_path) = snapshot.template_path.strip_prefix(root_template_dir) else {
        eprintln!(
            "{}",
            typesafe_not_authorised_line(
                "the upstream agent-rule template is outside the template root; nothing was sent",
                force,
            )
        );
        return fallback;
    };
    approve_typesafe_rules(
        typesafe,
        engine,
        &snapshot,
        &candidate_rules,
        publish_path,
        (&ctx.user_home, &ctx.xdg_config),
        fallback,
    )
}

#[derive(Clone, Copy, Debug)]
enum AgentsOutcome {
    PublishedEdit,
    PublishedDeletion,
    WithheldEdit,
    Other,
}

fn typesafe_after_push_line(
    outcome: AgentsOutcome,
    key_set: bool,
    force: bool,
    pr: bool,
) -> Option<String> {
    match (outcome, key_set, force, pr) {
        (AgentsOutcome::WithheldEdit, false, false, _) => Some(typesafe_not_authorised_line(
            "TYPESAFE_API_KEY is not set; nothing was sent",
            false,
        )),
        (AgentsOutcome::PublishedEdit, false, true, false) => Some(format!(
            "  {} TypeSafe check not run: TYPESAFE_API_KEY is not set; {TYPESAFE_AGENTS} was published under --force without one",
            "!".yellow()
        )),
        (AgentsOutcome::PublishedDeletion, _, true, false) => Some(format!(
            "  {} {TYPESAFE_AGENTS}: the local deletion was published under --force; no TypeSafe check covers a deletion",
            "!".yellow()
        )),
        _ => None,
    }
}

enum ScannedRuleRequest<'a, F> {
    NotNeeded(String),
    Refused(String),
    LocalFinding(F),
    OriginalFinding(F),
    Evaluated {
        verdict: Result<semantic::SemanticDriftVerdict, String>,
        original: &'a [u8],
        local: &'a [u8],
        published: String,
    },
}

fn evaluate_captured_rule_versions<'a, F>(
    engine: &sync::SyncEngine,
    snapshot: &'a sync::AgentRuleSnapshot,
    publish_path: &Path,
    (user_home, xdg_config): (&str, &str),
    mut scan_bytes: impl FnMut(&[u8], &Path) -> Option<F>,
    evaluate: impl FnOnce(&str, &str) -> Result<semantic::SemanticDriftVerdict, String>,
) -> ScannedRuleRequest<'a, F> {
    let has_logic = snapshot
        .original
        .as_deref()
        .is_some_and(|bytes| sync::template_bytes_have_logic(&snapshot.template_path, bytes));
    if let Some(reason) =
        typesafe_send_refusal(Path::new(TYPESAFE_AGENTS), &snapshot.status, has_logic)
    {
        return ScannedRuleRequest::NotNeeded(reason);
    }
    if let Some(reason) = sanitizer::unparameterizable_root(user_home, xdg_config) {
        return ScannedRuleRequest::Refused(format!(
            "{reason}, so its paths would reach the TypeSafe API; nothing was sent"
        ));
    }

    let Some(local) = snapshot.local.as_deref() else {
        return ScannedRuleRequest::Refused(format!(
            "{TYPESAFE_AGENTS} does not exist; nothing was sent"
        ));
    };
    let Ok(local_text) = std::str::from_utf8(local) else {
        return ScannedRuleRequest::Refused(format!(
            "{TYPESAFE_AGENTS} is not UTF-8 text; nothing was sent"
        ));
    };
    let Some(original) = snapshot.original.as_deref() else {
        return ScannedRuleRequest::Refused(format!(
            "the upstream template {} does not exist; nothing was sent",
            snapshot.template_path.display()
        ));
    };
    let Ok(original_text) = std::str::from_utf8(original) else {
        return ScannedRuleRequest::Refused(format!(
            "the upstream template {} is not UTF-8 text; nothing was sent",
            snapshot.template_path.display()
        ));
    };
    let published = engine.publish_snapshot_text(local_text, original_text, user_home, xdg_config);
    let original_sent =
        engine.publish_snapshot_text(original_text, original_text, user_home, xdg_config);
    for bytes in [local, published.as_bytes()] {
        if let Some(finding) = scan_bytes(bytes, publish_path) {
            return ScannedRuleRequest::LocalFinding(finding);
        }
    }
    for bytes in [original, original_sent.as_bytes()] {
        if let Some(finding) = scan_bytes(bytes, publish_path) {
            return ScannedRuleRequest::OriginalFinding(finding);
        }
    }
    ScannedRuleRequest::Evaluated {
        verdict: evaluate(&original_sent, &published),
        original,
        local,
        published,
    }
}

fn approve_typesafe_rules(
    typesafe: &semantic::TypeSafeClient,
    engine: &sync::SyncEngine,
    snapshot: &sync::AgentRuleSnapshot,
    candidate_rules: &Path,
    publish_path: &Path,
    roots: (&str, &str),
    fallback: sync::AgentRules,
) -> sync::AgentRules {
    let force = matches!(fallback, sync::AgentRules::Forced);
    let sanitizer = sanitizer::Sanitizer::new();
    let (verdict, original, local, published) = match evaluate_captured_rule_versions(
        engine,
        snapshot,
        publish_path,
        roots,
        |bytes, path| sanitizer.scan_bytes(bytes, path),
        |original, candidate| typesafe.evaluate_drift("AGENTS.md", original, candidate),
    ) {
        ScannedRuleRequest::NotNeeded(reason) => {
            println!("  {} TypeSafe check not needed: {reason}", "ℹ".blue());
            return fallback;
        }
        ScannedRuleRequest::Refused(reason) => {
            eprintln!("{}", typesafe_not_authorised_line(&reason, force));
            return fallback;
        }
        ScannedRuleRequest::LocalFinding(finding) => {
            eprintln!(
                "  {} Security Gate: Secret detected in {} before API transmission: {}",
                "✗".red(),
                candidate_rules.display(),
                finding.reason()
            );
            std::process::exit(EXIT_DRIFT);
        }
        ScannedRuleRequest::OriginalFinding(finding) => {
            let reason = format!(
                "the upstream template {} holds a secret ({}); nothing was sent",
                snapshot.template_path.display(),
                finding.reason()
            );
            eprintln!("{}", typesafe_not_authorised_line(&reason, force));
            return fallback;
        }
        ScannedRuleRequest::Evaluated {
            verdict,
            original,
            local,
            published,
        } => (verdict, original, local, published),
    };

    match verdict {
        Ok(semantic::SemanticDriftVerdict::PolicyShift) if !force => {
            eprintln!(
                "  {} TypeSafe Verdict: [policy_shift] Staged rule modification alters or weakens core governance policies.",
                "✗".red()
            );
            eprintln!("     Use --force to override if this policy change is intentional.");
            std::process::exit(EXIT_DRIFT);
        }
        Ok(semantic::SemanticDriftVerdict::PolicyShift) => {
            println!(
                "  {} TypeSafe Warning: [policy_shift] Overriding policy change due to --force flag.",
                "!".yellow()
            );
            fallback
        }
        Ok(semantic::SemanticDriftVerdict::ProjectException) => {
            eprintln!(
                "{}",
                typesafe_not_authorised_line(
                    "verdict project_exception does not authorise agent rules",
                    force
                )
            );
            fallback
        }
        Ok(semantic::SemanticDriftVerdict::BenignRephrase) => {
            println!(
                "  {} TypeSafe Verdict: [benign_rephrase] Clear phrasing / stylistic refinement.",
                "✓".green()
            );
            if force {
                fallback
            } else {
                sync::AgentRules::authorise(original, local, published.as_bytes())
            }
        }
        Ok(semantic::SemanticDriftVerdict::Uncertain(reason)) | Err(reason) => {
            eprintln!("{}", typesafe_not_authorised_line(&reason, force));
            fallback
        }
    }
}

/// How the private publish boundary treats a managed path in `eidetic sync push`.
enum PushBoundary {
    /// Push publishes it.
    Publishable,
    /// Push publishes it only with `--force` (agent rules).
    ForceOnly,
    /// Push never publishes it (`scratch/` and other local-only paths).
    Never,
}

fn push_boundary(path: &Path) -> PushBoundary {
    let sanitizer = sanitizer::Sanitizer::new();
    if !sanitizer.is_local_only_path(path, false) {
        PushBoundary::Publishable
    } else if !sanitizer.is_local_only_path(path, true) {
        PushBoundary::ForceOnly
    } else {
        PushBoundary::Never
    }
}

/// Status hint for a locally modified `file`, in the order `eidetic sync push` checks it:
/// a project-only override first (D-13, D-28), then a local-only path, then the
/// template-logic gate (CR-02), which `--force` cannot clear, then the `--force`
/// requirement for agent rules.
fn locally_modified_hint(template_root: &Path, file: &Path, project_override: bool) -> String {
    if project_override {
        return "project-only override, not published".to_string();
    }
    let boundary = push_boundary(file);
    if matches!(boundary, PushBoundary::Never) {
        return "local-only path, never pushed".to_string();
    }
    if let Some(template) = sync::map_to_upstream(template_root, file) {
        match sync::template_has_logic(&template) {
            Ok(true) => {
                return format!(
                    "push skips it: its template has logic; {}",
                    template_logic_remedy(file, template_root, &template)
                );
            }
            Err(reason) => return format!("push cannot check its template: {reason}"),
            Ok(false) => {}
        }
    }
    match boundary {
        PushBoundary::ForceOnly => "push with --force to publish".to_string(),
        _ => "ready to push".to_string(),
    }
}

/// Where a local edit of `file` can go when push skips it because its upstream
/// `template` has template logic.
/// The upstream template of `file` when it has template logic, which push never deletes.
fn logic_template(template_root: &Path, file: &Path) -> Option<PathBuf> {
    sync::map_to_upstream(template_root, file)
        .filter(|template| sync::template_has_logic(template).unwrap_or(false))
}

/// What to do about a local deletion that push skips because the template has logic.
fn deletion_logic_remedy(template_root: &Path, template: &Path) -> String {
    format!(
        "restore the file to keep it; to remove it for every project, delete {} from the shared templates",
        shared_template_path(template_root, template).display()
    )
}

/// `template` as a path in the shared templates (`projects/...`), not the local or cache
/// copy the engine reads it from.
fn shared_template_path<'a>(template_root: &Path, template: &'a Path) -> &'a Path {
    template.strip_prefix(template_root).unwrap_or(template)
}

fn template_logic_remedy(file: &Path, template_root: &Path, template: &Path) -> String {
    let local = sync::local_override_path(file);
    let project_only = if file == Path::new("mise.toml") {
        format!(
            "move the change into {}, which mise loads over mise.toml",
            local.display()
        )
    } else {
        format!(
            "keep it as a layered override by creating {}",
            local.display()
        )
    };
    format!(
        "for this project only, {project_only}; for every project, edit {} in the shared templates",
        shared_template_path(template_root, template).display()
    )
}

/// Managed files in `rels` that `state` tracks with an ancestor record and no open
/// conflict but that are absent locally (read like `scan_project` does): sync reads
/// each as deleted locally, and init leaves it deleted (D-15).
fn missing_tracked_files(
    project: &Path,
    state: &sync::ProjectState,
    rels: &[PathBuf],
) -> Vec<PathBuf> {
    rels.iter()
        .filter(|rel| state.get_ancestor_hash(rel).is_some() && state.conflict(rel).is_none())
        .filter(|rel| {
            matches!(
                fs::metadata(project.join(rel)),
                Err(e) if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                )
            )
        })
        .cloned()
        .collect()
}

/// Whether init renders `template` (below `root`) by [`template::should_render`]. Its
/// text counts as empty when it is not readable UTF-8 or is a symlink under `root`, so
/// an unreadable `.jinja` template still counts as rendered.
fn renders_template(root: Option<&Path>, template: &Path) -> bool {
    let text = root
        .and_then(|root| sync::refuse_symlink_under(root, template).ok())
        .and_then(|()| fs::read(template).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    template::should_render(template, &text)
}

/// Warns that init left the tracked file `rel` missing, what `eidetic sync push` will do
/// with its shared template, and how to restore the file.
fn print_missing_tracked_warning(
    template_root: Option<&Path>,
    rel: &Path,
    status: Option<&sync::SyncStatus>,
) {
    let template = template_root.and_then(|root| sync::map_to_upstream(root, rel));
    if status == Some(&sync::SyncStatus::BothDeleted) {
        println!(
            "  {} {} is tracked but missing; init does not recreate it, and its shared template is deleted too, so eidetic sync push deletes nothing and eidetic sync pull stops tracking it",
            "!".yellow(),
            rel.display()
        );
        println!(
            "    To keep it in this project only, run eidetic sync pull first, then restore it (git restore {} if it is committed)",
            rel.display()
        );
        return;
    }
    let has_logic = template_root
        .and_then(|root| logic_template(root, rel))
        .is_some();
    let consequence = match push_boundary(rel) {
        _ if status == Some(&sync::SyncStatus::Conflicted) => {
            "its shared template changed since it was recorded, so eidetic sync push skips it as a conflict and eidetic sync pull records the conflict"
        }
        PushBoundary::Publishable | PushBoundary::ForceOnly if has_logic => {
            "eidetic sync push skips the deletion because its shared template has logic"
        }
        PushBoundary::Publishable => "a plain eidetic sync push will delete its shared template",
        PushBoundary::ForceOnly => {
            "a plain eidetic sync push refuses the deletion, but eidetic sync push --force will delete its shared template"
        }
        PushBoundary::Never => "eidetic sync push never publishes this path",
    };
    println!(
        "  {} {} is tracked but missing; init does not recreate it, and {consequence}",
        "!".yellow(),
        rel.display()
    );
    let recovery = match (push_boundary(rel), template) {
        (PushBoundary::Never, Some(template)) => {
            format!("Restore it from {} to clear this", template.display())
        }
        (PushBoundary::Never, None) => "Restore it locally to clear this".to_string(),
        (_, Some(template)) if renders_template(template_root, &template) => {
            format!(
                "To keep it, restore it before pushing (git restore {} if it is committed; init does not re-render its template {} while it is tracked), then check eidetic sync status",
                rel.display(),
                template.display()
            )
        }
        (_, Some(template)) => format!(
            "To keep it, restore it before pushing (git restore {} if it is committed, or copy {}), then check eidetic sync status",
            rel.display(),
            template.display()
        ),
        (_, None) => format!(
            "To keep it, restore it before pushing (git restore {} if it is committed), then check eidetic sync status",
            rel.display()
        ),
    };
    println!("    {recovery}");
}

/// How to clear a local change push will never publish: restore the file to the
/// upstream template, which neither pull (D-15) nor push does for a local deletion.
fn boundary_restore_hint(template_root: &Path, file: &Path) -> String {
    match sync::map_to_upstream(template_root, file) {
        Some(template) => format!(
            "restore it from the upstream template {} to clear this",
            template.display()
        ),
        None => "restore it locally to clear this".to_string(),
    }
}

/// Template root for a sync action: the cached checkout of `remote_url` (with its
/// checkout root and the [`sync::RemoteCache`], whose lock the caller holds for the
/// whole action and whose fetched head a direct push must build on), or the local
/// templates directory. Exits with [`EXIT_HARD_FAILURE`] when the remote cannot be
/// synchronized.
/// The directory holding the global config layer `<dir>/eidetic/config.toml`:
/// `BaseDirs::config_dir` (`XDG_CONFIG_HOME` when absolute, else `$HOME/.config`),
/// falling back to `<home>/.config`.
fn user_config_dir() -> PathBuf {
    match directories::BaseDirs::new() {
        Some(base_dirs) => base_dirs.config_dir().to_path_buf(),
        None => {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string())).join(".config")
        }
    }
}

/// The cache directory holding remote template checkouts: `BaseDirs::cache_dir`
/// (`XDG_CACHE_HOME` when absolute, else `$HOME/.cache`) joined with `eidetic`, falling
/// back to `<home>/.cache/eidetic`. Init and sync share it, and with it the cache lock.
fn eidetic_cache_dir() -> PathBuf {
    let base_dirs = directories::BaseDirs::new();
    let user_home = base_dirs
        .as_ref()
        .map(|b| b.home_dir().to_string_lossy().to_string())
        .unwrap_or_else(|| std::env::var("HOME").unwrap_or_else(|_| ".".to_string()));
    base_dirs
        .as_ref()
        .map(|b| b.cache_dir().join("eidetic"))
        .unwrap_or_else(|| PathBuf::from(format!("{user_home}/.cache/eidetic")))
}

/// The template root for a sync action, or init with `central_repo` set: the remote's
/// cached checkout when `remote_url` is set, else the local templates directory. The
/// [`sync::RemoteCache`] holds the cache lock; keep it for the whole action. An error
/// names the remote with its userinfo redacted.
fn try_open_sync_templates(
    engine: &sync::SyncEngine,
    remote_url: Option<&str>,
    branch: &str,
    cache_dir: &Path,
) -> Result<(PathBuf, Option<PathBuf>, Option<sync::RemoteCache>), String> {
    let Some(r_url) = remote_url else {
        // Without templates every managed file would read as deleted upstream.
        let Some(templates) = find_templates_dir() else {
            return Err(
                "No eidetic templates directory found; pass --remote or set central_repo"
                    .to_string(),
            );
        };
        return Ok((templates, None, None));
    };
    match engine.ensure_remote_repo(r_url, branch, cache_dir) {
        Ok(cache) => {
            let tmpl_dir = cache.templates_dir.clone();
            let checkout_dir = cache.checkout_dir.clone();
            Ok((tmpl_dir, Some(checkout_dir), Some(cache)))
        }
        Err(e) => Err(format!(
            "Failed to sync with remote {}: {}",
            process::redact_userinfo(r_url),
            e
        )),
    }
}

/// [`try_open_sync_templates`] for sync status and pull: an error is printed and exits
/// with [`EXIT_HARD_FAILURE`].
fn open_sync_templates(
    engine: &sync::SyncEngine,
    remote_url: Option<&str>,
    branch: &str,
    cache_dir: &Path,
) -> (PathBuf, Option<PathBuf>, Option<sync::RemoteCache>) {
    match try_open_sync_templates(engine, remote_url, branch, cache_dir) {
        Ok(opened) => opened,
        Err(e) => {
            eprintln!("  {} {e}", "✗".red());
            std::process::exit(EXIT_HARD_FAILURE);
        }
    }
}

/// [`open_sync_templates`] for `eidetic sync push`: a remote is opened through
/// [`sync::SyncEngine::ensure_remote_repo_for_push`], so the fetched head the push builds
/// on is the commit the remote reports. A remote that moved during the fetch exits with
/// [`EXIT_DRIFT`] and the pull-first line; any other failure exits with
/// [`EXIT_HARD_FAILURE`]. Without a remote this is [`open_sync_templates`].
fn open_push_templates(
    engine: &sync::SyncEngine,
    remote_url: Option<&str>,
    branch: &str,
    cache_dir: &Path,
) -> (PathBuf, Option<PathBuf>, Option<sync::RemoteCache>) {
    let Some(r_url) = remote_url else {
        return open_sync_templates(engine, remote_url, branch, cache_dir);
    };
    match engine.ensure_remote_repo_for_push(r_url, branch, cache_dir) {
        Ok(cache) => {
            let tmpl_dir = cache.templates_dir.clone();
            let checkout_dir = cache.checkout_dir.clone();
            (tmpl_dir, Some(checkout_dir), Some(cache))
        }
        Err(sync::PushRemoteError::UpstreamMoved { branch }) => {
            eprintln!(
                "  {} Upstream branch {branch} moved since Eidetic fetched it; nothing was published.",
                "✗".red()
            );
            eprintln!("  upstream changed, run eidetic sync pull");
            std::process::exit(EXIT_DRIFT);
        }
        Err(sync::PushRemoteError::Failed(e)) => {
            eprintln!(
                "  {} Failed to sync with remote {}: {}",
                "✗".red(),
                process::redact_userinfo(r_url),
                e
            );
            std::process::exit(EXIT_HARD_FAILURE);
        }
    }
}

/// `eidetic sync resolve <file>`: prints what the resolution means, or the error to stderr
/// with exit [`EXIT_HARD_FAILURE`].
fn run_sync_resolve(engine: &sync::SyncEngine, local_project: &Path, file: &Path) {
    match engine.resolve_conflict(local_project, file) {
        Ok(outcome) => {
            let meaning = match outcome {
                // A marked file stays out of the store: no publish suggestion, which in a
                // stale clone would publish older bytes over the template (D-27).
                sync::ResolveOutcome::KeptLocal
                    if sync::ProjectState::load_from_dir(local_project)
                        .is_ok_and(|state| state.is_project_override(file)) =>
                {
                    "kept locally; it stays a project-only override, so push never publishes it"
                }
                sync::ResolveOutcome::KeptLocal => {
                    "local content will be published on the next push"
                }
                sync::ResolveOutcome::AcceptedLocalDeletion => {
                    "the next push deletes the upstream template if it still exists"
                }
                sync::ResolveOutcome::KeptUnmanaged => {
                    "kept as an unmanaged file; it will not be republished"
                }
                sync::ResolveOutcome::DroppedDeleted => "deletion accepted; tracking removed",
            };
            println!("  {} Resolved {}: {meaning}", "✓".green(), file.display());
        }
        Err(e) => {
            eprintln!("  {} {e}", "✗".red());
            std::process::exit(EXIT_HARD_FAILURE);
        }
    }
}

/// `eidetic sync resolve <file> --project-only` (`project_only`) or `--publish`: prints what
/// changed, or the error to stderr with exit [`EXIT_HARD_FAILURE`] (D-27). Offline.
fn run_sync_mark(engine: &sync::SyncEngine, local_project: &Path, file: &Path, project_only: bool) {
    let shown = file.display();
    let outcome = engine.set_project_override(local_project, file, project_only);
    match outcome {
        Ok(sync::OverrideMark::Marked { unchanged_locally }) => {
            println!(
                "  {} Marked {shown} as a project-only override: push never publishes it (eidetic sync resolve {shown} --publish makes your version publishable again)",
                "✓".green()
            );
            if unchanged_locally {
                println!(
                    "  {} {shown} has no local change, so the next eidetic sync pull clears this mark, and so does a re-run of eidetic init while the file matches the shared template",
                    "ℹ".blue()
                );
            }
        }
        Ok(sync::OverrideMark::AlreadyMarked) => {
            println!(
                "  {} {shown} is already a project-only override",
                "✓".green()
            );
        }
        Ok(sync::OverrideMark::Unmarked) => {
            println!(
                "  {} {shown} is publishable again: the next eidetic sync push publishes your local version over the shared template",
                "✓".green()
            );
        }
        Ok(sync::OverrideMark::NotMarked) => {
            println!(
                "  {} {shown} is not a project-only override; nothing to change",
                "✓".green()
            );
        }
        Err(e) => {
            eprintln!("  {} {e}", "✗".red());
            std::process::exit(EXIT_HARD_FAILURE);
        }
    }
    // The mark never touches an open conflict; say it is still there.
    if matches!(
        outcome,
        Ok(sync::OverrideMark::Marked { .. } | sync::OverrideMark::AlreadyMarked)
    ) && sync::ProjectState::load_from_dir(local_project)
        .is_ok_and(|state| state.conflict(file).is_some())
    {
        println!(
            "  {} {shown} still has an open conflict; run eidetic sync resolve {shown} to resolve it",
            "!".yellow()
        );
    }
}

/// `eidetic sync resolve <file> --take-template`: replaces the file with the shared render
/// from `template_root` and prints what happened, or the error to stderr with exit
/// [`EXIT_HARD_FAILURE`] (D-27).
fn run_sync_take_template(
    engine: &sync::SyncEngine,
    local_project: &Path,
    template_root: &Path,
    file: &Path,
    ctx: &template::TemplateContext,
) {
    // One UTC stamp, as init builds it, for the backup name (D-08).
    let backup_stamp = init::utc_backup_stamp(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs()),
    );
    let shown = file.display();
    match engine.take_template(local_project, template_root, file, ctx, &backup_stamp) {
        Ok(taken) => {
            if taken.already_matched {
                println!(
                    "  {} {shown} already matches the shared template",
                    "✓".green()
                );
            } else if taken.restored {
                println!(
                    "  {} Restored {shown} from the shared template",
                    "✓".green()
                );
            } else if let Some(backup) = &taken.backup {
                println!(
                    "  {} Replaced {shown} with the shared template; your version is saved as {}",
                    "✓".green(),
                    backup.display()
                );
            } else {
                println!(
                    "  {} Replaced {shown} with the shared template",
                    "✓".green()
                );
            }
            if taken.was_override {
                println!(
                    "  {} {shown} is no longer a project-only override",
                    "✓".green()
                );
            }
        }
        Err(e) => {
            eprintln!("  {} {e}", "✗".red());
            std::process::exit(EXIT_HARD_FAILURE);
        }
    }
}

/// The two ways out of a project-only override, the shared template first (D-27;
/// orchestrator decision 2026-12-12): any clone can take the template alone, while
/// `--publish` puts the local version (or its deletion) over it. `deleted`: the file is
/// absent locally.
fn override_route_lines(file: &Path, deleted: bool) -> [String; 2] {
    let shown = file.display();
    if deleted {
        [
            format!(
                "to restore it from the shared template: eidetic sync resolve {shown} --take-template"
            ),
            format!(
                "to delete the shared template as well: eidetic sync resolve {shown} --publish"
            ),
        ]
    } else {
        [
            format!("to take the shared template: eidetic sync resolve {shown} --take-template"),
            format!("to publish your version over it: eidetic sync resolve {shown} --publish"),
        ]
    }
}

/// An eidetic template tree, as opposed to a project's own `templates/` (Django, Flask, Helm).
fn is_eidetic_templates(dir: &Path) -> bool {
    dir.join("projects/generic").is_dir()
}

fn find_templates_dir() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok();
    let base_dirs = directories::BaseDirs::new();
    first_eidetic_templates(template_candidates(
        executable.as_deref().and_then(Path::parent),
        base_dirs.as_ref().map(directories::BaseDirs::data_dir),
    ))
}

/// Where templates can be, in search order. Every place with the new name comes before any
/// with the old one, so that an old installation cannot hide a new one.
fn template_candidates(executable_dir: Option<&Path>, data_dir: Option<&Path>) -> Vec<PathBuf> {
    let mut candidates = vec![PathBuf::from("templates")];
    if let Some(manifest_dir) = option_env!("CARGO_MANIFEST_DIR") {
        candidates.push(Path::new(manifest_dir).join("templates"));
    }
    if let Some(dir) = executable_dir {
        candidates.extend(["../../templates", "../templates"].map(|rel| dir.join(rel)));
    }
    for (share, data) in names::SHARE_TEMPLATES
        .into_iter()
        .zip(names::DATA_TEMPLATES)
    {
        candidates.extend(executable_dir.map(|dir| dir.join(share)));
        candidates.extend(data_dir.map(|dir| dir.join(data)));
    }
    candidates
}

/// The first candidate that is an eidetic template tree. `None` when there is none, which
/// init and sync refuse rather than read every managed file as deleted upstream.
fn first_eidetic_templates(candidates: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    candidates
        .into_iter()
        .find(|candidate| is_eidetic_templates(candidate))
}

/// The template `src` (below `root`) rendered with `ctx`, `None` when it does not exist.
fn rendered_template(
    renderer: &template::TemplateRenderer,
    root: &Path,
    src: &Path,
    ctx: &template::TemplateContext,
) -> Result<Option<String>, String> {
    sync::refuse_symlink_under(root, src)?;
    if !src.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(src)
        .map_err(|e| format!("Failed to read template {}: {e}", src.display()))?;
    renderer
        .render_str_checked(&content, ctx)
        .map(Some)
        .map_err(|failure| render_failure_message(root, src, &failure))
}

/// `cannot render shared template <projects/...>: <category> at line <n>[ (variable)]`:
/// the shared path, never the local or cache copy, and never the engine's detail text,
/// which quotes template source (D-16).
fn render_failure_message(
    template_root: &Path,
    template: &Path,
    failure: &template::RenderFailure,
) -> String {
    format!(
        "cannot render shared template {}: {}",
        shared_template_path(template_root, template).display(),
        failure.describe()
    )
}

/// What init would have written for the managed file `rel` from its template under
/// `template_root` (rendered whenever [`template::should_render`] holds, as
/// init writes it); `None` without a template.
fn kept_ancestor(
    renderer: &template::TemplateRenderer,
    template_root: Option<&Path>,
    rel: &Path,
    ctx: &template::TemplateContext,
) -> Result<Option<Vec<u8>>, String> {
    let Some(root) = template_root else {
        return Ok(None);
    };
    let Some(src) = sync::map_to_upstream(root, rel) else {
        return Ok(None);
    };
    sync::refuse_symlink_under(root, &src)?;
    let bytes = match fs::read(&src) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("Failed to read template {}: {e}", src.display())),
    };
    match std::str::from_utf8(&bytes) {
        Ok(text) if template::should_render(&src, text) => renderer
            .render_str_checked(text, ctx)
            .map(|rendered| Some(rendered.into_bytes()))
            .map_err(|failure| render_failure_message(root, &src, &failure)),
        _ => Ok(Some(bytes)),
    }
}

/// The paths in `rels` that git tracks in `project`'s index; empty when neither
/// `project` nor any parent has a `.git` (a project in a monorepo subdirectory has none
/// of its own). A git failure is an error when the project has its own `.git`: init
/// must not overwrite files it could not check. A `.git` only in a parent that git does
/// not recognise as a repository (an empty leftover directory, a copied worktree) is
/// warned about and ignored, as if there were none; a repository git recognises but
/// cannot read (a corrupt index, dubious ownership) is an error.
fn committed_paths(
    project: &Path,
    rels: &[PathBuf],
) -> Result<std::collections::HashSet<PathBuf>, String> {
    let absolute = fs::canonicalize(project)
        .map_err(|e| format!("Failed to resolve {}: {e}", project.display()))?;
    if !absolute.ancestors().any(|dir| dir.join(".git").exists()) {
        return Ok(std::collections::HashSet::new());
    }
    let mut cmd = Command::new("git");
    cmd.current_dir(project)
        .args(["ls-files", "-z", "--"])
        .args(rels);
    let out = process::run_bounded(cmd, "git ls-files", process::LOCAL_TIMEOUT)?;
    if !out.status.success() {
        let reason = format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
        if project.join(".git").exists() || recognised_repository(project)? {
            return Err(reason);
        }
        eprintln!(
            "  {} Warning: {reason}; not treating the project as a git checkout",
            "!".yellow()
        );
        return Ok(std::collections::HashSet::new());
    }
    Ok(out
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| PathBuf::from(String::from_utf8_lossy(path).into_owned()))
        .collect())
}

/// Whether git recognises `project` as inside a repository it should be able to read.
/// "Dubious ownership" counts: git found the repository and refuses it, which the user
/// must resolve.
fn recognised_repository(project: &Path) -> Result<bool, String> {
    let mut cmd = Command::new("git");
    cmd.current_dir(project)
        .args(["rev-parse", "--is-inside-work-tree"]);
    let out = process::run_bounded(cmd, "git rev-parse", process::LOCAL_TIMEOUT)?;
    Ok(out.status.success() || String::from_utf8_lossy(&out.stderr).contains("dubious ownership"))
}

/// Points git at the project's `.gitconfig` and `scripts/hooks`, then registers each
/// hook in `written_hooks` (file names below `scripts/hooks/`) as executable in the
/// index. Only hooks init wrote in this run are listed: `update-index --add` stages the
/// working-tree content, so a recorded or kept hook with an uncommitted edit would have
/// that edit staged (D-12 WR-03).
fn register_init_git_config(project: &Path, written_hooks: &[&str]) -> Result<(), String> {
    const ROOT_INCLUDE: &str = "../.gitconfig";
    let git = |args: &[&str]| {
        let mut command = Command::new("git");
        command.current_dir(project).args(args);
        command
    };
    let includes = run_git_values(
        git(&["config", "--local", "--null", "--get-all", "include.path"]),
        "git config --get-all include.path",
    )?;
    if !includes.iter().any(|value| value == ROOT_INCLUDE) {
        run_git_step(
            git(&["config", "--local", "--add", "include.path", ROOT_INCLUDE]),
            "git config include.path",
        )?;
    }
    run_git_step(
        git(&["config", "--local", "core.hooksPath", "scripts/hooks"]),
        "git config core.hooksPath",
    )?;

    for hook in written_hooks {
        let relative = format!("scripts/hooks/{hook}");
        let path = project.join(&relative);
        match fs::symlink_metadata(&path) {
            Ok(_) => run_git_step(
                git(&["update-index", "--add", "--chmod=+x", "--", &relative]),
                "git update-index --chmod=+x",
            )?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "Could not inspect hook {}: {error}",
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

fn git_step_exit_error(label: &str, out: &process::RunOutput) -> String {
    let code = out
        .status
        .code()
        .map_or_else(|| "no exit status".to_string(), |code| code.to_string());
    format!(
        "{label} exited with {code}: {}",
        process::stderr_excerpt(out)
    )
}

/// Runs a bounded Git step and reports launch or command failure.
fn run_git_step(cmd: Command, label: &str) -> Result<(), String> {
    let out = process::run_bounded(cmd, label, process::LOCAL_TIMEOUT)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(git_step_exit_error(label, &out))
    }
}

/// Reads Git's NUL-delimited config values, interpreting exit 1 as an unset key.
fn run_git_values(cmd: Command, label: &str) -> Result<Vec<String>, String> {
    let out = process::run_bounded(cmd, label, process::LOCAL_TIMEOUT)?;
    match out.status.code() {
        Some(0) => {
            let values = out
                .stdout
                .strip_suffix(b"\0")
                .ok_or_else(|| format!("{label} returned an incomplete config value list"))?;
            Ok(values
                .split(|byte| *byte == 0)
                .map(|value| String::from_utf8_lossy(value).into_owned())
                .collect())
        }
        Some(1) if out.stdout.is_empty() && out.stderr.is_empty() => Ok(Vec::new()),
        _ => Err(git_step_exit_error(label, &out)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_fixture_git(directory: &Path, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command
            .current_dir(directory)
            .env("GIT_CONFIG_GLOBAL", directory.join("test-global.gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(args);
        command
    }

    fn init_test_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let out = process::run_bounded(
            init_fixture_git(dir.path(), &["init", "-q"]),
            "fixture git init",
            process::LOCAL_TIMEOUT,
        )
        .unwrap();
        assert!(out.status.success(), "{}", process::stderr_excerpt(&out));
        dir
    }

    #[test]
    fn test_run_git_values_maps_exit_codes() {
        let repo = init_test_repo();
        let query = &["config", "--local", "--null", "--get-all", "fixture.values"];
        assert_eq!(
            run_git_values(init_fixture_git(repo.path(), query), "fixture get-all"),
            Ok(Vec::new())
        );
        let values = ["one", "two\nstill the second value"];
        for value in values {
            let command = init_fixture_git(
                repo.path(),
                &["config", "--local", "--add", "fixture.values", value],
            );
            let out = process::run_bounded(command, "fixture add", process::LOCAL_TIMEOUT).unwrap();
            assert!(out.status.success(), "{}", process::stderr_excerpt(&out));
        }
        assert_eq!(
            run_git_values(init_fixture_git(repo.path(), query), "fixture get-all"),
            Ok(values.map(str::to_owned).to_vec())
        );

        let invalid = tempfile::tempdir().unwrap();
        fs::write(
            invalid.path().join(".git"),
            format!("gitdir: {}\n", invalid.path().join("missing").display()),
        )
        .unwrap();
        let error = run_git_values(
            init_fixture_git(invalid.path(), query),
            "fixture invalid repo",
        )
        .unwrap_err();
        assert!(
            error.contains("fixture invalid repo") && error.contains("exited with 128"),
            "{error}"
        );

        #[cfg(unix)]
        for (script, diagnostic) in [
            ("printf 'partial output'; exit 1", "exited with 1"),
            (
                "printf 'fixture diagnostic' >&2; exit 1",
                "fixture diagnostic",
            ),
        ] {
            let mut command = Command::new("sh");
            command.args(["-c", script]);
            let result = run_git_values(command, "fixture failed query");
            assert!(
                result.is_err_and(|error| {
                    error.contains("fixture failed query") && error.contains(diagnostic)
                }),
                "exit 1 with output must report a failed query"
            );
        }
    }

    #[test]
    fn test_run_git_step_maps_failures() {
        let repo = init_test_repo();
        let missing_key = init_fixture_git(
            repo.path(),
            &["config", "--local", "--get", "fixture.unset"],
        );
        let error = run_git_step(missing_key, "fixture unset key").unwrap_err();
        assert!(
            error.contains("fixture unset key") && error.contains("exited with 1"),
            "{error}"
        );

        let version = init_fixture_git(repo.path(), &["--version"]);
        assert_eq!(run_git_step(version, "fixture version"), Ok(()));
        let error = run_git_step(
            Command::new(repo.path().join("missing-program")),
            "fixture launch",
        )
        .unwrap_err();
        assert!(error.contains("fixture launch"), "{error}");
    }

    #[test]
    fn test_doctor_format_parse_rows() {
        for value in ["yaml", "JSON"] {
            let error = cli::Cli::try_parse_from(["eidetic", "doctor", "--format", value])
                .expect_err("unsupported format should be a usage error");
            assert_eq!(error.kind(), clap::error::ErrorKind::InvalidValue);
        }
        for value in ["text", "json"] {
            let args = cli::Cli::try_parse_from(["eidetic", "doctor", "--format", value]).unwrap();
            let cli::Commands::Doctor(doctor) = args.command else {
                panic!("expected doctor command");
            };
            assert_eq!(doctor.format, value);
        }
    }

    #[test]
    fn test_push_stale_agent_rules_cli_outcome() {
        // These are the independent skip-only and ordinary-write observations
        // from the staging and ledger boundary controls.
        let stale = [PathBuf::from(TYPESAFE_AGENTS)];
        let only_skipped = describe_push_completion(0, &stale, false);
        let ordinary_applied = describe_push_completion(1, &stale, false);
        for completion in [&only_skipped, &ordinary_applied] {
            assert_eq!(completion.exit_code, Some(EXIT_DRIFT));
            assert_eq!(
                completion.stale_lines,
                [format!(
                    "{TYPESAFE_AGENTS}: changed after the TypeSafe check; skipped (re-run eidetic sync push)"
                )]
            );
        }
        assert_eq!(ordinary_applied.synchronized_files, Some(1));
        assert_eq!(
            only_skipped.synchronized_files, None,
            "only a stale skip cannot report publication"
        );
        let clean_noop = describe_push_completion(0, &[], false);
        assert_eq!(clean_noop.synchronized_files, Some(0));
        assert_eq!(clean_noop.exit_code, None);
        assert!(clean_noop.stale_lines.is_empty());
        assert_eq!(
            describe_push_completion(0, &[], true).exit_code,
            Some(EXIT_DRIFT)
        );
    }

    #[test]
    fn test_typesafe_after_push_line_rows() {
        use AgentsOutcome::*;
        let rows = [
            (
                WithheldEdit,
                false,
                false,
                false,
                Some("TYPESAFE_API_KEY is not set; nothing was sent"),
            ),
            (
                PublishedEdit,
                false,
                true,
                false,
                Some("published under --force without one"),
            ),
            (
                PublishedDeletion,
                true,
                true,
                false,
                Some(
                    "the local deletion was published under --force; no TypeSafe check covers a deletion",
                ),
            ),
            (
                PublishedDeletion,
                false,
                true,
                false,
                Some(
                    "the local deletion was published under --force; no TypeSafe check covers a deletion",
                ),
            ),
            (WithheldEdit, true, false, false, None),
            (PublishedEdit, true, true, false, None),
            (Other, true, true, false, None),
            (Other, false, false, false, None),
            (PublishedEdit, false, true, true, None),
            (PublishedDeletion, true, true, true, None),
            (
                WithheldEdit,
                false,
                false,
                true,
                Some("TypeSafe check failed closed"),
            ),
        ];
        for (outcome, key_set, force, pr, expected) in rows {
            let line = typesafe_after_push_line(outcome, key_set, force, pr);
            if let Some(expected) = expected {
                let line = line.expect("publication outcome needs a TypeSafe line");
                assert!(line.contains(expected), "{outcome:?}: {line}");
                if matches!(outcome, WithheldEdit) {
                    assert!(line.contains("TypeSafe check failed closed"), "{line}");
                }
                if matches!(outcome, PublishedEdit) {
                    assert!(line.contains("TypeSafe check not run"), "{line}");
                }
            } else {
                assert_eq!(line, None, "{outcome:?}");
            }
        }
    }

    #[test]
    fn test_typesafe_request_preparation_uses_classified_snapshot() {
        use std::cell::RefCell;
        let engine = sync::SyncEngine::new();
        let raw_original = b"Read /home/fixture/reference.\r\n";
        let raw_local = b"Read /home/fixture/notes.\n";
        let expected_original = "Read {{ user.home }}/reference.\r\n";
        let expected_local = "Read {{ user.home }}/notes.\r\n";
        let path = sync::map_to_upstream(Path::new(""), Path::new(TYPESAFE_AGENTS)).unwrap();
        let mut snapshot = sync::AgentRuleSnapshot {
            status: sync::SyncStatus::LocallyModified,
            template_path: path.clone(),
            original: Some(raw_original.to_vec()),
            local: Some(raw_local.to_vec()),
        };
        let run = |snapshot: &sync::AgentRuleSnapshot, refused: Option<&[u8]>| {
            let scans = RefCell::new(Vec::new());
            let mut request = None;
            let result = evaluate_captured_rule_versions(
                &engine,
                snapshot,
                &path,
                ("/home/fixture", "/home/fixture/.config"),
                |bytes, mapped| {
                    assert_eq!(mapped, path);
                    scans.borrow_mut().push(bytes.to_vec());
                    (refused == Some(bytes)).then_some(())
                },
                |original, local| {
                    assert_eq!(
                        &*scans.borrow(),
                        &[
                            raw_local.to_vec(),
                            expected_local.as_bytes().to_vec(),
                            raw_original.to_vec(),
                            expected_original.as_bytes().to_vec(),
                        ]
                    );
                    request = Some((original.to_owned(), local.to_owned()));
                    Ok(semantic::SemanticDriftVerdict::BenignRephrase)
                },
            );
            let status = match result {
                ScannedRuleRequest::Evaluated {
                    verdict: Ok(_),
                    original,
                    local,
                    published,
                } => {
                    assert_eq!(original, raw_original);
                    assert_eq!(local, raw_local);
                    assert_eq!(published, expected_local);
                    "evaluated"
                }
                ScannedRuleRequest::NotNeeded(_) => "ineligible",
                ScannedRuleRequest::LocalFinding(_) => "local scan refusal",
                ScannedRuleRequest::OriginalFinding(_) => "original scan refusal",
                _ => panic!("unexpected request observation"),
            };
            (status, request, scans.into_inner().len())
        };
        let (status, request, scanned) = run(&snapshot, None);
        assert_eq!(status, "evaluated");
        assert_eq!(scanned, 4);
        assert_eq!(
            request,
            Some((expected_original.to_owned(), expected_local.to_owned())),
            "request must be derived from the classified snapshot"
        );
        for (refused, expected, count) in [
            (raw_local.as_slice(), "local scan refusal", 1),
            (expected_local.as_bytes(), "local scan refusal", 2),
            (raw_original.as_slice(), "original scan refusal", 3),
            (expected_original.as_bytes(), "original scan refusal", 4),
        ] {
            assert_eq!(run(&snapshot, Some(refused)), (expected, None, count));
        }
        snapshot.status = sync::SyncStatus::Overridden;
        assert_eq!(run(&snapshot, None), ("ineligible", None, 0));
        snapshot.status = sync::SyncStatus::LocallyModified;
        snapshot.original = Some(b"{% if true %}Inert fixture.{% endif %}\r\n".to_vec());
        assert_eq!(run(&snapshot, None), ("ineligible", None, 0));
    }

    #[test]
    fn test_typesafe_send_refusal_rows() {
        use sync::SyncStatus::*;
        let agent = ".agents/AGENTS.md";
        let rows = [
            (agent, LocallyModified, false, None),
            (
                agent,
                LocallyModified,
                true,
                Some("template logic, which push never overwrites or deletes"),
            ),
            (agent, Overridden, true, Some("overridden")),
            (
                agent,
                LocalDeleted,
                false,
                Some("is deleted locally; a deletion is never sent"),
            ),
            (
                agent,
                LocalDeleted,
                true,
                Some("template logic, which push never overwrites or deletes"),
            ),
            (
                agent,
                UpstreamModified,
                false,
                Some("not a publish candidate"),
            ),
            (agent, InSync, false, Some("not a publish candidate")),
            (agent, Merged, true, Some("not a publish candidate")),
            (
                "scratch/AGENTS.md",
                LocallyModified,
                false,
                Some("local-only"),
            ),
            (
                ".agents/notes.md",
                LocallyModified,
                true,
                Some("local-only"),
            ),
        ];
        for (path, status, logic, expected) in rows {
            let result = typesafe_send_refusal(Path::new(path), &status, logic);
            match expected {
                None => assert_eq!(result, None),
                Some(reason) => {
                    let result = result.expect("unpublishable file must refuse TypeSafe");
                    assert!(result.contains(path) && result.contains(reason), "{result}");
                }
            }
        }
    }

    #[test]
    fn test_typesafe_not_authorised_line_follows_force() {
        let reason = "fixture confidence below threshold";
        let blocked = typesafe_not_authorised_line(reason, false);
        assert!(
            blocked.contains("TypeSafe check failed closed"),
            "{blocked}"
        );
        assert!(
            blocked.contains(".agents/AGENTS.md is not published"),
            "{blocked}"
        );
        assert!(blocked.contains(reason), "{blocked}");
        let advisory = typesafe_not_authorised_line(reason, true);
        assert!(
            advisory.contains("advisory only under --force"),
            "{advisory}"
        );
        assert!(advisory.contains(reason), "{advisory}");
        assert!(!advisory.contains("failed closed"), "{advisory}");
        assert!(!advisory.contains("is published"), "{advisory}");
    }

    #[test]
    fn test_missing_proposal_remote_rows() {
        for (remote, expected) in [
            (None, true),
            (Some(""), true),
            (Some("fixture.git"), false),
            (Some(" fixture.git "), false),
        ] {
            assert_eq!(missing_proposal_remote(true, remote), expected);
            assert!(!missing_proposal_remote(false, remote));
        }
    }

    #[test]
    fn test_status_needs_attention_rows() {
        use sync::SyncStatus::*;
        let rows = [
            (InSync, false),
            (LocallyModified, true),
            (UpstreamModified, true),
            (Merged, true),
            (Conflicted, true),
            (Overridden, false),
            (LocalDeleted, true),
            (UpstreamDeleted, true),
            (MissingUpstream, false),
            (BothDeleted, true),
            (Unmanaged, false),
            (Absent, false),
            (ConflictPending, true),
        ];
        for (status, expected) in rows {
            assert_eq!(status_needs_attention(&status), expected, "{status:?}");
        }
    }

    #[test]
    fn test_info_status_serialises_with_message() {
        assert_eq!(
            serde_json::to_value(audit::CheckStatus::Info("x".into())).unwrap(),
            serde_json::json!({"status": "Info", "message": "x"})
        );
    }

    #[test]
    fn test_doctor_exit_code_rows() {
        use audit::CheckStatus::{Critical, Fail, Info, Pass, Warning};

        let info = || Info("information".into());
        let warning = || Warning("warning".into());
        let failure = || Fail("failure".into());
        let critical = || Critical("critical".into());
        let rows = [
            (vec![], 0),
            (vec![Pass, info()], 0),
            (vec![warning()], EXIT_DRIFT),
            (vec![info(), warning()], EXIT_DRIFT),
            (vec![failure()], EXIT_HARD_FAILURE),
            (vec![critical()], EXIT_HARD_FAILURE),
            (vec![warning(), failure()], EXIT_HARD_FAILURE),
            (vec![warning(), critical()], EXIT_HARD_FAILURE),
        ];
        for (statuses, expected) in rows {
            let reports: Vec<_> = statuses
                .into_iter()
                .map(|status| audit::AuditReport {
                    category: String::new(),
                    name: String::new(),
                    status,
                })
                .collect();
            assert_eq!(doctor_exit_code(&reports), expected, "{reports:?}");
            assert_eq!(
                doctor_exit_code(reports.iter().rev()),
                expected,
                "reversed {reports:?}"
            );
        }
    }

    fn eidetic_tree(root: &Path) -> PathBuf {
        let tree = root.join("eidetic");
        fs::create_dir_all(tree.join("projects/generic")).unwrap();
        tree
    }

    fn foreign_tree(root: &Path) -> PathBuf {
        let tree = root.join("web/templates");
        fs::create_dir_all(&tree).unwrap();
        fs::write(tree.join("index.html"), "<html></html>\n").unwrap();
        tree
    }

    #[test]
    fn test_first_eidetic_templates_none_without_a_eidetic_tree() {
        let temp = tempfile::tempdir().unwrap();
        let candidates = [foreign_tree(temp.path()), temp.path().join("missing")];
        assert_eq!(first_eidetic_templates(candidates), None);
    }

    #[test]
    fn test_first_eidetic_templates_skips_a_foreign_templates_dir() {
        let temp = tempfile::tempdir().unwrap();
        let eidetic = eidetic_tree(temp.path());
        let candidates = [foreign_tree(temp.path()), eidetic.clone()];
        assert_eq!(first_eidetic_templates(candidates), Some(eidetic));
    }

    #[test]
    fn test_template_candidates_put_every_new_name_before_an_old_one() {
        let candidates = template_candidates(Some(Path::new("/p/bin")), Some(Path::new("/d")));
        let installed: Vec<_> = candidates
            .iter()
            .rev()
            .take(4)
            .rev()
            .map(|path| path.to_str().unwrap())
            .collect();
        assert_eq!(
            installed,
            [
                "/p/bin/../share/eidetic/templates",
                "/d/eidetic/templates",
                &format!("/p/bin/{}", names::SHARE_TEMPLATES[1]),
                &format!("/d/{}", names::DATA_TEMPLATES[1]),
            ]
        );
    }

    #[test]
    fn test_first_eidetic_templates_keeps_search_order() {
        let temp = tempfile::tempdir().unwrap();
        let first = eidetic_tree(&temp.path().join("a"));
        let second = eidetic_tree(&temp.path().join("b"));
        assert_eq!(
            first_eidetic_templates([first.clone(), second]),
            Some(first)
        );
    }
}
