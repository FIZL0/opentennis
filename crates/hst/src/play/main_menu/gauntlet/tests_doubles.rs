//! F37: Gauntlet doubles: the Setup page's Singles / Doubles, the partner on the select (a computer player or a second
//! human), each rung a computer pair of its rank, and the doubles run and best kept apart from the singles ones.

use super::*;

use super::tests::ranks;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

fn ok() -> Press {
    press(|p| p.ok = true)
}

/// Seat `p`'s card on disc character `ch`.
fn on(m: &mut Menu, p: usize, ch: usize) {
    m.players[p].random = false;
    m.players[p].cursor = super::super::GRID.iter().position(|g| g.0 == ch).unwrap();
}

/// A run's computer pair: both of the rung's rank, two characters, neither yours nor your partner's.
fn pair_ok(l: &[Rung], r: &Run) {
    let rung = &l[rung_of(l, r.rank)];
    let pair = r.pair.clone().expect("a pair");
    assert!(rung.picks.contains(&r.foe) && rung.picks.contains(&pair), "{r:?}");
    assert_ne!(r.foe.0, pair.0);
    let ours = [r.you.0.clone(), r.mate.clone().unwrap().0];
    assert!(!ours.contains(&r.foe.0) && !ours.contains(&pair.0), "{r:?}");
}

#[test]
fn doubles_run_draws_a_pair_of_the_rungs_rank_never_your_side() {
    // a rung of three characters (yours, your partner's and one more) and a rung of four
    let d = |ch: usize, k: usize| (Char::Disc(ch), k);
    let l = vec![Rung { rank: 0, picks: vec![d(0, 0), d(1, 0), d(2, 1), d(3, 2)] }, Rung { rank: 4, picks: vec![d(4, 2), d(5, 0), d(6, 3), d(0, 1), d(7, 0)] }];
    for seed in 0..30 {
        let mut r = Run::doubles(&l, 0, Some(Char::Disc(0)), Some(Char::Disc(1)), 4, seed);
        assert_eq!(r.mate, Some(d(1, 0)));
        pair_ok(&l, &r);
        r.won(&l, [4, 2]);
        assert_eq!(r.rank, 4);
        pair_ok(&l, &r);
        assert!(r.beaten[0].pair.is_some());
        // a Random partner: another character than yours
        let r = Run::doubles(&l, 1, Some(Char::Disc(4)), None, 4, seed);
        assert_ne!(r.mate.as_ref().unwrap().0, Char::Disc(4));
    }
}

#[test]
fn doubles_picks_wear_free_costumes() {
    let d = |ch: usize, k: usize| (Char::Disc(ch), k);
    let l = vec![Rung { rank: 0, picks: vec![d(0, 0), d(1, 0)] }];
    let mut r = Run::doubles(&l, 0, Some(Char::Disc(0)), Some(Char::Disc(1)), 4, 1);
    // a rung with only your side's characters: the computer keeps its costume, yours gives way
    (r.foe, r.pair) = (d(0, 0), Some(d(1, 0)));
    assert_eq!(r.doubles_picks(), [d(0, 1), d(1, 1), d(0, 0), d(1, 0)]);
}

/// The main menu to a doubles run: the Doubles tab, 1P's pick then its computer partner's on the select, the run's
/// rung a computer pair of its rank; Play launches a doubles match of the four; the run is kept as the doubles run
/// (the singles run untouched) and reads back; a win is a rank up, the pair drawn again.
#[test]
fn main_menu_to_a_doubles_run_and_its_save() {
    set_ranks(&ranks());
    let l = ladder_of(&ranks(), true);
    let mut m = Menu::default();
    m.sel = m.main_at(home::Row::Gauntlet);
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.gauntlet.page, m.sel), (Screen::Gauntlet, Page::Setup, 0));
    m.step(Dev::Keys, press(|p| p.page = true)); // F111: □, the Doubles tab
    assert!(m.gauntlet.doubles);
    assert_eq!(m.gauntlet_strip_rows()[0].1, "Doubles ladder");
    m.step(Dev::Keys, press(|p| p.up = true)); // wraps to Choose your player
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Go);
    m.gauntlet.you = Some(Who::Disc(0));
    m.step(Dev::Keys, ok());
    assert_eq!((m.screen, m.doubles), (Screen::Chars, true));
    assert!(m.players[1].random && !m.players[1].ready, "the partner starts on the Random card");
    assert!((2..4).all(|p| m.players[p].random && m.players[p].ready && m.contest_locked(p)));
    assert_eq!(m.contest_owner(1), Some(("Partner", "Computer partner")));
    m.step(Dev::Keys, ok()); // 1P ready on Ashley; its device picks the partner next
    on(&mut m, 1, 3);
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::GauntletSave), "{out:?}");
    let r = m.gauntlet.run.clone().expect("a run");
    assert_eq!((r.you.0.clone(), r.mate.clone(), m.gauntlet.page), (Char::Disc(0), Some((Char::Disc(3), m.players[1].costume)), Page::Ladder));
    pair_ok(&l, &r);
    // Play (B832c): the match on the run's picks, the partner on its pick, against the rung's pair
    let pair = r.pair.clone().unwrap();
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.doubles, m.seats), (Screen::Playing, true, [Some(Dev::Keys), None, None, None]));
    assert_eq!((0..4).map(|p| m.players[p].char()).collect::<Vec<_>>(), [0, 3, r.foe.0.disc().unwrap(), pair.0.disc().unwrap()]);
    // kept as the doubles run, the singles ones as they were, and read back
    let singles = Best { wins: 9, start: 0, top: 9 };
    let s = kept(&m, Saved { best: Some(singles), ..Saved::default() });
    let back: Saved = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
    assert_eq!(back.of(true).0.as_ref(), m.gauntlet.run.as_ref());
    assert_eq!(back.of(false), (None, Some(singles)));
    // won: a rank up, a new pair of that rank
    m.screen = Screen::Main;
    m.gauntlet.playing = false;
    let mut out = Vec::new();
    m.gauntlet_record(0, [4, 1], &mut out);
    let r = m.gauntlet.run.clone().unwrap();
    assert_eq!((r.wins(), r.rank), (1, l[1].rank));
    pair_ok(&l, &r);
    // lost: the doubles best, the partner kept for Try again
    m.gauntlet_record(1, [2, 4], &mut out);
    assert_eq!((m.gauntlet.page, m.gauntlet.best.map(|b| b.wins), m.gauntlet.partner), (Page::Over, Some(1), Some(Who::Disc(3))));
    let s = kept(&m, Saved { best: Some(singles), ..Saved::default() });
    assert_eq!((s.doubles_best.map(|b| b.wins), s.best, s.doubles_run.is_none()), (Some(1), Some(singles), true));
}

/// A second human's ✕ on a doubles run's select takes the partner's seat and picks for itself; the match seats it, and
/// the next rung's select seats it again.
#[test]
fn a_second_human_partners_on_its_own_device() {
    set_ranks(&ranks());
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    let mut m = Menu::default();
    m.gauntlet.doubles = true;
    m.gauntlet.you = Some(Who::Disc(0));
    m.contest_gauntlet(&mut Vec::new());
    m.step(pad, ok()); // joins as the partner
    assert_eq!(m.seats[1], Some(pad));
    assert_eq!(m.contest_owner(1).map(|o| o.0), Some("Partner"));
    m.step(Dev::Keys, ok());
    on(&mut m, 1, 5);
    m.step(pad, ok());
    let r = m.gauntlet.run.clone().expect("a run");
    assert_eq!((r.mate.clone(), m.gauntlet.partner_dev), (Some((Char::Disc(5), m.players[1].costume)), Some(pad)));
    let out = m.step(Dev::Keys, ok()); // Play (B832c): launched on the run's picks
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!(m.seats[..2], [Some(Dev::Keys), Some(pad)]);
    // its ○ before its pick hands the partner back to 1P's computer pick
    m.screen = Screen::Gauntlet;
    m.gauntlet.playing = false;
    m.step(Dev::Keys, press(|p| p.hand = true)); // B832c: Select, the character select
    m.step(pad, press(|p| p.back = true));
    assert_eq!((m.seats[1], m.gauntlet.partner_dev), (None, None));
}

/// A local run's Setup rows (F111: Singles / Doubles are the tabs, not a row) and a team-up run's.
#[test]
fn format_rows_and_the_team_setup() {
    let mut m = Menu::default();
    // F28: a local run's strip (Sets, Games, Offbeat Rules; B858: no handicaps) between Start rank and Start
    assert_eq!(m.gauntlet_setup_rows().iter().map(|r| r.1).collect::<Vec<_>>(), ["Start rank", "Sets", "Games", "Offbeat Rules", "Start"]);
    m.gauntlet.team = true;
    assert_eq!(m.gauntlet_setup_rows().len(), SETUP_ROWS.len());
    m.sel = 0;
    assert_eq!(m.gauntlet_setup_row(), SetupRow::Start);
}



/// A doubles run with a second human on `pad`, its first match launched.
fn two_humans_launched(pad: Dev) -> Menu {
    set_ranks(&ranks());
    let mut m = Menu::default();
    m.gauntlet.doubles = true;
    m.gauntlet.you = Some(Who::Disc(0));
    m.contest_gauntlet(&mut Vec::new());
    m.step(pad, ok());
    m.step(Dev::Keys, ok());
    on(&mut m, 1, 5);
    m.step(pad, ok());
    let out = m.step(Dev::Keys, ok());
    assert!(out.contains(&Effect::Launch), "{out:?}");
    m.screen = Screen::Main;
    m
}

/// Back from a won match with Next Match: the Ladder a rung up.
fn won_next_match(m: &mut Menu) {
    let mut out = Vec::new();
    m.gauntlet_back(Some(crate::play::match_stats::next::Next::NextMatch), Some((0, [4, 1])), &mut out);
    assert_eq!((m.screen, m.gauntlet.page, m.gauntlet.run.as_ref().map(|r| r.wins())), (Screen::Gauntlet, Page::Ladder, Some(1)));
}

/// B904: a two-human doubles run won, Next Match, then Play on the Ladder: the next rung's match seats both humans
/// again (1P and the partner on its own device), no computer player on your side; the controller still plugged in,
/// the match starts.
#[test]
fn next_match_keeps_the_second_human() {
    let e = Entity::from_raw_u32(7).unwrap();
    let pad = Dev::Pad(e);
    let mut m = two_humans_launched(pad);
    won_next_match(&mut m);
    let out = m.step(Dev::Keys, ok()); // Play
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.seats, m.bots), ([Some(Dev::Keys), Some(pad), None, None], [false, false, true, true]));
    assert!(!m.gauntlet_partner_gone(&[e], &mut Vec::new()));
    assert_eq!(m.screen, Screen::Playing);
}

/// B904: the pause menu's controller assignment moved the partner onto another pad over the match: the next rung
/// seats them on that one.
#[test]
fn next_match_follows_the_partner_onto_another_pad() {
    let [a, b] = [7, 9].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let mut m = two_humans_launched(a);
    m.seats[1] = Some(b);
    won_next_match(&mut m);
    m.step(Dev::Keys, ok());
    assert_eq!((m.seats, m.bots), ([Some(Dev::Keys), Some(b), None, None], [false, false, true, true]));
}

/// B904: the partner's controller unplugged before the next rung: no computer player in their place but the character
/// select, the partner's seat open for a controller to join; one joins and picks, and the match seats it.
#[test]
fn partner_pad_gone_opens_the_select_to_join() {
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    let mut m = two_humans_launched(pad);
    won_next_match(&mut m);
    m.step(Dev::Keys, ok()); // Play
    let mut out = Vec::new();
    assert!(m.gauntlet_partner_gone(&[], &mut out));
    assert_eq!((m.screen, m.contest, m.seats[1], m.gauntlet.partner_dev, m.gauntlet.playing), (Screen::Chars, Some(crate::play::main_menu::contest::Contest::Gauntlet), None, None, false));
    assert!(!m.players[1].ready);
    // another pad joins as the partner, picks, and the rung's match starts with it seated
    let other = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    m.step(other, ok());
    assert_eq!(m.seats[1], Some(other));
    on(&mut m, 1, 5);
    m.step(other, ok());
    let out = m.step(Dev::Keys, ok()); // 1P ready too
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.seats, m.bots, m.gauntlet.run.as_ref().map(|r| r.wins())), ([Some(Dev::Keys), Some(other), None, None], [false, false, true, true], Some(1)));
}

/// B904: the pause menu's assignment moved the partner onto 1P's seat (their pad 1P now, the keyboard off): the next
/// rung opens the select with the partner's seat open, not a computer partner.
#[test]
fn partner_on_1ps_controller_opens_the_select() {
    let e = Entity::from_raw_u32(7).unwrap();
    let pad = Dev::Pad(e);
    let mut m = two_humans_launched(pad);
    (m.seats, m.p1) = ([Some(pad), None, None, None], Some(pad));
    won_next_match(&mut m);
    m.step(pad, ok()); // Play
    assert!(m.gauntlet_partner_gone(&[e], &mut Vec::new()));
    assert_eq!((m.screen, m.seats[1], m.gauntlet.partner_dev), (Screen::Chars, None, None));
}

/// B1172b: a run's launch seats the computer: on the controller cards the opponents are COM and no pad can join them,
/// singles and doubles; a doubles partner's seat stays open to a second human (theirs once they have it).
#[test]
fn gauntlet_computer_seats_not_joinable() {
    use super::super::assign::{Kind, can_join};
    set_ranks(&ranks());
    let mut single = Menu { bots: [true; 4], ..Menu::default() };
    single.gauntlet.run = Some(Run::new(&ladder(&ranks()), 3, Some(Char::Disc(0)), 4, 7));
    single.gauntlet_launch(&mut Vec::new());
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    let pair = two_humans_launched(pad);
    // the same run with a computer partner
    let mut alone = two_humans_launched(pad);
    alone.gauntlet.partner_dev = None;
    alone.gauntlet_launch(&mut Vec::new());
    let (you, com) = ((Kind::Device(Dev::Keys), false), (Kind::Com, false));
    let cases = [("singles", single, vec![you, com]), ("computer partner", alone, vec![you, (Kind::Free, true), com, com]), ("two humans", pair, vec![you, (Kind::Device(pad), false), com, com])];
    for (what, mut m, want) in cases {
        (m.screen, m.paused) = (Screen::Assign, true);
        assert_eq!((0..m.players()).map(|p| (m.assign_kind(p), can_join(&m, p))).collect::<Vec<_>>(), want, "{what}");
    }
}
