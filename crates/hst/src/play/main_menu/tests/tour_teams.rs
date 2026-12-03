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

/// B856: Who's playing? in a doubles cup takes four names (B859a: one per person, Enter goes on to the next); the cup
/// names its two teams (B859b: paired at random) "Ana & Bo" style; their match's select has "Team 1" and "Team 2" over the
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
    // B859b: the teams paired at random from the four
    let c = m.tour.cup.clone().expect("drawn");
    let team = |e: usize| [c.entry.entrants[e].name.clone(), c.entry.entrants[e].mate.clone()];
    let (t0, t1) = (team(0), team(1));
    let mut all = [t0.clone(), t1.clone()].concat();
    all.sort();
    assert_eq!(all, ["Ana", "Bo", "Cy", "Di"], "each person on one team");
    let names: Vec<String> = (0..4).map(|e| c.name(e)).collect();
    assert_eq!(names, [t0.join(" & "), t1.join(" & "), "Computer Team 1".into(), "Computer Team 2".into()], "the draw, Standings and bracket names");
    let c = (0..200).map(|seed| Cup::draw(c.entry.clone(), seed)).find(|c| c.next().is_some_and(|(r, i)| matches!(c.sides(r, i), [Side::In(0), Side::In(1)] | [Side::In(1), Side::In(0)]))).expect("a draw where they meet");
    let at = c.next().unwrap();
    let first = match c.side(at.0, at.1, 0) {
        Side::In(e) => e,
        _ => unreachable!(),
    };
    (m.tour.cup, m.tour.revealed) = (Some(c), None);
    m.step(Dev::Keys, pointer::OK);
    assert_eq!((m.screen, m.doubles, m.tour.pick), (Screen::Chars, true, Some(at)));
    let (mut labels, mut people) = (["Team 1", "Team 2"].map(String::from), [&t0[..], &t1[..]].concat());
    if first == 1 {
        labels.reverse();
        people = [&t1[..], &t0[..]].concat();
    }
    assert_eq!(m.tour_team_names(), Some(labels), "each team's label over its pair");
    for (p, person) in people.iter().enumerate() {
        assert_eq!(m.player_name(p).as_deref(), Some(person.as_str()), "card {p}");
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
    assert_eq!(*names, [&people[0], &people[2], &people[1], &people[3]].map(String::as_str).join(","));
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

/// B859b: Draw pairs a doubles cup's people at random: six people make three teams of two, each person once, the list
/// itself untouched; different seeds give different pairings and brackets; an odd one out gets a computer partner;
/// singles is left as it is.
#[test]
fn draw_pairs_people_at_random() {
    use crate::play::tournament::Entry;
    let six = ["Ann", "Bo", "Cy", "Di", "Ed", "Flo"];
    let mut e = Entry::with_names(&six, 8);
    e.toggle_doubles();
    assert!(e.rules.doubles);
    let list = e.people_names();
    let teams = |p: &Entry| -> Vec<[String; 2]> { p.entrants.iter().filter(|x| x.human()).map(|x| [x.name.clone(), x.mate.clone()]).collect() };
    let mut pairings = std::collections::HashSet::new();
    let mut brackets = std::collections::HashSet::new();
    for seed in 0..20 {
        let p = e.paired(seed);
        let t = teams(&p);
        assert_eq!(t.len(), 3, "three teams");
        let mut used: Vec<String> = t.concat();
        assert!(used.iter().all(|n| !n.is_empty()), "teams of two");
        used.sort();
        assert_eq!(used, six, "each person used once");
        assert_eq!((p.size, p.entrants.len()), (e.size, e.size));
        assert_eq!(e.people_names(), list, "the list itself unchanged");
        let mut key: Vec<[String; 2]> = t.iter().map(|[a, b]| if a < b { [a.clone(), b.clone()] } else { [b.clone(), a.clone()] }).collect();
        key.sort();
        pairings.insert(key);
        let c = Cup::draw(p, seed.wrapping_mul(31) + 1);
        brackets.insert(c.lines.iter().map(|l| l.map(|i| c.name(i))).collect::<Vec<_>>());
    }
    assert!(pairings.len() > 1, "seeds pair differently");
    assert!(brackets.len() > 1, "seeds draw differently");
    let mut odd = e.clone();
    odd.remove_person(5);
    let t = teams(&odd.paired(3));
    assert_eq!(t.len(), 3);
    assert_eq!(t.iter().filter(|[_, b]| b.is_empty()).count(), 1, "the odd one out with a computer partner");
    let singles = Entry::with_names(&six, 8);
    assert_eq!(singles.paired(5), singles, "singles as it is");
}

/// B867: an online doubles cup's Draw pairs at random too, each person kept on their machine: a lobby person leads a
/// team with a typed name while they last (two lobby people never share a team), the rest of the typed names pair up.
#[test]
fn online_draw_pairs_people_on_their_machines() {
    use crate::play::tournament::Entry;
    let on = |n: &str, p: &str| (n.to_string(), p.to_string());
    let mut e = Entry::online(&[on("Ann", "host"), on("Bo", "p2")]);
    e.rules.doubles = true;
    let typed = ["Cy", "Di", "Ed", "Flo"];
    for n in typed {
        assert!(e.add_person(n).is_some());
    }
    let mut pairings = std::collections::HashSet::new();
    for seed in 0..20 {
        let p = e.paired(seed);
        let teams: Vec<_> = p.entrants.iter().filter(|x| x.human()).map(|x| (x.name.clone(), x.peer.clone(), x.mate.clone())).collect();
        assert_eq!(teams.len(), 3, "three teams of two");
        assert!(teams.iter().all(|t| !t.2.is_empty()), "nobody with a computer partner");
        let mut lobby: Vec<_> = teams.iter().filter(|t| !t.1.is_empty()).map(|t| (t.0.as_str(), t.1.as_str())).collect();
        lobby.sort();
        assert_eq!(lobby, [("Ann", "host"), ("Bo", "p2")], "each lobby person leads a team on their machine");
        let mut used: Vec<_> = teams.iter().flat_map(|t| [t.0.clone(), t.2.clone()]).collect();
        used.sort();
        assert_eq!(used, ["Ann", "Bo", "Cy", "Di", "Ed", "Flo"], "each person once");
        pairings.insert(teams);
    }
    assert!(pairings.len() > 1, "seeds pair differently");
    // more lobby people than typed names: the ones left over keep a computer partner
    let mut few = Entry::online(&[on("Ann", "host"), on("Bo", "p2"), on("Cy", "p3")]);
    few.rules.doubles = true;
    few.add_person("Di");
    let p = few.paired(7);
    let humans: Vec<_> = p.entrants.iter().filter(|x| x.human()).collect();
    assert_eq!(humans.len(), 3);
    assert!(humans.iter().all(|x| !x.peer.is_empty()), "each on their machine");
    assert_eq!(humans.iter().filter(|x| x.mate == "Di").count(), 1);
}
