//! What the oracle tests share across the releases: running a test on every disc present, and the RAM image of a
//! match on each release that has one.
#![allow(dead_code)]

use hst_data::exe::Release;
use hst_data::fixture::{self, Disc};
use hst_oracle::{Ee, HstEe};

/// Runs `test` on every disc present (`fixture::discs`), naming each on stderr so a failure says which.
pub fn on_every_disc(test: impl Fn(&Disc)) {
    for disc in fixture::discs() {
        eprintln!("on {}", disc.name());
        test(&disc);
    }
}

/// A match's RAM on `disc`'s release, its GAME overlay checked against that disc's: the US one is
/// `fixtures/ram/<us>`; the others a bot match on their own disc (`7z e -so <state.p2s> eeMemory.bin`, the state
/// saved mid-match): the Japanese `fixtures/ram/jp-match.bin` (on `fixtures/discs/SCPS-15113.iso`), the European
/// `fixtures/m169/eu-bot-late_ee.bin` (on `fixtures/discs/SCES-54535.iso`). `None` when the image is missing, saying so.
pub fn match_ram(disc: &Disc, us: &str) -> Option<Ee> {
    match disc.release {
        Release::Us => Ee::from_ram(us),
        Release::Japan => release_ram(disc, "fixtures/ram/jp-match.bin"),
        Release::Europe => release_ram(disc, "fixtures/m169/eu-bot-late_ee.bin"),
    }
}

/// A RAM image of a match on another release's disc (`file`, under the repo root), its GAME overlay checked against
/// that disc's.
fn release_ram(disc: &Disc, file: &str) -> Option<Ee> {
    // not the user's disc: a missing image is skipped even under HST_REQUIRE_DISC
    let path = fixture::path(file);
    let Ok(ram) = std::fs::read(&path) else {
        eprintln!("skipped on {}: no {}", disc.name(), path.display());
        return None;
    };
    let game = disc.iso().read("ZZBIN/GAME.BIN").ok()?;
    let load = u32::from_le_bytes(game[8..12].try_into().unwrap()) as usize;
    let (at, n) = (load + 0x100, 0x1000);
    assert_eq!(ram[at..at + n], game[0x100..0x100 + n], "{file} holds another GAME overlay");
    Some(Ee::with_ram(ram))
}
