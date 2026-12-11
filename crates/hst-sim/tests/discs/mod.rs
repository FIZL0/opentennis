//! The discs hst-sim's disc tests run on, and each disc's archives unpacked once per test file (T157a).
//!
//! A normal run tests the US disc only; the European and Japanese discs (when present in `fixtures/discs/`) join on
//! a full run, `HST_FULL_TESTS=1` (tools/release.sh sets it). An archive a test unpacks through [`Unpacked`] stays
//! unpacked for the rest of the test binary, so the file's other tests (and the same test's other characters) take
//! the same bytes without reading and decompressing them again.
#![allow(dead_code)]

use hst_data::exe::Release;
use hst_data::fixture::{self, Disc};
use hst_data::iso::Iso;
use hst_data::xb::Archive;
use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, OnceLock};

/// A full run (`HST_FULL_TESTS=1`): every disc present, not just the US one.
pub fn full() -> bool {
    std::env::var("HST_FULL_TESTS").is_ok_and(|v| !v.is_empty() && v != "0")
}

/// The discs a test runs on, US first ([`fixture::discs`]): every one present on a full run ([`full`]), the US disc
/// alone otherwise (saying which it left out).
#[track_caller]
pub fn present() -> Vec<Disc> {
    let mut all = fixture::discs();
    if !full() {
        for d in all.iter().filter(|d| d.release != Release::Us) {
            eprintln!("skipped on {}: a normal run (HST_FULL_TESTS=1 runs it)", d.name());
        }
        all.retain(|d| d.release == Release::Us);
    }
    all
}

/// One archive's files, decompressed: (name as stored, bytes or why they wouldn't unpack).
pub type Files = Vec<(String, Result<Arc<[u8]>, String>)>;

/// One archive's place in the cache: filled once, None when the disc has no such archive.
type Slot = Arc<OnceLock<Option<Arc<Files>>>>;

/// A disc whose archives are unpacked when first asked for and kept for the rest of the test binary.
pub struct Unpacked {
    pub disc: Disc,
    archives: Mutex<HashMap<String, Slot>>,
}

/// [`present`]'s discs, each [`Unpacked`], shared by every test in the binary.
#[track_caller]
pub fn unpacked() -> &'static [Unpacked] {
    static ALL: OnceLock<Vec<Unpacked>> = OnceLock::new();
    ALL.get_or_init(|| present().into_iter().map(|disc| Unpacked { disc, archives: Default::default() }).collect())
}

impl Unpacked {
    /// Its serial, region and version (`"SCUS-97610 US 1.00"`).
    pub fn name(&self) -> &'static str {
        self.disc.name()
    }

    /// The disc, opened afresh, for what a test reads past the cache (the port's own disc reads).
    pub fn iso(&self) -> Iso {
        self.disc.iso()
    }

    /// File `path` off the disc as [`Iso::read`] gives it (not kept: reading is cheap, unpacking isn't).
    pub fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        self.disc.iso().read(path)
    }

    /// Every file of archive `path` (`PCANI/PC03ANI.XB`), decompressed; None when the disc has no such archive.
    /// Panics on an archive that doesn't parse, as the tests' own `unwrap`s did.
    pub fn archive(&self, path: &str) -> Option<Arc<Files>> {
        let key = path.to_ascii_uppercase();
        let slot = self.archives.lock().unwrap().entry(key).or_default().clone();
        slot.get_or_init(|| {
            let data = self.read(path).ok()?;
            let arc = Archive::parse(&data).unwrap_or_else(|e| panic!("{}: {path}: {e}", self.name()));
            let files = arc.entries.iter().map(|e| (e.name.clone(), arc.read(e).map(Arc::from).map_err(|err| err.to_string()))).collect();
            Some(Arc::new(files))
        })
        .clone()
    }

    /// The first file of archive `path` whose lower-case name `pick` takes; panics if it wouldn't unpack.
    pub fn file(&self, path: &str, pick: impl Fn(&str) -> bool) -> Option<Arc<[u8]>> {
        let files = self.archive(path)?;
        let (name, data) = files.iter().find(|(n, _)| pick(&n.to_ascii_lowercase()))?;
        Some(data.clone().unwrap_or_else(|e| panic!("{}: {path}: {name}: {e}", self.name())))
    }
}
