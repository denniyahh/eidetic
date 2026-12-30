use super::super::store::{PublicationBoundary, with_publication_probe};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const DEADLINE: Duration = Duration::from_secs(15);
const HELPER: &str = "scan::history::tests::publication_child";
const ROLE: &str = "EIDETIC_HISTORY_TEST_ROLE";

pub(super) struct Process {
    child: Child,
    barrier: PathBuf,
}

impl Process {
    pub(super) fn start(fixture: &Path, role: &str) -> Self {
        let barrier = fixture.join(role);
        fs::create_dir(&barrier).unwrap();
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", HELPER, "--nocapture"])
            .env_clear()
            .env(ROLE, role)
            .env("EIDETIC_HISTORY_TEST_BARRIER", &barrier)
            .env("HOME", fixture.join("home"))
            .env("XDG_STATE_HOME", fixture.join("state"))
            .current_dir(fixture)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        Self { child, barrier }
    }

    pub(super) fn wait_at(&mut self, point: &str) -> Option<String> {
        let path = self.barrier.join(format!("{point}.ready"));
        let deadline = Instant::now() + DEADLINE;
        while !path.exists() {
            assert!(
                self.child.try_wait().unwrap().is_none(),
                "helper exited before {point}"
            );
            assert!(Instant::now() < deadline, "helper never reached {point}");
            thread::sleep(Duration::from_millis(5));
        }
        let data = fs::read_to_string(path).unwrap();
        (!data.is_empty()).then_some(data)
    }

    pub(super) fn resume(&self, point: &str) {
        fs::write(self.barrier.join(format!("{point}.resume")), []).unwrap();
    }

    pub(super) fn kill(mut self) {
        self.child.kill().unwrap();
        assert!(!self.child.wait().unwrap().success());
    }

    pub(super) fn finish(mut self) -> Vec<u8> {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "helper failed: {status}");
                return fs::read(self.barrier.join("listing.json")).unwrap();
            }
            assert!(Instant::now() < deadline, "helper did not finish");
            thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn pause(barrier: &Path, point: &str, data: &str) {
    // Publish readiness only after the full result is available to the parent.
    let temp = barrier.join(format!("{point}.writing"));
    fs::write(&temp, data).unwrap();
    fs::rename(temp, barrier.join(format!("{point}.ready"))).unwrap();
    let resume = barrier.join(format!("{point}.resume"));
    let deadline = Instant::now() + DEADLINE;
    while !resume.exists() {
        assert!(Instant::now() < deadline, "parent did not release {point}");
        thread::sleep(Duration::from_millis(5));
    }
}

pub(super) fn run_child() {
    use crate::cli::{Cli, Commands, ScanFormat};
    use clap::Parser;

    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let barrier = PathBuf::from(std::env::var_os("EIDETIC_HISTORY_TEST_BARRIER").unwrap());
    let probe_role = role.clone();
    let role = role.as_str();
    let signal = barrier.clone();
    let probe = move |event: PublicationBoundary<'_>| {
        let barrier = &signal;
        match (probe_role.as_str(), event) {
            ("first-writer", PublicationBoundary::BeforeBootstrap) => {
                pause(barrier, "bootstrap", "");
            }
            ("first-writer" | "before-catalog", PublicationBoundary::BodySynced(id)) => {
                pause(barrier, "body", id);
            }
            ("after-catalog", PublicationBoundary::AfterReplace) => {
                pause(barrier, "visible", "");
            }
            ("missing-reader", PublicationBoundary::MissingCatalog) => {
                pause(barrier, "missing", "");
            }
            ("existing-reader", PublicationBoundary::BeforeCatalogOpen) => {
                pause(barrier, "open", "");
            }
            _ => {}
        }
        Ok(())
    };
    let listing = with_publication_probe(probe, || {
        if role.ends_with("-reader") {
            let mut bytes = Vec::new();
            super::super::list(ScanFormat::Json, &mut bytes)?;
            return Ok::<Vec<u8>, String>(bytes);
        }
        let args = Cli::try_parse_from([
            "eidetic",
            "scan",
            "--include",
            "directories",
            "--save",
            "--baseline",
            role,
            "--format",
            "json",
        ])
        .unwrap();
        let Commands::Scan(args) = args.command else {
            unreachable!("fixture invokes a scan");
        };
        let mut bytes = Vec::new();
        super::super::save(&args, &mut bytes)?;
        Ok(bytes)
    })
    .unwrap_or_else(|error| panic!("publication helper failed: {error}"));
    fs::write(barrier.join("listing.json"), listing).expect("write helper result");
}
