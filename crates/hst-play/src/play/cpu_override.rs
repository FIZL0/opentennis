//! F40: CPU overrides. A Challenge can hand a computer player its own stats and skill level on top of a stock
//! costume (base Ashley with other stats, playing at Master level): `--cpu-overrides o0,o1,o2,o3`, one entry per
//! match slot, each `<stats>:<rank>` with either part left empty, or empty for none.
//!
//! - Stats are the character select's five grades (Serve, Stroke, Volley, Impact, Footwork), `F` to `A` or `S`, one
//!   letter for all five or five letters: the player's row graded as Everyone's stats grades it (M147), fed to the
//!   run, stamina, aim, power, shot timing and serve.
//! - The skill level is an AI rank (the disc's AI table, `Lv 5` 0 … `Master` 10 …): the player plays the AI row at
//!   that rank, its own character's (any costume) where it has one, else the nearest rank's, its own first.
//!
//! The stock data (the disc's rows and the character) is never changed: the override lands on the match's copy. A
//! slot with none, and a match without the flag, plays exactly as before. Everyone's stats, when on too, grades
//! every player after this (its rule wins).

use crate::grades::{CHARACTERS, disc_grades, graded_row};
use hst_data::iso::Iso;
use hst_sim::swing;

use super::{Game, ai_table, aim_of, mod_match, serve_character, serve_data, stats_of, tparam};

/// One computer player's override; the default changes nothing.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub struct Override {
    /// Its five grades (0 F … 5 A, 6 S), in the select's order.
    pub stats: Option<[u8; 5]>,
    /// The AI rank it plays at.
    pub rank: Option<u8>,
}

/// The grades' letters, F (0) to S (6).
const LETTERS: &str = "FEDCBAS";

impl Override {
    /// Whether it changes anything.
    pub fn is_none(&self) -> bool {
        self.stats.is_none() && self.rank.is_none()
    }

    /// One slot's entry of the flag (`BACEB:10`, `A:`, `:10`, empty); anything unreadable is left out.
    pub fn parse(s: &str) -> Self {
        let (stats, rank) = s.split_once(':').unwrap_or((s, ""));
        let grades: Option<Vec<u8>> = stats
            .trim()
            .chars()
            .map(|l| LETTERS.find(l).map(|g| g as u8))
            .collect();
        let stats = match grades.as_deref() {
            Some(&[g]) => Some([g; 5]),
            Some(g) if g.len() == 5 => g.try_into().ok(),
            _ => None,
        };
        Override {
            stats,
            rank: rank.trim().parse().ok(),
        }
    }

    /// The flag's entry for it (empty for none).
    pub fn entry(&self) -> String {
        if self.is_none() {
            return String::new();
        }
        let stats: String = self.stats.map_or(String::new(), |g| {
            g.iter()
                .map(|&g| LETTERS.as_bytes()[g.min(6) as usize] as char)
                .collect()
        });
        format!(
            "{stats}:{}",
            self.rank.map_or(String::new(), |r| r.to_string())
        )
    }
}

/// The `--cpu-overrides` value for overrides by match slot (`None` when no slot has one: the flag is left out).
pub fn flag(o: &[Override; 4]) -> Option<String> {
    o.iter()
        .any(|o| !o.is_none())
        .then(|| o.map(|o| o.entry()).join(","))
}

/// The overrides by match slot in a `--cpu-overrides` value.
pub fn parse(list: &str) -> [Override; 4] {
    std::array::from_fn(|i| {
        list.split(',')
            .nth(i)
            .map(Override::parse)
            .unwrap_or_default()
    })
}

/// The AI row (index into the match's half of the table, `ai_table`) at `rank` for character `c`: its own rows at the
/// rank first, else the nearest rank's, its own first, then the lowest row.
pub fn row_at(table: &[hst_sim::ai::AiParams], rank: u8, c: usize) -> usize {
    let other = |r: usize| r % CHARACTERS != c;
    (0..table.len())
        .min_by_key(|&r| (table[r].rank.abs_diff(rank), other(r), r))
        .unwrap_or(0)
}

/// Every overridden player of the match takes its skill level and stats (before the match's build rules and
/// opening formations, which read them).
pub(super) fn apply(g: &mut Game, iso: &mut Iso, mm: Option<&crate::mods::MatchMod>) {
    let over = g.challenge.cpus;
    if over.iter().all(Override::is_none) {
        return;
    }
    let n = g.players.len();
    let half = if n == 4 { hst_sim::ai::DOUBLES_ROWS } else { 0 };
    let table = ai_table(iso);
    let (grades, rows) = match over.iter().any(|o| o.stats.is_some()) {
        true => (
            disc_grades(iso),
            (0..CHARACTERS).map(|c| tparam(iso, c)).collect(),
        ),
        false => (None, Vec::new()),
    };
    for (i, o) in over.iter().enumerate().take(n) {
        let c = g.chars[i] as usize;
        if let Some(rank) = o.rank {
            let own = &table[half..half + hst_sim::ai::DOUBLES_ROWS];
            g.players[i].ai = own[row_at(own, rank, c)];
        }
        if let (Some(grade), Some(grades)) = (o.stats, grades.as_ref()) {
            let row = graded_row(&mod_match::row(iso, mm, i, c), &rows, grades, grade);
            let p = &mut g.players[i];
            p.stats = stats_of(&row);
            p.body.stamina = p.stats.stamina;
            g.aim_stats[i] = aim_of(&row);
            g.finish.power[i] = [13, 14].map(|k| row[k].parse().expect("TParam power"));
            let s = hst_sim::player::ReachStats::from_tparam(&row.join(","));
            g.reaches[i].grades = swing::timing(s.after, s.before).0;
            g.timing[i].restat(&row);
            let mut serve = serve_data(&row, &g.data[i]);
            serve_character(iso, c, g.aim_stats[i], &mut serve);
            g.serve_data[i] = serve;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::challenge_setup::Flags;

    /// The flag's entries both ways.
    #[test]
    fn cpu_override_flag() {
        let o = parse(",BACEB:10,,A:");
        assert_eq!(o[0], Override::default());
        assert_eq!(
            o[1],
            Override {
                stats: Some([4, 5, 3, 1, 4]),
                rank: Some(10)
            }
        );
        assert_eq!(
            o[3],
            Override {
                stats: Some([5; 5]),
                rank: None
            }
        );
        assert_eq!(
            Override::parse(":12"),
            Override {
                stats: None,
                rank: Some(12)
            }
        );
        assert_eq!(
            Override::parse("S"),
            Override {
                stats: Some([6; 5]),
                rank: None
            }
        );
        assert_eq!(
            Override::parse("BAC:x"),
            Override::default(),
            "unreadable parts are left out"
        );
        assert_eq!(flag(&o).as_deref(), Some(",BACEB:10,,AAAAA:"));
        assert_eq!(flag(&[Override::default(); 4]), None);
        let f = Flags::from_args(&["--play", "--cpu-overrides", ",:10,,"]);
        assert_eq!(f.cpus[1].rank, Some(10));
        assert_eq!(Flags::from_args(&["--play"]).cpus, [Override::default(); 4]);
    }

    /// An overridden computer player (slot 1, character 1) plays the given stats and skill level: its row graded
    /// to the given grades (run, stamina, aim, power, timing, serve) and an AI row at the given rank, where the
    /// slot's own costume row has another; the other slots, and the match without overrides, are as before
    /// (skipped without the ISO).
    #[test]
    fn cpu_override_reaches_the_match() {
        let Some(plain) = start(Flags::default(), false) else {
            return;
        };
        let mut iso = Iso::open(hst_data::fixture::ISO_PATH).unwrap();
        let table = ai_table(&mut iso);
        let rows_ = hst_sim::ai::DOUBLES_ROWS;
        let both = |r: u8| {
            table[..rows_].iter().any(|a| a.rank == r) && table[rows_..].iter().any(|a| a.rank == r)
        };
        let rank = (0..17)
            .find(|&r| r != plain.players[1].ai.rank && both(r))
            .unwrap();
        // grades the character doesn't have: footwork F or A, whichever changes its run
        let rows: Vec<Vec<String>> = (0..CHARACTERS).map(|c| tparam(&mut iso, c)).collect();
        let grades = disc_grades(&mut iso).unwrap();
        let graded = |grade| graded_row(&rows[1], &rows, &grades, grade);
        let grade = [[5, 0, 2, 4, 0], [5, 0, 2, 4, 5]]
            .into_iter()
            .find(|&g| stats_of(&graded(g)) != plain.players[1].stats)
            .unwrap();
        let mut f = Flags::default();
        f.cpus[1] = Override {
            stats: Some(grade),
            rank: Some(rank),
        };
        let g = start(f, false).unwrap();
        // the stats: the character's row graded
        let row = graded(grade);
        assert_eq!(g.players[1].stats, stats_of(&row), "run and stamina");
        assert_ne!(g.players[1].stats, plain.players[1].stats);
        assert_eq!(g.aim_stats[1].con, aim_of(&row).con, "aim");
        assert_eq!(
            g.finish.power[1],
            [13, 14].map(|k| row[k].parse::<i32>().unwrap()),
            "power"
        );
        // the skill level: a row at the rank, the character's own
        assert_eq!(g.players[1].ai.rank, rank, "skill level");
        let r = row_at(&table[rows_..], rank, 1);
        assert_eq!(g.players[1].ai, table[rows_ + r]);
        // the stock rows and the other slots untouched
        assert_eq!(tparam(&mut iso, 1), rows[1]);
        for i in [0, 2, 3] {
            assert_eq!(
                (g.players[i].stats, g.players[i].ai),
                (plain.players[i].stats, plain.players[i].ai),
                "slot {i}"
            );
            assert_eq!(g.finish.power[i], plain.finish.power[i], "slot {i}");
        }
        // a skill level alone in singles takes the singles half
        let mut f = Flags::default();
        f.cpus[1].rank = Some(rank);
        let s = start(f, true).unwrap();
        assert_eq!(s.players[1].ai.rank, rank);
        assert_eq!(
            s.players[1].stats,
            start(Flags::default(), true).unwrap().players[1].stats,
            "stats as before"
        );
    }

    /// A rank's row: the character's own where it has one, else the nearest rank's.
    #[test]
    fn cpu_override_row_at() {
        let t: Vec<hst_sim::ai::AiParams> = [3, 5, 7, 5, 9]
            .iter()
            .map(|&rank| hst_sim::ai::AiParams {
                rank,
                ..Default::default()
            })
            .collect();
        assert_eq!(row_at(&t, 5, 3), 3, "own first");
        assert_eq!(row_at(&t, 5, 0), 1, "else the lowest row");
        assert_eq!(row_at(&t, 8, 2), 2, "nearest rank, own first");
        assert_eq!(row_at(&t, 16, 0), 4);
    }

    /// A match of four computer players (characters 6, 1, 2, 3; `singles`: the first two) with the Challenge flags
    /// `f`, as set up.
    fn start(f: Flags, singles: bool) -> Option<Game> {
        use crate::play::*;
        use crate::{Args, GameSpace};
        if !hst_data::fixture::has_iso() {
            return None;
        }
        AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<Image>()
            .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        let chars = if singles {
            vec![6, 1]
        } else {
            vec![6, 1, 2, 3]
        };
        app.insert_resource(Args {
            iso: hst_data::fixture::ISO_PATH.into(),
            archives: vec![],
            shot: None,
            shot_at: 0.5,
            radius: None,
            ball: false,
            court: 0,
            stage: None,
            play: true,
            singles,
            chars,
            outfits: vec![],
            viewer: None,
            sound: None,
            music: false,
            umpire: 4,
            sets: 1,
            games: 4,
            pads: None,
        });
        app.insert_resource(f);
        app.init_resource::<Pads>()
            .init_resource::<tick_input::TickPads>();
        app.world_mut()
            .spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_systems(Startup, setup);
        app.update();
        Some(app.world().resource::<Game>().clone())
    }
}
