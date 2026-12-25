//! B1179: the characters' names as the disc's own character select spells them, one source for every screen that
//! names a disc character (the menus, the match's stats plate). Each release names some of them its own way (the
//! European disc's Yelena, Yuki, Rock Bull and Ryu for the US disc's Ashley, Cody, Big Chief and Kent), so they are
//! read from the disc: the US and European menus' text table (`message0.dat`), the Japanese menu overlay's names
//! (in katakana, shown as they are: B1180, the menus' letters take kana while that disc's names are loaded, [`kana`]).
//!
//! Always the player's own disc (`Iso::read_disc`): a lobby host's or a lending disc's data never renames anyone.

use crate::exe::{Menu, Release};
use crate::iso::Iso;
use crate::xb::Archive;
use std::sync::{Mutex, RwLock};

/// Characters on the disc, in the select's order.
pub const CHARACTERS: usize = 14;

/// The US release's names: what [`SHOWN`] holds before any disc is read, or for a disc whose names can't be read.
pub const US: [&str; CHARACTERS] = ["Ashley", "Cody", "Jun", "Kaito", "Momoko", "JJ", "Carol", "Big Chief", "Miranda", "Kent", "Lola", "Will", "Gloria", "Suzuki"];

/// Where the select's names start in the US text table; the European table holds the same entries 20 places later
/// (its extra memory card lines ahead of them, as `disc_text` in the menus finds).
const TABLE_NAMES: usize = 757;
/// The same names again, one every other entry (the costume screen's list): read to check the table is laid out as
/// we think, so another entry's words never name a character.
const TABLE_PAIRS: usize = 613;

/// The names the screens show: the last disc [`load`]ed, else [`US`]. Derefs to the 14 names, as a `[&str; 14]`.
pub static SHOWN: Shown = Shown;

/// [`SHOWN`]'s type.
pub struct Shown;

static NOW: RwLock<&'static [&'static str; CHARACTERS]> = RwLock::new(&US);
/// The disc [`load`] read last, and what it gave.
static LOADED: Mutex<Option<(String, [String; CHARACTERS])>> = Mutex::new(None);

impl std::ops::Deref for Shown {
    type Target = [&'static str; CHARACTERS];
    fn deref(&self) -> &Self::Target {
        *NOW.read().unwrap_or_else(|e| e.into_inner())
    }
}

/// Make [`SHOWN`] the names of the disc image at `path` (once per image: again for the same one does nothing). A disc
/// that won't open or whose names can't be read shows [`US`].
pub fn load(path: &str) {
    let mut loaded = LOADED.lock().unwrap_or_else(|e| e.into_inner());
    if loaded.as_ref().is_some_and(|(p, _)| p == path) {
        return;
    }
    let shown = Iso::open(path).ok().and_then(|mut iso| read(&mut iso)).map_or_else(|| US.map(String::from), |names| names);
    let same = loaded.as_ref().is_some_and(|(_, s)| *s == shown) || (loaded.is_none() && shown == US);
    if !same {
        // a few times a run at most (a disc switch): the old ones are kept, so a name already handed out stays valid
        let leaked: [&'static str; CHARACTERS] = shown.clone().map(|n| &*Box::leak(n.into_boxed_str()));
        *NOW.write().unwrap_or_else(|e| e.into_inner()) = Box::leak(Box::new(leaked));
    }
    *loaded = Some((path.to_string(), shown));
}

/// The disc's own name for each character, as its select spells it (katakana on the Japanese disc); `None` for a disc
/// whose names this doesn't find.
pub fn read(iso: &mut Iso) -> Option<[String; CHARACTERS]> {
    let release = Release::of(&iso.read_disc("SYSTEM.CNF").ok()?).ok()?;
    let shift = match release {
        Release::Us => 0,
        Release::Europe => 20,
        Release::Japan => {
            let (cnf, bin) = (iso.read_disc("SYSTEM.CNF").ok()?, iso.read_disc("ZZBIN/MENU.BIN").ok()?);
            let names = Menu::new(&cnf, &bin).ok()?.names()?;
            let names: Vec<String> = names.iter().map(|n| shift_jis(n)).collect::<Option<_>>()?;
            return names.iter().all(|n| !n.is_empty()).then(|| names.try_into().ok()).flatten();
        }
    };
    let data = iso.read_disc("MENU/MENU00B.XB0").ok()?;
    let arc = Archive::parse(&data).ok()?;
    let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with("/message0.dat"))?;
    let table = messages(&arc.read(e).ok()?);
    let names: [String; CHARACTERS] = std::array::from_fn(|c| table.get(TABLE_NAMES + shift + c).cloned().unwrap_or_default());
    let pairs_agree = (0..CHARACTERS).all(|c| table.get(TABLE_PAIRS + shift + 2 * c) == Some(&names[c]));
    (pairs_agree && names.iter().all(|n| !n.is_empty() && n.len() < 24)).then_some(names)
}

/// A `message0.dat` table's entries (an entry count, an offset each from the end of the offsets; each entry's text
/// after an optional colour code, up to its zero).
fn messages(d: &[u8]) -> Vec<String> {
    let u = |o: usize| d.get(o..o + 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let base = 4 + 4 * u(0);
    (0..u(0))
        .map(|i| {
            let s = d.get(base + u(4 + 4 * i)..).unwrap_or(&[]);
            let s = s.strip_prefix(b"\x07\x7f").unwrap_or(s);
            s.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect()
        })
        .collect()
}

/// A name in Shift-JIS as text: ASCII, katakana, the long-vowel mark, the middle dot and full-width letters and
/// digits (as plain ones); `None` for anything else.
fn shift_jis(b: &[u8]) -> Option<String> {
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c < 0x80 {
            out.push(c as char);
            i += 1;
            continue;
        }
        let t = *b.get(i + 1)?;
        let ch = match (c, t) {
            (0x83, 0x40..=0x96) if t != 0x7f => char::from_u32(0x30a1 + (t - 0x40 - u8::from(t > 0x7f)) as u32)?,
            (0x81, 0x5b) => 'ー',
            (0x81, 0x45) => '・',
            (0x82, 0x4f..=0x58) => (b'0' + t - 0x4f) as char,
            (0x82, 0x60..=0x79) => (b'A' + t - 0x60) as char,
            (0x82, 0x81..=0x9a) => (b'a' + t - 0x81) as char,
            _ => return None,
        };
        out.push(ch);
        i += 2;
    }
    Some(out)
}

/// B1180: whether a name [`SHOWN`] holds now is in katakana (the Japanese disc's): the menus' letters add theirs then.
pub fn kana() -> bool {
    SHOWN.iter().any(|n| n.chars().any(is_kana))
}

/// A katakana, the long-vowel mark or the middle dot: what [`shift_jis`] reads beyond Latin letters and digits.
pub fn is_kana(c: char) -> bool {
    matches!(c, '\u{30a1}'..='\u{30f6}' | '・' | 'ー')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shift-JIS katakana, the long mark, the dot and full-width letters decode; anything else is refused.
    #[test]
    fn shift_jis_names_decode() {
        assert_eq!(shift_jis(&[0x83, 0x8d, 0x83, 0x62, 0x83, 0x4e, 0x81, 0x45, 0x83, 0x75, 0x83, 0x8b]).as_deref(), Some("ロック・ブル"));
        assert_eq!(shift_jis(&[0x82, 0x69, 0x82, 0x69]).as_deref(), Some("JJ"));
        assert_eq!(shift_jis(&[0x83, 0x8d, 0x81, 0x5b, 0x83, 0x89]).as_deref(), Some("ローラ"));
        assert_eq!(shift_jis(&[0x88, 0x9f]), None);
    }

    /// Each disc present names its characters as its own select does: the US disc as ever, the European one
    /// (`fixtures/discs/SCES-54535.iso`) Yelena, Yuki, Rock Bull and Ryu, the Japanese one
    /// (`fixtures/discs/SCPS-15113.iso`) in katakana; each disc skipped without it.
    #[test]
    fn each_disc_names_its_own_characters() {
        let mut discs = Vec::new();
        match crate::fixture::iso() {
            Ok(iso) => discs.push(("US", iso)),
            Err(_) => crate::fixture::skip("no ISO, skipped the US disc"),
        }
        for (name, file) in [("Europe", "fixtures/discs/SCES-54535.iso"), ("Japan", "fixtures/discs/SCPS-15113.iso")] {
            let path = crate::fixture::path(file);
            match path.exists() {
                true => discs.push((name, Iso::open(&path).unwrap())),
                false => eprintln!("skipped: no {file}"),
            }
        }
        for (disc, mut iso) in discs {
            let names = read(&mut iso).unwrap_or_else(|| panic!("{disc}: no names read"));
            let want: [&str; CHARACTERS] = match disc {
                "US" => US,
                "Europe" => ["Yelena", "Yuki", "Jun", "Kaito", "Momoko", "JJ", "Carol", "Rock Bull", "Miranda", "Ryu", "Lola", "Will", "Gloria", "Suzuki"],
                _ => ["エレノア", "ユウキ", "ジュン", "カイト", "モモコ", "JJ", "キャロル", "ロック・ブル", "ミランダ", "リュウ", "ローラ", "ウィル", "グロリア", "スズキ"],
            };
            assert_eq!(names, want.map(String::from), "{disc}");
        }
    }

    /// [`SHOWN`] follows the disc loaded, in its own letters (B1180: the Japanese disc's katakana), and stays on [`US`] for an image that won't open.
    #[test]
    fn shown_follows_the_loaded_disc() {
        load("/nonexistent/disc.iso");
        assert_eq!(*SHOWN, US);
        let discs = [("fixtures/discs/SCES-54535.iso", [0, 1, 7, 9], ["Yelena", "Yuki", "Rock Bull", "Ryu"]), ("fixtures/discs/SCPS-15113.iso", [0, 1, 6, 11], ["エレノア", "ユウキ", "キャロル", "ウィル"])];
        for (file, at, want) in discs {
            let path = crate::fixture::path(file);
            if !path.exists() {
                eprintln!("skipped: no {file}");
                continue;
            }
            load(path.to_str().unwrap());
            assert_eq!(at.map(|c| SHOWN[c]), want, "{file}");
            assert_eq!(kana(), file.contains("SCPS"), "{file}");
        }
    }
}
