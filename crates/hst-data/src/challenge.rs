//! Challenge mode's match table, read from the user's disc at run time (`challenge.csv` in the menu text archive).
//! One [`Match`] per numbered match of the ladder: its rank, how many of that rank's wins raise the rank, the two
//! matches it waits for, its format, court, length, rules, computer players and reward. Nothing here decides
//! anything; the ladder's rules are the game's (`hst::play::challenge`).

use crate::iso::Iso;
use crate::xb::Archive;
use std::io;

/// The archive holding the menu's text tables, and the table's entry in it.
pub const ARCHIVE: &str = "MENU/MENU30C.XB";
/// (Entry names start with a relative prefix, `..\\data\\…`, so it is found by its end.)
pub const ENTRY: &str = "\\data\\menu\\text\\challenge.csv";

/// Matches in the ladder.
pub const MATCHES: usize = 66;
/// Ranks (classes) 0..=6; the last holds the extra matches that never raise the rank.
pub const RANKS: usize = 7;
/// Characters, courts and umpires the items name.
pub const CHARACTERS: usize = 14;
pub const COURTS: usize = 11;
pub const UMPIRES: usize = 5;
/// Items in the one list of unlockables.
pub const ITEMS: usize = 72;

/// The table's "not set" value.
const UNSET: u32 = 99;
/// Cells in a data row: 15 match cells, then three opponent groups of eight.
const CELLS: usize = 39;
const GROUP: usize = 8;
const FIRST_GROUP: usize = 15;

/// An unlockable. Items are numbered in one list of [`ITEMS`]: the characters (with their costumes 0–3), the
/// characters' costumes 5–8, the umpires, the courts, the costume 4s and the costume 9s, in that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    /// A character and its costumes 0–3.
    Character(u8),
    /// A character's costumes 5–8.
    Costumes5To8(u8),
    Umpire(u8),
    Court(u8),
    /// A character's costume 4.
    Costume4(u8),
    /// A character's costume 9.
    Costume9(u8),
}

/// Where each kind starts in the item list, in the table's category order.
const FIRST: [usize; 6] = [0, 14, 28, 33, 44, 58];

impl Item {
    /// The item's number in the list (0..72).
    pub fn number(self) -> usize {
        let (cat, i) = match self {
            Item::Character(c) => (0, c),
            Item::Costumes5To8(c) => (1, c),
            Item::Umpire(u) => (2, u),
            Item::Court(k) => (3, k),
            Item::Costume4(c) => (4, c),
            Item::Costume9(c) => (5, c),
        };
        FIRST[cat] + i as usize
    }

    /// The item numbered `n` (`None`: past the list).
    pub fn from_number(n: usize) -> Option<Item> {
        let cat = FIRST.iter().rposition(|&f| n >= f)?;
        Item::of(cat, n - FIRST[cat])
    }

    /// The table's way of naming one: a category (0 character, 1 costumes 5–8, 2 umpire, 3 court, 4 costume 4,
    /// 5 costume 9) and an index within it.
    pub fn of(category: usize, index: usize) -> Option<Item> {
        let count = [CHARACTERS, CHARACTERS, UMPIRES, COURTS, CHARACTERS, CHARACTERS].get(category)?;
        if index >= *count {
            return None;
        }
        let i = index as u8;
        Some([Item::Character, Item::Costumes5To8, Item::Umpire, Item::Court, Item::Costume4, Item::Costume9][category](i))
    }
}

/// One computer player of a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opponent {
    /// The AI table row it plays as (the character is the row modulo [`CHARACTERS`]).
    pub ai_row: u8,
    /// The doubles formation the pair opens the first point in: 0 none, 1 attacking, 2 defensive. The table names
    /// them the other way round (its 1 is defensive, its 2 attacking); this is the formation's own number.
    pub formation: u8,
    /// Its costume (`None`: any, it keeps what it gets).
    pub costume: Option<u8>,
    /// Its handicap setting (`None`: none).
    pub handicap: Option<u8>,
    /// The row it plays as once the match has been lost twice (`None`: its own row).
    pub weak_row: Option<u8>,
}

impl Opponent {
    pub fn character(&self) -> u8 {
        self.ai_row % CHARACTERS as u8
    }
}

/// One match of the ladder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// Its number, 0..66 (equal to its place in the table).
    pub id: u8,
    /// The rank it belongs to, 0..=6.
    pub rank: u8,
    /// Cleared matches of its rank that raise the rank; 0 for the last rank's (they never do).
    pub wins_needed: u8,
    /// The matches that must be cleared first (`None`: no such match).
    pub needs: [Option<u8>; 2],
    pub doubles: bool,
    /// Its court (`None`: drawn from the courts the player owns).
    pub court: Option<u8>,
    /// Sets in the match (1 or 3) and the games a set is played to.
    pub sets: u8,
    pub games: u8,
    /// Character pick limited to a grade: 0 beginners only, 1 up to intermediate, 2 experts only.
    pub grade: Option<u8>,
    /// The human side's handicap setting.
    pub handicap: Option<u8>,
    /// What a first win unlocks.
    pub reward: Option<Item>,
    /// The camera stays on the same side.
    pub fixed_camera: bool,
    /// Shot markers off.
    pub markers_off: bool,
    /// Its computer players, in the order they take the slots after the human side's.
    pub opponents: Vec<Opponent>,
}

/// The table from the disc.
pub fn read(iso: &mut Iso) -> io::Result<Vec<Match>> {
    let data = iso.read(ARCHIVE)?;
    let arc = Archive::parse(&data).map_err(|e| io::Error::other(e.0))?;
    let e = arc
        .entries
        .iter()
        .find(|e| e.name.to_ascii_lowercase().replace('/', "\\").ends_with(ENTRY))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, ENTRY))?;
    let csv = arc.read(e).map_err(|e| io::Error::other(e.0))?;
    parse(&csv).map_err(io::Error::other)
}

/// The table from `challenge.csv`'s bytes: its data rows (those starting with a digit; the header's cells are text),
/// which must be [`MATCHES`] rows numbered in order.
pub fn parse(csv: &[u8]) -> Result<Vec<Match>, String> {
    let mut out = Vec::with_capacity(MATCHES);
    for line in csv.split(|&b| b == b'\n') {
        if !line.first().is_some_and(u8::is_ascii_digit) {
            continue;
        }
        let text = std::str::from_utf8(line).map_err(|_| format!("row {}: not text", out.len()))?;
        let cells: Vec<u32> = text
            .trim_end()
            .split(',')
            .take(CELLS)
            .map(|c| c.trim().parse::<u32>())
            .collect::<Result<_, _>>()
            .map_err(|e| format!("row {}: {e}", out.len()))?;
        if cells.len() < CELLS {
            return Err(format!("row {}: {} cells, want {CELLS}", out.len(), cells.len()));
        }
        let m = row(&cells).map_err(|e| format!("row {}: {e}", out.len()))?;
        if m.id as usize != out.len() {
            return Err(format!("row {} is numbered {}", out.len(), m.id));
        }
        out.push(m);
    }
    if out.len() != MATCHES {
        return Err(format!("{} matches, want {MATCHES}", out.len()));
    }
    Ok(out)
}

fn set(v: u32) -> Option<u8> {
    (v != UNSET).then_some(v as u8)
}

fn row(c: &[u32]) -> Result<Match, String> {
    let small = |i: usize, max: u32| if c[i] == UNSET || c[i] <= max { Ok(set(c[i])) } else { Err(format!("cell {i} is {}", c[i])) };
    let id = small(0, MATCHES as u32 - 1)?.ok_or("no number")?;
    let rank = small(1, RANKS as u32 - 1)?.ok_or("no rank")?;
    let reward = match (set(c[11]), set(c[12])) {
        (Some(cat), Some(i)) => Some(Item::of(cat as usize, i as usize).ok_or(format!("no item {cat}/{i}"))?),
        _ => None,
    };
    let opponents = (0..3)
        .map(|g| &c[FIRST_GROUP + g * GROUP..FIRST_GROUP + (g + 1) * GROUP])
        .filter(|o| o[0] != UNSET)
        .map(|o| {
            let formation = match o[1] {
                1 => 2,
                2 => 1,
                _ => 0,
            };
            Opponent { ai_row: o[0] as u8, formation, costume: set(o[2]), handicap: set(o[3]), weak_row: set(o[4]).filter(|&w| w as u32 != o[0]) }
        })
        .collect();
    Ok(Match {
        id,
        rank,
        wins_needed: c[2] as u8,
        needs: [small(3, MATCHES as u32 - 1)?, small(4, MATCHES as u32 - 1)?],
        doubles: c[5] == 1,
        court: small(6, COURTS as u32 - 1)?,
        sets: c[7] as u8,
        games: c[8] as u8,
        grade: small(9, 2)?,
        handicap: set(c[10]),
        reward,
        fixed_camera: c[13] != UNSET,
        markers_off: c[14] != UNSET,
        opponents,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A made-up table in the disc file's shape: a text header, then rows of 39 numbers with CR LF ends.
    fn table(rows: impl Fn(usize) -> String) -> Vec<u8> {
        let mut t = "\"a\nb\",c,d\r\n".to_string();
        for i in 0..MATCHES {
            t += &rows(i);
            t += "\r\n";
        }
        t.into_bytes()
    }

    fn plain(i: usize) -> String {
        let mut c = [99u32; CELLS];
        c[..9].copy_from_slice(&[i as u32, 0, 4, 99, 99, 0, 99, 1, 4]);
        c[15..20].copy_from_slice(&[14, 0, 5, 99, 70]);
        c.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
    }

    #[test]
    fn reads_a_row() {
        let t = table(|i| {
            if i == 4 {
                "4,0,4,2,3,1,7,3,2,1,99,3,7,0,99,2,1,1,99,58,99,99,99,5,2,99,99,99,99,99,99,99,99,99,99,99,99,99,99".into()
            } else {
                plain(i)
            }
        });
        let m = &parse(&t).unwrap()[4];
        assert_eq!((m.rank, m.wins_needed, m.needs, m.doubles, m.court), (0, 4, [Some(2), Some(3)], true, Some(7)));
        assert_eq!((m.sets, m.games, m.grade, m.handicap), (3, 2, Some(1), None));
        assert_eq!((m.reward, m.fixed_camera, m.markers_off), (Some(Item::Court(7)), true, false));
        // the table's strategy 1 is the defensive formation (2), its 2 the attacking one (1)
        assert_eq!(m.opponents[0], Opponent { ai_row: 2, formation: 2, costume: Some(1), handicap: None, weak_row: Some(58) });
        assert_eq!(m.opponents[1], Opponent { ai_row: 5, formation: 1, costume: None, handicap: None, weak_row: None });
        assert_eq!(m.opponents.len(), 2);
        assert!(parse(&table(plain)).unwrap()[0].reward.is_none());
    }

    #[test]
    fn refuses_a_bad_table() {
        assert!(parse(&table(|i| plain(if i == 3 { 4 } else { i }))).is_err());
        assert!(parse(&table(|i| plain(i).replacen(",99", ",x", 1))).is_err());
        let short = table(plain);
        assert!(parse(&short[..short.len() / 2]).is_err());
    }

    #[test]
    fn item_numbers_round_trip() {
        for n in 0..ITEMS {
            assert_eq!(Item::from_number(n).unwrap().number(), n);
        }
        assert_eq!(Item::from_number(ITEMS), None);
        assert_eq!(Item::of(2, 1).unwrap().number(), 29);
        assert_eq!(Item::of(3, 11), None);
        assert_eq!(Item::Costume9(13).number(), ITEMS - 1);
    }
}
