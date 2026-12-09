//! B942: the grades a pick really plays at. Where something hands a player other grades than their own (Everyone's
//! stats for every player, a Daily challenge tier's stats for its computer players), the match grades that player's
//! row to them (`play::offbeat`'s stats, `play::cpu_override`); the cards show what that graded row plays at, read
//! back the way a mod character's card reads its row (`crate::grades::grades_of`), not the disc's stock grades.

use super::contest::Contest;
use super::*;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// The disc's TParam.csv once the menu has read it (`TParam`), for grading rows at draw time.
static CSV: Mutex<Option<Arc<Vec<u8>>>> = Mutex::new(None);
/// Graded picks already worked out, by row (a disc character's number or a mod's folder) and the grades asked for.
static MEMO: LazyLock<Mutex<HashMap<(String, [u8; 5]), [u8; 5]>>> = LazyLock::new(Default::default);

/// Keeps the menu's TParam.csv for [`played`] (the graded picks worked out on the old one are dropped).
pub(super) fn keep_csv(t: Res<TParam>) {
    set_csv(t.0.clone());
}

fn set_csv(csv: Vec<u8>) {
    *CSV.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(csv));
    MEMO.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// The grades every player gets from the match's rules, if any: Everyone's stats (offline only, as its flag; a
/// Gauntlet run's own rules on its picks).
fn everyone(m: &Menu) -> Option<[u8; 5]> {
    let stats = match m.contest {
        Some(Contest::Gauntlet) => m.gauntlet.run.as_ref().map_or(0, |r| r.rules.offbeat.stats),
        _ if m.online() => 0,
        _ => m.offbeat.stats,
    };
    (stats > 0).then(|| [stats - 1; 5])
}

/// The grades seat `p` is handed, if any: Everyone's stats (its rule wins), else a Daily tier's computer player's.
fn handed(m: &Menu, p: usize) -> Option<[u8; 5]> {
    everyone(m).or_else(|| {
        if m.contest != Some(Contest::Daily) || !m.contest_locked(p) {
            return None;
        }
        let first = if m.doubles { 2 } else { 1 };
        m.daily_next_setup()?.cpus.get(p - first)?.over.stats
    })
}

/// Seat `p`'s grades as its card shows them, on `who` (the character it shows).
pub(super) fn played(m: &Menu, text: &Text, p: usize, who: Who) -> [u8; 5] {
    graded(m, text, who, handed(m, p))
}

/// A Daily tier's computer player's grades on its Match conditions card: its tier's `stats`, or Everyone's stats.
pub(super) fn daily_foe(m: &Menu, text: &Text, who: Who, stats: Option<[u8; 5]>) -> [u8; 5] {
    graded(m, text, who, everyone(m).or(stats))
}

/// `who`'s grades with its row graded to `to` (none: its own); `to` as is if its row can't be read.
fn graded(m: &Menu, text: &Text, who: Who, to: Option<[u8; 5]>) -> [u8; 5] {
    let Some(to) = to else { return grades_of(text, who) };
    let Some(csv) = CSV.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return to };
    let (key, row) = match who {
        Who::Disc(c) => (c.to_string(), crate::mods::row_of(&csv, c)),
        Who::Mod(i) => match m.mods.get(i) {
            Some(md) => (md.dir.display().to_string(), crate::mods::tparam_row(&csv, Some(&text.grades), md).ok()),
            None => return to,
        },
    };
    if let Some(&g) = MEMO.lock().unwrap_or_else(|e| e.into_inner()).get(&(key.clone(), to)) {
        return g;
    }
    let g = row.and_then(|row| regrade(&csv, &text.grades, &row, to)).unwrap_or(to);
    MEMO.lock().unwrap_or_else(|e| e.into_inner()).insert((key, to), g);
    g
}

/// What `own` plays at graded to `to`: the match's graded row ([`crate::grades::graded_row`]) read back as a card
/// reads a row; its shots' power its own graded cells. None without the disc's stock rows.
fn regrade(csv: &[u8], grades: &[[u8; 5]; 14], own: &[String], to: [u8; 5]) -> Option<[u8; 5]> {
    let rows: Vec<Vec<String>> = (0..crate::grades::CHARACTERS).map(|n| crate::mods::row_of(csv, n)).collect::<Option<_>>()?;
    let row = crate::grades::graded_row(own, &rows, grades, to);
    Some(crate::grades::grades_of(&row, [&row, &row, &row], [0.0; 3], &rows, grades))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The menu's text with the disc's grades, its TParam.csv kept for grading.
    fn disc_text() -> Option<Text> {
        let mut iso = hst_data::fixture::iso().ok()?;
        let grades = crate::grades::disc_grades(&mut iso)?;
        set_csv(crate::mods::tparam_csv(&mut iso).ok()?);
        Some(Text { msg: Vec::new(), glyphs: default(), grades, style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() })
    }

    /// An installed mod character on body `donor`.
    fn mod_char(donor: usize) -> crate::mods::Mod {
        crate::mods::Mod {
            dir: "mods/hst_m".into(),
            id: "hst_m".into(),
            name: "Mod".into(),
            source: String::new(),
            costumes: vec!["model/c00.glb".into()],
            donor,
            hand: 1.0,
            base: donor,
            overrides: vec![],
            ai_row: donor,
            texture_face: false,
            no_face: false,
            voice: "voice/".into(),
            motions: None,
            costume_of: None,
            skeleton: None,
            emotes: None,
            voice_takes: None,
            upscale: true,
            build: Default::default(),
        }
    }

    /// The Daily's roster: today's next tier, its computer player locked in seat 1.
    fn daily_roster() -> Menu {
        let net = online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
        let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
        m.net.daily.open = true;
        m.sel = m.net.daily.first_row();
        m.daily_pick(&mut Vec::new());
        assert_eq!((m.screen, m.contest), (Screen::Chars, Some(Contest::Daily)));
        m
    }

    /// The Daily's computer player's card shows the grades its tier hands it (its row graded to them, read back),
    /// not its character's stock ones; your own card stays your character's.
    #[test]
    fn daily_computer_card_shows_its_tier_stats() {
        let Some(text) = disc_text() else { return hst_data::fixture::skip("no ISO, skipped") };
        let m = daily_roster();
        let s = m.daily_next_setup().unwrap();
        let (c, stats) = (s.cpus[0].character as usize, s.cpus[0].over.stats.unwrap());
        assert_eq!(m.who(1), Who::Disc(c));
        let shown = played(&m, &text, 1, m.who(1));
        assert_ne!(shown, text.grades[c], "not the stock grades");
        let csv = crate::mods::tparam_csv(&mut hst_data::fixture::iso().unwrap()).unwrap();
        assert_eq!(Some(shown), regrade(&csv, &text.grades, &crate::mods::row_of(&csv, c).unwrap(), stats));
        // the tier's grades, read back within a grade of what it sets
        assert!(shown.iter().zip(stats).all(|(&g, s)| g.abs_diff(s) <= 1), "{shown:?} for {stats:?}");
        assert_eq!(daily_foe(&m, &text, Who::Disc(c), Some(stats)), shown, "the Match conditions card agrees");
        let you = m.who(0);
        assert_eq!(played(&m, &text, 0, you), grades_of(&text, you));
    }

    /// Everyone's stats: every card shows the rule's grade, a stock character's and a mod's alike (its rule wins over
    /// a Daily tier's); off, each its own.
    #[test]
    fn everyones_stats_cards_show_the_rules_grade() {
        let Some(text) = disc_text() else { return hst_data::fixture::skip("no ISO, skipped") };
        let mut m = Menu { mods: vec![mod_char(9)], ..Menu::default() };
        assert_eq!(played(&m, &text, 0, Who::Disc(0)), text.grades[0]);
        for g in 1..=6u8 {
            m.offbeat.stats = g;
            for c in 0..14 {
                let shown = played(&m, &text, 0, Who::Disc(c));
                assert!(shown.iter().all(|&s| s.abs_diff(g - 1) <= 1), "char {c} at {g}: {shown:?}");
            }
            let shown = played(&m, &text, 1, Who::Mod(0));
            assert!(shown.iter().all(|&s| s.abs_diff(g - 1) <= 1), "mod at {g}: {shown:?}");
        }
        // all A: no stock character is all A, so every card changes
        m.offbeat.stats = 6;
        for c in 0..14 {
            assert_ne!(played(&m, &text, 0, Who::Disc(c)), text.grades[c], "char {c}");
        }
        let mut d = daily_roster();
        d.offbeat.stats = 1;
        let shown = played(&d, &text, 1, d.who(1));
        assert!(shown.iter().all(|&s| s <= 1), "Everyone's stats F wins over the tier's: {shown:?}");
    }

    /// A Gauntlet run's own Everyone's stats grades its picks' cards (Play's rule left off), as its matches play.
    #[test]
    fn gauntlet_runs_everyones_stats_on_the_cards() {
        let Some(text) = disc_text() else { return hst_data::fixture::skip("no ISO, skipped") };
        let mut run = super::super::gauntlet::Run::new(&[], 0, Some(super::super::gauntlet::Char::Disc(0)), 4, 1);
        run.rules.offbeat.stats = 6;
        let mut m = Menu { contest: Some(Contest::Gauntlet), ..Menu::default() };
        m.gauntlet.run = Some(run);
        let shown = played(&m, &text, 1, Who::Disc(3));
        assert_eq!(shown, played(&Menu { offbeat: crate::play::offbeat::Offbeat { stats: 6, ..default() }, ..Menu::default() }, &text, 1, Who::Disc(3)));
        assert_ne!(shown, text.grades[3]);
        m.offbeat.stats = 1;
        m.gauntlet.run.as_mut().unwrap().rules.offbeat.stats = 0;
        assert_eq!(played(&m, &text, 1, Who::Disc(3)), text.grades[3], "Play's own rule isn't the run's");
    }
}
