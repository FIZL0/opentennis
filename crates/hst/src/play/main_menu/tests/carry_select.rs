//! Menu tests: F31b, 1P moving players between slots on the local character select.
use super::*;

/// The local doubles select: 1P (`pa`) and 2P (`pb`) still picking, 3P a computer player, 4P (`pc`) ready.
fn select(pa: Dev, pb: Dev, pc: Dev, aspect: f32) -> Menu {
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(pa), Some(pb), None, Some(pc)], bots: [false, false, true, false], ..default() };
    m.grid = Grid::fit(aspect);
    for (p, pl) in m.players.iter_mut().enumerate() {
        (pl.cursor, pl.random, pl.ready) = (p * 3 + 1, false, p == 3);
    }
    m
}

/// 1P's ↑ until its cursor leaves the grid's top row for the player cards (bounded).
fn up_to_cards(m: &mut Menu, dev: Dev) {
    for _ in 0..60 {
        m.step(dev, press(|p| &mut p.up));
        if m.card_hover.is_some() {
            return;
        }
    }
    panic!("↑ never reached the cards");
}

/// F124: the pointer drags slot `from`'s player card onto slot `to`'s (on the select its card, on Ready to play? its
/// plate), as 1P's device.
pub(super) fn drag(m: &mut Menu, from: usize, to: usize) {
    let rects = if m.screen == Screen::Chars { m.card_rects() } else { m.confirm_geo().plates };
    let mid = |[x, y, w, h]: [f32; 4]| [x + w / 2.0, y + h / 2.0];
    let dev = m.lead().unwrap_or(Dev::Keys);
    m.point(dev, pointer::Act::Carry(from, mid(rects[from]), mid(rects[to])), true);
    m.point(dev, pointer::Act::Land(from, mid(rects[to])), true);
}

/// 1P, not yet ready, drags 4P's card in doubles onto 2P's slot: the two swap, with their devices, picks and
/// readiness; 2P keeps picking while 1P drags; a computer player can't take 1P's slot. F124: ✕ up on a card opens that
/// player's pick (another person's buzzes), and ○ (or ↓) goes back down to the grid.
#[test]
fn p1_moves_4p_onto_2p_on_the_select() {
    let [pa, pb, pc] = [5, 6, 7].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let key = |f: fn(&mut Press) -> &mut bool| press(f);
    let mut m = select(pa, pb, pc, 16.0 / 9.0);
    // another player's ↑ off the top row never goes up onto the cards
    for _ in 0..60 {
        m.step(pb, key(|p| &mut p.up));
    }
    assert_eq!(m.card_hover, None);
    up_to_cards(&mut m, pa);
    assert_eq!((m.card_hover, m.players[0].ready), (Some(0), false));
    for _ in 0..3 {
        m.step(pa, key(|p| &mut p.right));
    }
    assert_eq!(m.card_hover, Some(3));
    // ✕ on another person's card: theirs to pick again, nothing moves
    m.step(pa, key(|p| &mut p.ok));
    assert_eq!((m.carry, m.card_hover, m.players[3].ready), (None, Some(3), true));
    // the drag: 2P picks on undisturbed while it's held
    let mid = |r: [f32; 4]| [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0];
    let (c3, c1) = (mid(m.card_rects()[3]), mid(m.card_rects()[1]));
    m.point(pa, pointer::Act::Carry(3, c3, c1), true);
    assert_eq!((m.carry, m.carry_over()), (Some(3), Some(1)));
    let before = m.players[1];
    m.step(pb, key(|p| &mut p.down));
    assert_ne!(m.players[1], before);
    let picks = m.players;
    m.point(pa, pointer::Act::Land(3, c1), true);
    assert_eq!((m.carry, m.drag, m.screen), (None, None, Screen::Chars));
    assert_eq!(m.seats, [Some(pa), Some(pc), None, Some(pb)]);
    assert_eq!([m.players[1], m.players[3]], [picks[3], picks[1]]);
    assert!(m.players[1].ready && !m.players[3].ready);
    // 2P picks on in 4P's slot; 4P, ready, stays on its own card (B828a: no computer pick it didn't ask for)
    assert_eq!((m.driven(pc), m.driven(pb)), (Some(1), Some(3)));
    assert_eq!((m.players[0], m.players[2]), (picks[0], picks[2]));
    // the computer player can't take 1P's slot (no controller left there): dropped there it goes back
    drag(&mut m, 2, 0);
    assert_eq!((m.carry, m.bots), (None, [false, false, true, false]));
    // ✕ up on the computer player's card (ready): its pick opens for 1P, 1P's cursor back down on the grid
    m.players[2].ready = true;
    up_to_cards(&mut m, pa);
    while m.card_hover != Some(2) {
        m.step(pa, key(|p| &mut p.right));
    }
    m.step(pa, key(|p| &mut p.ok));
    assert_eq!((m.card_hover, m.players[2].ready, m.carry), (None, false, None));
    // ○ off the cards back down to 1P's grid, where ↓ moves the cursor again
    m.players[2].ready = true;
    up_to_cards(&mut m, pa);
    m.step(pa, key(|p| &mut p.back));
    assert_eq!((m.card_hover, m.screen), (None, Screen::Chars));
    let at = m.players[0];
    m.step(pa, key(|p| &mut p.down));
    assert_ne!(m.players[0], at);
}

/// The legend says the cards' controls, and a carried card draws lifted within the menu's quad pool at any aspect.
#[test]
fn a_carried_card_on_the_select_draws_and_is_explained() {
    let [pa, pb, pc] = [5, 6, 7].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let t = pointer::tests::text_with_mods(0);
    let bind = controls::Bindings::default();
    for a in [21.0 / 9.0, 16.0 / 9.0, 1.6, 4.0 / 3.0, 9.0 / 16.0] {
        let mut m = select(pa, pb, pc, a);
        up_to_cards(&mut m, pa);
        let words = |m: &Menu| legend::acts(m, pa).into_iter().map(|(_, w)| w).collect::<Vec<_>>();
        assert!(words(&m).contains(&"Change".to_string()), "{a}: {:?}", words(&m));
        let still = drawn(&m, &t, &bind, &[], 0, 0.0).out;
        (m.carry, m.card_hover) = (Some(3), Some(1));
        let held = drawn(&m, &t, &bind, &[], 0, 0.0).out;
        assert!(held.len() > still.len() && held.len() < POOL, "{a}: {} quads", held.len());
        assert!(words(&m).contains(&"Swap".to_string()) && words(&m).contains(&"Cancel".to_string()), "{a}: {:?}", words(&m));
        // 2P's legend is its own grid's, untouched
        assert!(legend::acts(&m, pb).iter().any(|(_, w)| w.starts_with("Character")));
    }
}

/// 1P drags its own card onto 2P's (both people): the pads trade slots, 2P's pad now drives the menus from its own
/// grid (nothing left up on the cards for it) and 1P's old pad picks on; once everyone is ready and the screen moves on,
/// no card stays held.
#[test]
fn p1_hands_over_and_nothing_stays_held() {
    let [pa, pb, pc] = [5, 6, 7].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    let key = |f: fn(&mut Press) -> &mut bool| press(f);
    let mut m = select(pa, pb, pc, 16.0 / 9.0);
    up_to_cards(&mut m, pa);
    drag(&mut m, 0, 1);
    assert_eq!((m.seats[0], m.seats[1], m.lead()), (Some(pb), Some(pa), Some(pb)));
    assert_eq!((m.carry, m.card_hover), (None, None));
    let before = m.players[0];
    m.step(pb, key(|p| &mut p.down));
    assert_ne!(m.players[0], before);
    // held while the last one readies and the screen moves on to Ready to play?
    for q in [0, 2, 3] {
        m.players[q].ready = true;
    }
    (m.card_hover, m.carry) = (Some(2), Some(2));
    m.step(pa, key(|p| &mut p.ok));
    assert_ne!(m.screen, Screen::Chars);
    assert_eq!((m.carry, m.card_hover), (None, None));
}
