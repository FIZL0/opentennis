//! Menu tests: F90, a cup match's select works as the normal roster.
use super::*;
use crate::play::tournament::{Cup, Entrant, Entry};

/// A cup on its Standings, the next match's select opened with ✕ (16:9 cards).
fn cup_select(entry: Entry) -> (Menu, [usize; 2]) {
    let mut m = Menu { grid: Grid::fit(16.0 / 9.0), ..Default::default() };
    m.tour.cup = Some(Cup::draw(entry, 7));
    (m.screen, m.tour.page) = (Screen::Tournament, tour::Page::Standings);
    let (_, sides) = m.tour_next().expect("a match to play");
    m.step(Dev::Keys, press(|p| &mut p.ok));
    (m, sides)
}

fn up_to_cards(m: &mut Menu, dev: Dev) {
    for _ in 0..60 {
        m.step(dev, press(|p| &mut p.up));
        if m.card_hover.is_some() {
            return;
        }
    }
    panic!("↑ never reached the cards");
}

/// Ann and Bo's final opens the roster with each card named after its entrant; the keyboard joins the first card (Ann's)
/// and, being Bo, goes up onto the cards and moves its card onto Bo's: the cards keep their names, the keyboard is Bo.
#[test]
fn a_cup_match_opens_the_roster_with_names_and_cards_move() {
    let (mut m, sides) = cup_select(Entry::with_names(&["Ann", "Bo"]));
    assert_eq!(m.screen, Screen::Chars);
    let name = |m: &Menu, e: usize| m.tour.cup.as_ref().unwrap().entry.entrants[e].name.clone();
    let (first, second) = (name(&m, sides[0]), name(&m, sides[1]));
    assert_eq!((m.player_name(0), m.player_name(1)), (Some(first.clone()), Some(second.clone())));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!(m.seats[..2], [Some(Dev::Keys), Some(Dev::Open)]);
    up_to_cards(&mut m, Dev::Keys);
    assert_eq!(m.card_hover, Some(0));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!(m.carry, Some(0));
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!(m.seats[..2], [Some(Dev::Open), Some(Dev::Keys)]);
    assert_eq!((m.player_name(0), m.player_name(1)), (Some(first), Some(second)));
}

/// A cup saved with a computer player: once Dad's pick is in he picks the computer's character too (not only its random
/// one).
#[test]
fn a_computer_players_card_takes_a_pick() {
    let entry = Entry { entrants: vec![Entrant::person("Dad"), Entrant::computer()], size: 2, rules: Default::default() };
    let (mut m, sides) = cup_select(entry);
    let cpu = sides.iter().position(|&e| e == 1).unwrap();
    let dad = 1 - cpu;
    assert_eq!((m.seats[cpu], m.players[cpu].ready), (None, false));
    assert_eq!(m.player_name(cpu), Some("Computer".into()));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.players[dad].ready);
    assert_eq!(m.driven(Dev::Keys), Some(cpu));
    // moves the computer's cursor three faces on, ✕: that's its character
    for _ in 0..3 {
        m.step(Dev::Keys, press(|p| &mut p.right));
    }
    let c = m.grid_cell(cpu);
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.players[cpu].ready);
    assert_eq!((m.cell(cpu), m.screen), (c, Screen::Confirm));
}

/// Who plays an entrant changes per match: 1P switches Bo's open card to the computer and back up on the cards; a
/// match of two computer players can be played (the pop-up's first pill), a pad's ✕ taking a computer's seat.
#[test]
fn an_entrant_switches_between_computer_and_person() {
    let (mut m, _) = cup_select(Entry::with_names(&["Ann", "Bo"]));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    up_to_cards(&mut m, Dev::Keys);
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert_eq!(m.card_hover, Some(1));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.seats[1], m.bots[1], m.card_hover), (None, true, None), "the computer plays Bo");
    assert!(m.player_name(1).is_some(), "Bo's card keeps Bo's name");
    up_to_cards(&mut m, Dev::Keys);
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.seats[1], m.bots[1]), (Some(Dev::Open), false), "a person's seat again");
    // two computer players' match (a cup saved with them): Play it on the pop-up, a pad takes a computer's seat
    let entry = Entry { entrants: vec![Entrant::computer(), Entrant::computer()], size: 2, rules: Default::default() };
    let mut m = Menu::default();
    m.tour.cup = Some(Cup::draw(entry, 7));
    (m.screen, m.tour.page) = (Screen::Tournament, tour::Page::Standings);
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert!(m.tour.ask.is_some());
    assert_eq!(m.ask_pills()[0], tour::Pill::Plays);
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.screen, m.seats[..2].to_vec()), (Screen::Chars, vec![None, None]));
    let pad = Dev::Pad(Entity::from_raw_u32(7).unwrap());
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!((m.seats[0], m.bots[0]), (Some(pad), false));
    assert_ne!(m.player_name(0), Some("Computer".into()), "the pad's own name, not the computer's");
    // its pick, the other computer's, Start: the match is the pad's
    m.step(pad, press(|p| &mut p.right));
    m.step(pad, press(|p| &mut p.ok));
    m.step(pad, press(|p| &mut p.ok));
    assert_eq!(m.screen, Screen::Confirm);
    m.sel = 0;
    let out = m.step(pad, press(|p| &mut p.ok));
    assert!(out.contains(&Launch));
    assert_eq!(m.seats[0], Some(pad));
}

/// Ann, Bo and Cy (one bye): the computer plays for the first match's second entrant, who wins; in the final that
/// entrant's card is a person's seat again, open for a controller.
#[test]
fn the_computer_plays_one_match_and_a_person_the_next() {
    let (mut m, sides) = cup_select(Entry::with_names(&["Ann", "Bo", "Cy"]));
    let at = m.tour.pick.expect("the first match's select");
    m.step(Dev::Keys, press(|p| &mut p.ok));
    up_to_cards(&mut m, Dev::Keys);
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.seats[1], m.bots[1]), (None, true), "the computer plays the second entrant");
    // both picks in, Start
    m.step(Dev::Keys, press(|p| &mut p.right));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!(m.screen, Screen::Confirm);
    m.sel = 0;
    assert!(m.step(Dev::Keys, press(|p| &mut p.ok)).contains(&Launch));
    // the computer won it for them; the final next
    m.screen = Screen::Main;
    m.tour_frame(&mut vec![]);
    m.tour_record(at, 1, [1, 0], [[1, 0, 0, 0, 0], [4, 0, 0, 0, 0]], &mut vec![]);
    let (fin, final_sides) = m.tour_next().expect("the final");
    assert_ne!(fin, at);
    let side = final_sides.iter().position(|&e| e == sides[1]).expect("the winner in the final");
    m.step(Dev::Keys, press(|p| &mut p.ok));
    assert_eq!((m.screen, m.tour.pick), (Screen::Chars, Some(fin)));
    assert_eq!((m.seats[side], m.bots[side]), (Some(Dev::Open), false), "a person's seat again");
}
