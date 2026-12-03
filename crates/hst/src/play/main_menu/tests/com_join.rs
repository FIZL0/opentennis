//! Menu tests: B828a, computer players join the local select only on 1P's ✕ on an open "Add CPU" card.
use super::*;

/// Doubles, 1P alone: its ready pick leaves its cursor on its own card, the three other slots open with no computer
/// pick started; ↑ onto the cards and ✕ on an open one adds a computer player there and opens its pick for 1P (✕ on a
/// face picks; □ takes it off again, B881); Start fills the slots still open with their automatic computer picks.
#[test]
fn p1_adds_a_computer_on_an_open_card() {
    let key = |f: fn(&mut Press) -> &mut bool| press(f);
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.step(Dev::Keys, key(|p| &mut p.right)); // off Random onto a face
    let open = m.players;
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert!(m.players[0].ready);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)), "the cursor stays on 1P's own card");
    assert!((1..4).all(|q| m.add_com_slot(q) && !m.players[q].ready && m.players[q] == open[q]));
    assert!(m.held_coms().is_empty(), "no computer pick started");
    // B857: 1P's cursor is up on the next player card, 2P's open one: ✕ there adds a computer player
    assert_eq!(m.card_hover, Some(1));
    assert!(legend::acts(&m, Dev::Keys).contains(&(legend::Act::Ok, "Add CPU".into())));
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert_eq!((m.bots[1], m.card_hover, m.driven(Dev::Keys)), (true, None, Some(1)));
    assert!(!m.players[1].ready && !m.add_com_slot(1));
    // B881: Remove is □, as on every screen (not Singles / Doubles while picking for it); ○ is Back
    let acts = legend::acts(&m, Dev::Keys);
    assert!(acts.contains(&(legend::Act::Page, "Remove".into())) && acts.contains(&(legend::Act::Back, "Back".into())), "{acts:?}");
    assert!(!acts.iter().any(|(a, l)| *a == legend::Act::Page && l != "Remove"), "{acts:?}");
    // the COM cursor moves on its own grid; ✕ on a face picks it, and 1P is back on its own card
    m.step(Dev::Keys, key(|p| &mut p.right));
    let c = m.grid_cell(1);
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert!(m.players[1].ready && m.cell(1) == c);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)));
    // B857: and up on the next card, 3P's: added, then □ (B881) takes it off again, open as before, the cursor still on it
    assert_eq!(m.card_hover, Some(2));
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert_eq!((m.driven(Dev::Keys), m.card_hover), (Some(2), None));
    m.step(Dev::Keys, key(|p| &mut p.page));
    assert!(m.add_com_slot(2) && !m.bots[2] && m.doubles, "□ removed it, no mode swap");
    assert_eq!((m.screen, m.driven(Dev::Keys), m.card_hover), (Screen::Chars, Some(0), Some(2)));
    // ↓ (1P's pick in: off the cards, as from its grid) to the strip, Start: 3P and 4P fill with their automatic picks
    m.step(Dev::Keys, key(|p| &mut p.down));
    assert_eq!(m.screen, Screen::Confirm);
    m.sel = 0;
    let fx = m.step(Dev::Keys, key(|p| &mut p.ok));
    assert!(fx.contains(&Effect::Launch), "{fx:?}");
    assert!(m.players.iter().all(|p| p.ready));
    let picks: Vec<_> = (0..4).map(|q| m.pick(q)).collect();
    assert!((0..4).all(|a| (0..a).all(|b| picks[a] != picks[b])), "{picks:?}");
    assert_eq!(m.players[1].char(), m.cell(1).map_or(99, |w| if let Who::Disc(c) = w { c } else { 99 }));
}

/// Two people: 2P readies while 1P still picks and stays on its own card; nobody's ready pick moves into a computer
/// slot, and once both are in the open slots still wait (no Ready to play? jump).
#[test]
fn ready_people_stay_on_their_own_cards() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!((m.driven(pad), m.driven(Dev::Keys)), (Some(1), Some(0)));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.screen, m.driven(pad), m.driven(Dev::Keys)), (Screen::Chars, Some(1), Some(0)));
    assert!(m.add_com_slot(2) && m.add_com_slot(3));
    // B857: 1P's pick sent its cursor up onto the next card, 2P's; 2P's ↑ never moves it (1P's alone)
    assert_eq!(m.card_hover, Some(1));
    for _ in 0..30 {
        m.step(pad, press(|p| &mut p.up));
    }
    assert_eq!(m.card_hover, Some(1));
}

/// B857: the cursor after a pick. Singles, 1P alone: its pick goes up onto 2P's open card; ✕ adds a computer there
/// (its pick open), ○ takes it off again and the cursor stays on that card; added again and picked, the cursor wraps
/// on to the next card, 1P's own; ○ there undoes 1P's own pick, as on its grid.
#[test]
fn picks_move_the_cursor_on_and_back_keeps_it() {
    let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.players[0].ready, m.card_hover), (true, Some(1)));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.bots[1], m.driven(Dev::Keys), m.card_hover), (true, Some(1), None));
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.bots[1], m.card_hover), (false, Some(1)), "back after adding: still on 2P's card");
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    // both picks in: Ready to play?, nothing up on the cards
    assert!(m.players[1].ready && m.screen == Screen::Confirm && m.card_hover.is_none());
    // doubles: 4P's pick (the last card) wraps to the first
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..default() };
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.card_hover = Some(3);
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.players[3].ready, m.screen, m.card_hover), (true, Screen::Chars, Some(0)));
    // ○ on the cards, 1P's pick in: undoes it, as on its grid
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!((m.card_hover, m.players[0].ready), (None, false));
}
