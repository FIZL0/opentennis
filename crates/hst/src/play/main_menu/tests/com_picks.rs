//! Menu tests: com picks.
use super::*;

/// B216 / B258 / B346: a singles match with nobody on 2P: once 1P is ready, 2P's COM card starts on 1P's
/// character (its next free costume); ✕ keeps it, or 1P picks another; ○ (B355) undoes 1P's pick instead of
/// picking for the computer.
#[test]
fn an_open_seat_is_a_com_card() {
    let (ok, back) = (press(|p| &mut p.ok), press(|p| &mut p.back));
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    assert_eq!(m.driven(Dev::Keys), Some(0));
    m.step(Dev::Keys, press(|p| &mut p.right)); // from Random onto Ashley
    m.step(Dev::Keys, ok);
    // B828a: 1P stays on its own card until it adds 2P's computer player
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)));
    add_next_com(&mut m, Dev::Keys);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(1)));
    assert!(!m.players[1].ready);
    assert_eq!((m.players[1].char(), m.players[1].costume), (0, 1));
    // 1P moves the COM's cursor (B799: its card stays), then backs out: B828a: the computer player is off again,
    // 1P's own pick stays in
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert_eq!((m.players[1].char(), m.players[1].costume), (0, 1));
    assert_ne!(m.grid_cell(1), m.cell(1));
    m.step(Dev::Keys, back);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)));
    assert!(m.players[0].ready && !m.players[1].ready && m.open(1));
    // 1P adds it again; this time 1P picks the COM's character: ✕ on the face sets it (B799)
    add_next_com(&mut m, Dev::Keys);
    m.step(Dev::Keys, press(|p| &mut p.right));
    let c = m.grid_cell(1);
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    assert_eq!(m.cell(1), c);
    // doubles, two humans: either one can pick each COM card
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.step(Dev::Keys, ok);
    add_next_com(&mut m, Dev::Keys);
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(2), Some(1)), "B572: 1P on 3P's computer while 2P picks");
    // B828a: 2P, ready, stays on its own card; the computer 1P added is 1P's to pick
    m.step(pad, ok);
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(2), Some(1)));
    m.step(Dev::Keys, ok);
    assert_eq!(m.driven(Dev::Keys), Some(0));
    assert!(m.players[2].ready && m.add_com_slot(3));
}

/// B355: on a phone (touch only, the keyboard's device) the title tab's Back after 1P's pick undoes it, never
/// readies the computer's card; a second one leaves the select.
#[test]
fn touch_back_after_1p_picks_undoes_it() {
    let mut m = Menu::default();
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.players[0].ready && m.driven(Dev::Keys) == Some(0));
    let tab = pointer::press(|k| k.back = true);
    assert!(pointer::tests::hits(&m).0.iter().any(|h| h.act == tab), "the title tab is drawn");
    m.point(Dev::Keys, tab, true);
    assert_eq!(m.screen, Screen::Chars);
    assert!(!m.players[0].ready && !m.players[1].ready);
    m.point(Dev::Keys, tab, true); // concept: off 1P's seat, then out
    m.point(Dev::Keys, tab, true);
    assert_eq!(m.screen, Screen::Main);
}

/// B385: the same with a pad (○) that chose Local: its pick undone, still on the roster with 1P picking; a
/// second ○ leaves for the main menu.
#[test]
fn pad_back_after_1p_picks_undoes_it() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu::default();
    m.step(pad, press(|p| &mut p.ok));
    m.step(pad, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!((m.screen, m.seats), (Screen::Chars, [Some(pad), None, None, None]));
    m.step(pad, press(|p| &mut p.right));
    m.step(pad, press(|p| &mut p.ok));
    assert!(m.players[0].ready && m.driven(pad) == Some(0));
    m.step(pad, press(|p| &mut p.back));
    assert_eq!((m.screen, m.driven(pad)), (Screen::Chars, Some(0)));
    assert!(!m.players[0].ready && !m.players[1].ready);
    m.step(pad, press(|p| &mut p.back)); // concept: off 1P's seat, then out
    m.step(pad, press(|p| &mut p.back));
    assert_eq!(m.screen, Screen::Main);
}

/// B388: 1P's pad unplugged on the select: the keyboard takes 1P over (from its 2P seat, which the pad gets back)
/// and backs out; with 1P's pad still in, the keyboard keeps its own seat.
#[test]
fn keyboard_takes_over_a_lost_1p() {
    let [a, b] = [9, 10].map(|n| Entity::from_raw_u32(n).unwrap());
    let pad = Dev::Pad(a);
    let mut m = Menu::default();
    m.step(pad, press(|p| &mut p.ok));
    m.step(pad, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    assert_eq!(m.seats[0], Some(pad));
    m.takes_lost_1p(Dev::Keys, &[a]);
    assert_eq!(m.seats[0], Some(pad), "1P's pad is in");
    m.takes_lost_1p(Dev::Keys, &[]);
    assert_eq!(m.seats, [Some(Dev::Keys), None, None, None]);
    m.step(Dev::Keys, press(|p| &mut p.back)); // concept: off 1P's seat, then out
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!(m.screen, Screen::Main);
    // the keyboard seated as 2P trades seats; a seated pad never takes 1P, a spare one does
    m.seats = [Some(pad), Some(Dev::Keys), Some(Dev::Pad(b)), None];
    m.takes_lost_1p(Dev::Pad(b), &[b]);
    assert_eq!(m.seats[0], Some(pad));
    m.takes_lost_1p(Dev::Keys, &[b]);
    assert_eq!(m.seats, [Some(Dev::Keys), Some(pad), Some(Dev::Pad(b)), None]);
    m.seats = [Some(pad), None, None, None];
    m.takes_lost_1p(Dev::Pad(b), &[b]);
    assert_eq!(m.seats[0], Some(Dev::Pad(b)));
}

#[test]
fn locked_costumes_and_match_order() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu::default();
    let ok = press(|p| &mut p.ok);
    m.step(Dev::Keys, ok); // Local: straight to the roster (B331)
    m.step(Dev::Keys, ok); // F8: Singles on Local's mode list
    assert_eq!(m.screen, Screen::Chars);
    m.step(pad, ok); // the pad joins as 2P
    assert_eq!((m.doubles, m.seats), (false, [Some(Dev::Keys), Some(pad), None, None]));
    // B361: a third device makes it doubles (the pad 1P's partner, the new one across the net); leaving keeps it
    // doubles
    let pad2 = Dev::Pad(Entity::from_raw_u32(11).unwrap());
    m.step(pad2, ok);
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pad), Some(pad2), None]));
    m.step(pad2, press(|p| &mut p.back));
    assert_eq!((m.doubles, m.seats), (true, [Some(Dev::Keys), Some(pad), None, None]));
    // doubles with the pad as 1P's partner (a paused match's seats); B216: a computer player 1P picks for on 3P;
    // 4P stays open (its automatic pick)
    m.doubles = true;
    m.bots[2] = true;
    // B346: both from Random onto Ashley
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(pad, press(|p| &mut p.right));
    // B66: both on Ashley costume 1: 1P locks it in, 2P moves on to costume 2; leaving Ashley and coming back
    // lands on costume 2 again, and L1 / R1 pass costume 1
    m.step(Dev::Keys, ok);
    assert!(m.players[0].ready && !m.blocked(1));
    assert_eq!(m.players[1].costume, 1);
    m.step(pad, press(|p| &mut p.down));
    assert_eq!((m.players[1].char(), m.players[1].costume), (4, 0));
    m.step(pad, press(|p| &mut p.up));
    assert_eq!((m.players[1].char(), m.players[1].costume), (0, 1));
    m.step(pad, press(|p| &mut p.prev));
    assert_eq!(m.players[1].costume, COSTUMES - 1);
    m.step(pad, press(|p| &mut p.next));
    assert_eq!(m.players[1].costume, 1, "10 → 2, past 1");
    m.step(pad, ok);
    assert!(m.players[1].ready);
    // 1P now picks the computer's 3P: Cody; the open 4P starts on Cody too (B346), his next free costume
    assert_eq!(m.driven(Dev::Keys), Some(2));
    // (from Jun, ← onto Cody)
    m.players[2].cursor = GRID.iter().position(|g| g.0 == 2).unwrap();
    m.step(Dev::Keys, press(|p| &mut p.left));
    m.step(Dev::Keys, ok);
    // B828a: then 1P adds the open 4P's computer player
    assert_eq!(m.driven(Dev::Keys), Some(0));
    add_next_com(&mut m, Dev::Keys);
    assert_eq!(m.driven(Dev::Keys), Some(3));
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    let a = m.args(&[Entity::from_raw_u32(3).unwrap(), Entity::from_raw_u32(9).unwrap()]);
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    // match order: 1P, 3P, 2P, 4P
    assert_eq!(flag("--chars"), "0,1,0,1");
    assert_eq!(flag("--outfits"), "0,0,1,1");
    assert_eq!(flag("--pads"), "k,1,-,-");
    assert_eq!((flag("--sets"), flag("--games")), ("1".into(), "4".into()));
    assert!(flag("--umpire").parse::<usize>().unwrap() < UMPIRES, "B191: Random by default, thrown at Start");
    assert!(!a.contains(&"--singles".to_string()));
    // B66: a character with no free costume is passed over by left/right/up/down (one-costume mods, 4 a row:
    // 1 and 4 taken), never stopped on
    let one = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["model/c00.glb".into()], ..fake_mod(i) };
    let mut m = Menu { screen: Screen::Chars, doubles: true, mods: (0..9).map(one).collect(), seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players = [Player { modded: true, ..default() }; 4];
    for (q, i) in [(1, 1), (2, 4)] {
        (m.players[q].pick, m.players[q].ready) = (i, true);
    }
    let go = |m: &mut Menu, f: fn(&mut Press) -> &mut bool| {
        m.step(Dev::Keys, press(f));
        m.cell(0)
    };
    // B382: the one grid (8 a row here): the mods' section under Hot Shots Tennis' two rows
    m.grid = Grid::fit(4.0 / 3.0);
    while m.columns().cols < 8 {
        m.grid.view[2] += 1.0;
    }
    assert_eq!(m.columns().cols, 8);
    assert_eq!(go(&mut m, |p| &mut p.right), Some(Who::Mod(2)));
    assert_eq!(go(&mut m, |p| &mut p.left), Some(Who::Mod(0)));
    assert_eq!(go(&mut m, |p| &mut p.left), Some(Who::Mod(0)), "the row's start");
    assert_eq!(go(&mut m, |p| &mut p.down), Some(Who::Mod(8)));
    assert_eq!(go(&mut m, |p| &mut p.down), Some(Who::Mod(8)), "the grid's end");
    assert_eq!(go(&mut m, |p| &mut p.up), Some(Who::Mod(0)));
    assert_eq!(go(&mut m, |p| &mut p.up), Some(Who::Disc(GRID[7].0)), "↑ over the heading");
    assert_eq!(go(&mut m, |p| &mut p.up), None, "the Random card");
}

/// F6 / B800: a computer player on Random: L1 / R1 pick a difficulty (Random first, then each rank lowest first);
/// readied, the character and costume are drawn among those that play at that rank (mod characters by their own AI
/// row); on Random anything is drawn.
#[test]
fn a_com_on_random_keeps_its_picked_rank() {
    super::super::gauntlet::set_ranks(&super::super::gauntlet::test_ranks());
    let ranks = super::super::gauntlet::test_ranks();
    let one = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["model/c00.glb".into()], ai_row: 13, ..fake_mod(i) };
    let fresh = || {
        let mut m = Menu { screen: Screen::Chars, mods: (0..3).map(one).collect(), seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], ..default() };
        m.players[0].cursor = 3;
        m.step(Dev::Keys, press(|p| &mut p.ok));
        assert_eq!(m.driven(Dev::Keys), Some(1));
        m.players[1].random = true;
        m
    };
    let mut m = fresh();
    let choices = m.com_rank_choices(1);
    assert!(choices.len() > 3 && choices.windows(2).all(|w| w[0] < w[1]), "lowest first: {choices:?}");
    assert_eq!((m.random_rank(1), m.random_rank_name(1)), (None, Some("Random")));
    m.step(Dev::Keys, press(|p| &mut p.next));
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.random_rank(1), Some(choices[1]), "the second lowest");
    m.step(Dev::Keys, press(|p| &mut p.prev));
    m.step(Dev::Keys, press(|p| &mut p.prev));
    assert_eq!(m.random_rank(1), None, "back to Random");
    m.step(Dev::Keys, press(|p| &mut p.prev));
    assert_eq!(m.random_rank(1), choices.last().copied(), "round the other way");
    // each rank: every draw plays at it
    for &r in &choices {
        m.players[1].random_rank = Some(r);
        assert_eq!(m.random_rank_name(1), Some(super::super::gauntlet::rank_name(r)));
        for seed in 0..200u64 {
            let (w, c) = m.draw(1, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15)).unwrap();
            assert_eq!(m.rank_of(&ranks, w, c), r, "{w:?} costume {c}");
        }
    }
    // the mod characters (AI row 13, one costume) come up at their own rank
    let top = m.rank_of(&ranks, Who::Mod(0), 0);
    m.players[1].random_rank = Some(top);
    assert!((0..400u64).filter_map(|s| m.draw(1, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).any(|d| matches!(d.0, Who::Mod(_))));
    assert!(m.roll_random(1));
    assert!(m.players[1].random && m.rank_of(&ranks, m.who(1), m.players[1].costume) == top);
    // Random: any rank
    let m = fresh();
    let drawn: std::collections::HashSet<u8> = (0..400u64).filter_map(|s| m.draw(1, s.wrapping_mul(0x9e37_79b9_7f4a_7c15))).map(|(w, c)| m.rank_of(&ranks, w, c)).collect();
    assert!(drawn.len() > 3, "{drawn:?}");
    // a human on Random: L1 / R1 don't pick a difficulty
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].random = true;
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!((m.players[0].random_rank, m.random_rank(0), m.random_rank_name(0)), (None, None, None));
}

/// B269: with 3 computer players added in doubles, 1P picking Random leaves each next COM's cursor on Random, so
/// ✕ ✕ ✕ gives them all Random; a character carries over too (on its next free costume).
#[test]
fn the_next_com_starts_on_the_last_pick() {
    let ok = press(|p| &mut p.ok);
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert!(m.players[0].random);
    for q in 1..4 {
        m.step(Dev::Keys, ok);
        assert_eq!(m.driven(Dev::Keys), Some(q));
        assert!(m.players[q].random && !m.players[q].ready, "COM {q} on Random");
    }
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
    assert!(m.players.iter().all(|p| p.random && p.ready));
    // a character: the next COM lands on it, on the costume after the taken one
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
    m.players[0].cursor = 3;
    m.step(Dev::Keys, ok);
    assert_eq!((m.players[1].cursor, m.players[1].random, m.players[1].costume), (3, false, 1));
    m.step(Dev::Keys, ok);
    assert_eq!((m.players[2].cursor, m.players[2].costume), (3, 2));
    // a one-costume mod: the next COM can't have it, so its cursor moves on to the next character
    let one = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["model/c00.glb".into()], ..fake_mod(i) };
    let mut m = Menu { screen: Screen::Chars, doubles: true, mods: (0..3).map(one).collect(), seats: [Some(Dev::Keys), None, None, None], bots: [false, true, true, true], ..default() };
    m.players[0] = Player { modded: true, pick: 1, random: false, ..default() };
    m.step(Dev::Keys, ok);
    assert_eq!(m.cell(1), Some(Who::Mod(2)));
}

/// Singles ↔ Doubles while a ready 1P picks for a computer player: the card it drives after the swap carries that
/// pick (doubles' partner → singles' opponent, and back).
#[test]
fn swap_keeps_the_computer_pick_being_made() {
    // B828a: 2P a computer player added (not an open slot)
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], ..default() };
    m.players[0].ready = true;
    m.players[1] = Player { cursor: 4, costume: 1, ..Player::fresh() };
    m.players[1].random = false;
    assert_eq!(m.driven(Dev::Keys), Some(1));
    let pick = m.cell(1);
    m.swap_mode(true);
    assert!(!m.doubles);
    assert_eq!((m.driven(Dev::Keys), m.cell(1)), (Some(1), pick), "singles' opponent");
    m.swap_mode(true);
    assert_eq!((m.driven(Dev::Keys), m.cell(1)), (Some(1), pick), "doubles' partner");
}

/// B572: a ready human picks for the computer players while another human is still choosing: 1P readies, then
/// readies 3P's computer while 2P is on the grid; 2P's pick doesn't reset it, and 2P then picks for 4P. ○ while
/// picking for a computer undoes a computer's pick or the driver's own, never the other human's.
#[test]
fn bots_pick_while_another_human_chooses() {
    let ok = press(|p| &mut p.ok);
    let back = press(|p| &mut p.back);
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], bots: [false, false, true, true], ..default() };
    m.players[0].cursor = 3;
    m.step(Dev::Keys, ok);
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(2), Some(1)), "1P on 3P's computer, 2P still on its own");
    assert_eq!((m.players[2].cursor, m.players[2].costume), (3, 1), "3P carried 1P's pick");
    // ○ on 3P's card with no computer ready: 1P's own pick, not 2P's
    m.step(Dev::Keys, back);
    assert!(!m.players[0].ready && !m.players[1].ready);
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, ok);
    assert!(m.players[2].ready, "3P's computer ready before 2P picked");
    assert_eq!(m.driven(Dev::Keys), Some(3));
    m.step(Dev::Keys, press(|p| &mut p.right));
    let four = m.players[3];
    // 2P readies: 4P's card (1P's, mid-pick) stays as it is; B828a: 2P stays on its own card
    m.step(pad, ok);
    assert_eq!(m.screen, Screen::Chars);
    assert_eq!((m.players[3].cursor, m.players[3].random, m.players[3].costume), (four.cursor, four.random, four.costume));
    assert_eq!(m.driven(pad), Some(1));
    m.step(Dev::Keys, ok);
    assert_eq!(m.screen, Screen::Confirm);
}

/// B346: a local select opens with 1P on the Random card (not Ashley); in doubles the open seats' COM cards then
/// take the character 1P readied on, each on its next free costume, not the next character.
#[test]
fn select_opens_on_random_and_coms_keep_the_character() {
    let ok = press(|p| &mut p.ok);
    let mut m = Menu::default();
    let mut out = Vec::new();
    m.local_start(Dev::Keys, &mut out);
    assert_eq!((m.screen, m.doubles), (Screen::Chars, false));
    // three COM cards (B361: a local roster is doubles only from a third device; the COM cards work alike)
    m.doubles = true;
    assert!(m.players.iter().all(|p| p.random && !p.ready), "every cursor on Random");
    assert_eq!(m.cell(0), None);
    m.step(Dev::Keys, press(|p| &mut p.right));
    let ch = m.players[0].char();
    m.step(Dev::Keys, ok);
    for q in 1..4 {
        // B828a: 1P adds each one on its open card
        assert!(m.open(q) && m.driven(Dev::Keys) == Some(0));
        add_next_com(&mut m, Dev::Keys);
        assert_eq!(m.driven(Dev::Keys), Some(q));
        assert_eq!((m.players[q].char(), m.players[q].random, m.players[q].costume), (ch, false, q), "COM {q}");
        m.step(Dev::Keys, ok);
    }
    assert_eq!(m.screen, Screen::Confirm);
}

/// B217: Random locked in many times lands on disc characters (a costume pack's costumes too), custom ones and
/// their costumes beyond the first, never on a costume someone's ready on; picking again goes back to the ? card; a computer's
/// Random draws the same way.
#[test]
fn random_card_draws_disc_and_mods() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let three = |i: usize| crate::mods::Mod { id: format!("m{i}"), costumes: vec!["a".into(), "b".into(), "c".into()], ..fake_mod(i) };
    let pack = crate::mods::Mod { id: "pack".into(), costumes: vec!["a".into(), "b".into()], costume_of: Some(0), ..fake_mod(0) };
    let mut m = Menu { screen: Screen::Chars, doubles: true, mods: vec![three(1), three(2), pack], seats: [Some(Dev::Keys), Some(pad), None, None], bots: [false, false, true, true], ..default() };
    // B216: 3P and 4P are added computer players (a seat with nobody would be filled at Start)
    // taken: 2P ready on Jun's costume 4, the computer's 3P on the first mod's costume 2
    m.players[1] = Player { cursor: GRID.iter().position(|g| g.0 == 2).unwrap(), costume: 3, ready: true, ..default() };
    m.players[2] = Player { modded: true, pick: 0, costume: 1, ready: true, ..default() };
    let taken = [(Who::Disc(2), 3), (Who::Mod(0), 1)];
    // B296: ← from the first character reaches the Random card, the roster's first cell
    m.players[0].cursor = 0;
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert!(m.players[0].random);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..3000 {
        m.step(Dev::Keys, press(|p| &mut p.ok));
        assert!(m.players[0].ready);
        let pick = m.pick(0);
        assert!(!taken.contains(&pick), "{pick:?} is taken");
        seen.insert(pick);
        // ○'s picking again (here 1P's ○ would go to the computers', the humans all ready)
        m.unready(0);
        assert!(m.players[0].random);
    }
    assert!(seen.iter().any(|&(w, c)| matches!(w, Who::Disc(_)) && c > 0), "disc costumes beyond the first");
    assert!(seen.contains(&(Who::Mod(2), 1)), "the costume pack's");
    assert!(seen.contains(&(Who::Mod(1), 2)) && seen.contains(&(Who::Mod(0), 2)), "custom characters' costumes");
    assert_eq!(seen.len(), 14 * 10 + 2 + 3 + 3 - taken.len(), "every open pick comes up");
    // the computer's 4P on Random, driven by 1P once the humans are ready
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.players[3].random = true;
    assert_eq!(m.driven(Dev::Keys), Some(3));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.players[3].ready && m.screen == Screen::Confirm);
    let picks: Vec<_> = (0..4).map(|p| m.pick(p)).collect();
    assert!((0..4).all(|p| (0..4).all(|q| p == q || picks[p] != picks[q])), "{picks:?}");
}

/// Concept: the local select is one screen: 1P, ready, goes down to the strip while the other still picks; Start
/// waits for every card; N / Start names (ready too), never starts; a tap on the strip takes it for that device.
#[test]
fn local_strip_while_others_pick() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    let (ok, down) = (press(|p| &mut p.ok), press(|p| &mut p.down));
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, down);
    assert_eq!((m.screen, m.sel), (Screen::Confirm, 1));
    m.step(Dev::Keys, ok);
    assert_eq!(m.picking, Some(m.court));
    m.step(Dev::Keys, ok);
    m.sel = 0;
    assert_eq!(m.step(Dev::Keys, ok), [Sound(1)], "2P still picking");
    assert!(!m.step(Dev::Keys, press(|p| &mut p.name)).contains(&Launch));
    assert!(m.naming(0), "1P names, ready");
    m.names.open = default();
    m.step(pad, ok);
    assert!(m.players[1].ready && m.screen == Screen::Confirm);
    assert_eq!(m.step(Dev::Keys, ok), [Sound(2), Launch]);
    // the pad's tap on the strip on the cards: it drives the picker
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.point(pad, pointer::Act::Row(4, pointer::OK), true);
    assert_eq!((m.screen, m.sel, m.picking.is_some(), m.foot), (Screen::Confirm, 4, true, Some(pad)));
}

/// A pad taking the computer player 1P was picking for (after 1P readied on Random): 1P moves on to the next
/// computer player on Random too, not its automatic pick.
#[test]
fn a_join_carries_the_pick_to_the_next_computer() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.players[0].random = true;
    let ok = press(|p| &mut p.ok);
    m.step(Dev::Keys, ok);
    add_next_com(&mut m, Dev::Keys);
    assert!(m.driven(Dev::Keys) == Some(1) && m.players[1].random);
    m.step(pad, ok);
    assert_eq!(m.seats[1], Some(pad));
    assert!(m.players[1].random, "the pad keeps the computer's Random");
    // B828a: 1P back on its own card; the next computer it adds starts on Random too
    assert_eq!((m.driven(Dev::Keys), m.bots[1]), (Some(0), false));
    add_next_com(&mut m, Dev::Keys);
    assert_eq!(m.driven(Dev::Keys), Some(2));
    assert!(m.players[2].random, "1P's next computer is on Random");
}

/// 1P and a pad that joined both ready, then 1P readies the first computer player on Random: the next one starts
/// on Random too (B828a: each added on its open card by 1P).
#[test]
fn both_ready_the_next_computer_keeps_the_last_pick() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    let ok = press(|p| &mut p.ok);
    m.step(pad, ok);
    m.players[0].random = true;
    // B828a: the pad readies first, 1P's Random is the last pick readied
    m.step(pad, ok);
    m.step(Dev::Keys, ok);
    // B828a: both stay on their own cards until 1P adds a computer player
    assert_eq!((m.driven(Dev::Keys), m.driven(pad)), (Some(0), Some(1)));
    add_next_com(&mut m, Dev::Keys);
    let q = m.driven(Dev::Keys).unwrap();
    assert!(m.seats[q].is_none() && m.players[q].random, "1P's computer starts on its Random");
    m.step(Dev::Keys, ok);
    add_next_com(&mut m, Dev::Keys);
    let r = m.driven(Dev::Keys).unwrap();
    assert!(r != q && m.seats[r].is_none());
    assert!(m.players[r].random, "the next computer is on Random, not its automatic pick");
}

/// Concept: a pad joins while 1P has the strip; 1P's ○ then empties its seat (the pad stays 2P), and the next ✕
/// takes 1P; alone with nobody seated, ○ leaves the screen.
#[test]
fn local_join_on_the_strip_and_1p_leaves() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..default() };
    let (ok, back) = (press(|p| &mut p.ok), press(|p| &mut p.back));
    m.step(Dev::Keys, ok);
    (m.screen, m.sel) = (Screen::Confirm, 1); // 1P on the strip
    m.step(pad, ok);
    assert_eq!(m.seats[1], Some(pad), "joined on the strip");
    m.step(Dev::Keys, back); // off the strip
    m.step(Dev::Keys, back); // unready
    m.step(Dev::Keys, back);
    assert_eq!((&m.seats[..2], m.screen), (&[Some(Dev::Open), Some(pad)][..], Screen::Chars));
    m.step(pad, back);
    m.step(Dev::Keys, ok);
    assert_eq!((&m.seats[..2], m.p1), (&[Some(Dev::Keys), None][..], Some(Dev::Keys)), "the next ✕ is 1P");
    m.step(Dev::Keys, back);
    assert_eq!(m.screen, Screen::Chars, "seat emptied");
    m.step(Dev::Keys, back);
    assert_eq!(m.screen, Screen::Main);
}

/// B799: once 1P is Ready, its cursor roams the computer's grid without setting the computer: several faces over,
/// the COM card is as it was; ✕ on a face sets it (and readies it). With the mouse, hovering faces doesn't set it,
/// a click does.
#[test]
fn moving_over_faces_leaves_the_com_card() {
    let (ok, right, down) = (press(|p| &mut p.ok), press(|p| &mut p.right), press(|p| &mut p.down));
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok); // Singles on Local's mode list
    m.step(Dev::Keys, right);
    m.step(Dev::Keys, ok);
    add_next_com(&mut m, Dev::Keys);
    assert!(m.players[0].ready && m.driven(Dev::Keys) == Some(1));
    let card = m.players[1];
    for k in [right, right, down, right] {
        m.step(Dev::Keys, k);
        assert_eq!(m.players[1], card, "the COM card stays while the cursor moves");
    }
    let face = m.grid_cell(1);
    assert!(face.is_some() && face != m.cell(1));
    // R1 off the card's face: the cursor's costume (shown on the pills), the card's stays
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[1], card);
    let costume = m.cursor_view(1).map(|v| v.players[1].costume);
    m.step(Dev::Keys, ok);
    assert!(m.players[1].ready);
    assert_eq!((m.cell(1), Some(m.players[1].costume)), (face, costume));

    // the mouse: hovering faces leaves the card, a click sets it
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, right);
    m.step(Dev::Keys, ok);
    add_next_com(&mut m, Dev::Keys);
    let card = m.players[1];
    let secs = m.sections();
    let picks: Vec<usize> = (0..secs.iter().map(|s| s.cells.len()).sum()).filter(|&k| {
        let (s, i) = super::super::tabs::unflat(&secs, k).unwrap();
        secs[s].cells[i].is_some_and(|c| Some(c) != m.cell(0) && Some(c) != m.cell(1))
    }).take(3).collect();
    for &k in &picks {
        m.point(Dev::Keys, pointer::Act::Cell(1, k), false);
        assert_eq!(m.players[1], card, "hovering doesn't set the COM");
    }
    let (s, i) = super::super::tabs::unflat(&secs, picks[0]).unwrap();
    m.point(Dev::Keys, pointer::Act::Cell(1, picks[0]), true);
    assert!(m.players[1].ready);
    assert_eq!(m.cell(1), secs[s].cells[i]);

    // F6: the cursor on the Random card picks its difficulty (B800) before ✕, the card a character till then
    let mut m = Menu::default();
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, ok);
    m.step(Dev::Keys, right);
    m.step(Dev::Keys, ok);
    add_next_com(&mut m, Dev::Keys);
    let card = m.players[1];
    assert!(!card.random);
    let secs = m.sections();
    let random = (0..secs.iter().map(|s| s.cells.len()).sum()).find(|&k| super::super::tabs::unflat(&secs, k).is_some_and(|(s, i)| secs[s].cells[i].is_none())).unwrap();
    m.point(Dev::Keys, pointer::Act::Cell(1, random), false);
    m.step(Dev::Keys, press(|p| &mut p.next));
    assert_eq!(m.players[1], card);
    assert_eq!(m.cursor_view(1).map(|v| v.players[1].random_rank.is_some()), Some(true));
    m.step(Dev::Keys, ok);
    assert!(m.players[1].ready && m.players[1].random_rank.is_some());
}

/// B833: on the local doubles select 1P adds its computer players and, for each, moves the COM cursor onto the Random
/// card, R1s to the top difficulty (King on the disc; the shared test ranks' doubles top) and ✕: each readies on a
/// character and costume that play at it, and the match gets those. The Gauntlet's computer partner on Random at it
/// keeps such a pick for the run too (it used to be drawn again at the run's start as any character in its first
/// costume).
#[test]
fn a_com_teammate_on_random_at_king_plays_at_king() {
    use super::super::gauntlet::{self, Page};
    gauntlet::set_ranks(&gauntlet::test_ranks());
    let ranks = gauntlet::test_ranks();
    // the hardest difficulty a doubles computer can pick, which only some characters play at
    let probe = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], ..default() };
    let king = *probe.com_rank_choices(1).last().unwrap();
    let at_top = (0..CHARS).filter(|&c| (0..COSTUMES).any(|k| super::super::com_rank(&ranks, c, k, true) as u8 == king)).count();
    assert!(at_top < CHARS / 2, "{at_top} characters at the top");
    let ok = press(|p| &mut p.ok);
    let at_king = |m: &Menu, p: usize| m.rank_of(&ranks, m.pick(p).0, m.pick(p).1) == king;
    // the cursor of the computer player 1P picks for onto the Random card, then R1 till its pill says King
    let to_king = |m: &mut Menu, q: usize| {
        let secs = m.sections();
        let random = (0..secs.iter().map(|s| s.cells.len()).sum()).find(|&k| super::super::tabs::unflat(&secs, k).is_some_and(|(s, i)| secs[s].cells[i].is_none())).unwrap();
        m.point(Dev::Keys, pointer::Act::Cell(q, random), false);
        assert!(m.com_rank_choices(q).contains(&king), "{:?}", m.com_rank_choices(q));
        for _ in 0..20 {
            if m.cursor_view(q).map_or(m.random_rank(q), |v| v.random_rank(q)) == Some(king) {
                return;
            }
            m.step(Dev::Keys, press(|p| &mut p.next));
        }
        panic!("no King on the pill");
    };
    for _ in 0..20 {
        let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
        m.players[0] = Player { cursor: 3, ..default() };
        m.step(Dev::Keys, ok);
        for q in 1..4 {
            add_next_com(&mut m, Dev::Keys);
            assert_eq!(m.driven(Dev::Keys), Some(q));
            to_king(&mut m, q);
            m.step(Dev::Keys, ok);
            assert!(m.players[q].ready && at_king(&m, q), "COM {q}: {:?}", m.players[q]);
        }
        assert_eq!(m.screen, Screen::Confirm);
        let a = m.args(&[]);
        let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].split(',').map(|v| v.parse::<usize>().unwrap()).collect::<Vec<_>>();
        let (chars, outfits) = (flag("--chars"), flag("--outfits"));
        // match order: 1P, 3P, 2P, 4P
        for (q, slot) in [(1, 2), (2, 1), (3, 3)] {
            assert_eq!(super::super::com_rank(&ranks, chars[slot], outfits[slot], true) as u8, king, "COM {q}: {a:?}");
        }
    }
    // the Gauntlet: 1P on Ashley, the computer partner on Random at King
    for _ in 0..20 {
        let mut m = Menu::default();
        m.sel = m.main_at(home::Row::Gauntlet);
        m.step(Dev::Keys, ok);
        m.step(Dev::Keys, press(|p| &mut p.right)); // Format: Doubles
        m.step(Dev::Keys, press(|p| &mut p.up));
        m.gauntlet.you = Some(Who::Disc(0));
        m.step(Dev::Keys, ok);
        assert_eq!((m.screen, m.doubles), (Screen::Chars, true));
        m.step(Dev::Keys, ok); // 1P ready; its device picks the partner next
        assert!(m.players[1].random && m.com_on_random(1));
        while m.random_rank(1) != Some(king) {
            m.step(Dev::Keys, press(|p| &mut p.next));
        }
        m.step(Dev::Keys, ok);
        assert_eq!(m.gauntlet.page, Page::Ladder);
        let mate = m.gauntlet.run.as_ref().and_then(|r| r.mate.clone()).expect("a partner");
        let ch = mate.0.disc().expect("a disc character");
        assert_eq!(super::super::com_rank(&ranks, ch, mate.1, true) as u8, king, "{mate:?}");
        assert_eq!((m.gauntlet.partner, m.gauntlet.partner_costume), (Some(Who::Disc(ch)), mate.1), "kept for the run");
    }
}
