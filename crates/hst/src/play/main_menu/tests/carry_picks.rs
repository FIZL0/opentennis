//! Menu tests: B901, each player card keeps its own pick through a card move on the local select and on Ready to
//! play?; B902, an open card after a move on the select.
use super::*;

fn key(f: fn(&mut Press) -> &mut bool) -> Press {
    press(f)
}

/// 1P's ↑ until its cursor is up on the player cards (bounded).
fn up_to_cards(m: &mut Menu) {
    for _ in 0..60 {
        if m.card_hover.is_some() {
            return;
        }
        m.step(Dev::Keys, key(|p| &mut p.up));
    }
    panic!("↑ never reached the cards");
}

/// 1P's cursor along the cards to slot `q` (bounded).
fn hover(m: &mut Menu, q: usize) {
    for _ in 0..8 {
        if m.card_hover == Some(q) {
            return;
        }
        m.step(Dev::Keys, key(if m.card_hover.is_some_and(|h| h > q) { |p| &mut p.left } else { |p| &mut p.right }));
    }
    panic!("never reached card {q}");
}

/// The doubles select on the keyboard: 1P and 2P (a pad) ready on characters of their own, 3P a computer player 1P
/// added and picked for, 4P a computer player 1P added whose pick is still open, its cursor moved off its card to Random.
fn four_cards() -> (Menu, Dev) {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players = [Player::fresh(); 4];
    m.grid = Grid::fit(16.0 / 9.0);
    for _ in 0..2 {
        m.step(Dev::Keys, key(|p| &mut p.right));
    }
    m.step(Dev::Keys, key(|p| &mut p.ok));
    for _ in 0..5 {
        m.step(pad, key(|p| &mut p.right));
    }
    m.step(pad, key(|p| &mut p.ok));
    // 3P: added, its cursor moved on to a face of its own, picked
    hover(&mut m, 2);
    m.step(Dev::Keys, key(|p| &mut p.ok));
    m.step(Dev::Keys, key(|p| &mut p.down));
    m.step(Dev::Keys, key(|p| &mut p.ok));
    // 4P: added, its cursor off the card onto Random, not picked
    hover(&mut m, 3);
    m.step(Dev::Keys, key(|p| &mut p.ok));
    for _ in 0..40 {
        if m.grid_cell(3).is_none() {
            break;
        }
        m.step(Dev::Keys, key(if m.card_hover.is_some() { |p| &mut p.down } else if m.grid_cell(3) == m.cell(3) { |p| &mut p.up } else { |p| &mut p.left }));
    }
    assert!((0..3).all(|q| m.players[q].ready) && !m.players[3].ready && m.bots[2] && m.bots[3]);
    assert_eq!((m.driven(Dev::Keys), m.grid_cell(3)), (Some(3), None), "4P's cursor on Random, its pick open");
    assert_ne!(m.cell(3), None, "4P's card still on the face it started on");
    (m, pad)
}

/// What each card says: its character, costume, Random and readiness.
fn shown(m: &Menu, q: usize) -> (Option<(Who, usize)>, bool) {
    let pl = m.players[q];
    ((!pl.random).then(|| m.pick(q)), pl.ready)
}

/// On the select, 1P drags 2P's card onto the open-picked 4P computer's slot: every card shows its own pick, the
/// moved ones in their new slots, and 4P's open pick (its cursor on Random, 1P picking for it) goes with it.
#[test]
fn each_card_keeps_its_pick_through_a_move_on_the_select() {
    let (mut m, pad) = four_cards();
    let before: Vec<_> = (0..4).map(|q| shown(&m, q)).collect();
    let picks: Vec<_> = (0..3).map(|q| m.pick(q)).collect();
    assert!((0..3).all(|a| (0..a).all(|b| picks[a].0 != picks[b].0)), "three different characters: {picks:?}");
    super::carry_select::drag(&mut m, 1, 3);
    assert_eq!((m.carry, m.seats), (None, [Some(Dev::Keys), None, None, Some(pad)]));
    let after: Vec<_> = (0..4).map(|q| shown(&m, q)).collect();
    assert_eq!(after, [before[0], before[3], before[2], before[1]]);
    // the computer's open pick moved with its card: its cursor still on Random, 1P still picking for it
    assert_eq!((m.driven(Dev::Keys), m.grid_cell(1)), (Some(1), None));
    assert_eq!(m.grid_cell(3), m.cell(3));
}

/// On Ready to play?, the pointer's drag trades two cards the same way: their picks, and a computer player's open
/// pick (its cursor, and who picks for it) with them.
#[test]
fn each_card_keeps_its_pick_through_a_move_on_ready_to_play() {
    let (mut m, pad) = four_cards();
    let before: Vec<_> = (0..4).map(|q| shown(&m, q)).collect();
    (m.screen, m.card_hover) = (Screen::Confirm, None);
    m.sel = CONFIRM_ROWS + 3;
    super::carry_select::drag(&mut m, 3, 2);
    assert_eq!((m.carry, m.seats), (None, [Some(Dev::Keys), Some(pad), None, None]));
    let after: Vec<_> = (0..4).map(|q| shown(&m, q)).collect();
    assert_eq!(after, [before[0], before[1], before[3], before[2]]);
    // the computer's open pick moved with its card: its cursor still on Random, 1P picking for it
    assert_eq!((m.grid_cell(2), m.grid_cell(3)), (None, m.cell(3)));
    assert_eq!(m.driven(Dev::Keys), Some(2));
}

/// B902 / F124: doubles on the keyboard, 1P and 2P (a pad) ready, 3P and 4P open. 1P drags 2P's card onto 4P's
/// slot: the cursor stays on 1P's grid; up on the cards, ✕ on 3P's open card adds a computer player there.
#[test]
fn after_a_move_an_open_card_still_adds_a_computer() {
    let pad = Dev::Pad(Entity::from_raw_u32(9).unwrap());
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pad), None, None], ..default() };
    m.players = [Player::fresh(); 4];
    m.grid = Grid::fit(16.0 / 9.0);
    m.step(Dev::Keys, key(|p| &mut p.right));
    m.step(Dev::Keys, key(|p| &mut p.ok));
    m.step(pad, key(|p| &mut p.right));
    m.step(pad, key(|p| &mut p.ok));
    super::carry_select::drag(&mut m, 1, 3);
    assert_eq!((m.carry, m.seats, m.card_hover), (None, [Some(Dev::Keys), None, None, Some(pad)], None));
    up_to_cards(&mut m);
    hover(&mut m, 2);
    m.step(Dev::Keys, key(|p| &mut p.ok));
    assert!(m.bots[2] && m.driven(Dev::Keys) == Some(2), "✕ there added a computer player");
}
