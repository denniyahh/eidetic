//! Bounded subprocess runner for every `git` / `gh` spawn in UDE (SYNC-03), and a capped one
//! for commands whose output is not trusted.

use process_wrap::std::{ChildWrapper, CommandWrap};
use regex::Regex;
use std::io::{self, Read, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::LazyLock;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Time limit for local git queries (config reads, index updates, ls-files).
pub const LOCAL_TIMEOUT: Duration = Duration::from_secs(30);

/// Time limit for network operations (clone, fetch, push, ls-remote) and every `gh` call.
pub const NETWORK_TIMEOUT: Duration = Duration::from_secs(60);

/// Interval between child and reader polls.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// How long the output reader threads may take to reach EOF after the process
/// group was killed before they are detached.
const KILL_GRACE: Duration = Duration::from_secs(1);

/// Repository-local git variables (`git rev-parse --local-env-vars`, git 2.56.0).
/// An inherited value would redirect a spawned git to another repository.
pub const GIT_LOCAL_ENV_VARS: [&str; 15] = [
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_OBJECT_DIRECTORY",
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_GRAFT_FILE",
    "GIT_INDEX_FILE",
    "GIT_NO_REPLACE_OBJECTS",
    "GIT_REPLACE_REF_BASE",
    "GIT_PREFIX",
    "GIT_SHALLOW_FILE",
    "GIT_COMMON_DIR",
];

/// The null device's path. `std` has no such constant. The Windows spelling is from this
/// cfg alone and has not been run (backlog Phase 999.1).
#[cfg(not(windows))]
pub const NULL_DEVICE: &str = "/dev/null";

/// The null device's path. `std` has no such constant. The Windows spelling is from this
/// cfg alone and has not been run (backlog Phase 999.1).
#[cfg(windows)]
pub const NULL_DEVICE: &str = "NUL";

/// Number of trailing non-empty stderr lines that [`stderr_excerpt`] keeps.
pub const STDERR_EXCERPT_LINES: usize = 5;

/// `scheme://userinfo@`: the userinfo runs from `://` to the first `@` and contains
/// no `/`, whitespace or quote, so an `@` later in a path is not mistaken for it.
static URL_USERINFO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"([A-Za-z][A-Za-z0-9+.\-]*://)[^/\s'"@]+@"#).expect("valid userinfo pattern")
});

/// Replaces the userinfo of every `scheme://userinfo@host` occurrence in `text` with
/// `***`, so a token-bearing remote URL can be printed or logged. Text without such
/// an occurrence is returned unchanged.
pub fn redact_userinfo(text: &str) -> String {
    URL_USERINFO.replace_all(text, "${1}***@").into_owned()
}

/// The last [`STDERR_EXCERPT_LINES`] non-empty lines of `out`'s stderr (lossy UTF-8,
/// each trimmed), joined with ` | ` and passed through [`redact_userinfo`]. Empty
/// stderr gives an empty string.
pub fn stderr_excerpt(out: &RunOutput) -> String {
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<&str> = stderr
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    let start = lines.len().saturating_sub(STDERR_EXCERPT_LINES);
    redact_userinfo(&lines[start..].join(" | "))
}

/// Exit status and captured output of a child run through [`run_bounded`].
#[derive(Debug)]
pub struct RunOutput {
    /// Exit status of the child process.
    pub status: ExitStatus,
    /// Everything the child wrote to stdout, in order.
    pub stdout: Vec<u8>,
    /// Everything the child wrote to stderr, in order.
    pub stderr: Vec<u8>,
}

/// Makes `cmd` hermetic and non-interactive: removes every [`GIT_LOCAL_ENV_VARS`]
/// entry, sets `GIT_TERMINAL_PROMPT=0`, `GH_PROMPT_DISABLED=1` and
/// `GH_NO_UPDATE_NOTIFIER=1`, binds stdin to the null device and pipes stdout and
/// stderr. Global git config overrides, `HOME` and the XDG variables pass through
/// unchanged, so callers (and the e2e fixtures) can still point git at a config file.
pub fn prepare_command(cmd: &mut Command) {
    for var in GIT_LOCAL_ENV_VARS {
        cmd.env_remove(var);
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

/// Runs `cmd` to completion within `timeout`, capturing stdout and stderr.
///
/// The child is prepared with [`prepare_command`] and spawned as the leader of a
/// new process group (Unix) or inside a Job Object (Windows). Both output streams
/// are drained on their own threads, so a full pipe cannot deadlock the child.
/// When the deadline passes the whole group is killed, not just the leader.
/// Reader threads are only joined once they have finished; after a group kill they
/// get [`KILL_GRACE`] to reach EOF and are then detached, so a descendant that left
/// the group cannot hold the call open. Worst case the call returns after
/// `timeout + KILL_GRACE` plus the time to reap the killed group.
///
/// `label` is a redacted description such as `git fetch`. Error messages name only
/// the label, never the argv, which may carry a token-bearing remote URL.
pub fn run_bounded(cmd: Command, label: &str, timeout: Duration) -> Result<RunOutput, String> {
    let mut cmd = cmd;
    prepare_command(&mut cmd);
    run_uncapped(cmd, label, timeout, None)
}

/// [`run_bounded`] with `input` fed to the child's stdin, which is a pipe instead of the
/// null device; nothing else differs. The bytes are written on a thread of its own that
/// closes the pipe at the end, so the child sees end of input. A child that exits without
/// reading gives that thread a broken pipe, which is ignored. The thread is not joined:
/// the deadline, the group kill and [`KILL_GRACE`] bound the call as they bound
/// [`run_bounded`].
pub fn run_bounded_with_input(
    cmd: Command,
    label: &str,
    timeout: Duration,
    input: Vec<u8>,
) -> Result<RunOutput, String> {
    let mut cmd = cmd;
    prepare_command(&mut cmd);
    cmd.stdin(Stdio::piped());
    run_uncapped(cmd, label, timeout, Some(input))
}

/// [`run_bounded`] for a `git push` only: the child sees `GIT_GRAFT_FILE` at
/// [`NULL_DEVICE`], so its object walk reads no grafts file. [`prepare_command`] still
/// removes an inherited or caller-set value, and only this constant is set after it, so
/// no caller can pass another value.
pub fn run_bounded_ignoring_grafts(
    cmd: Command,
    label: &str,
    timeout: Duration,
) -> Result<RunOutput, String> {
    let mut cmd = cmd;
    prepare_command(&mut cmd);
    cmd.env("GIT_GRAFT_FILE", NULL_DEVICE);
    run_uncapped(cmd, label, timeout, None)
}

/// The most bytes a child run through [`run_capped`] may write to each stream.
#[allow(dead_code)] // Plan 08-05 is the first caller. Plan 08-08 removes this.
#[derive(Clone, Copy)]
pub struct OutputCaps {
    pub stdout: u64,
    pub stderr: u64,
}

/// Exit status and stdout of a child run through [`run_capped`]. What the child wrote to
/// stderr is never kept.
#[allow(dead_code)] // Plan 08-05 is the first caller. Plan 08-08 removes this.
pub struct CappedOutput {
    /// Exit status of the child process. A child can pass a limit and still exit 0.
    pub status: ExitStatus,
    /// What the child wrote to stdout, up to the limit.
    pub stdout: Vec<u8>,
    /// Whether either stream passed its limit or could not be read to its end.
    pub truncated: bool,
}

/// Why [`run_capped`] has no output. It holds no text, so no message from the system or
/// the child can travel with it.
#[allow(dead_code)] // Plan 08-05 is the first caller. Plan 08-08 removes this.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CappedError {
    /// The child could not be started.
    Spawn,
    /// The child was still running at the time limit. Its process group was killed.
    TimedOut,
    /// The child or its output could not be waited for.
    Wait,
    /// A process outside the killed group still holds the output pipes.
    OutputHeld,
}

/// Runs `cmd` within `timeout` and the output limits in `caps`.
///
/// It spawns, waits and cleans up as [`run_bounded`] does, so the worst case is also
/// `timeout + KILL_GRACE` plus the time to reap the killed group. A stream that passes its
/// limit is closed, which ends a child that keeps writing to it.
///
/// Check `truncated` before parsing stdout. The start of a list looks like a complete
/// shorter list, and the exit status can still be 0.
///
/// [`prepare_command`] sets its three prompt-disabling variables after the caller has built
/// the environment, so the child sees them even when the caller cleared it.
#[allow(dead_code)] // Plan 08-05 is the first caller. Plan 08-08 removes this.
pub fn run_capped(
    cmd: Command,
    timeout: Duration,
    caps: OutputCaps,
) -> Result<CappedOutput, CappedError> {
    let mut cmd = cmd;
    prepare_command(&mut cmd);
    match spawn_prepared(cmd, timeout, None, Some(caps)) {
        Ok(finished) => Ok(CappedOutput {
            status: finished.status,
            stdout: finished.stdout.bytes,
            truncated: finished.stdout.truncated || finished.stderr.truncated,
        }),
        Err(RunFailure::Spawn(_)) => Err(CappedError::Spawn),
        Err(RunFailure::TimedOut) => Err(CappedError::TimedOut),
        Err(RunFailure::OutputHeld) => Err(CappedError::OutputHeld),
        Err(RunFailure::NoStdin | RunFailure::Wait(_) | RunFailure::ReaderPanicked) => {
            Err(CappedError::Wait)
        }
    }
}

/// Why [`spawn_prepared`] has no result.
enum RunFailure {
    Spawn(io::Error),
    NoStdin,
    TimedOut,
    Wait(io::Error),
    ReaderPanicked,
    OutputHeld,
}

impl RunFailure {
    /// The message for a person who ran a git or gh command.
    fn message(&self, label: &str, timeout: Duration) -> String {
        match self {
            Self::Spawn(e) => format!("Failed to spawn {label}: {e}"),
            Self::NoStdin => format!("{label}: the child has no stdin pipe to write to"),
            Self::TimedOut => format!(
                "{label} timed out after {secs:.1}s and was terminated (UDE runs git/gh non-interactively: cache your credentials or load your SSH key into ssh-agent)",
                secs = timeout.as_secs_f64()
            ),
            Self::Wait(e) => format!("{label}: failed to wait for child: {e}"),
            Self::ReaderPanicked => format!("{label}: output reader panicked"),
            Self::OutputHeld => format!(
                "{label}: output pipes still held open {grace:.1}s after its process group was killed (a descendant left the process group); output discarded",
                grace = KILL_GRACE.as_secs_f64()
            ),
        }
    }
}

/// [`spawn_prepared`] without output limits, with every failure as a message.
fn run_uncapped(
    cmd: Command,
    label: &str,
    timeout: Duration,
    input: Option<Vec<u8>>,
) -> Result<RunOutput, String> {
    let finished = spawn_prepared(cmd, timeout, input, None)
        .map_err(|failure| failure.message(label, timeout))?;
    Ok(RunOutput {
        status: finished.status,
        stdout: finished.stdout.bytes,
        stderr: finished.stderr.bytes,
    })
}

/// A child that exited, and what its readers got.
struct Finished {
    status: ExitStatus,
    stdout: Stream,
    stderr: Stream,
}

/// What was read from one output pipe.
struct Stream {
    bytes: Vec<u8>,
    /// Always false without a limit.
    truncated: bool,
}

/// Spawns `cmd`, already prepared with [`prepare_command`], and waits as [`run_bounded`]
/// describes. With `input`, `cmd`'s stdin must be piped; the bytes are written as
/// [`run_bounded_with_input`] describes. With `caps`, each stream is read up to its limit
/// and the stderr bytes are dropped.
fn spawn_prepared(
    cmd: Command,
    timeout: Duration,
    input: Option<Vec<u8>>,
    caps: Option<OutputCaps>,
) -> Result<Finished, RunFailure> {
    let mut wrapped = CommandWrap::from(cmd);
    #[cfg(unix)]
    wrapped.wrap(process_wrap::std::ProcessGroup::leader());
    #[cfg(windows)]
    wrapped.wrap(process_wrap::std::JobObject);
    let mut child = wrapped.spawn().map_err(RunFailure::Spawn)?;
    let readers = Readers {
        stdout: spawn_reader(child.stdout().take(), caps.map(|caps| caps.stdout)),
        stderr: match caps {
            Some(caps) => spawn_counter(child.stderr().take(), caps.stderr),
            None => spawn_reader(child.stderr().take(), None),
        },
    };
    if let Some(input) = input {
        let Some(mut stdin) = child.stdin().take() else {
            terminate(child.as_mut(), readers);
            return Err(RunFailure::NoStdin);
        };
        // Not joined: a child that never reads cannot hold the call past its deadline.
        // A write error (a broken pipe from a child that exited without reading) is
        // ignored; dropping `stdin` closes the pipe.
        thread::spawn(move || {
            let _ = stdin.write_all(&input);
        });
    }
    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return finish_after_exit(child, readers, status, deadline),
            Ok(None) if Instant::now() >= deadline => {
                terminate(child.as_mut(), readers);
                return Err(RunFailure::TimedOut);
            }
            Ok(None) => thread::sleep(POLL_INTERVAL),
            Err(e) => {
                terminate(child.as_mut(), readers);
                return Err(RunFailure::Wait(e));
            }
        }
    }
}

/// The two output reader threads of one child.
struct Readers {
    stdout: JoinHandle<Stream>,
    stderr: JoinHandle<Stream>,
}

impl Readers {
    /// Polls until both readers have finished (true) or `limit` passes (false).
    fn finish_by(&self, limit: Instant) -> bool {
        loop {
            if self.stdout.is_finished() && self.stderr.is_finished() {
                return true;
            }
            if Instant::now() >= limit {
                return false;
            }
            thread::sleep(POLL_INTERVAL);
        }
    }

    /// Joins both readers. Call only after [`Readers::finish_by`] returned true,
    /// so the join never blocks.
    fn collect(self) -> Result<(Stream, Stream), RunFailure> {
        let panicked = |_| RunFailure::ReaderPanicked;
        let stdout = self.stdout.join().map_err(panicked)?;
        let stderr = self.stderr.join().map_err(panicked)?;
        Ok((stdout, stderr))
    }
}

/// Reads `pipe` on a new thread, to EOF or up to `limit` bytes. Reading one byte past the
/// limit shows that there is more. The pipe is then dropped, so the writer cannot go on.
fn spawn_reader<R: Read + Send + 'static>(
    pipe: Option<R>,
    limit: Option<u64>,
) -> JoinHandle<Stream> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let mut truncated = false;
        match (pipe, limit) {
            (Some(pipe), Some(limit)) => {
                let read = pipe.take(limit.saturating_add(1)).read_to_end(&mut bytes);
                truncated = read.is_err() || bytes.len() as u64 > limit;
                bytes.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
            }
            (Some(mut pipe), None) => {
                let _ = pipe.read_to_end(&mut bytes);
            }
            (None, _) => {}
        }
        Stream { bytes, truncated }
    })
}

/// [`spawn_reader`] with a limit, but the bytes are dropped as they arrive.
fn spawn_counter<R: Read + Send + 'static>(pipe: Option<R>, limit: u64) -> JoinHandle<Stream> {
    thread::spawn(move || Stream {
        bytes: Vec::new(),
        truncated: pipe.is_some_and(|pipe| {
            let read = io::copy(&mut pipe.take(limit.saturating_add(1)), &mut io::sink());
            read.map_or(true, |bytes| bytes > limit)
        }),
    })
}

/// The leader exited on its own. Background helpers that closed the inherited
/// pipes (a credential-cache daemon, for example) are left running; group members
/// still holding the pipes at the deadline are killed with the group.
fn finish_after_exit(
    mut child: Box<dyn ChildWrapper>,
    readers: Readers,
    status: ExitStatus,
    deadline: Instant,
) -> Result<Finished, RunFailure> {
    if !readers.finish_by(deadline) {
        // Fails with ESRCH when no group member is left; the grace poll still applies.
        let _ = child.start_kill();
        if !readers.finish_by(Instant::now() + KILL_GRACE) {
            // Dropping the handles detaches the readers; they exit once the pipes close.
            return Err(RunFailure::OutputHeld);
        }
    }
    let (stdout, stderr) = readers.collect()?;
    Ok(Finished {
        status,
        stdout,
        stderr,
    })
}

/// Kills the whole process group, reaps it, and gives the readers [`KILL_GRACE`]
/// to reach EOF. Readers still blocked after that are detached; output is discarded.
fn terminate(child: &mut dyn ChildWrapper, readers: Readers) {
    let _ = child.start_kill();
    let _ = child.wait();
    let _ = readers.finish_by(Instant::now() + KILL_GRACE);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::collections::HashMap;
    #[cfg(unix)]
    use std::ffi::OsStr;

    const LABEL: &str = "test command";

    /// Kills a recorded PID with the `kill` binary when dropped, so a failed
    /// assertion still cleans up the background process it was checking.
    #[cfg(unix)]
    struct PidGuard(u32);

    #[cfg(unix)]
    impl Drop for PidGuard {
        fn drop(&mut self) {
            let _ = Command::new("kill")
                .args(["-KILL", &self.0.to_string()])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }

    #[cfg(unix)]
    fn sh(script: &str, args: &[&OsStr]) -> Command {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(script).arg("sh").args(args);
        cmd
    }

    #[cfg(target_os = "linux")]
    fn read_pid(path: &std::path::Path) -> u32 {
        let text = std::fs::read_to_string(path).expect("read pidfile");
        let trimmed = text.trim();
        assert!(!trimmed.is_empty(), "pidfile empty");
        trimmed.parse().expect("pidfile holds a PID")
    }

    #[cfg(target_os = "linux")]
    fn parse_pid(stdout: &[u8]) -> u32 {
        let text = String::from_utf8_lossy(stdout);
        let trimmed = text.trim();
        assert!(!trimmed.is_empty(), "child printed no PID");
        trimmed.parse().expect("child printed a PID")
    }

    /// Alive = /proc/PID present and its State is neither zombie nor dead.
    #[cfg(target_os = "linux")]
    fn is_alive(pid: u32) -> bool {
        let Ok(status) = std::fs::read_to_string(format!("/proc/{pid}/status")) else {
            return false;
        };
        let state = status
            .lines()
            .find_map(|line| line.strip_prefix("State:"))
            .expect("/proc status has a State line")
            .trim();
        !(state.starts_with('Z') || state.starts_with('X'))
    }

    /// A SIGKILLed process closes its pipes a moment before the kernel marks it
    /// a zombie; give it a short window so the check measures the kill, not that race.
    #[cfg(target_os = "linux")]
    fn dies_within(pid: u32, window: Duration) -> bool {
        let limit = Instant::now() + window;
        while is_alive(pid) {
            if Instant::now() >= limit {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }

    #[cfg(target_os = "linux")]
    fn setsid_path() -> std::path::PathBuf {
        which::which("setsid").expect("setsid (util-linux) not found on PATH")
    }

    #[test]
    fn test_redact_userinfo() {
        assert_eq!(
            redact_userinfo(
                "fatal: unable to access 'https://x-access-token:ghp_abc@github.com/o/r.git/': 403"
            ),
            "fatal: unable to access 'https://***@github.com/o/r.git/': 403"
        );
        assert_eq!(redact_userinfo("ssh://git@host/r"), "ssh://***@host/r");
        assert_eq!(
            redact_userinfo("from https://a:b@one.example/x to https://c@two.example/y"),
            "from https://***@one.example/x to https://***@two.example/y"
        );

        // Negative controls: no userinfo, no scheme, or an `@` after the first `/`.
        for unchanged in [
            "https://github.com/o/r.git",
            "plain text naming user@example.com without a scheme",
            "https://host.example/path@not-userinfo",
        ] {
            assert_eq!(redact_userinfo(unchanged), unchanged);
        }
    }

    #[test]
    fn test_stderr_excerpt_redacts_and_truncates() {
        let output = |stderr: &str| RunOutput {
            status: ExitStatus::default(),
            stdout: Vec::new(),
            stderr: stderr.as_bytes().to_vec(),
        };
        // 8 lines, one of them empty: the last 5 non-empty lines start at line3.
        let stderr = "line1\nline2\nline3\n\nline4\nfatal: unable to access 'https://user:tok@host/r.git/'\nline6\nline7\n";
        assert_eq!(STDERR_EXCERPT_LINES, 5);
        assert_eq!(
            stderr_excerpt(&output(stderr)),
            "line3 | line4 | fatal: unable to access 'https://***@host/r.git/' | line6 | line7"
        );

        // Negative control: no stderr, no excerpt.
        assert_eq!(stderr_excerpt(&output("")), "");
    }

    #[test]
    fn test_run_bounded_captures_git_output() {
        let mut version = Command::new("git");
        version.arg("--version");
        let out = run_bounded(version, LABEL, Duration::from_secs(10)).expect("git --version runs");
        assert!(
            out.status.success(),
            "git --version failed: {:?}",
            out.status
        );
        assert!(
            out.stdout.starts_with(b"git version"),
            "unexpected stdout: {:?}",
            String::from_utf8_lossy(&out.stdout)
        );

        // Negative control: the spawn works, the command fails.
        let mut bogus = Command::new("git");
        bogus.arg("definitely-not-a-subcommand");
        let out = run_bounded(bogus, LABEL, Duration::from_secs(10)).expect("git spawns");
        assert!(
            !out.status.success(),
            "bogus git subcommand reported success"
        );
    }

    /// `git hash-object --stdin` in `dir`, outside any repository: the ceiling is the
    /// temp dir, `dir`'s parent, because a ceiling equal to the working directory does not
    /// stop git looking above it.
    fn hash_object_stdin(dir: &std::path::Path) -> Command {
        let mut cmd = Command::new("git");
        cmd.current_dir(dir)
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
            .env("GIT_CONFIG_GLOBAL", NULL_DEVICE)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["hash-object", "--stdin"]);
        cmd
    }

    #[test]
    fn test_run_bounded_with_input_feeds_stdin() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let out = run_bounded_with_input(
            hash_object_stdin(dir.path()),
            LABEL,
            Duration::from_secs(10),
            b"hello\n".to_vec(),
        )
        .expect("git hash-object runs");
        assert!(
            out.status.success(),
            "{:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.stdout, b"ce013625030ba8dba906f756967f9e9ca394464a\n");

        // Negative control: run_bounded binds stdin to the null device, so git hashes
        // empty input.
        let out = run_bounded(
            hash_object_stdin(dir.path()),
            LABEL,
            Duration::from_secs(10),
        )
        .expect("git hash-object runs");
        assert!(
            out.status.success(),
            "{:?}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.stdout, b"e69de29bb2d1d6434b8b29ae775ad8c2e48c5391\n");
    }

    #[test]
    fn test_run_bounded_with_input_returns_when_the_child_ignores_stdin() {
        const INPUT_BYTES: usize = 4 * 1024 * 1024;
        let timeout = Duration::from_secs(10);
        let mut version = Command::new("git");
        version.arg("--version");
        let started = Instant::now();
        let out = run_bounded_with_input(version, LABEL, timeout, vec![b'x'; INPUT_BYTES])
            .expect("git --version runs although it never reads its input");
        assert!(out.status.success(), "{:?}", out.status);
        assert!(out.stdout.starts_with(b"git version"));
        assert!(
            started.elapsed() < timeout,
            "the call took {:?}, past its timeout",
            started.elapsed()
        );
    }

    /// A child that neither reads its input nor exits, given more input than a pipe buffer
    /// holds, is still bounded by the deadline: the writer runs on its own thread, so the
    /// call times out instead of blocking on the write until the child exits.
    #[test]
    #[cfg(unix)]
    fn test_run_bounded_with_input_times_out_when_the_child_neither_reads_nor_exits() {
        const INPUT_BYTES: usize = 4 * 1024 * 1024;
        let timeout = Duration::from_millis(500);
        let started = Instant::now();
        let result =
            run_bounded_with_input(sh("sleep 10", &[]), LABEL, timeout, vec![b'x'; INPUT_BYTES]);
        let elapsed = started.elapsed();
        let err = match result {
            Ok(out) => panic!(
                "a child that neither reads nor exits returned Ok after {elapsed:?}: {:?}",
                out.status
            ),
            Err(e) => e,
        };
        assert!(err.contains(LABEL), "timeout error lacks the label: {err}");
        assert!(
            err.contains("timed out after 0.5s"),
            "timeout error lacks the limit: {err}"
        );
        let bound = timeout + KILL_GRACE + Duration::from_secs(1);
        assert!(elapsed < bound, "the call took {elapsed:?}, past {bound:?}");
    }

    #[test]
    fn test_spawn_failure_names_label() {
        let mut cmd = Command::new("ude-test-no-such-program-7f3a9c");
        cmd.arg("https://user:secret@example.invalid/x");
        let err = match run_bounded(cmd, "fake fetch", Duration::from_secs(10)) {
            Ok(out) => panic!("missing program spawned: {:?}", out.status),
            Err(e) => e,
        };
        assert!(
            err.contains("Failed to spawn"),
            "error lacks spawn context: {err}"
        );
        assert!(err.contains("fake fetch"), "error lacks the label: {err}");
        assert!(!err.contains("secret"), "error leaks an argument: {err}");
        assert!(
            !err.contains("example.invalid"),
            "error leaks an argument: {err}"
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_timeout_kills_group() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let pidfile = dir.path().join("bg.pid");
        let cmd = sh(
            r#"sleep 5 & echo $! > "$1"; sleep 5"#,
            &[pidfile.as_os_str()],
        );

        let start = Instant::now();
        let result = run_bounded(cmd, LABEL, Duration::from_millis(300));
        let elapsed = start.elapsed();
        let grandchild = PidGuard(read_pid(&pidfile));

        let err = match result {
            Ok(out) => panic!("hung child returned Ok after {elapsed:?}: {:?}", out.status),
            Err(e) => e,
        };
        assert!(err.contains(LABEL), "timeout error lacks the label: {err}");
        assert!(
            err.contains("timed out after 0.3s"),
            "timeout error lacks the limit: {err}"
        );
        assert!(elapsed < Duration::from_secs(3), "timeout took {elapsed:?}");
        assert!(
            dies_within(grandchild.0, Duration::from_secs(1)),
            "background grandchild {} survived the timeout: the process group was not killed",
            grandchild.0
        );

        // Negative control: a fast child under the same limit is not killed.
        let out = run_bounded(sh("echo ok", &[]), LABEL, Duration::from_millis(300))
            .expect("fast child returns Ok");
        assert!(out.status.success());
        assert_eq!(out.stdout, b"ok\n");
    }

    #[test]
    #[cfg(unix)]
    fn test_drains_large_output() {
        const MIB: usize = 1_048_576;
        let cmd = sh(
            "head -c 1048576 /dev/zero; head -c 1048576 /dev/zero >&2",
            &[],
        );
        let out = run_bounded(cmd, LABEL, Duration::from_secs(10)).expect("large output drains");
        assert!(out.status.success());
        assert_eq!(out.stdout.len(), MIB, "stdout length");
        assert_eq!(out.stderr.len(), MIB, "stderr length");

        // Negative control: a silent child returns empty buffers and its real status.
        let out = run_bounded(sh("true", &[]), LABEL, Duration::from_secs(10))
            .expect("silent child runs");
        assert!(out.status.success());
        assert!(out.stdout.is_empty(), "stdout not empty: {:?}", out.stdout);
        assert!(out.stderr.is_empty(), "stderr not empty: {:?}", out.stderr);
    }

    #[test]
    #[cfg(unix)]
    fn test_run_bounded_ignoring_grafts_sets_the_null_device() {
        let script = r#"printf "%s" "${GIT_GRAFT_FILE-unset}""#;
        let mut ignoring = sh(script, &[]);
        ignoring.env("GIT_GRAFT_FILE", "/decoy");
        let out = run_bounded_ignoring_grafts(ignoring, LABEL, Duration::from_secs(10))
            .expect("child runs");
        assert_eq!(String::from_utf8_lossy(&out.stdout), NULL_DEVICE);

        // The opposite direction: the plain run still removes the value.
        let mut plain = sh(script, &[]);
        plain.env("GIT_GRAFT_FILE", "/decoy");
        let out = run_bounded(plain, LABEL, Duration::from_secs(10)).expect("child runs");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "unset");
    }

    #[test]
    #[cfg(unix)]
    fn test_env_scrub() {
        // Structural: prepare_command removes every repo-local variable and sets the
        // non-interactive variables, leaving the global config override alone.
        let mut cmd = Command::new("git");
        cmd.env("GIT_DIR", "/decoy")
            .env("GIT_CONFIG_GLOBAL", "/keep");
        prepare_command(&mut cmd);
        let envs: HashMap<&OsStr, Option<&OsStr>> = cmd.get_envs().collect();
        for var in GIT_LOCAL_ENV_VARS {
            assert_eq!(
                envs.get(OsStr::new(var)),
                Some(&None),
                "{var} is not removed"
            );
        }
        assert_eq!(
            envs.get(OsStr::new("GIT_TERMINAL_PROMPT")),
            Some(&Some(OsStr::new("0")))
        );
        assert_eq!(
            envs.get(OsStr::new("GH_PROMPT_DISABLED")),
            Some(&Some(OsStr::new("1")))
        );
        assert_eq!(
            envs.get(OsStr::new("GH_NO_UPDATE_NOTIFIER")),
            Some(&Some(OsStr::new("1")))
        );
        assert_eq!(
            envs.get(OsStr::new("GIT_CONFIG_GLOBAL")),
            Some(&Some(OsStr::new("/keep")))
        );

        // Behavioural: the child really sees the scrubbed environment.
        let script = r#"printf "%s|%s" "${GIT_DIR-unset}" "${GIT_TERMINAL_PROMPT-unset}""#;
        let mut scrubbed = sh(script, &[]);
        scrubbed.env("GIT_DIR", "/decoy");
        let out =
            run_bounded(scrubbed, LABEL, Duration::from_secs(10)).expect("scrubbed child runs");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "unset|0");

        // Negative control: the same command through plain std sees the decoy. The
        // prompt variable is removed so a value exported by the host cannot leak in.
        let mut plain = sh(script, &[]);
        plain
            .env("GIT_DIR", "/decoy")
            .env_remove("GIT_TERMINAL_PROMPT");
        let out = plain.output().expect("plain child runs");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "/decoy|unset");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_background_process_without_pipes_survives() {
        // A background job that closed the inherited pipes survives a normal leader exit.
        let start = Instant::now();
        let out = run_bounded(
            sh("sleep 6 >/dev/null 2>&1 & echo $!", &[]),
            LABEL,
            Duration::from_secs(10),
        )
        .expect("leader exits normally");
        let elapsed = start.elapsed();
        let detached = PidGuard(parse_pid(&out.stdout));
        assert!(elapsed < Duration::from_secs(2), "call took {elapsed:?}");
        assert!(
            is_alive(detached.0),
            "background job without pipes was killed"
        );

        // Negative control: a background job holding the pipes (same group) is killed at
        // the deadline, and the call still returns Ok with the leader's output.
        let start = Instant::now();
        let out = run_bounded(
            sh("sleep 6 & echo $!", &[]),
            LABEL,
            Duration::from_millis(500),
        )
        .expect("leader exited, pipe-holding group member killed");
        let elapsed = start.elapsed();
        let holder = PidGuard(parse_pid(&out.stdout));
        assert!(elapsed < Duration::from_secs(3), "call took {elapsed:?}");
        assert!(
            dies_within(holder.0, Duration::from_secs(1)),
            "pipe-holding background job {} survived",
            holder.0
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_pipe_holder_outside_group_timeout_path() {
        let setsid = setsid_path();
        let dir = tempfile::TempDir::new().expect("tempdir");
        let pidfile = dir.path().join("holder.pid");
        let cmd = sh(
            r#""$2" sleep 10 & echo $! > "$1"; sleep 10"#,
            &[pidfile.as_os_str(), setsid.as_os_str()],
        );

        let start = Instant::now();
        let result = run_bounded(cmd, LABEL, Duration::from_millis(300));
        let elapsed = start.elapsed();
        let holder = PidGuard(read_pid(&pidfile));

        let err = match result {
            Ok(out) => panic!("hung child returned Ok after {elapsed:?}: {:?}", out.status),
            Err(e) => e,
        };
        assert!(err.contains(LABEL), "timeout error lacks the label: {err}");
        assert!(
            err.contains("timed out after 0.3s"),
            "timeout error lacks the limit: {err}"
        );
        assert!(elapsed < Duration::from_secs(5), "timeout took {elapsed:?}");
        // Negative control: the holder really was outside the killed group, so the early
        // return came from the bounded reader join, not from the group kill.
        assert!(is_alive(holder.0), "outside holder {} is dead", holder.0);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_pipe_holder_outside_group_post_exit_path() {
        let setsid = setsid_path();
        let dir = tempfile::TempDir::new().expect("tempdir");
        let pidfile = dir.path().join("holder.pid");
        let cmd = sh(
            r#""$2" sleep 10 & echo $! > "$1""#,
            &[pidfile.as_os_str(), setsid.as_os_str()],
        );

        let start = Instant::now();
        let result = run_bounded(cmd, LABEL, Duration::from_millis(300));
        let elapsed = start.elapsed();
        let holder = PidGuard(read_pid(&pidfile));

        let err = match result {
            Ok(out) => panic!(
                "pipes held open but returned Ok after {elapsed:?}: {:?}",
                out.status
            ),
            Err(e) => e,
        };
        assert!(err.contains(LABEL), "error lacks the label: {err}");
        assert!(
            err.contains("still held open"),
            "error does not name the held pipes: {err}"
        );
        assert!(elapsed < Duration::from_secs(5), "call took {elapsed:?}");
        // Negative control: the holder is alive, so it was outside the group.
        assert!(is_alive(holder.0), "outside holder {} is dead", holder.0);
    }

    #[cfg(unix)]
    const CAPS: OutputCaps = OutputCaps {
        stdout: 1024,
        stderr: 1024,
    };

    #[test]
    #[cfg(unix)]
    fn test_capped_over_limit_is_flagged() {
        let text: String = ('a'..='z').cycle().take(1025).collect();
        let write = |bytes: usize| {
            let cmd = sh(r#"printf %s "$1""#, &[OsStr::new(&text[..bytes])]);
            run_capped(cmd, Duration::from_secs(10), CAPS).expect("the child runs")
        };
        let over = write(1025);
        assert!(over.truncated, "one byte over the limit is flagged");
        assert!(over.status.success(), "the child still exits 0");
        assert!(over.stdout.len() <= 1024, "no more than the limit is kept");

        // Negative control: exactly the limit is complete output.
        let full = write(1024);
        assert!(!full.truncated, "output at the limit is not flagged");
        assert!(full.status.success());
        assert_eq!(full.stdout, &text.as_bytes()[..1024]);
    }

    #[test]
    #[cfg(unix)]
    fn test_capped_endless_writer_ends_early() {
        let timeout = Duration::from_secs(10);
        let start = Instant::now();
        let out = run_capped(sh("while :; do echo line; done", &[]), timeout, CAPS)
            .expect("an endless writer ends before the timeout");
        let elapsed = start.elapsed();
        assert!(out.truncated, "endless output is flagged");
        assert!(elapsed < timeout / 2, "the call took {elapsed:?}");
    }

    #[test]
    #[cfg(unix)]
    fn test_capped_stderr_limit_is_flagged() {
        let write = |bytes: &str| {
            let cmd = sh(
                r#"head -c "$1" /dev/zero >&2; echo ok"#,
                &[OsStr::new(bytes)],
            );
            run_capped(cmd, Duration::from_secs(10), CAPS).expect("the child runs")
        };
        // The pattern names every field, so a field for stderr bytes would not compile.
        let CappedOutput {
            status,
            stdout,
            truncated,
        } = write("1048576");
        assert!(truncated, "stderr over its limit is flagged");
        assert!(status.success());
        assert_eq!(stdout, b"ok\n");

        // Negative control: exactly the limit is not flagged.
        assert!(!write("1024").truncated);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_capped_timeout_kills_group() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let pidfile = dir.path().join("bg.pid");
        let cmd = sh(
            r#"sleep 5 & echo $! > "$1"; sleep 5"#,
            &[pidfile.as_os_str()],
        );

        let start = Instant::now();
        let result = run_capped(cmd, Duration::from_millis(300), CAPS);
        let elapsed = start.elapsed();
        let grandchild = PidGuard(read_pid(&pidfile));

        assert_eq!(result.err(), Some(CappedError::TimedOut));
        assert!(elapsed < Duration::from_secs(3), "timeout took {elapsed:?}");
        assert!(
            dies_within(grandchild.0, Duration::from_secs(1)),
            "background grandchild {} survived the timeout: the process group was not killed",
            grandchild.0
        );

        // Negative control: a fast child under the same limit is not killed.
        let out = run_capped(sh("echo ok", &[]), Duration::from_millis(300), CAPS)
            .expect("fast child returns Ok");
        assert!(out.status.success());
        assert_eq!(out.stdout, b"ok\n");
    }

    #[test]
    #[cfg(unix)]
    fn test_capped_missing_program_is_spawn_error() {
        let cmd = Command::new("ude-test-no-such-program-7f3a9c");
        let result = run_capped(cmd, Duration::from_secs(10), CAPS);
        assert_eq!(result.err(), Some(CappedError::Spawn));
    }

    #[test]
    #[cfg(unix)]
    fn test_capped_reports_exit_status() {
        let cmd = sh("echo partial; exit 3", &[]);
        let out = run_capped(cmd, Duration::from_secs(10), CAPS)
            .expect("a failing command is not a runner error");
        assert_eq!(out.status.code(), Some(3));
        assert_eq!(out.stdout, b"partial\n");
        assert!(!out.truncated);
    }

    /// Output that could not be read to its end is not complete output.
    #[test]
    fn test_capped_read_error_is_flagged() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("read failed"))
            }
        }
        for reader in [
            spawn_reader(Some(Broken), Some(1024)),
            spawn_counter(Some(Broken), 1024),
        ] {
            let stream = reader.join().expect("the reader does not panic");
            assert!(stream.truncated, "a failed read is flagged");
        }
    }
}
