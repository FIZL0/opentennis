//! B854: a doubles cup's select: each team's label once over its pair (1P+2P the first side's team, 3P+4P the
//! other's), and in the match 1P and 2P are partners on one side. B856: a team is two named people: Who's playing?
//! takes its names in pairs, each card has its own person's name, the cup's pages name a team "Ana & Bo".
use super::super::tour::Line;
use super::*;
use crate::play::tournament::{Cup, Side};

/// The sample cup's next match (two teams of people) on its select.
fn select() -> Menu {
    let mut m = Menu::default();
    super::super::tour::sample(&mut m, "tour-doubles-pick");
    assert_eq!((m.screen, m.doubles), (Screen::Chars, true));
    m
}

/// The two labels are the match's sides' team numbers, first side first; each card has its own person's name (1P and
/// 3P a team's first, 2P and 4P its second); the cards sit lower to make room for the labels over the pairs.
#[test]
fn team_names_over_their_pairs() {
    let m = select();
    let c = m.tour.cup.as_ref().unwrap();
    let at = m.tour.pick.unwrap();
    let side = |s: usize| match c.side(at.0, at.1, s) {
        Side::In(e) => e,
        _ => unreachable!(),
    };
    assert_eq!(m.tour_team_names(), Some([c.team(side(0)), c.team(side(1))]));
    for p in 0..4 {
        let ent = &c.entry.entrants[side(p / 2)];
        let person = if p % 2 == 0 { &ent.name } else { &ent.mate };
        assert_eq!(m.player_name(p).as_deref(), Some(person.as_str()), "seat {p}: its own person's name");
    }
    let mut single = m.clone();
    single.doubles = false;
    assert_eq!(single.tour_team_names(), None);
    let lower = m.columns().parts(0).card[1] - single.columns().parts(0).card[1];
    assert!((lower - super::super::roster::teams::TEAM_LINE * super::super::roster::PY).abs() < 1e-3, "{lower}");
}

/// Four people seated 1P–4P: the match gets 1P's and 2P's characters as players 1 and 3 (one side's two; the match's
/// pad slots map slot 1 → player 3), 3P's and 4P's as players 2 and 4, each seat's controller in its own slot.
#[test]
fn first_pair_partners_in_the_match() {
    let mut m = select();
    let pads = [1, 2, 3].map(|k| Entity::from_raw_u32(k).unwrap());
    m.seats = [Some(Dev::Keys), Some(Dev::Pad(pads[0])), Some(Dev::Pad(pads[1])), Some(Dev::Pad(pads[2]))];
    m.bots = [false; 4];
    for p in 0..4 {
        m.players[p] = Player { cursor: 1 + p, costume: 0, ready: true, ..Player::default() };
    }
    let chars: Vec<usize> = (0..4).map(|p| m.players[p].char()).collect();
    m.step(Dev::Keys, press(|p| &mut p.down));
    assert_eq!(m.screen, Screen::Confirm);
    m.sel = 0;
    let out = m.step(Dev::Keys, pointer::OK);
    assert!(out.contains(&Effect::Launch), "{out:?}");
    let a = m.tour_flags(m.args(&pads));
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    let match_chars: Vec<usize> = flag("--chars").split(',').map(|s| s.parse().unwrap()).collect();
    assert_eq!(match_chars, [chars[0], chars[2], chars[1], chars[3]], "1P and 2P are match players 1 and 3, one side");
    assert_eq!(flag("--pads"), "k,0,1,2", "each seat's controller in its own slot");
    let c = m.tour.cup.as_ref().unwrap();
    let at = m.tour.playing.unwrap();
    let [Side::In(x), Side::In(y)] = c.sides(at.0, at.1) else { panic!("two teams") };
    let (x, y) = (&c.entry.entrants[x], &c.entry.entrants[y]);
    assert_eq!(flag("--names"), format!("{},{},{},{}", x.name, y.name, x.mate, y.mate), "each person's name on their own character");
}

/// B856: Who's playing? in a doubles cup takes four names (B859a: one per person, Enter goes on to the next); the cup names the teams "Ana & Bo" and "Cy & Di"; their match's select has "Team 1" and "Team 2" over the
/// pairs and each person's name on their card; the match gets all four names, each on its person's character.
#[test]
fn four_names_make_two_teams() {
    let mut m = Menu::default();
    m.tour_open(&mut vec![]);
    let line = |m: &Menu, l: Line| m.tour_lines().iter().position(|x| *x == l).unwrap();
    m.sel = line(&m, Line::Format);
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert!(m.tour.entry.rules.doubles);
    m.sel = line(&m, Line::Add);
    m.step(Dev::Keys, pointer::OK);
    for name in ["Ana", "Bo", "Cy", "Di"] {
        m.tour.typing.as_mut().expect("the next name typing").1 = name.into();
        m.step(Dev::Keys, pointer::OK);
    }
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert!(m.tour.typing.is_none());
    let e = &m.tour.entry;
    assert_eq!(e.people(), 2, "four names, two teams");
    assert_eq!([&e.entrants[0].name, &e.entrants[0].mate, &e.entrants[1].name, &e.entrants[1].mate], ["Ana", "Bo", "Cy", "Di"]);
    assert!(!m.tour_saved().iter().any(|n| n == "Bo" || n == "Di"), "a second person isn't offered again");
    // draw (size 4), then the draw where the two teams meet first
    m.sel = line(&m, Line::Size);
    m.step(Dev::Keys, press(|p| &mut p.left));
    m.step(Dev::Keys, press(|p| &mut p.name));
    // B859a: the drawn cup shown first; Start
    m.step(Dev::Keys, pointer::OK);
    let c = m.tour.cup.clone().expect("drawn");
    let names: Vec<String> = (0..4).map(|e| c.name(e)).collect();
    assert_eq!(names, ["Ana & Bo", "Cy & Di", "Computer Team 1", "Computer Team 2"], "the draw, Standings and bracket names");
    let c = (0..200).map(|seed| Cup::draw(c.entry.clone(), seed)).find(|c| c.next().is_some_and(|(r, i)| matches!(c.sides(r, i), [Side::In(0), Side::In(1)] | [Side::In(1), Side::In(0)]))).expect("a draw where they meet");
    let at = c.next().unwrap();
    let first = match c.side(at.0, at.1, 0) {
        Side::In(e) => e,
        _ => unreachable!(),
    };
    (m.tour.cup, m.tour.revealed) = (Some(c), None);
    m.step(Dev::Keys, pointer::OK);
    assert_eq!((m.screen, m.doubles, m.tour.pick), (Screen::Chars, true, Some(at)));
    let (mut labels, mut people) = (["Team 1", "Team 2"].map(String::from), ["Ana", "Bo", "Cy", "Di"]);
    if first == 1 {
        labels.reverse();
        people = ["Cy", "Di", "Ana", "Bo"];
    }
    assert_eq!(m.tour_team_names(), Some(labels), "each team's label over its pair");
    for (p, person) in people.into_iter().enumerate() {
        assert_eq!(m.player_name(p).as_deref(), Some(person), "card {p}");
    }
    // four people seated, all picked, Start: the match's names in match order (a side's first players, then partners)
    let pads = [1, 2, 3].map(|k| Entity::from_raw_u32(k).unwrap());
    m.seats = [Some(Dev::Keys), Some(Dev::Pad(pads[0])), Some(Dev::Pad(pads[1])), Some(Dev::Pad(pads[2]))];
    m.bots = [false; 4];
    for p in 0..4 {
        m.players[p] = Player { cursor: 1 + p, costume: 0, ready: true, ..Player::default() };
    }
    m.step(Dev::Keys, press(|p| &mut p.down));
    m.sel = 0;
    let out = m.step(Dev::Keys, pointer::OK);
    assert!(out.contains(&Effect::Launch), "{out:?}");
    let a = m.tour_flags(m.args(&pads));
    let names = &a[a.iter().position(|x| x == "--names").unwrap() + 1];
    assert_eq!(*names, [people[0], people[2], people[1], people[3]].join(","));
}

/// B856: a cup saved with one name per team still loads: the name is the team's first person's, the second blank.
#[test]
fn a_one_name_team_save_loads() {
    let mut e = crate::play::tournament::Entry::default();
    e.add("Smiths");
    e.rules.doubles = true;
    e.entrants[0].mate = "Bo".into();
    let mut v: serde_json::Value = serde_json::from_str(&Cup::draw(e, 3).to_text()).unwrap();
    assert_eq!(v["entry"]["entrants"][0]["mate"], "Bo");
    v["entry"]["entrants"][0].as_object_mut().unwrap().remove("mate");
    let c = Cup::from_text(&v.to_string()).expect("an older save");
    assert_eq!((c.entry.entrants[0].name.as_str(), c.entry.entrants[0].mate.as_str(), c.name(0)), ("Smiths", "", "Smiths".to_string()));
}
