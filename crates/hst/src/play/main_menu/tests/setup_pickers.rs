//! Menu tests: setup pickers.
use super::*;

/// Back while a launch waits on the picks' faces calls it off: back on the confirm screen, nothing launched.
#[test]
fn back_calls_off_a_waiting_launch() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    assert!(m.step(Dev::Keys, press(|p| &mut p.ok)).contains(&Effect::Launch));
    assert_eq!(m.screen, Screen::Playing);
    assert!(!m.step(Dev::Keys, press(|p| &mut p.back)).contains(&Effect::Launch));
    assert_eq!(m.screen, Screen::Confirm);
}

/// B297: Start leaves the match to play again; B821: as the Continue page's first card (B931: with no saves too,
/// Continue opens that page first), never a Rematch row. It launches the same match flags, Local takes it off again, and Back
/// from Local lands on the Local row.
#[test]
fn rematch_replays_the_setup() {
    // a fixed umpire: Random (B191's default) draws again for the rematch
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], court: 3, umpire: 2, ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    assert!(!m.main_rows().contains(&home::Row::Continue));
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.ok)), [Effect::Sound(2), Effect::Launch]);
    let first = m.args(&[]);
    (m.screen, m.sel) = (Screen::Main, m.main_at(home::Row::Continue));
    assert_eq!(m.main_rows()[m.sel], home::Row::Continue);
    // B931: Continue opens its page even with only the last match on it; ✕ there starts it
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.ok)), [Effect::Sound(2)]);
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.ok)), [Effect::Sound(2), Effect::Launch]);
    assert_eq!((m.screen, m.args(&[])), (Screen::Playing, first));
    (m.screen, m.sel) = (Screen::Main, m.main_at(home::Row::Local));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    m.step(Dev::Keys, press(|p| &mut p.back)); // concept: off 1P's seat, then out
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.screen, m.sel, m.rematch), (Screen::Main, 0, false));
    assert_eq!(m.main_rows()[0], home::Row::Local);
}

#[test]
fn random_court_and_umpire() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], court: 0, ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    let (right, ok) = (press(|p| &mut p.right), press(|p| &mut p.ok));
    m.sel = 1;
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.left)); // court 0, the strip's first after Random
    m.step(Dev::Keys, ok);
    assert_eq!(m.court, COURTS);
    m.sel = 4;
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, right); // B191: Random by default (the strip's first) → umpire 0
    assert_eq!(m.step(Dev::Keys, ok), [Sound(2), SaveSettings]);
    assert_eq!((m.umpire, Settings::parse(&m.settings.text()).umpire), (0, 0), "the pick is saved");
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.left)); // umpire 0 → Random
    m.step(Dev::Keys, ok);
    assert_eq!(m.umpire as usize, UMPIRES);
    assert_eq!(Settings::parse(&m.settings.text()).umpire as usize, UMPIRES);
    // an older settings.txt (no umpire line) or an unknown value: Random
    for t in ["", "umpire = 9\n", "umpire = lily\n"] {
        assert_eq!(Settings::parse(t).umpire as usize, UMPIRES, "{t:?}");
    }
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        (m.screen, m.sel) = (Screen::Confirm, 0);
        m.step(Dev::Keys, press(|p| &mut p.ok));
        let a = m.args(&[]);
        let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].parse::<usize>().unwrap();
        assert!((1..=COURTS).contains(&flag("--court")) && flag("--umpire") < UMPIRES);
        seen.insert((flag("--court"), flag("--umpire")));
    }
    assert!(seen.len() > 20, "the dice should vary: {seen:?}");
    // the pick stays Random for the next match
    assert_eq!((m.court, m.umpire as usize), (COURTS, UMPIRES));
}

/// B371 / B375: Start (keyboard N) on the select opens the device's own seat's name picker; a pad's Start is ✕ too,
/// but there it doesn't ready the pick.
#[test]
fn start_opens_the_name_picker_on_the_select() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players[0].cursor = 6;
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert!(m.naming(0) && !m.naming(1), "Start names the device's own player");
    m.step(pad, Press { ok: true, name: true, ..default() });
    assert!(m.naming(1) && !m.players[1].ready);
}

/// B64: ✕ on Select Court / Select Umpire opens its picker; B257: ←→↑↓ walk the court grid (three to a row, no wrap),
/// ←→ the umpire cards; ○ puts the value back.
#[test]
fn court_and_umpire_pickers() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], court: 0, umpire: 0, ..default() };
    let [down, left, right, ok, back] = [press(|p| &mut p.down), press(|p| &mut p.left), press(|p| &mut p.right), press(|p| &mut p.ok), press(|p| &mut p.back)];
    m.sel = 1;
    assert_eq!(m.court, 0);
    m.step(Dev::Keys, ok);
    let walk: Vec<usize> = [right, right, down, left, left, left, right].iter().map(|&k| (m.step(Dev::Keys, k), m.court).1).collect();
    // the strip: Random, then the original's 0 3 5 1 7 8 10 9 2 6 4; ↑↓ do nothing, the ends stop
    assert_eq!(walk, [3, 5, 5, 3, 0, COURTS, 0]);
    for _ in 0..12 {
        m.step(Dev::Keys, right);
    }
    assert_eq!(m.court, 4);
    m.step(Dev::Keys, back);
    assert_eq!((m.court, m.picking, m.screen), (0, None, Screen::Confirm));
    // B449: → from the court's cell is the umpire's
    m.step(Dev::Keys, right);
    assert_eq!(m.sel, 4);
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, left);
    assert_eq!(m.step(Dev::Keys, left), []); // the umpire cards don't wrap: Random first
    assert_eq!(m.umpire as usize, UMPIRES);
    // Preview Voice: not for Random; one of the picked umpire's lines in turn
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.card)), []);
    for _ in 0..9 {
        m.step(Dev::Keys, right);
    }
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.card)), [Hear(4, CALLS[0].0, CALLS[0].1)]);
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.card)), [Hear(4, CALLS[1].0, CALLS[1].1)]);
    m.step(Dev::Keys, ok);
    assert_eq!((m.umpire, m.picking), (4, None));
}

/// B212: Sets and Games are picked like the court and umpire: ←→ on the unpicked row do nothing, ✕ picks the pill,
/// ←→ step it and stop at the ends (the original's 1/3/5 and 2/4/6), ✕ keeps, ○ puts back; a tap picks it too,
/// its thirds step it and keep it, a tap off puts it back.
#[test]
fn markers_toggle_reaches_the_match() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], sel: MARKS_ROW, ..default() };
    let off = |m: &Menu| m.args(&[]).contains(&"--no-shot-markers".to_string());
    assert!(!off(&m));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(off(&m) && m.picking.is_none());
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(!off(&m));
}

#[test]
fn sets_and_games_pickers() {
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], sel: 2, sets: 0, games: 4, ..default() };
    let [left, right, ok, back] = [press(|p| &mut p.left), press(|p| &mut p.right), press(|p| &mut p.ok), press(|p| &mut p.back)];
    assert_eq!((m.sets, m.picking), (0, None));
    m.step(Dev::Keys, ok);
    assert_eq!(m.picking, Some(0));
    assert_eq!(m.step(Dev::Keys, left), [], "1 set is the end");
    let walk: Vec<usize> = (0..3).map(|_| (m.step(Dev::Keys, right), m.sets).1).collect();
    assert_eq!(walk, [1, 2, 2]);
    m.step(Dev::Keys, ok);
    assert_eq!((m.sets, m.picking, m.screen), (2, None, Screen::Confirm));
    // B449: → from Sets is Games (the strip's next cell)
    m.step(Dev::Keys, right);
    assert_eq!(m.sel, 3);
    m.step(Dev::Keys, ok);
    let walk: Vec<i32> = (0..3).map(|_| (m.step(Dev::Keys, right), m.games).1).collect();
    assert_eq!(walk, [6, 6, 6]);
    let walk: Vec<i32> = (0..3).map(|_| (m.step(Dev::Keys, left), m.games).1).collect();
    assert_eq!(walk, [4, 2, 2]);
    m.step(Dev::Keys, back);
    assert_eq!((m.games, m.picking, m.screen), (4, None, Screen::Confirm));
    // pointer: a tap on Sets picks it, its left third steps down, a tap off puts it back; the middle keeps
    let act = |m: &Menu, x: f32| {
        let [rx, ry, rw, rh] = confirm::rects(m)[2];
        pointer::tests::act_at(m, rx + rw * x, ry + rh / 2.0)
    };
    let tap = |m: &mut Menu, x: f32| {
        let a = act(m, x).unwrap_or(pointer::press(|k| k.back = true));
        m.point(Dev::Keys, a, true)
    };
    tap(&mut m, 0.1);
    assert_eq!((m.sel, m.picking, m.sets), (2, Some(2), 2), "the first tap only picks it");
    tap(&mut m, 0.1);
    assert_eq!(m.sets, 1);
    tap(&mut m, 2.0); // off the pill
    assert_eq!((m.sets, m.picking), (2, None));
    tap(&mut m, 0.5);
    tap(&mut m, 0.1);
    tap(&mut m, 0.5);
    assert_eq!((m.sets, m.picking), (1, None));
}

/// F32b: who serves first. Random (the default) draws from the menu's dice among the players on court when both
/// sides have a person, and varies by the dice; against a computer side 1P serves (no flag, the original's). Offbeat
/// Rules' First serve (the box's last pill) picks a player on court in any match and reaches the match as
/// `--first-server` by match slot; a switch to singles drops a 3P / 4P pick back to Random.
#[test]
fn first_server_random_and_the_rule_reach_the_match() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let flag = |m: &Menu| {
        let a = m.args(&[]);
        a.iter().position(|f| f == "--first-server").map_or(0, |i| a[i + 1].parse::<u8>().unwrap())
    };
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), None, None, None], ..default() };
    for d in 0..32u64 {
        m.serve_dice = d << 24;
        assert_eq!((flag(&m), m.first_server()), (0, (0, false)), "against the computer: 1P serves");
    }
    m.seats[1] = Some(pad);
    let drawn: std::collections::BTreeSet<_> = (0..32u64).map(|d| { m.serve_dice = d << 24; (flag(&m), m.first_server_words()) }).collect();
    assert_eq!(drawn, [(0, "1P serves".into()), (1, "2P serves".into())].into(), "Random varies by the dice");
    m.throw_serve_dice();
    let was = m.serve_dice;
    m.throw_serve_dice();
    assert_ne!(m.serve_dice, was, "a fresh throw each time");
    // the rules box: Select opens it, ↑ wraps to First serve (the last pill), ✕ steps 1P (the default against the
    // computer) → 2P → Random → 1P
    m.seats[1] = None;
    m.step(Dev::Keys, press(|p| &mut p.hand));
    m.step(Dev::Keys, press(|p| &mut p.up));
    assert_eq!((m.first_serve_shown(), m.rules_label()), (1, Some("Rules")), "1P by default, no rule on");
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.first_serve, flag(&m), m.first_server()), (2, 1, (1, true)), "the rule overrides a computer side");
    assert_eq!(m.rules_label(), Some("Rules (1 on)"));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.first_serve_shown(), m.first_server().1), (0, true), "past the players on court: Random");
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!(m.first_serve, 0, "back to 1P: the default again");
    // doubles: 3P (the other team's first) is match slot 1
    m.doubles = true;
    m.first_serve = 3;
    assert_eq!(flag(&m), 1);
    m.first_serve = 2;
    assert_eq!(flag(&m), 2, "1P's partner");
    m.doubles = false;
    m.first_serve = 3;
    assert_eq!((m.first_serve_choice(), flag(&m)), (0, 0), "3P isn't on court in singles");
    // Start, then the rematch (Continue's last match): the same server again (Random isn't drawn again)
    let mut m = Menu { screen: Screen::Confirm, seats: [Some(Dev::Keys), Some(pad), None, None], court: 3, umpire: 2, ..default() };
    m.players.iter_mut().for_each(|p| p.ready = true);
    m.serve_dice = 1 << 24;
    assert_eq!(m.step(Dev::Keys, press(|p| &mut p.ok)), [Effect::Sound(2), Effect::Launch]);
    let first = m.args(&[]);
    assert_eq!(flag(&m), 1);
    (m.screen, m.sel) = (Screen::Main, m.main_at(home::Row::Continue));
    assert_eq!(m.main_rows()[m.sel], home::Row::Continue);
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!(m.args(&[]), first);
}
