//! Known-good results: a test that compares a port against the original (the function oracle, a recording) keeps
//! its seeded inputs, but on a normal run only hashes the port's results and compares the hash with the one stored
//! in its crate's `tests/known/<name>.hash`. The full comparison against the original runs when `HST_FULL_TESTS=1`
//! (tools/release.sh sets it). `HST_UPDATE_HASHES=1` runs the full comparison and, once it passes, stores the new
//! hash: the refresh after a change the original has confirmed.
//!
//! The hash is of our own port's output only (no game data in it), so it lives in git. Std only: hst-sim's tests
//! take this file in with `#[path]` (hst-sim can't depend on hst-oracle, which depends on it).

use std::fmt::{self, Debug, Write as _};
use std::path::{Path, PathBuf};

/// The full comparison against the original is asked for: `HST_FULL_TESTS=1`, or `HST_UPDATE_HASHES=1` (which
/// stores what passed).
pub fn full() -> bool {
    on("HST_FULL_TESTS") || update()
}

/// `HST_UPDATE_HASHES=1`: the full comparison runs and, when it passes, its hash is stored.
pub fn update() -> bool {
    on("HST_UPDATE_HASHES")
}

fn on(var: &str) -> bool {
    std::env::var(var).is_ok_and(|v| !v.is_empty() && v != "0")
}

/// One test's known-good results (see the module doc). Call [`Known::check`] per input, then [`Known::finish`].
pub struct Known {
    name: String,
    file: PathBuf,
    full: bool,
    hash: u64,
    n: usize,
    bad: Vec<String>,
}

/// 64-bit FNV-1a: the same on every platform (std's hasher isn't). It hashes each result's Debug text, so a change
/// to a result type's fields or its Debug output changes the hash too: refresh with `HST_UPDATE_HASHES=1`.
struct Fnv<'a>(&'a mut u64);

impl fmt::Write for Fnv<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            *self.0 = (*self.0 ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
        Ok(())
    }
}

impl Known {
    /// The results of test `name` (letters, digits, `-` and `_`; a release's disc name may be part of it), its hash
    /// kept in `dir` (a crate's `tests/known`).
    pub fn new(dir: impl AsRef<Path>, name: &str) -> Self {
        let name: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
        Self { file: dir.as_ref().join(format!("{name}.hash")), name, full: full(), hash: 0xcbf2_9ce4_8422_2325, n: 0, bad: vec![] }
    }

    /// True when this run compares against the original (else only the port runs).
    pub fn full(&self) -> bool {
        self.full
    }

    /// One input: the port's result `port` goes into the hash; in a full run the original's (`game`, run only then)
    /// is compared with it, and `case` describes the input when they differ. Returns what the test goes on with:
    /// the original's result in a full run, the port's otherwise (the same whenever the check passes).
    pub fn check<T: Debug + PartialEq>(&mut self, port: T, game: impl FnOnce() -> T, case: impl FnOnce() -> String) -> T {
        self.record(&port);
        if !self.full {
            return port;
        }
        let want = game();
        if want != port {
            self.bad.push(format!("{}: game {want:?}, port {port:?}", case()));
        }
        want
    }

    /// A port result with no counterpart of its own in the original (a derived value, a second port of the same
    /// input) that should stay as it is: hashed only.
    pub fn record(&mut self, port: &impl Debug) {
        let _ = write!(Fnv(&mut self.hash), "{port:?}\u{1f}");
        self.n += 1;
    }

    /// A difference the test found itself in a full run (where it compares more than [`Known::check`] can).
    pub fn differ(&mut self, what: String) {
        self.bad.push(what);
    }

    /// The verdict: in a full run, no input differed from the original (and with `HST_UPDATE_HASHES=1` the hash is
    /// stored); otherwise the hash matches the stored one.
    pub fn finish(self) {
        let line = format!("{:016x} {}\n", self.hash, self.n);
        if self.full {
            let shown: Vec<&str> = self.bad.iter().take(8).map(String::as_str).collect();
            assert!(self.bad.is_empty(), "{}: {} of {} differ from the original:\n{}", self.name, self.bad.len(), self.n, shown.join("\n"));
            if update() {
                std::fs::create_dir_all(self.file.parent().unwrap()).unwrap();
                std::fs::write(&self.file, &line).unwrap_or_else(|e| panic!("{}: {e}", self.file.display()));
                eprintln!("{}: stored {}", self.name, self.file.display());
            }
            return;
        }
        let stored = std::fs::read_to_string(&self.file).unwrap_or_else(|_| {
            panic!(
                "{}: no known-good hash ({}): run the full comparison against the original with HST_UPDATE_HASHES=1 to store it",
                self.name,
                self.file.display()
            )
        });
        assert!(
            stored == line,
            "{}: the port's results over the seeded inputs changed (hash {}, known-good {}). Compare them against the \
             original with HST_FULL_TESTS=1, and once that passes store them with HST_UPDATE_HASHES=1",
            self.name,
            line.trim(),
            stored.trim()
        );
    }
}

/// An f32 compared by its bits and shown with them, for [`Known::check`].
#[derive(Clone, Copy)]
pub struct F(pub f32);

impl PartialEq for F {
    fn eq(&self, o: &Self) -> bool {
        self.0.to_bits() == o.0.to_bits()
    }
}

impl Debug for F {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:e} ({:08x})", self.0, self.0.to_bits())
    }
}

/// Each component as an [`F`].
pub fn bits<const N: usize>(v: [f32; N]) -> [F; N] {
    v.map(F)
}
