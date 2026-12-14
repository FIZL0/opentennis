//! F58: the Daily challenge's roster pick, the Doubles daily beside the Singles one, and the singles day seed kept.

use super::super::Dev;
use super::*;

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

fn ok() -> Press {
    press(|k| k.ok = true)
}

fn pad() -> Dev {
    Dev::Pad(bevy::prelude::Entity::from_raw_u32(7).unwrap())
}

/// The Daily page open on today's runs, player 1 on the keyboard.
fn page() -> Menu {
    let net = super::super::online::View { cfg: Some(crate::net::Online::default()), ..Default::default() };
    let mut m = Menu { screen: Screen::Online, seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    let _ = m.net.daily.today(&super::page::daily_day());
    m.net.daily.open = true;
    m.sel = m.net.daily.first_row();
    m
}

/// An installed mod character with `costumes` costumes on body `donor`.
pub(super) fn mod_char(id: &str, donor: usize, costumes: usize) -> crate::mods::Mod {
    crate::mods::Mod {
        dir: format!("mods/{id}").into(),
        id: id.into(),
        name: format!("Mod {id}"),
        source: String::new(),
        costumes: (0..costumes).map(|k| format!("model/c{k:02}.glb")).collect(),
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

/// The singles day seed is the one the Daily challenge has always had: the same day gives the same tiers on every
/// version (a changed seed would split one day's board between versions).
#[test]
fn daily_challenge_singles_seed_unchanged() {
    let got: Vec<(usize, usize, u8, u8, [u8; 5])> = tiers("20261201").iter().map(|t| (t.foe.0, t.foe.1, t.court, t.umpire, t.over.stats.unwrap())).collect();
    assert_eq!(got, SEED_20261201);
    assert_eq!(seed_of("hst-daily/1/20261201"), seed_of("hst-daily/1/20261201"));
    assert_eq!(team_pairs("20261201"), TEAM_20261201);
}

const SEED_20261201: [(usize, usize, u8, u8, [u8; 5]); TIERS] = [(1, 3, 10, 1, [4, 5, 5, 5, 4]), (10, 9, 10, 4, [4, 5, 4, 4, 4]), (0, 4, 4, 2, [6, 5, 5, 5, 5]), (12, 4, 9, 4, [6, 5, 5, 6, 5]), (11, 8, 7, 3, [6, 6, 6, 6, 6])];
const TEAM_20261201: [(usize, usize); TIERS] = [(4, 8), (13, 2), (3, 7), (9, 6), (2, 6)];

/// □ swaps the page to the Doubles daily: ✕ on tier 1 opens the roster as doubles, a computer partner beside you and
/// the tier's computer pair locked; both picks launch the tier into the Doubles daily's own run (its own board entry,
/// on the Doubles board), the Singles run untouched.
#[test]
fn daily_doubles_own_run_and_board() {
    let mut m = page();
    m.step(Dev::Keys, press(|k| k.page = true));
    assert!(m.net.daily.duo && m.sel == 0);
    assert_eq!(m.net.daily.kind(), Kind::Doubles);
    m.step(Dev::Keys, ok());
    let s = team_setup_of(&m.net.daily.saved.day, 0).unwrap();
    assert_eq!((m.screen, m.doubles, m.seats[1]), (Screen::Chars, true, None));
    assert!(m.contest_locked(2) && m.contest_locked(3) && !m.contest_locked(1));
    assert_eq!((m.players[2].char(), m.players[3].char()), (s.cpus[0].character as usize, s.cpus[1].character as usize));
    m.put(0, Some(Who::Disc(1)));
    m.step(Dev::Keys, ok());
    assert!(m.players[0].ready && !m.players[1].ready, "your ✕: the partner's pick next");
    m.put(1, Some(Who::Disc(5)));
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.doubles, m.players[0].char(), m.players[1].char()), (Screen::Playing, true, 1, 5));
    let d = &m.net.daily;
    let r = d.saved.doubles.clone().unwrap();
    assert_eq!((r.you, r.partner, r.playing), (1, Some(5), true));
    assert!(d.saved.run.is_none() && d.saved.team.is_none());
    let e = d.entry_of(&r, Kind::Doubles, "Sunny");
    assert_eq!((e.character, e.partner), (1, Some(5)));
    assert_eq!(e.id, pair_id(&d.saved.id));
    assert!(e.id != d.saved.id && e.id != team_id(&d.saved.id), "beside your Singles entry and a Team up run's");
    assert!(board::on_doubles(&e) && Arc::ptr_eq(d.board_of(Kind::Doubles), &d.board_stock_pair));
    // back from it won: the next tier on the Doubles daily
    m.screen = Screen::Main;
    m.daily_record(Some((true, [4, 1], Some(88))));
    assert_eq!((m.net.daily.saved.doubles.as_ref().unwrap().cleared, m.sel, m.net.daily.duo), (1, 1, true));
    // □ back: the Singles daily not started
    m.step(Dev::Keys, press(|k| k.page = true));
    assert!(!m.net.daily.duo && m.net.daily.shown().is_none() && m.sel == 0);
}

/// A mod character in any of its costumes plays the Daily as itself; its name goes on the board; your next pick
/// plays on it (F92: locked). Another machine's mod character and a costume pack stay closed. (F70: on the Modded daily.)
#[test]
fn daily_pick_plays_a_mod_character() {
    let mut m = page();
    // F70: the Modded daily's
    m.net.daily.modded = true;
    let mut pack = mod_char("pack", 4, 1);
    pack.costume_of = Some(4);
    m.mods = vec![mod_char("hst_m", 9, 3), pack];
    m.step(Dev::Keys, ok());
    assert!(!m.contest_barred(0, Some(Who::Mod(0))) && m.contest_barred(0, Some(Who::Mod(1))));
    m.put(0, Some(Who::Mod(0)));
    m.players[0].costume = 2;
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.who(0), m.players[0].costume), (Who::Mod(0), 2));
    let r = m.net.daily.saved.modded.run.clone().unwrap();
    assert_eq!((r.you_mod.as_deref(), r.costume, r.names.as_deref()), (Some("hst_m"), 2, Some("Mod hst_m")));
    assert_eq!(m.net.daily.entry("You").unwrap().names.as_deref(), Some("Mod hst_m"));
    m.screen = Screen::Main;
    m.daily_record(Some((true, [3, 0], Some(90))));
    // F92: tier 2 plays straight on it
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.who(0), m.players[0].costume), (Screen::Playing, Who::Mod(0), 2));
}

/// On the Doubles daily a second controller's ✕ on the page takes the partner's seat (they pick on the roster), and
/// their ○ there before their pick leaves it to a computer partner.
#[test]
fn daily_doubles_second_human() {
    let mut m = page();
    m.net.daily.duo = true;
    assert!(m.daily_duo_press(pad(), ok(), &mut Vec::new()));
    assert_eq!(m.net.daily.mate_dev, Some(pad()));
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.seats[1]), (Screen::Chars, Some(pad())));
    m.step(pad(), press(|k| k.back = true));
    assert_eq!((m.seats[1], m.net.daily.mate_dev), (None, None));
    m.step(pad(), ok());
    assert_eq!((m.seats[1], m.net.daily.mate_dev), (Some(pad()), Some(pad())));
    // the Singles daily's page takes no partner
    let mut m = page();
    assert!(!m.daily_duo_press(pad(), ok(), &mut Vec::new()));
}

/// ○ on your own card goes back to the page; the legend offers Play on the next tier only, and Singles / Doubles off
/// a Team up lobby.
#[test]
fn daily_pick_back_and_legend() {
    use super::super::legend::Act;
    let mut m = page();
    assert!(m.daily_legend().contains(&(Act::Ok, "Play")) && m.daily_legend().contains(&(Act::Page, "Singles / Doubles")));
    m.sel = 3;
    assert!(!m.daily_legend().iter().any(|a| a.0 == Act::Ok));
    let out = m.step(Dev::Keys, ok());
    assert_eq!((m.screen, out), (Screen::Online, vec![Effect::Sound(1)]), "a later tier doesn't start");
    m.sel = 0;
    m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Chars);
    m.step(Dev::Keys, press(|k| k.back = true));
    assert_eq!((m.screen, m.contest, m.net.daily.open, m.sel), (Screen::Online, None, true, 0));
    m.net.daily.team = true;
    assert!(!m.daily_legend().iter().any(|a| a.0 == Act::Page));
}

/// F79: the Modded daily's tiers come from a draw of their own: on one date its courts, umpires and grades differ
/// from the Stock daily's (singles and doubles alike), the Stock daily's own unchanged, and with a store listing (an
/// open upload in it too) every computer player it plays is a store character.
#[test]
fn daily_modded_tiers_differ_from_stock() {
    let conditions = |m: &Menu| (0..TIERS).map(|t| m.daily_setup_at(t).map(|s| (s.court, s.umpire, s.cpus[0].over.stats))).collect::<Vec<_>>();
    let mut m = page();
    m.net.daily.saved.day = "20261204".into();
    for duo in [false, true] {
        m.net.daily.duo = duo;
        m.net.daily.modded = false;
        let stock = conditions(&m);
        let want = if duo { (0..TIERS).map(|t| team_setup_of("20261204", t)).collect::<Vec<_>>() } else { tiers("20261204").iter().map(|t| Some(setup_of(t))).collect() };
        assert_eq!(stock, want.iter().map(|s| s.as_ref().map(|s| (s.court, s.umpire, s.cpus[0].over.stats))).collect::<Vec<_>>());
        m.net.daily.modded = true;
        assert_ne!(conditions(&m), stock, "duo {duo}");
        assert_eq!(m.net.daily.next_setup().map(|s| s.court), m.daily_setup_at(0).map(|s| s.court), "the run plays the tiers the page shows");
    }
    let listed = |id: &str, verified: bool| crate::modstore::Entry {
        meta: crate::modstore::Meta { id: id.into(), name: id.to_uppercase(), author: "someone".into(), costumes: Some(2), ..Default::default() },
        rev: if verified { "main".into() } else { "refs/pr/3".into() },
        verified,
    };
    m.store_listed(vec![listed("char_00", true), listed("char_01", false)]);
    m.daily_store_frame(&mut Vec::new());
    let l = m.daily_lineup();
    assert!(l.foes.iter().chain(&l.pairs).all(|(c, _)| matches!(c, super::super::gauntlet::Char::Mod(_))), "{l:?}");
    assert!(l.store.iter().any(|f| f.id == "char_01"), "an open upload draws in too: {l:?}");
}

/// F92: once tier 1 is launched the run's pick is locked: ✕ on tier 2 launches it straight on tier 1's character,
/// costume and hand (no roster to change it), on the run kept across a restart too; a new run picks again.
#[test]
fn daily_tier_two_plays_tier_one_pick() {
    let mut m = page();
    m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Chars);
    m.put(0, Some(Who::Disc(3)));
    let k = costume_clear_of_foes(&m.net.daily.saved.day, 3);
    (m.players[0].costume, m.players[0].swap) = (k, true);
    assert!(m.step(Dev::Keys, ok()).contains(&Effect::Launch));
    let r = m.net.daily.saved.run.clone().unwrap();
    assert_eq!((r.you, r.costume, r.swap), (3, k, true));
    m.screen = Screen::Main;
    m.daily_record(Some((true, [4, 1], Some(88))));
    assert_eq!(m.sel, 1);
    // another pick remembered on this machine changes nothing; the run's saved pick is what plays
    m.net.daily.you = Some((Who::Disc(7), 0));
    m.net.daily.swap = false;
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_ne!(m.screen, Screen::Chars, "no roster: the pick is the run's");
    assert_eq!((m.screen, m.contest, m.who(0), m.players[0].swap), (Screen::Playing, None, Who::Disc(3), true));
    let s = m.net.daily.setup.clone().unwrap();
    assert_eq!(s.cpus[0].character, tiers(&m.net.daily.saved.day)[1].foe.0 as u8, "tier 2's computer player");
    let r = m.net.daily.saved.run.as_ref().unwrap();
    assert_eq!((r.you, r.costume, r.swap, r.cleared), (3, k, true, 1));
    // a new run (none started): the roster opens to pick again
    let mut m = page();
    m.step(Dev::Keys, ok());
    assert_eq!(m.screen, Screen::Chars);
}

/// F92: the Doubles daily locks both humans' picks the same way: tier 2 launches on tier 1's two characters,
/// costumes and hands, the second human still in the partner's seat.
#[test]
fn daily_doubles_tier_two_plays_both_picks() {
    let mut m = page();
    m.net.daily.duo = true;
    assert!(m.daily_duo_press(pad(), ok(), &mut Vec::new()));
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.seats[1]), (Screen::Chars, Some(pad())));
    m.put(0, Some(Who::Disc(1)));
    m.step(Dev::Keys, ok());
    m.put(1, Some(Who::Disc(5)));
    let k = partner_costume_clear_of_foes(&m.net.daily.saved.day, 5);
    (m.players[1].costume, m.players[1].swap) = (k, true);
    assert!(m.step(pad(), ok()).contains(&Effect::Launch));
    m.screen = Screen::Main;
    m.daily_record(Some((true, [4, 1], Some(88))));
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.doubles, m.who(0), m.who(1), m.players[1].swap), (Screen::Playing, true, Who::Disc(1), Who::Disc(5), true));
    assert_eq!(m.seats[1], Some(pad()));
    let r = m.net.daily.saved.doubles.as_ref().unwrap();
    assert_eq!((r.you, r.partner, r.partner_costume, r.partner_swap, r.cleared), (1, Some(5), k, true, 1));
}

/// B1166: a costume of character `ch` (from 1 up) that no computer player of `day`'s first two Singles tiers wears
/// (on 2027-11-11 tier 1's computer player was character 3 in costume 1), as `partner_costume_clear_of_foes` does
/// for the Doubles daily.
fn costume_clear_of_foes(day: &str, ch: usize) -> usize {
    let worn: Vec<_> = tiers(day).iter().take(2).map(|t| t.foe).collect();
    (1..super::super::COSTUMES).find(|&k| !worn.contains(&(ch, k))).unwrap()
}

/// B1165: a costume of character `ch` (from 2 up) that no computer player of `day`'s first two Doubles tiers wears:
/// the launch moves a human off a computer player's look, so a pick on one would not be the pick kept (on
/// 2026-12-14 tier 1's computer player was character 5 in costume 2).
fn partner_costume_clear_of_foes(day: &str, ch: u8) -> usize {
    let worn: Vec<_> = (0..2).filter_map(|t| team_setup_for(day, t, false)).flat_map(|s| s.cpus).map(|c| (c.character, c.costume)).collect();
    (2..super::super::COSTUMES).find(|&k| !worn.contains(&(ch, Some(k as u8)))).unwrap()
}
