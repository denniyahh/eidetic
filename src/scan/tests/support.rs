//! A synthetic host with fake executables.

use super::{Scan, registered};
use crate::records::live::Collector;
use crate::scan::ScanEnv;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tempfile::TempDir;

/// A temporary host with `home`, `bin`, `system`, `work` and `calls`. Write every script
/// before the first scan. `bin` is the only PATH entry, so a script names other programs by
/// their absolute path.
pub(in crate::scan) struct FakeHost {
    root: TempDir,
    vars: Vec<(&'static str, OsString)>,
}

impl FakeHost {
    pub(in crate::scan) fn new() -> Self {
        let root = tempfile::tempdir().expect("create isolated root");
        for name in ["home", "bin", "system", "work", "calls"] {
            fs::create_dir(root.path().join(name)).unwrap();
        }
        Self {
            root,
            vars: Vec::new(),
        }
    }

    pub(in crate::scan) fn path(&self, below_root: &str) -> PathBuf {
        self.root.path().join(below_root)
    }

    /// Writes a file and its parent directories.
    pub(in crate::scan) fn file(&self, below_root: &str, content: &str) {
        let path = self.path(below_root);
        fs::create_dir_all(path.parent().expect("a parent")).unwrap();
        fs::write(path, content).unwrap();
    }

    /// Writes a shell script anywhere on the host.
    pub(in crate::scan) fn script(&self, below_root: &str, body: &str) {
        self.file(below_root, &format!("#!/bin/sh\n{body}\n"));
        set_mode(&self.path(below_root), 0o755);
    }

    /// Sets one variable of the snapshot. The test process keeps its own environment.
    pub(in crate::scan) fn set(&mut self, name: &'static str, value: impl Into<OsString>) {
        self.vars.push((name, value.into()));
    }

    pub(in crate::scan) fn env(&self) -> ScanEnv {
        let mut env = ScanEnv::for_tests(self.root.path());
        env.vars.extend(self.vars.iter().cloned());
        env
    }

    pub(in crate::scan) fn scan(&self, collector: Collector) -> Scan {
        Scan::of(&registered(collector), || self.env())
    }

    /// [`Self::scan`] with a shorter limit for the whole collector.
    pub(in crate::scan) fn scan_within(&self, collector: Collector, limit: Duration) -> Scan {
        let mut specs = registered(collector);
        for spec in &mut specs {
            spec.limit = limit;
        }
        Scan::of(&specs, || self.env())
    }

    /// What a script wrote to `calls/NAME`. `None` when it never ran.
    pub(in crate::scan) fn calls(&self, name: &str) -> Option<String> {
        fs::read_to_string(self.path("calls").join(name)).ok()
    }
}

/// A directory without any permission. Dropping it restores access, so it must be dropped
/// before the temporary root.
pub(in crate::scan) struct Denied(PathBuf);

impl Denied {
    /// `None` when the current user can read the directory anyway, as root can.
    pub(in crate::scan) fn new(path: &Path) -> Option<Self> {
        set_mode(path, 0o000);
        let denied = Self(path.into());
        if fs::read_dir(path).is_ok() {
            eprintln!("skipped: this user can read a directory with mode 000");
            return None;
        }
        Some(denied)
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        set_mode(&self.0, 0o700);
    }
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("change the mode");
}
