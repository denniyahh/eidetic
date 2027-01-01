use crate::{profiles::EditOperation, scan::Selector};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "eidetic",
    author = "Dennis Kim <d10475u5@outlook.com>",
    version,
    about = "Understand, compare and reproduce development environments",
    long_about = "Auditable, iterable, and bidirectionally synchronizable AI development environment system."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Audit machine-global setup and repository baseline for drift
    Doctor(DoctorArgs),
    /// Initialize a repository with the portable project baseline
    Init(InitArgs),
    /// Manage project baselines
    Project(ProjectCommands),
    /// Bidirectional synchronization with the central configuration repository
    Sync(SyncArgs),
    /// Inspect synthetic component classifications
    Taxonomy(TaxonomyCommands),
    /// Inspect declared profile intent
    Profiles(ProfilesCommands),
    /// Compare declared intent or saved observations without collecting new data
    Diff(DiffArgs),
    /// Inventory this machine. Print only unless --save is requested
    Scan(ScanArgs),
    /// Inspect saved local observations
    History(HistoryCommands),
}

#[derive(Args, Debug)]
#[command(
    after_help = "Compare two revision:PROFILE/REVISION selectors or two target:ID selectors with --input. To require an exact target assignment, use target:ID@PROFILE/REVISION. Select a saved observation with id:ID or baseline:NAME. Follow it with another saved selector, desired for historical intent, or revision:PROFILE/REVISION for hypothetical intent. Supply the declaration with --input to resolve saved intent."
)]
pub struct DiffArgs {
    /// First revision, target or saved observation selector
    #[arg(allow_hyphen_values = true)]
    pub before: String,
    /// Second revision, target or saved observation selector
    #[arg(allow_hyphen_values = true)]
    pub after: String,
    #[command(flatten)]
    pub input: DiffInputs,
    /// Output format
    #[arg(long, value_enum, default_value = "text")]
    pub format: ProfilesFormat,
}

#[derive(Args, Debug)]
pub struct DiffInputs {
    /// Path to the JSON declaration
    #[arg(long, value_name = "FILE")]
    pub input: Option<PathBuf>,
    /// Path to optional JSON mapping evidence for saved observations
    #[arg(long, value_name = "FILE")]
    pub mapping: Option<PathBuf>,
    /// Exact declaration key or observed setting identity from the report
    #[arg(long, value_name = "SETTING", allow_hyphen_values = true)]
    pub setting: Option<String>,
    /// Exact reason code from a factual row or either side's explanation
    #[arg(long, value_name = "REASON")]
    pub reason: Option<String>,
}

#[derive(Args, Debug)]
pub struct HistoryCommands {
    #[command(subcommand)]
    pub action: HistoryAction,
}

#[derive(Subcommand, Debug)]
pub enum HistoryAction {
    /// List committed captures in observation order
    List {
        #[arg(long, value_enum, default_value = "text")]
        format: ScanFormat,
    },
    /// Give a committed capture an immutable baseline name
    Baseline {
        #[arg(value_name = "NAME")]
        name: String,
        #[arg(value_name = "id:SNAPSHOT_ID")]
        reference: String,
    },
    /// Compare two committed observations without collecting new data
    Compare {
        #[arg(value_name = "BEFORE", allow_hyphen_values = true)]
        before: String,
        #[arg(value_name = "AFTER", allow_hyphen_values = true)]
        after: String,
        #[arg(long, value_enum, default_value = "text")]
        format: ScanFormat,
    },
}

#[derive(Args, Debug)]
pub struct ScanArgs {
    /// Save a screened local snapshot under the user state directory (Linux)
    #[arg(long)]
    pub save: bool,
    /// Give the saved capture an immutable baseline name
    #[arg(long, value_name = "NAME")]
    pub baseline: Option<String>,
    /// Read the target assignment from this profile declaration when saving
    #[arg(long, value_name = "FILE")]
    pub profile_input: Option<PathBuf>,
    /// Pin the current profile revision declared for this target when saving
    #[arg(long, value_name = "ID")]
    pub target: Option<String>,
    /// Scan only this collector, or one scope of it. Repeat the flag to add more
    #[arg(long, value_name = "NAME[/SCOPE]", value_parser = crate::scan::parse_selector)]
    pub include: Vec<Selector>,
    /// Leave out this collector, or one scope of it, even if it is included. Repeat the flag
    /// to leave out more
    #[arg(long, value_name = "NAME[/SCOPE]", value_parser = crate::scan::parse_selector)]
    pub exclude: Vec<Selector>,
    /// Look for project manifests below this directory and not below the current one. Repeat
    /// the flag to add more. Projects outside the home are labeled <root-1>, <root-2> and so
    /// on. The labels depend on the set of roots, so compare only scans with the same roots
    #[arg(long, value_name = "PATH")]
    pub root: Vec<PathBuf>,
    /// Output format
    #[arg(long, value_enum, default_value = "text")]
    pub format: ScanFormat,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum ScanFormat {
    Text,
    Json,
}

#[derive(Args, Debug)]
pub struct ProfilesCommands {
    #[command(subcommand)]
    pub action: ProfilesAction,
}

#[derive(Subcommand, Debug)]
pub enum ProfilesAction {
    /// Preview changing one setting in a fresh profile revision
    Edit(ProfilesEditArgs),
    /// Resolve the effective intent of an exact profile revision
    #[command(
        after_help = "For identifiers starting with a dash, use the equals form, such as --profile=-team and --revision=-r1."
    )]
    Resolve {
        /// Path to the JSON declaration
        #[arg(long)]
        input: PathBuf,
        /// Profile identifier
        #[arg(long)]
        profile: String,
        /// Exact revision identifier
        #[arg(long)]
        revision: String,
        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: ProfilesFormat,
    },
    /// Inspect a target's current assignment and ordered history
    #[command(
        after_help = "For an identifier starting with a dash, use the equals form, such as --target=-vm."
    )]
    Target {
        /// Path to the JSON declaration
        #[arg(long)]
        input: PathBuf,
        /// Target identifier
        #[arg(long)]
        target: String,
        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: ProfilesFormat,
    },
    /// Preview a proposed parent revision for linked profiles
    #[command(
        after_help = "For identifiers starting with a dash, use the equals form, such as --profile=-team, --base-revision=-r1, and --proposed-revision=-r2."
    )]
    Preview {
        /// Path to the JSON declaration
        #[arg(long)]
        input: PathBuf,
        /// Parent profile identifier
        #[arg(long)]
        profile: String,
        /// Currently pinned parent revision
        #[arg(long)]
        base_revision: String,
        /// Proposed parent revision
        #[arg(long)]
        proposed_revision: String,
        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: ProfilesFormat,
    },
}

#[derive(Args, Debug)]
pub struct ProfilesEditArgs {
    /// Path to the JSON declaration
    #[arg(long)]
    pub input: PathBuf,
    /// Path to optional JSON mapping evidence
    #[arg(long, value_name = "FILE")]
    pub mapping: Option<PathBuf>,
    #[arg(long, value_enum)]
    pub(crate) operation: EditOperation,
    /// Exact source: revision:PROFILE/REVISION, id:ID or baseline:NAME
    #[arg(long)]
    pub from: Option<String>,
    /// Exact declaration key
    #[arg(long)]
    pub key: String,
    /// Destination profile
    #[arg(long)]
    pub profile: String,
    /// Exact destination revision
    #[arg(long)]
    pub revision: String,
    /// Fresh revision identifier within the destination profile
    #[arg(long)]
    pub new_revision: String,
    /// Exclusively create this new declaration after confirming a preview
    #[arg(long, value_name = "NEW_FILE", requires = "confirm")]
    pub save: Option<PathBuf>,
    /// Review token from a preview of the same proposal
    #[arg(long, value_name = "TOKEN", requires = "save")]
    pub confirm: Option<String>,
    #[arg(long, value_enum, default_value = "text")]
    pub format: ProfilesFormat,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum ProfilesFormat {
    Text,
    Json,
}

#[derive(Args, Debug)]
pub struct TaxonomyCommands {
    #[command(subcommand)]
    pub action: TaxonomyAction,
}

#[derive(Subcommand, Debug)]
pub enum TaxonomyAction {
    /// Show the embedded taxonomy demonstration
    Demo {
        /// Output format
        #[arg(long, value_enum, default_value = "text")]
        format: TaxonomyFormat,
    },
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum TaxonomyFormat {
    Text,
    Json,
}

#[derive(Args, Debug)]
pub struct ProjectCommands {
    #[command(subcommand)]
    pub action: ProjectAction,
}

#[derive(Subcommand, Debug)]
pub enum ProjectAction {
    /// Initialize a repository with the portable project baseline
    Init(InitArgs),
}

#[derive(Args, Debug)]
pub struct DoctorArgs {
    /// Audit host machine configuration only
    #[arg(long, alias = "host")]
    pub host_only: bool,

    /// Target repository path to audit (defaults to current directory)
    #[arg(short, long)]
    pub repo: Option<PathBuf>,

    /// Output format, either text or json
    #[arg(long, default_value = "text", value_parser = ["text", "json"])]
    pub format: String,
}

#[derive(Args, Debug, Clone)]
pub struct InitArgs {
    /// Destination path for new project (positional)
    #[arg(value_name = "PATH")]
    pub positional_path: Option<PathBuf>,

    /// Destination path for new project (flag)
    #[arg(long)]
    pub path: Option<PathBuf>,

    /// Project ecosystem type (rust, node, polyglot, or generic to detect it). Default: the
    /// type recorded by an earlier init, else rust
    #[arg(short = 't', long = "type", value_parser = ["rust", "node", "polyglot", "generic"])]
    pub project_type: Option<String>,

    /// Enable MemPalace memory stage (`--mempalace=false` to skip)
    #[arg(long, default_value_t = true, num_args = 0..=1, default_missing_value = "true", action = clap::ArgAction::Set)]
    pub mempalace: bool,

    /// Enable Graphify knowledge graph scaffold (`--graphify=false` to skip)
    #[arg(long, default_value_t = true, num_args = 0..=1, default_missing_value = "true", action = clap::ArgAction::Set)]
    pub graphify: bool,
}

impl InitArgs {
    pub fn resolved_path(&self) -> PathBuf {
        self.path
            .clone()
            .or_else(|| self.positional_path.clone())
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

#[derive(Args, Debug)]
pub struct SyncArgs {
    /// Remote git repository URL to synchronize with (defaults to central_repo in .eidetic.toml or cached upstream)
    #[arg(long, global = true)]
    pub remote: Option<String>,

    /// Branch to synchronize with (defaults to main)
    #[arg(long, global = true)]
    pub branch: Option<String>,

    #[command(subcommand)]
    pub action: SyncAction,
}

#[derive(Subcommand, Debug)]
pub enum SyncAction {
    /// Show drift status between local files and upstream templates
    Status,
    /// Pull updates from the central store into local environment
    Pull,
    /// Push sanitized local updates back to the central repository
    Push {
        /// Force push ignoring non-critical warnings
        #[arg(long)]
        force: bool,

        /// Open a GitHub Pull Request via gh instead of pushing directly to target branch
        #[arg(long)]
        pr: bool,
    },
    /// Resolve a conflicted file with its current local state, mark or unmark it as
    /// project-only, or replace it with the shared template
    Resolve {
        /// Managed file path relative to the project root
        file: PathBuf,

        /// Keep this file out of the shared template store: push never publishes it
        #[arg(long, conflicts_with = "publish")]
        project_only: bool,

        /// Make a project-only file publishable again
        #[arg(long)]
        publish: bool,

        /// Replace this file with the current shared template; differing local bytes are
        /// saved to a .bak first
        #[arg(long, conflicts_with_all = ["project_only", "publish"])]
        take_template: bool,
    },
}
