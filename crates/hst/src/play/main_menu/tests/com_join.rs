//! Menu tests: B828a, computer players join the local select only on 1P's ✕ on an open "Add CPU" card.
use super::*;

/// Doubles, 1P alone: its ready pick leaves its cursor on its own card, the three other slots open with no computer
/// pick started; ↑ onto the cards and ✕ on an open one adds a computer player there and opens its pick for 1P (✕ on a
/// face picks; ○ takes it off again); Start fills the slots still open with their automatic computer picks.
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
    // ↑ onto the player cards, → to 2P's open card: ✕ there adds a computer player
    m.step(Dev::Keys, key(|p| &mut p.up));
    assert_eq!(m.card_hover, Some(0));
    m.step(Dev::Keys, key(|p| &mut p.right));
    assert_eq!(m.card_hover, Some(1));
    assert!(legend::acts(&m, Dev::Keys).contains(&(legend::Act::Ok, "Add CPU".into())));
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert_eq!((m.bots[1], m.card_hover, m.driven(Dev::Keys)), (true, None, Some(1)));
    assert!(!m.players[1].ready && !m.add_com_slot(1));
    assert!(legend::acts(&m, Dev::Keys).contains(&(legend::Act::Back, "Remove".into())));
    // the COM cursor moves on its own grid; ✕ on a face picks it, and 1P is back on its own card
    m.step(Dev::Keys, key(|p| &mut p.right));
    let c = m.grid_cell(1);
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert!(m.players[1].ready && m.cell(1) == c);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)));
    // 3P: added, then ○ takes it off again, open as before
    m.step(Dev::Keys, key(|p| &mut p.up));
    m.step(Dev::Keys, key(|p| &mut p.right));
    m.step(Dev::Keys, key(|p| &mut p.right));
    assert_eq!(m.card_hover, Some(2));
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert_eq!(m.driven(Dev::Keys), Some(2));
    m.step(Dev::Keys, key(|p| &mut p.back));
    assert!(m.add_com_slot(2) && !m.bots[2]);
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(0)));
    // ↓ to the strip, Start: 3P and 4P fill with their automatic picks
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
    // 2P's ↑ never goes up onto the cards (1P's alone)
    for _ in 0..30 {
        m.step(pad, press(|p| &mut p.up));
    }
    assert_eq!(m.card_hover, None);
}
