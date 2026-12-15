//! What several disc tests share: each disc present ([`fixture::discs`]) read for the files they take from it.
#![allow(dead_code)]

use hst_data::exe::Release;
use hst_data::fixture;
use hst_data::xb::Archive;

/// A disc's name, `SYSTEM.CNF` and program.
pub type Exe = (&'static str, (Vec<u8>, Vec<u8>));

/// Each disc present by name, with its `SYSTEM.CNF` and program (`ZZBIN/GAME.BIN`), for a test that reads the
/// program's tuning (`exe::Game::new`).
pub fn exes() -> Vec<Exe> {
    exes_except(&[])
}

/// A disc's trajectory tables (`TRAJ/TRAJ<cc><A|B>.XB`), each archive read once when first asked for.
pub struct Traj {
    pub disc: fixture::Disc,
    iso: hst_data::iso::Iso,
    archives: std::collections::HashMap<String, Option<Vec<u8>>>,
}

impl Traj {
    pub fn new(disc: fixture::Disc) -> Self {
        Self { iso: disc.iso(), disc, archives: Default::default() }
    }

    /// File `inner` (`data/hatsuyama/traj/tr_pc02_strk0.dat`) of archive `archive` (`TRAJ/TRAJ02A.XB`), None when
    /// either is missing.
    pub fn file(&mut self, archive: &str, inner: &str) -> Option<Vec<u8>> {
        let iso = &mut self.iso;
        let data = self.archives.entry(archive.to_string()).or_insert_with(|| iso.read(archive).ok()).as_ref()?;
        let arc = Archive::parse(data).ok()?;
        let inner = inner.to_ascii_lowercase();
        let e = arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(&inner))?;
        arc.read(e).ok()
    }

    /// Character `c`'s table `name` (`strk0_dw1`), from whichever of its two archives holds it.
    pub fn table(&mut self, c: i32, name: &str) -> Option<Vec<u8>> {
        ["A", "B"].iter().find_map(|ab| self.file(&format!("TRAJ/TRAJ{c:02}{ab}.XB"), &format!("data/hatsuyama/traj/tr_pc{c:02}_{name}.dat")))
    }
}

/// Whether a test runs on `disc`: not when `skip` names its release, saying why (a release whose data for the test
/// differs from the US game's, with no recording of its own).
fn runs_on(disc: &fixture::Disc, skip: &[(Release, &str)]) -> bool {
    let why = skip.iter().find(|(r, _)| *r == disc.release).map(|(_, why)| why);
    if let Some(why) = why {
        eprintln!("skipped on {}: {why}", disc.name());
    }
    why.is_none()
}

/// [`exes`] but for the releases `skip` names (with why).
pub fn exes_except(skip: &[(Release, &str)]) -> Vec<Exe> {
    let read = |disc: fixture::Disc| {
        let mut iso = disc.iso();
        (disc.name(), (iso.read("SYSTEM.CNF").unwrap(), iso.read("ZZBIN/GAME.BIN").unwrap()))
    };
    crate::discs::present().into_iter().filter(|d| runs_on(d, skip)).map(read).collect()
}

/// Why the European disc's trajectory tables can't fly the recordings.
pub const EUROPE_TRAJ: (Release, &str) =
    (Release::Europe, "its trajectory tables are re-solved for 50 Hz; the recordings are of the 60 Hz game");

/// Each disc present whose trajectory tables the recordings (all of the 60 Hz US game) were flown on, as [`Traj`]:
/// not the European disc ([`EUROPE_TRAJ`]), nor the releases `skip` names (with why).
pub fn traj_discs(skip: &[(Release, &str)]) -> Vec<Traj> {
    crate::discs::present().into_iter().filter(|d| runs_on(d, &[EUROPE_TRAJ]) && runs_on(d, skip)).map(Traj::new).collect()
}
