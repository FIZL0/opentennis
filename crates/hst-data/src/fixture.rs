//! Test-only: the user's disc and the recordings in `fixtures/` for the tests of every crate (on through the
//! `testing` feature). Neither is ever in git (both are game data), so a test skips when its data is missing, saying
//! so on stderr; a run that has to check the port against the game sets `HST_REQUIRE_DISC=1` (tools/check.sh does)
//! and then a missing file fails the test instead of letting it pass without checking anything.
//!
//! Tests read only `fixtures/`, never `context/` (scratch that `tools/context_prune.py` clears): a recording a test
//! needs is copied into `fixtures/<task>/` when the test lands.
//!
//! The readers return what `std` would, so a test's `let Ok(..) = .. else { return }` stays as it is.
//!
//! A git worktree (a runner slot, `git worktree add`) links the main checkout's `fixtures/` (runner.toml `links`);
//! one without the link, or a file only another checkout has, is taken from the main checkout's or another
//! worktree's. `tools/context_sync.py` copies a worktree's own into the main checkout's (run by `tools/done.sh`).

use crate::exe::Release;
use crate::iso::Iso;
use std::io;
use std::path::{Path, PathBuf};

/// The disc image's file name, in the repo root.
pub const ISO: &str = "Hot Shots Tennis (USA).iso";

/// The disc image's path, for a test that hands it on as a file name (the Bevy app's `Args::iso`); check
/// [`has_iso`] first. Relative to the working directory, which cargo sets to the test's own crate (`crates/<name>`)
/// when it runs a test binary, so it names the repo root's disc. Not built from `env!("CARGO_MANIFEST_DIR")`: sccache
/// hands a worktree a copy of this crate compiled in another checkout, the path baked into it then names that checkout
/// (T12: a deleted slot dir), and every test in this worktree that reads the disc failed.
pub const ISO_PATH: &str = "../../Hot Shots Tennis (USA).iso";

/// The repo root (for the disc, `fixtures/` and `research/`): the running test crate's (cargo sets
/// `CARGO_MANIFEST_DIR` when it runs a test), else the one this crate was built in, else the one holding the test
/// binary's `target/`. Found at run time for the sccache reason at [`ISO_PATH`].
pub fn root() -> &'static Path {
    static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let is_root = |p: &Path| p.join("crates/hst-data/Cargo.toml").is_file();
        let built = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
        let running = std::env::var_os("CARGO_MANIFEST_DIR").map(|d| PathBuf::from(d).join("../.."));
        let exe = std::env::current_exe().ok().and_then(|e| e.ancestors().find(|a| is_root(a)).map(Path::to_path_buf));
        running.into_iter().chain([built.clone()]).chain(exe).find(|p| is_root(p)).unwrap_or(built)
    })
}

/// Every checkout of the repo that could hold `fixtures/`: this one, then (when it is a git worktree, its `.git` a
/// file naming its git dir) the main checkout, then the other worktrees (a recording made in a runner slot stays in
/// that slot's `fixtures/`).
fn checkouts() -> &'static [PathBuf] {
    static ALL: std::sync::OnceLock<Vec<PathBuf>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let here = root().canonicalize().unwrap_or_else(|_| root().to_path_buf());
        let mut all = vec![here.clone()];
        let common = std::fs::read_to_string(here.join(".git")).ok().and_then(|git| {
            let dir = PathBuf::from(git.strip_prefix("gitdir:")?.trim());
            dir.join(std::fs::read_to_string(dir.join("commondir")).ok()?.trim()).canonicalize().ok()
        });
        let common = common.unwrap_or_else(|| here.join(".git"));
        all.extend(common.parent().map(Path::to_path_buf));
        let mut trees: Vec<PathBuf> = std::fs::read_dir(common.join("worktrees"))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|w| Some(PathBuf::from(std::fs::read_to_string(w.path().join("gitdir")).ok()?.trim()).parent()?.to_path_buf()))
            .collect();
        trees.sort();
        for t in trees {
            if !all.contains(&t) {
                all.push(t);
            }
        }
        all
    })
}

/// A path under the repo root (`"fixtures/x.bin"`; absolute paths are kept as they are). A `fixtures/` file
/// this checkout lacks is taken from the first other checkout that has it.
#[track_caller]
pub fn path(rel: impl AsRef<Path>) -> PathBuf {
    let p = root().join(rel);
    let s = p.to_string_lossy();
    assert!(!s.contains("/context/"), "tests read fixtures/, not context/: copy {s} into fixtures/<task>/ and read it there");
    if p.exists() {
        return p;
    }
    let Some(at) = s.find("/fixtures/") else { return p };
    if Path::new(&s[..at]).canonicalize().ok().as_ref() != checkouts().first() {
        return p;
    }
    checkouts().iter().map(|c| c.join(&s[at + 1..])).find(|q| q.exists()).unwrap_or(p)
}

/// Whether this run must have the data (`HST_REQUIRE_DISC=1`).
pub fn required() -> bool {
    std::env::var_os("HST_REQUIRE_DISC").is_some_and(|v| !v.is_empty() && v != "0")
}

/// A test that can't run without `what`: says it skipped, or fails under `HST_REQUIRE_DISC`.
/// `return fixture::skip("no recording")` in a test that returns `()`.
#[track_caller]
pub fn skip(what: impl std::fmt::Display) {
    assert!(!required(), "HST_REQUIRE_DISC: {what}");
    eprintln!("skipped: {what}");
}

#[track_caller]
fn checked<T>(r: io::Result<T>, p: &Path) -> io::Result<T> {
    if let Err(e) = &r
        && e.kind() == io::ErrorKind::NotFound
    {
        skip(format_args!("no {}", p.display()));
    }
    r
}

/// The user's disc. Under `HST_DISC_EU=1` (M174) the European disc instead (`fixtures/discs/SCES-54535.iso`, read
/// through a link of its own) with the US disc's gameplay data lent to it (`crossplay::lend`), as a player with both
/// discs plays it: every test that reads the disc through here then checks the European disc plays the US game
/// exactly (`HST_DISC_EU=1 tools/check.sh -p hst-sim`).
#[track_caller]
pub fn iso() -> io::Result<Iso> {
    let p = path(ISO);
    if std::env::var_os("HST_DISC_EU").is_some_and(|v| !v.is_empty() && v != "0") && p.exists() {
        return Iso::open(europe_lent(&p));
    }
    checked(Iso::open(&p), &p)
}

/// `HST_DISC_EU`'s disc: a link to the European disc with the US disc `us` lent to it, made once per test binary.
fn europe_lent(us: &Path) -> &'static Path {
    static LINK: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    LINK.get_or_init(|| {
        let eu = path(EUROPE_ISO);
        assert!(eu.exists(), "HST_DISC_EU: no {}", eu.display());
        let link = std::env::temp_dir().join(format!("hst-disc-eu-{}.iso", std::process::id()));
        let _ = std::fs::remove_file(&link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(eu.canonicalize().unwrap(), &link).unwrap();
        #[cfg(not(unix))]
        std::fs::hard_link(&eu, &link).unwrap();
        crate::crossplay::lend(&link, us).unwrap();
        link
    })
}

/// The European disc (Everybody's Tennis), for [`discs`]; never the user's disc, so optional.
pub const EUROPE_ISO: &str = "fixtures/discs/SCES-54535.iso";
/// The Japanese disc (Minna no Tennis), for [`discs`]; never the user's disc, so optional.
pub const JAPAN_ISO: &str = "fixtures/discs/SCPS-15113.iso";

/// One release's disc that a disc test runs on ([`discs`]).
#[derive(Clone, Debug)]
pub struct Disc {
    /// Which release it is: where the releases differ, the test's expected value is looked up by it.
    pub release: Release,
    /// The image's path, for a test that hands it on as a file name.
    pub path: PathBuf,
}

impl Disc {
    /// The disc, opened. The US one comes through [`iso`], so `HST_DISC_EU=1` swaps in the European disc with the
    /// US disc lent to it there too.
    #[track_caller]
    pub fn iso(&self) -> Iso {
        let iso = if self.release == Release::Us { iso() } else { Iso::open(&self.path) };
        iso.unwrap_or_else(|e| panic!("{}: {e}", self.path.display()))
    }

    /// Its serial, region and version, for a failure message (`"SCUS-97610 US 1.00"`).
    pub fn name(&self) -> &'static str {
        self.release.name()
    }
}

/// Every disc present, for a test that reads the disc to run on each in turn: the US disc (the user's: missing, it
/// skips or fails as [`iso`] does, and the list is empty), then the European and Japanese discs in `fixtures/discs/`
/// (a missing one is left out, saying so, even under `HST_REQUIRE_DISC`: neither is the user's disc). Where the
/// releases really differ, a test takes its expected value from a table keyed by [`Disc::release`].
#[track_caller]
pub fn discs() -> Vec<Disc> {
    let us = path(ISO);
    if !us.exists() {
        skip(format_args!("no {}", us.display()));
        return Vec::new();
    }
    let mut all = vec![Disc { release: Release::Us, path: us }];
    for (release, rel) in [(Release::Europe, EUROPE_ISO), (Release::Japan, JAPAN_ISO)] {
        let p = path(rel);
        if p.exists() {
            all.push(Disc { release, path: p });
        } else {
            eprintln!("skipped on {}: no {}", release.name(), p.display());
        }
    }
    all
}

/// Whether the user's disc is there (skip/fail as above when it isn't), for a test that only needs [`ISO_PATH`].
#[track_caller]
pub fn has_iso() -> bool {
    exists(ISO)
}

/// `std::fs::read` of a file under the repo root.
#[track_caller]
pub fn read(rel: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    let p = path(rel);
    checked(std::fs::read(&p), &p)
}

/// `std::fs::read_to_string` of a file under the repo root.
#[track_caller]
pub fn read_to_string(rel: impl AsRef<Path>) -> io::Result<String> {
    let p = path(rel);
    checked(std::fs::read_to_string(&p), &p)
}

/// Whether a file or directory under the repo root is there (skip/fail as above when it isn't).
#[track_caller]
pub fn exists(rel: impl AsRef<Path>) -> bool {
    let p = path(rel);
    let there = p.exists();
    if !there {
        skip(format_args!("no {}", p.display()));
    }
    there
}
