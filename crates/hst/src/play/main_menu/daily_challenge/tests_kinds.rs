//! F70: the Stock daily and the Modded daily: the Stock one's players from the stock roster only, each kind its own
//! runs and boards.

use super::super::gauntlet::Char;
use super::*;
use crate::modstore::{Entry as StoreEntry, Meta};

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// The Daily page open on today's runs (the Stock daily), player 1 on the keyboard.
fn page() -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(super::super::Dev::Keys), None, None, None], net, ..Menu::default() };
    m.daily_open(&mut Vec::new());
    m
}

/// A store listing of 40 characters on its main: enough that the Modded daily draws some in.
fn listing() -> Vec<StoreEntry> {
    (0..40)
        .map(|i| StoreEntry { meta: Meta { id: format!("char_{i:02}"), name: format!("CHAR {i}"), author: "someone".into(), costumes: Some(2), ..Meta::default() }, rev: "main".into(), verified: true })
        .collect()
}

/// Each tier's computer players as the page would play them, singles and doubles.
fn players(m: &mut Menu) -> Vec<Vec<(Char, usize)>> {
    let mut v = Vec::new();
    for duo in [false, true] {
        m.net.daily.duo = duo;
        let l = m.daily_lineup();
        v.extend((0..TIERS).map(|t| l.at(t, duo)));
        v.extend((0..TIERS).map(|t| m.daily_setup_at(t).unwrap().cpus.iter().map(|c| (Char::Disc(c.character as usize), c.costume.unwrap_or(0) as usize)).collect()));
    }
    m.net.daily.duo = false;
    v
}

/// The same date gives the same Stock lineup with the store's catalog or without it (the store not reached), all
/// stock characters; the Modded daily draws store characters in from the same catalog.
#[test]
fn daily_kinds_stock_lineup_ignores_the_catalog() {
    let mut bare = page();
    bare.daily_store_frame(&mut Vec::new());
    let mut listed = page();
    listed.store_listed(listing());
    listed.daily_store_frame(&mut Vec::new());
    assert!(!listed.net.daily.modded, "the page opens on the Stock daily");
    let stock = players(&mut bare);
    assert_eq!(stock, players(&mut listed));
    assert!(stock.iter().flatten().all(|(c, _)| matches!(c, Char::Disc(_))), "{stock:?}");
    let day = bare.net.daily.saved.day.clone();
    assert_eq!(listed.daily_lineup().foes, tiers(&day).iter().map(|t| (Char::Disc(t.foe.0), t.foe.1)).collect::<Vec<_>>());
    // △: the Modded daily, its draw from the catalog
    listed.step(super::super::Dev::Keys, press(|k| k.card = true));
    assert!(listed.net.daily.modded);
    listed.daily_store_frame(&mut Vec::new());
    assert!(listed.daily_lineup().foes.iter().chain(&listed.daily_lineup().pairs).any(|(c, _)| matches!(c, Char::Mod(_))));
    // and △ back: the stock draw again
    listed.step(super::super::Dev::Keys, press(|k| k.card = true));
    assert_eq!(players(&mut listed), stock);
}

/// The Stock daily refuses a mod character: closed on the roster, a kept pick of one not seated, and a run never
/// starts on one; the Modded daily takes it.
#[test]
fn daily_kinds_stock_refuses_a_mod_pick() {
    let mut m = page();
    m.mods = vec![super::tests_pick::mod_char("hst_m", 9, 2)];
    assert!(m.daily_barred(Some(Who::Mod(0))) && !m.daily_barred(Some(Who::Disc(3))));
    m.net.daily.you = Some((Who::Mod(0), 1));
    m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    assert_eq!(m.screen, Screen::Chars);
    assert!(m.contest_barred(0, Some(Who::Mod(0))));
    assert_ne!(m.who(0), Who::Mod(0), "a kept mod pick isn't seated on the Stock daily");
    // a mod character on your seat anyway: the launch refuses it
    m.put(0, Some(Who::Mod(0)));
    m.players[0].ready = true;
    let mut out = Vec::new();
    m.daily_launch(&mut out);
    assert_eq!(out, vec![Effect::Sound(1)]);
    assert!(m.net.daily.saved.run.is_none() && !m.net.daily.playing);
    // ✕ on its tile on the roster: refused, nothing starts
    m.daily_pick_left();
    m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    m.put(0, Some(Who::Mod(0)));
    m.players[0].ready = false;
    let out = m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    assert!(!out.contains(&Effect::Launch) && out.contains(&Effect::Sound(1)), "{out:?}");
    assert!(m.screen == Screen::Chars && m.net.daily.saved.run.is_none());
    // the Modded daily: the mod character plays
    let mut m = page();
    m.mods = vec![super::tests_pick::mod_char("hst_m", 9, 2)];
    m.step(super::super::Dev::Keys, press(|k| k.card = true));
    assert!(!m.daily_barred(Some(Who::Mod(0))));
    m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    m.put(0, Some(Who::Mod(0)));
    let out = m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!(m.net.daily.saved.modded.run.as_ref().unwrap().you_mod.as_deref(), Some("hst_m"));
    assert!(m.net.daily.saved.run.is_none());
}

/// Each kind keeps its own runs and boards: a Modded run leaves the Stock daily unstarted, each run's result goes to
/// its own, each kind's board is its own record online; a Team up run is a Stock one; a save from before the two
/// kinds keeps its runs as the Modded daily's; an earlier day's runs go to their own kind's board.
#[test]
fn daily_kinds_runs_and_boards_apart() {
    let mut m = page();
    m.step(super::super::Dev::Keys, press(|k| k.card = true));
    m.net.daily.you = Some((Who::Disc(2), 0));
    m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    m.step(super::super::Dev::Keys, press(|k| k.ok = true));
    assert!(m.net.daily.playing);
    m.screen = Screen::Main;
    m.daily_record(Some((true, [3, 1], Some(80))));
    let d = &m.net.daily;
    assert_eq!(d.saved.modded.run.as_ref().map(|r| r.cleared), Some(1));
    assert!(d.saved.run.is_none() && d.saved.doubles.is_none() && d.saved.modded.doubles.is_none());
    // △ to the Stock daily: not started, its tier 1 next
    m.step(super::super::Dev::Keys, press(|k| k.card = true));
    let d = &m.net.daily;
    assert!(!d.modded && d.shown().is_none() && m.sel == 0);
    // four boards, none shared; a team run on the Stock singles one
    let boards = [d.board_of(Kind::Singles), d.board_of(Kind::Doubles), d.board_of(Kind::Team)];
    assert!(Arc::ptr_eq(boards[0], &d.board_stock) && Arc::ptr_eq(boards[1], &d.board_stock_pair) && Arc::ptr_eq(boards[2], &d.board_stock));
    let mut md = d.clone();
    md.modded = true;
    assert!(Arc::ptr_eq(md.board_of(Kind::Singles), &md.board) && Arc::ptr_eq(md.board_of(Kind::Doubles), &md.board_pair) && Arc::ptr_eq(md.board_of(Kind::Team), &md.board_stock));
    let all = [&d.board, &d.board_pair, &d.board_stock, &d.board_stock_pair];
    for (i, a) in all.iter().enumerate() {
        assert!(all.iter().skip(i + 1).all(|b| !Arc::ptr_eq(a, b)));
    }
    assert_ne!(board_day("20261203", true), board_day("20261203", false));
    assert_eq!(board_day("20261203", false), "20261203", "the Modded boards are the ones from before");
    assert!(md.stock(Kind::Team) && !md.stock(Kind::Singles) && d.stock(Kind::Singles));

    // a save from before the two kinds: its runs are the Modded daily's
    let mut old = Daily { saved: Saved { id: "x".into(), day: "20261201".into(), run: Some(Run { you: 4, over: true, ..Run::default() }), ..Saved::default() }, ..Daily::default() };
    let left = old.today("20261202");
    assert!(old.saved.kinds && old.saved.run.is_none());
    assert_eq!(left.iter().map(|(day, k, modded, r)| (day.as_str(), *k, *modded, r.you)).collect::<Vec<_>>(), [("20261201", Kind::Singles, true, 4)]);
    // an earlier day's runs of each kind, each to its own board
    let mut two = Daily::default();
    let _ = two.today("20261201");
    two.saved.run = Some(Run { you: 1, over: true, ..Run::default() });
    two.saved.modded.run = Some(Run { you: 2, over: true, ..Run::default() });
    two.saved.modded.doubles = Some(Run { you: 3, over: true, partner: Some(4), ..Run::default() });
    let left = two.today("20261202");
    let mut got: Vec<_> = left.iter().map(|(_, k, modded, r)| (*k == Kind::Doubles, *modded, r.you)).collect();
    got.sort();
    assert_eq!(got, [(false, false, 1), (false, true, 2), (true, true, 3)]);
}

// F95: the computer teams pair by play style.

use super::super::gauntlet::{TeamStyle, TeamStyles, team_allowed};
use super::store_foes::{StoreFoe, lineup_styled};

/// The disc's play styles (none without the disc).
fn disc_styles() -> Option<TeamStyles> {
    let csv = crate::mods::tparam_csv(&mut hst_data::fixture::iso().ok()?).ok()?;
    Some(TeamStyles { disc: super::super::styles(&csv).to_vec(), mods: Vec::new() })
}

/// Play-style tables drawn by `seed`, each with an all-rounder (without one a net player may have nobody to pair with).
fn drawn_styles(seed: u64) -> TeamStyles {
    let mut d = Dice::new(seed);
    let mut disc: Vec<usize> = (0..CHARS).map(|_| d.below(4)).collect();
    disc[d.below(CHARS)] = 0;
    TeamStyles { disc, mods: Vec::new() }
}

/// The style tables the draws are checked over: the disc's, lopsided ones and drawn ones.
fn style_tables() -> Vec<TeamStyles> {
    let mut v: Vec<TeamStyles> = disc_styles().into_iter().collect();
    // all net players but one all-rounder; all baseliners but one; two of each
    let mut lop = vec![2; CHARS];
    lop[13] = 0;
    v.push(TeamStyles { disc: lop, mods: Vec::new() });
    let mut lop = vec![1; CHARS];
    lop[0] = 3;
    v.push(TeamStyles { disc: lop, mods: Vec::new() });
    v.push(TeamStyles { disc: (0..CHARS).map(|c| c % 3).collect(), mods: Vec::new() });
    v.extend((0..12).map(|s| drawn_styles(0xF95 + s)));
    v
}

fn days(n: u32) -> impl Iterator<Item = String> {
    (0..n).map(|i| format!("{}{:02}{:02}", 2026 + i / 372, 1 + i / 31 % 12, 1 + i % 31))
}

#[test]
fn team_styles_pair_as_asked() {
    use TeamStyle::*;
    for (a, b, ok) in [(Net, AllRound, true), (Net, Baseline, true), (AllRound, AllRound, true), (Baseline, AllRound, true), (Baseline, Baseline, false), (Net, Net, false)] {
        assert_eq!(team_allowed(a, b), ok, "{a:?} + {b:?}");
        assert_eq!(team_allowed(b, a), ok, "{b:?} + {a:?}");
    }
    // a big server pairs as an all-rounder
    assert_eq!(TeamStyle::of(3), AllRound);
    assert_eq!((TeamStyle::of(0), TeamStyle::of(1), TeamStyle::of(2)), (AllRound, Baseline, Net));
}

#[test]
fn daily_computer_teams_are_allowed_pairs() {
    for st in style_tables() {
        for day in days(800) {
            for modded in [false, true] {
                let ts = tiers_for(&day, modded);
                let pairs = super::team_pairs_styled(&day, modded, &st);
                assert_eq!(pairs, super::team_pairs_styled(&day, modded, &st), "{day}: the same draw every time");
                for (t, (tier, (c, _))) in ts.iter().zip(&pairs).enumerate() {
                    let f = tier.foe.0;
                    assert_ne!(f, *c, "{day} tier {t}: two characters");
                    assert!(team_allowed(st.disc(f), st.disc(*c)), "{day} modded {modded} tier {t}: {:?} + {:?} ({st:?})", st.disc(f), st.disc(*c));
                }
            }
        }
    }
}

#[test]
fn daily_teams_unchanged_without_styles() {
    // no styles read: any pair is allowed, so the draw is the one from before (the day's shuffled characters in order)
    for day in days(60) {
        let ts = tiers_for(&day, false);
        let pairs = super::team_pairs_styled(&day, false, &TeamStyles::default());
        let mut seen = Vec::new();
        for (t, (c, _)) in pairs.iter().enumerate() {
            assert!(ts.iter().all(|x| x.foe.0 != *c) && !seen.contains(c), "{day} tier {t}");
            seen.push(*c);
        }
    }
}

#[test]
fn modded_daily_teams_are_allowed_pairs() {
    let style = |st: &TeamStyles, l: &super::store_foes::Lineup, c: &Char| match c {
        Char::Disc(d) => st.disc(*d),
        Char::Mod(m) => TeamStyle::of(l.store_foe(m).map_or(0, |f| f.style as usize)),
    };
    for (n, st) in style_tables().into_iter().enumerate() {
        let mut d = Dice::new(0x5F95 + n as u64);
        // catalogs of 1 to 30 store characters, their styles drawn (one catalog all net players)
        for size in [1, 2, 3, 5, 8, 13, 30] {
            let all_net = size == 3;
            let catalog: Vec<StoreFoe> = (0..size)
                .map(|i| StoreFoe { id: format!("c{i}"), key: format!("a/c{i}"), name: format!("C{i}"), costumes: 1 + d.below(3), style: if all_net { 2 } else { d.below(4) as u8 } })
                .collect();
            for day in days(120) {
                let l = lineup_styled(&day, &catalog, &st);
                assert_eq!(l, lineup_styled(&day, &catalog, &st), "{day}: the same draw every time");
                let check = |l: &super::store_foes::Lineup, what: &str| {
                    for t in 0..TIERS {
                        let [a, b] = &l.at(t, true)[..] else { panic!("{day} tier {t}: two players") };
                        assert!(team_allowed(style(&st, l, &a.0), style(&st, l, &b.0)), "{day} size {size} tier {t} {what}: {a:?} + {b:?}");
                    }
                };
                check(&l, "drawn");
                // store characters that can't be fetched: stock characters in their place still pair
                let mut gone = l.clone();
                for f in l.store.iter().take(1 + d.below(l.store.len())) {
                    gone.stock_for_styled(&f.id, &st);
                }
                check(&gone, "with stock stand-ins");
            }
        }
    }
}
