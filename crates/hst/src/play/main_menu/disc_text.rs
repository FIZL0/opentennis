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
    match table {
        Some(d) => aligned(super::messages(&d)),
        None => fallback(),
    }
}

/// The US table's length; the European one has [`EXTRA`] more entries.
const US_LEN: usize = 830;
/// B1090a: the European table words its memory card messages over 20 more entries, so from the first entry past them
/// ([`PAST_CARD`]) on everything sits 20 later than on the US disc (court 1's name at 296, not 276).
const EXTRA: usize = 20;
const PAST_CARD: usize = 184;

/// The table with its entries where the menus read them: the European one with its 20 extra entries taken out just
/// before [`PAST_CARD`], so every entry from there on lines up with the US table's; any other table as it is. Known by
/// its length, not the disc's serial: the menus read the disc's own table whatever data is lent over it (M174).
fn aligned(mut t: Vec<String>) -> Vec<String> {
    if t.len() == US_LEN + EXTRA {
        t.drain(PAST_CARD..PAST_CARD + EXTRA);
    }
    t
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

    /// B1090a: the European disc (`fixtures/discs/SCES-54535.iso`; skipped without it, as below) reads the same entries
    /// as the US one wherever the menus read: the mode, Local and Settings lines and each court's two-line name word
    /// for word, each umpire's caption at the same entry (the European disc renames one of them; compared by its first
    /// word). No words of our own are compared to the disc's.
    #[test]
    fn the_european_table_lines_up_with_the_us_one() {
        let path = hst_data::fixture::path("fixtures/discs/SCES-54535.iso");
        if !path.exists() {
            return eprintln!("skipped: no fixtures/discs/SCES-54535.iso");
        }
        let Ok(mut iso) = hst_data::fixture::iso() else {
            return hst_data::fixture::skip("no ISO, skipped");
        };
        let us = messages(&mut iso);
        let eu = messages(&mut Iso::open(&path).unwrap());
        assert_eq!(us.len(), US_LEN);
        assert_eq!(eu.len(), US_LEN);
        let read = [LOCAL, SETTINGS, MODE].into_iter().chain((0..super::super::COURTS).flat_map(|c| [COURT + 2 * c, COURT + 2 * c + 1]));
        for i in read {
            assert_eq!(eu[i], us[i], "entry {i}");
        }
        assert!((0..super::super::COURTS).all(|c| !us[COURT + 2 * c].is_empty()));
        let first = |t: &str| t.split(' ').next().unwrap_or_default().to_string();
        for i in (0..super::super::UMPIRES).map(|u| UMPIRE + 2 * u) {
            assert!(!eu[i].is_empty() && first(&eu[i]) == first(&us[i]) && eu[i + 1].is_empty(), "entry {i}");
        }
    }

    /// Any table but the European one's length is left as it is.
    #[test]
    fn only_the_european_length_is_moved() {
        let t: Vec<String> = (0..US_LEN + EXTRA).map(|i| i.to_string()).collect();
        let a = aligned(t.clone());
        assert_eq!((a.len(), a[PAST_CARD - 1].as_str(), a[PAST_CARD].as_str()), (US_LEN, "183", "204"));
        for n in [US_LEN, US_LEN + 1, 10] {
            assert_eq!(aligned(t[..n].to_vec()), t[..n].to_vec());
        }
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
}
