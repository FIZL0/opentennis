//! The menus' text table (`message0.dat` in the menu archive) and our own words for a disc without one: the
//! Japanese release (M163a1a) keeps its menu text inside its program, in Japanese, which the menus' letter sheet
//! can't set. The few entries the menus read get plain English there; court and umpire names become numbers.

use hst_data::iso::Iso;
use hst_data::xb::Archive;

/// The disc's serial for the main menu's header ("SCUS-97610", "SCPS-15113"), noted when the menus read their text.
static SERIAL: std::sync::RwLock<String> = std::sync::RwLock::new(String::new());

/// The serial of the disc the menus last read ([`messages`]); the US one before any.
pub(in crate::play) fn serial() -> String {
    let s = SERIAL.read().map(|s| s.clone()).unwrap_or_default();
    if s.is_empty() {
        return "SCUS-97610".into();
    }
    match s.strip_suffix(CLOSE) {
        // M174: a US disc beside it lends it the US game's data (found after the menus read their text)
        Some(serial) if hst_data::crossplay::any_lent() => format!("{serial} (60 Hz: the US game, from your US disc)"),
        _ => s,
    }
}

/// M170: the header's note on a disc that plays its 60 Hz shot tables off our own solver.
const CLOSE: &str = " (60 Hz: close, not the original)";

/// The menu archive's text table, or [`fallback`] when the disc has none.
pub(in crate::play) fn messages(iso: &mut Iso) -> Vec<String> {
    // the disc's own release, not one whose data is read over it (M174: the US disc's lent to the European one)
    let release = iso.read_disc("SYSTEM.CNF").ok().and_then(|cnf| hst_data::exe::Release::of(&cnf).ok());
    if let (Some(r), Ok(mut s)) = (release, SERIAL.write()) {
        *s = r.name().split(' ').next().unwrap_or_default().to_string();
        if r.regenerated_shots() {
            // M170: its 60 Hz shot tables are our own solver's, close to the original but not it
            s.push_str(CLOSE);
        }
    }
    let table = iso.read("MENU/MENU00B.XB0").ok().and_then(|data| {
        let arc = Archive::parse(&data).ok()?;
        let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with("/message0.dat"))?;
        arc.read(e).ok()
    });
    match (table, release.and_then(table_shift)) {
        (Some(d), Some(shift)) => at_us_places(super::messages(&d), shift).unwrap_or_else(fallback),
        _ => fallback(),
    }
}

/// B1094: how many places later than on the US disc the menus' entries sit in a release's text table, for the
/// releases we've checked (`each_disc_reads_the_menus_entries`). The European table has 20 more memory card lines
/// ahead of them. Any other disc gets [`fallback`]: our own words, never another entry's.
fn table_shift(release: hst_data::exe::Release) -> Option<usize> {
    use hst_data::exe::Release;
    match release {
        Release::Us => Some(0),
        Release::Europe => Some(20),
        Release::Japan => None,
    }
}

/// The disc's table moved to the US places from [`LOCAL`] on (the first entry the menus read), the entries before
/// it left empty; `None` when the table is too short to hold every umpire or an umpire entry doesn't name one.
fn at_us_places(mut table: Vec<String>, shift: usize) -> Option<Vec<String>> {
    if table.len() < UMPIRE + 2 * super::UMPIRES + shift {
        return None;
    }
    if shift > 0 {
        table.drain(LOCAL..LOCAL + shift);
        table[..LOCAL].iter_mut().for_each(String::clear);
    }
    // a check on the disc's own words: every umpire entry names one, or the table isn't laid out as we think
    (0..super::UMPIRES).all(|u| table[UMPIRE + 2 * u].starts_with("Umpire ")).then_some(table)
}

/// Where the menus read from the table: the Local and Settings rows' words, the mode screen's line, each court's
/// two-line name and each umpire's.
const LOCAL: usize = 188;
const SETTINGS: usize = 190;
const MODE: usize = 192;
const COURT: usize = 276;
const UMPIRE: usize = 669;

/// Our own words at the entries the menus read, everything else empty.
fn fallback() -> Vec<String> {
    let mut t = vec![String::new(); UMPIRE + 2 * super::UMPIRES];
    t[LOCAL] = "Play a match with one to four players, against each other or the computer.".into();
    t[SETTINGS] = "Display, graphics, sound and controller settings.".into();
    t[MODE] = "Singles is one player against one, doubles two against two.".into();
    for c in 0..super::COURTS {
        t[COURT + 2 * c] = format!("Court {}", c + 1);
    }
    for u in 0..super::UMPIRES {
        t[UMPIRE + 2 * u] = format!("Umpire {}", u + 1);
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every entry the menus read has words, and the court and umpire captions read as the disc's do.
    #[test]
    fn the_fallback_fills_what_the_menus_read() {
        let t = fallback();
        assert!([LOCAL, SETTINGS, MODE].iter().all(|&i| !t[i].is_empty()));
        assert_eq!((t[COURT].as_str(), t[COURT + 1].as_str()), ("Court 1", ""));
        assert_eq!(super::super::pause::umpire_caption(&t[UMPIRE + 2]), "Umpire 2");
    }

    /// The Japanese disc (`fixtures/discs/SCPS-15113.iso`; skipped without it, even under HST_REQUIRE_DISC: it isn't
    /// the user's disc) has no text table: the menus get the fallback instead of stopping.
    #[test]
    fn the_japanese_disc_reads_the_fallback() {
        let path = hst_data::fixture::path("fixtures/discs/SCPS-15113.iso");
        if !path.exists() {
            return eprintln!("skipped: no fixtures/discs/SCPS-15113.iso");
        }
        let mut iso = Iso::open(&path).unwrap();
        assert_eq!(messages(&mut iso), fallback());
    }

    /// Every disc with a text table (the US one and the European one, `fixtures/discs/SCES-54535.iso`, skipped
    /// without it) reads the menus' entries at the US places: the Local, Settings and mode lines, the first court's
    /// two-line name, the first umpire's and the first Challenge match's help line.
    #[test]
    fn each_disc_reads_the_menus_entries() {
        let mut discs = Vec::new();
        match hst_data::fixture::iso() {
            Ok(iso) => discs.push(("US", iso)),
            Err(_) => hst_data::fixture::skip("no ISO, skipped the US disc"),
        }
        let pal = hst_data::fixture::path("fixtures/discs/SCES-54535.iso");
        match pal.exists() {
            true => discs.push(("Europe", Iso::open(&pal).unwrap())),
            false => eprintln!("skipped: no fixtures/discs/SCES-54535.iso"),
        }
        for (disc, mut iso) in discs {
            let t = messages(&mut iso);
            assert!(t[LOCAL].starts_with("Enjoy a round of group tennis"), "{disc} Local: {}", t[LOCAL]);
            assert_eq!(t[SETTINGS], "Change various settings for this game.", "{disc} Settings");
            assert!(t[MODE].starts_with("Choose between singles and doubles."), "{disc} mode: {}", t[MODE]);
            assert_eq!((t[COURT].as_str(), t[COURT + 1].as_str()), ("North Academy", "Grounds"), "{disc} court");
            assert_eq!(t[COURT + 2 * (super::super::COURTS - 1)], "Miyabi", "{disc} last court");
            assert_eq!(t[UMPIRE], "Umpire Chika", "{disc} umpire");
            assert_eq!(t[UMPIRE + 2 * (super::super::UMPIRES - 1)], "Umpire Anna", "{disc} last umpire");
            for c in 0..super::super::COURTS {
                assert!(!t[COURT + 2 * c].is_empty() && !t[COURT + 2 * c].starts_with("Umpire"), "{disc} court {c}: {}", t[COURT + 2 * c]);
            }
            assert!(t[UMPIRE + 2 * super::super::UMPIRES - 1].is_empty(), "{disc} after the umpires");
            assert!(t[198].starts_with("Meet "), "{disc} help: {}", t[198]);
        }
    }
}
