//! The catalog rename is the sole publication point. Writers cooperate via
//! a separate stable lock. A body without a catalog entry is never visible.
use super::{
    Capture, INCOMPATIBLE, INVALID, LIMIT, Report, ScanProjection, ScopeEvidence, ScopeProofs,
    Target, VERSION,
    codec::{self, StoredSnapshot},
    complete_scopes, valid_baseline, valid_id,
};
use crate::records::live::CollectorScope;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const IO: &str = "history.unavailable";
const MAX_CATALOG: u64 = 8 * 1024 * 1024;
const MAX_BODY: u64 = 64 * 1024 * 1024;
const MAX_CAPTURES: usize = 10_000;
const MAX_BASELINES: usize = 10_000;
const CATALOG_OPEN_ATTEMPTS: usize = 3;
const CATALOG: &str = "catalog.json";
const LOCK: &str = "writer.lock";
const BODIES: &str = "bodies";

#[derive(Clone, Copy)]
enum EntryMode {
    File,
    PrivateDirectory,
    StateParent,
}

// Faults and synchronization belong to the test executable and are thread-local.
#[cfg(test)]
pub(super) enum PublicationBoundary<'a> {
    BeforeBootstrap,
    BeforeCatalogOpen,
    MissingCatalog,
    BeforeCatalogRecheck,
    BeforeCatalogStage(&'a mut u64),
    BeforeBodyInstall(&'a Path),
    BodySynced(&'a str),
    AfterReplace,
}

#[cfg(test)]
type PublicationProbe = Box<dyn for<'a> FnMut(PublicationBoundary<'a>) -> Result<(), &'static str>>;

#[cfg(test)]
thread_local! {
    static PUBLICATION_PROBE: std::cell::RefCell<Option<PublicationProbe>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(super) fn with_publication_probe<T>(
    probe: impl for<'a> FnMut(PublicationBoundary<'a>) -> Result<(), &'static str> + 'static,
    run: impl FnOnce() -> T,
) -> T {
    struct RemoveProbe;
    impl Drop for RemoveProbe {
        fn drop(&mut self) {
            PUBLICATION_PROBE.with_borrow_mut(|probe| *probe = None);
        }
    }

    PUBLICATION_PROBE.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(Box::new(probe));
    });
    let _guard = RemoveProbe;
    run()
}

#[cfg(test)]
fn probe(boundary: PublicationBoundary<'_>) -> Result<(), &'static str> {
    PUBLICATION_PROBE
        .with_borrow_mut(|probe| probe.as_mut().map_or(Ok(()), |probe| probe(boundary)))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Catalog {
    version: u16,
    pub(super) captures: Vec<Capture>,
    pub(super) baselines: Vec<Baseline>,
    pub(super) last_complete: Vec<LastComplete>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Baseline {
    pub(super) name: String,
    pub(super) id: String,
}

#[derive(Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LastComplete {
    pub(super) id: String,
    pub(super) at: CollectorScope,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Lineage<'a> {
    target_id: Option<&'a str>,
    at: CollectorScope,
    representation_version: u16,
    normalization_version: u16,
    evidence: &'a ScopeEvidence,
}

impl Catalog {
    fn empty() -> Self {
        Self {
            version: VERSION,
            captures: vec![],
            baselines: vec![],
            last_complete: vec![],
        }
    }

    fn validate(&self, store: &Store) -> Result<(), &'static str> {
        if self.version != VERSION {
            return Err(INCOMPATIBLE);
        }
        if self.captures.len() > MAX_CAPTURES || self.baselines.len() > MAX_BASELINES {
            return Err(LIMIT);
        }
        let mut ids = BTreeSet::new();
        let mut previous = 0;
        for entry in &self.captures {
            entry.validate()?;
            if entry.sequence <= previous || !ids.insert(entry.id.as_str()) {
                return Err(INVALID);
            }
            previous = entry.sequence;
            let metadata = store
                .check(&store.body(&entry.id), EntryMode::File)?
                .ok_or(INVALID)?;
            if metadata.len() == 0 || metadata.len() > MAX_BODY {
                return Err(INVALID);
            }
        }
        let mut previous = "";
        for baseline in &self.baselines {
            if !valid_baseline(&baseline.name)
                || baseline.name.as_str() <= previous
                || !ids.contains(baseline.id.as_str())
            {
                return Err(INVALID);
            }
            previous = &baseline.name;
        }
        if self.last_complete != self.latest_complete() {
            return Err(INVALID);
        }
        Ok(())
    }

    /// All members already belong to captures ordered by checked sequence. A
    /// later eligible capture replaces only the reference for its own lineage.
    fn latest_complete(&self) -> Vec<LastComplete> {
        let mut latest = BTreeMap::new();
        for capture in &self.captures {
            for scope in &capture.complete_scopes {
                latest.insert(
                    Lineage {
                        target_id: capture.target.stable_id(),
                        at: scope.at,
                        representation_version: capture.representation_version,
                        normalization_version: capture.normalization_version,
                        evidence: &scope.evidence,
                    },
                    capture.id.as_str(),
                );
            }
        }
        latest
            .into_iter()
            .map(|(key, id)| LastComplete {
                id: id.to_owned(),
                at: key.at,
            })
            .collect()
    }

    fn baseline_position(&self, name: &str) -> Result<usize, &'static str> {
        match self
            .baselines
            .binary_search_by(|entry| entry.name.as_str().cmp(name))
        {
            Ok(_) => Err("history.baseline-exists"),
            Err(_) if self.baselines.len() >= MAX_BASELINES => Err(LIMIT),
            Err(index) => Ok(index),
        }
    }

    fn insert_baseline(&mut self, position: usize, name: &str, id: &str) {
        self.baselines.insert(
            position,
            Baseline {
                name: name.to_owned(),
                id: id.to_owned(),
            },
        );
    }
}

pub(super) struct Store {
    root: PathBuf,
    owner: u32,
}

impl Store {
    fn resolve() -> Result<Self, &'static str> {
        let dirs = directories::BaseDirs::new().ok_or(IO)?;
        let state = dirs.state_dir().filter(|p| p.is_absolute()).ok_or(IO)?;
        Self::at(state.join("eidetic/history"))
    }

    pub(super) fn at(root: PathBuf) -> Result<Self, &'static str> {
        Ok(Self {
            root,
            owner: fs::metadata("/proc/self").map_err(|_| IO)?.uid(),
        })
    }

    fn body(&self, id: &str) -> PathBuf {
        self.root.join(BODIES).join(format!("{id}.json"))
    }

    fn read_capture(&self, catalog: &Catalog, id: &str) -> Result<StoredSnapshot, &'static str> {
        let entry = catalog
            .captures
            .iter()
            .find(|entry| entry.id == id)
            .ok_or("history.unknown-id")?;
        self.check(&self.root.join(BODIES), EntryMode::PrivateDirectory)?
            .ok_or(INVALID)?;
        let bytes = self.read(&self.body(&entry.id), MAX_BODY)?.ok_or(INVALID)?;
        codec::decode(&bytes, entry)
    }

    fn check(&self, path: &Path, mode: EntryMode) -> Result<Option<Metadata>, &'static str> {
        let meta = match fs::symlink_metadata(path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(IO),
        };
        let valid = match mode {
            EntryMode::File => meta.is_file() && meta.mode() & 0o7777 == 0o600,
            EntryMode::PrivateDirectory => meta.is_dir() && meta.mode() & 0o7777 == 0o700,
            EntryMode::StateParent => meta.is_dir() && meta.mode() & 0o7022 == 0,
        };
        if !valid || meta.uid() != self.owner {
            return Err(INVALID);
        }
        Ok(Some(meta))
    }

    fn directory(&self, path: &Path, mode: EntryMode) -> Result<(), &'static str> {
        match fs::DirBuilder::new().mode(0o700).create(path) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            Err(_) => return Err(IO),
        }
        self.check(path, mode)?.ok_or(INVALID)?;
        // Also sync entries left behind by an interrupted initializer.
        sync(path)?;
        sync(path.parent().ok_or(IO)?)
    }

    fn read(&self, path: &Path, limit: u64) -> Result<Option<Vec<u8>>, &'static str> {
        let is_catalog = path.file_name().is_some_and(|name| name == CATALOG);
        let same_file = |left: &Metadata, right: &Metadata| {
            left.ino() == right.ino() && left.dev() == right.dev()
        };
        for _ in 0..CATALOG_OPEN_ATTEMPTS {
            let Some(before) = self.check(path, EntryMode::File)? else {
                return Ok(None);
            };
            if before.len() > limit {
                return Err(LIMIT);
            }
            #[cfg(test)]
            if is_catalog {
                probe(PublicationBoundary::BeforeCatalogOpen)?;
            }
            let file = File::open(path).map_err(|_| IO)?;
            let opened = file.metadata().map_err(|_| IO)?;
            if !opened.is_file() || opened.mode() & 0o7777 != 0o600 || opened.uid() != self.owner {
                return Err(INVALID);
            }
            if opened.len() > limit {
                return Err(LIMIT);
            }
            let after = self.check(path, EntryMode::File)?.ok_or(INVALID)?;
            if is_catalog {
                // The atomic replacement may have happened between path checks and open.
                // Accept a checked generation and read all its bytes from that descriptor.
                if !same_file(&opened, &before) && !same_file(&opened, &after) {
                    continue;
                }
            } else if !same_file(&opened, &before) || !same_file(&opened, &after) {
                return Err(INVALID);
            }
            let mut bytes = Vec::new();
            file.take(limit + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| IO)?;
            if bytes.len() as u64 > limit {
                return Err(LIMIT);
            }
            return Ok(Some(bytes));
        }
        Err("history.busy")
    }

    fn catalog(&self) -> Result<Option<Catalog>, &'static str> {
        let bodies = self.root.join(BODIES);
        let has_bodies = self.check(&bodies, EntryMode::PrivateDirectory)?.is_some();
        let path = self.root.join(CATALOG);
        let initial = self.read(&path, MAX_CATALOG)?;
        #[cfg(test)]
        if initial.is_none() {
            probe(PublicationBoundary::MissingCatalog)?;
        }
        let bytes = match initial {
            Some(bytes) => bytes,
            // A first writer can initialize the catalog and install a body
            // between a reader's failed open and its directory check.
            None if has_bodies && fs::read_dir(bodies).map_err(|_| IO)?.next().is_some() => {
                #[cfg(test)]
                probe(PublicationBoundary::BeforeCatalogRecheck)?;
                self.read(&path, MAX_CATALOG)?.ok_or(INVALID)?
            }
            None => return Ok(None),
        };
        let catalog: Catalog = super::decode_document(&bytes)?;
        catalog.validate(self)?;
        Ok(Some(catalog))
    }

    fn replace(&self, staged: tempfile::NamedTempFile, id: Option<&str>) -> Result<(), String> {
        let path = self.root.join(CATALOG);
        self.check(&path, EntryMode::File)?;
        staged.persist(path).map_err(|_| IO)?;
        let uncertain = || match id {
            Some(id) => format!("history.uncertain-commit id:{id}"),
            None => IO.into(),
        };
        #[cfg(test)]
        if id.is_some() {
            probe(PublicationBoundary::AfterReplace).map_err(|_| uncertain())?;
        }
        sync(&self.root).map_err(|_| uncertain())
    }

    fn lock(&self, create: bool) -> Result<File, &'static str> {
        let path = self.root.join(LOCK);
        if self.check(&path, EntryMode::File)?.is_none() && !create {
            return Err("history.unknown-id");
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(create)
            .truncate(false)
            .mode(0o600)
            .open(&path)
            .map_err(|_| IO)?;
        let named = self.check(&path, EntryMode::File)?.ok_or(INVALID)?;
        let held = lock.metadata().map_err(|_| IO)?;
        if named.dev() != held.dev() || named.ino() != held.ino() {
            return Err(INVALID);
        }
        lock.try_lock().map_err(|e| match e {
            std::fs::TryLockError::WouldBlock => "history.busy",
            std::fs::TryLockError::Error(_) => IO,
        })?;
        Ok(lock)
    }
}

/// Readers never initialize the store or acquire a writer lock.
pub(super) struct Reader {
    store: Store,
    pub(super) catalog: Catalog,
}

impl Reader {
    pub(super) fn open() -> Result<Self, &'static str> {
        Self::open_at(Store::resolve()?)
    }

    pub(super) fn open_at(store: Store) -> Result<Self, &'static str> {
        let parent = store.root.parent().ok_or(IO)?;
        if store.check(parent, EntryMode::StateParent)?.is_none()
            || store
                .check(&store.root, EntryMode::PrivateDirectory)?
                .is_none()
        {
            return Ok(Self {
                store,
                catalog: Catalog::empty(),
            });
        }
        store.check(&store.root.join(LOCK), EntryMode::File)?;
        let catalog = store.catalog()?.unwrap_or_else(Catalog::empty);
        Ok(Self { store, catalog })
    }

    pub(super) fn read_capture(&self, id: &str) -> Result<StoredSnapshot, &'static str> {
        self.store.read_capture(&self.catalog, id)
    }
}

fn sync(dir: &Path) -> Result<(), &'static str> {
    File::open(dir)
        .and_then(|dir| dir.sync_all())
        .map_err(|_| IO)
}

fn temporary(dir: &Path) -> Result<tempfile::NamedTempFile, &'static str> {
    tempfile::Builder::new()
        .prefix(".stage-")
        .rand_bytes(24)
        .tempfile_in(dir)
        .map_err(|_| IO)
}

/// Bound serialization as it happens, including JSON escaping.
struct Bounded<'a> {
    file: &'a mut File,
    remaining: u64,
}
impl Write for Bounded<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() as u64 > self.remaining {
            self.remaining = 0;
            return Err(io::Error::other(LIMIT));
        }
        let n = self.file.write(bytes)?;
        self.remaining -= n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

fn stage(
    mut file: tempfile::NamedTempFile,
    value: &impl Serialize,
    limit: u64,
) -> Result<tempfile::NamedTempFile, &'static str> {
    if file.as_file().metadata().map_err(|_| IO)?.mode() & 0o7777 != 0o600 {
        return Err(INVALID);
    }
    let mut out = io::BufWriter::new(Bounded {
        file: file.as_file_mut(),
        remaining: limit,
    });
    if serde_json::to_writer(&mut out, value).is_err() || out.flush().is_err() {
        return Err(if out.get_ref().remaining == 0 {
            LIMIT
        } else {
            IO
        });
    }
    drop(out);
    file.as_file().sync_all().map_err(|_| IO)?;
    Ok(file)
}

pub(super) struct Writer {
    store: Store,
    catalog: Catalog,
    _lock: File,
}

impl Writer {
    pub(super) fn open() -> Result<Self, String> {
        Self::open_at(Store::resolve()?)
    }

    pub(super) fn open_existing() -> Result<Self, String> {
        let store = Store::resolve()?;
        let app = store.root.parent().ok_or(IO)?;
        store
            .check(app, EntryMode::StateParent)?
            .ok_or("history.unknown-id")?;
        store
            .check(&store.root, EntryMode::PrivateDirectory)?
            .ok_or("history.unknown-id")?;
        let lock = store.lock(false)?;
        let catalog = store.catalog()?.ok_or("history.unknown-id")?;
        Ok(Self {
            store,
            catalog,
            _lock: lock,
        })
    }

    pub(super) fn open_at(store: Store) -> Result<Self, String> {
        let app = store.root.parent().ok_or(IO)?;
        let state = app.parent().ok_or(IO)?;
        // Sync each newly created ancestor as well as the managed directories.
        let mut missing = Vec::new();
        for dir in state.ancestors() {
            if dir.try_exists().map_err(|_| IO)? {
                break;
            }
            missing.push(dir);
        }
        for dir in missing.into_iter().rev() {
            store.directory(dir, EntryMode::PrivateDirectory)?;
        }
        store.directory(app, EntryMode::StateParent)?;
        store.directory(&store.root, EntryMode::PrivateDirectory)?;
        let lock = store.lock(true)?;
        store.directory(&store.root.join(BODIES), EntryMode::PrivateDirectory)?;
        let catalog = match store.catalog()? {
            Some(catalog) => catalog,
            None => {
                #[cfg(test)]
                probe(PublicationBoundary::BeforeBootstrap)?;
                let empty = Catalog::empty();
                store.replace(stage(temporary(&store.root)?, &empty, MAX_CATALOG)?, None)?;
                empty
            }
        };
        if catalog.captures.len() >= MAX_CAPTURES {
            return Err(LIMIT.into());
        }
        Ok(Self {
            store,
            catalog,
            _lock: lock,
        })
    }

    pub(super) fn check_baseline_available(&self, name: &str) -> Result<(), &'static str> {
        self.catalog.baseline_position(name).map(|_| ())
    }

    pub(super) fn name_baseline(mut self, name: &str, id: &str) -> Result<(), String> {
        let position = self.catalog.baseline_position(name)?;
        self.store.read_capture(&self.catalog, id)?;
        self.catalog.insert_baseline(position, name, id);
        let catalog = stage(temporary(&self.store.root)?, &self.catalog, MAX_CATALOG)?;
        self.store.replace(catalog, Some(id))
    }

    pub(super) fn publish(
        mut self,
        scan: &ScanProjection,
        report: &Report<'_>,
        evidence: &ScopeProofs,
        target: Target,
        baseline: Option<&str>,
    ) -> Result<Capture, String> {
        let position = baseline
            .map(|name| self.catalog.baseline_position(name))
            .transpose()?;
        let sequence = self
            .catalog
            .captures
            .last()
            .map_or(0, |entry| entry.sequence)
            .checked_add(1)
            .ok_or(LIMIT)?;
        let bodies = self.store.root.join(BODIES);
        let temp = temporary(&bodies)?;
        let id = temp
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(".stage-"))
            .filter(|id| valid_id(id))
            .ok_or(INVALID)?
            .to_owned();
        let capture = Capture {
            id,
            sequence,
            target,
            captured_at: scan.captured_at,
            representation_version: scan.representation_version,
            normalization_version: scan.normalization_version,
            digest: report.digest.clone(),
            summary: report.summary.clone(),
            complete_scopes: complete_scopes(scan, evidence),
        };
        capture.validate()?;
        let body = stage(
            temp,
            &codec::encode(&capture, scan, report, evidence),
            MAX_BODY,
        )?;
        self.catalog.captures.push(capture.clone());
        self.catalog.last_complete = self.catalog.latest_complete();
        if let Some((name, position)) = baseline.zip(position) {
            self.catalog.insert_baseline(position, name, &capture.id);
        }
        // A rejected catalog must not leave a new body. Stage both files
        // before installation, then make the synced body visible by rename
        // of the catalog.
        let catalog_limit = MAX_CATALOG;
        #[cfg(test)]
        let catalog_limit = {
            let mut limit = catalog_limit;
            probe(PublicationBoundary::BeforeCatalogStage(&mut limit))?;
            limit
        };
        let catalog = stage(temporary(&self.store.root)?, &self.catalog, catalog_limit)?;
        let body_path = self.store.body(&capture.id);
        #[cfg(test)]
        probe(PublicationBoundary::BeforeBodyInstall(&body_path))?;
        body.persist_noclobber(body_path).map_err(|_| IO)?;
        sync(&bodies)?;
        #[cfg(test)]
        probe(PublicationBoundary::BodySynced(&capture.id))?;
        self.store.replace(catalog, Some(&capture.id))?;
        Ok(capture)
    }
}
