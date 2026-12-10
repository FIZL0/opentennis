//! Menu tests: the Tournament setup page (B801b): typing a name leaves the list where it is; the rules are Settings
//! rows, stepped by ← → and by their stepper's halves. F61: a doubles cup from its setup to its first match.
use super::super::tour::Line;
use super::*;
use crate::play::tournament::{Cup, Side};

/// The setup as drawn, up to the on-screen keys' dimming (the page under the popup).
fn page_under_keys(m: &Menu) -> Vec<Quad> {
    let t = pointer::tests::text_with_mods(0);
    let out = drawn(m, &t, &Bindings::default(), &[], 0, 0.0).out;
    let dim = out.iter().position(|q| q.tex == Tex::Solid && q.alpha == 70.0 && q.dst == [0.0, 0.0, 640.0, 448.0]).expect("the keys' dimming");
    out[..dim].to_vec()
}

/// A long setup (16 names, scrolled) typing a new name on the on-screen keys: moving round the keys, typing and
/// deleting leave the list (and everything else under the keys) as it was; the list keeps the typed line in view.
#[test]
fn typing_leaves_the_scroll() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-big");
    (m.screen, m.tour.page, m.tour.cup) = (Screen::Tournament, super::tour::Page::Setup, None);
    // a line near the foot (the list scrolled to it), its name being typed on the keys (as a pad or touch opens them)
    let row = m.tour_lines().iter().position(|l| *l == Line::Name(10)).unwrap();
    (m.tour.row_back, m.sel, m.tour.typing) = (row, osk::START, Some((10, String::new(), true)));
    assert_eq!(super::tour_screen::list_row(&m), row);
    let before = page_under_keys(&m);
    for k in [press(|p| &mut p.down), press(|p| &mut p.down), press(|p| &mut p.down), press(|p| &mut p.right), pointer::OK, press(|p| &mut p.up), pointer::OK, press(|p| &mut p.page)] {
        m.step(Dev::Keys, k);
        assert!(m.tour.typing.is_some());
        assert_eq!(super::tour_screen::list_row(&m), row);
        assert_eq!(page_under_keys(&m), before, "the page moved under the keys at key {}", m.sel);
    }
}

/// B877: ← → leave the rule under the cursor as it is; F67: a tap on its row picks it and opens its dropdown.
#[test]
fn left_right_leave_a_rule() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-setup");
    m.screen = Screen::Tournament;
    let sets = m.tour_lines().iter().position(|l| *l == Line::Sets).unwrap();
    m.sel = sets;
    let was = m.tour.entry.rules.sets;
    for k in [press(|p| &mut p.right), press(|p| &mut p.left)] {
        m.step(Dev::Keys, k);
        assert_eq!((m.tour.entry.rules.sets, m.listing), (was, None), "← → change nothing");
    }
    // the pointer: the row takes ✕ only (no stepper halves)
    let row: Vec<_> = pointer::tests::hits(&m).0.into_iter().filter(|h| matches!(h.act, pointer::Act::Row(r, _) if r == sets)).collect();
    assert!(!row.is_empty() && row.iter().all(|h| matches!(h.act, pointer::Act::Row(_, k) if k == pointer::OK)));
    m.sel = 0;
    m.point(Dev::Keys, row[0].act, true);
    assert_eq!((m.sel, m.listing.is_some()), (sets, true), "a tap picks the row and opens its list");
}

/// F67: ✕ on each rule (Matches, Courts, Final On, Sets, Games, Computer Matches) opens its dropdown on the value it
/// has, drawn at 16:9 and 4:3 inside the view; ↓ and ✕ pick the next choice, applied, the list shut and the cursor
/// still on the rule; ○ shuts it unchanged; a tap on a choice picks it; ← → stay off the people list while it's open.
#[test]
fn tour_setup_rules_are_dropdowns() {
    for view in [[0.0, 0.0, 448.0 * 16.0 / 9.0, 448.0], [0.0, 0.0, 640.0, 448.0]] {
        let mut m = Menu::default();
        super::tour::sample(&mut m, "tour-setup");
        (m.screen, m.tour.page, m.tour.cup) = (Screen::Tournament, super::tour::Page::Setup, None);
        m.grid.view = view;
        let lines = m.tour_lines();
        for l in [Line::Format, Line::Courts, Line::Final, Line::Sets, Line::Games, Line::Cpu] {
            let at = lines.iter().position(|x| *x == l).unwrap();
            m.sel = at;
            let (now, n) = m.tour_rule_at(l).unwrap();
            m.step(Dev::Keys, pointer::OK);
            assert_eq!((m.sel, m.listing), (at, Some(now)), "{l:?}: ✕ opens on its value");
            // drawn over the page (its hits gone): a row per choice, inside the view
            let picks: Vec<_> = pointer::tests::hits(&m).0.into_iter().filter_map(|h| match h.act {
                pointer::Act::Row(k, p) if p == pointer::OK => Some((k, h.rect)),
                _ => None,
            }).collect();
            assert!(picks.len() >= n.min(5) && picks.iter().all(|(k, _)| *k < n), "{l:?}: {picks:?} of {n}");
            assert!(picks.iter().all(|(_, [_, y, _, h])| *y >= 0.0 && y + h <= view[3] + 0.5), "{l:?}: the list runs off the view");
            // ← → stay put while it's open
            m.step(Dev::Keys, press(|p| &mut p.right));
            assert_eq!((m.sel, m.listing), (at, Some(now)));
            m.step(Dev::Keys, press(|p| &mut p.down));
            assert_eq!(m.listing, Some((now + 1) % n));
            let rules = m.tour.entry.rules;
            m.step(Dev::Keys, press(|p| &mut p.back));
            assert_eq!((m.sel, m.listing, &m.tour.entry.rules), (at, None, &rules), "{l:?}: ○ shuts it unchanged");
            assert_eq!(m.screen, Screen::Tournament);
            m.step(Dev::Keys, pointer::OK);
            m.step(Dev::Keys, press(|p| &mut p.down));
            m.step(Dev::Keys, pointer::OK);
            assert_eq!((m.sel, m.listing), (at, None), "{l:?}: the pick shuts it, the cursor on its row");
            assert_eq!(m.tour_rule_at(l), Some(((now + 1) % n, n)), "{l:?}: the next choice applied");
        }
        // the pointer: a tap on a choice picks it
        let sets = lines.iter().position(|x| *x == Line::Sets).unwrap();
        m.sel = sets;
        m.step(Dev::Keys, pointer::OK);
        let (now, n) = m.tour_rule_at(Line::Sets).unwrap();
        let want = (now + 1) % n;
        m.point(Dev::Keys, pointer::Act::Row(want, pointer::OK), true);
        assert_eq!((m.sel, m.listing, m.tour_rule_at(Line::Sets)), (sets, None, Some((want, n))), "a tap on a choice picks it");
    }
}

/// F61: Tournament → Matches: Doubles → three people named (B859: one name each), the draw size down to 4 → Draw, the
/// drawn cup shown (B859a), Start: two teams of people (one of them a person with a computer partner) and two computer
/// teams, the bracket with both of a team's faces. The two teams' match opens a four-seat select: the lone person
/// picks both their characters (never the other team's), the pair one each (the second moving onto their team's seat
/// with □); Start plays it as doubles with all four seats picked and the team names over the people. The cup keeps
/// both of each team's characters and reads back as doubles.
#[test]
fn a_doubles_cup_from_setup_to_its_first_match() {
    let mut m = Menu::default();
    m.tour_open(&mut vec![]);
    assert_eq!((m.screen, m.tour.page), (Screen::Tournament, super::tour::Page::Setup));
    let line = |m: &Menu, l: Line| m.tour_lines().iter().position(|x| *x == l).unwrap();
    m.sel = line(&m, Line::Format);
    for k in [press(|p| &mut p.ok), press(|p| &mut p.down), press(|p| &mut p.ok)] {
        m.step(Dev::Keys, k);
    }
    assert!(m.tour.entry.rules.doubles, "Matches: Doubles from its list");
    m.sel = line(&m, Line::Add);
    m.step(Dev::Keys, pointer::OK);
    for name in ["Ann", "Bo", "Cy"] {
        m.tour.typing.as_mut().expect("typing").1 = name.into();
        m.step(Dev::Keys, pointer::OK);
    }
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert_eq!(m.tour.entry.people_names(), ["Ann", "Bo", "Cy"], "one line per person");
    // F68: two teams make just a final, no computer teams
    assert_eq!((m.tour.entry.people(), m.tour.entry.size, m.tour.entry.computers()), (2, 2, 0));
    m.step(Dev::Keys, press(|p| &mut p.name));
    assert!(m.tour.preview.is_some(), "the drawn cup shown before it starts");
    let out = m.step(Dev::Keys, pointer::OK);
    assert!(out.contains(&Effect::TourSave));
    let c = m.tour.cup.clone().expect("drawn");
    assert!(c.doubles());
    let mut people = c.entry.people_names();
    people.sort();
    assert_eq!(people, ["Ann", "Bo", "Cy"], "everyone on a team once");
    // the team of one (a computer partner) and the pair
    let lone = (0..2).find(|&e| c.entry.entrants[e].mate.is_empty()).expect("the odd one out");
    let (lone_name, pair) = (c.entry.entrants[lone].name.clone(), c.entry.entrants[1 - lone].clone());
    // the same entry drawn so the two teams meet first, the lone person's team on the upper line (the menu's own seed
    // is random)
    let c = (0..200).map(|seed| Cup::draw(c.entry.clone(), seed)).find(|c| c.next().is_some_and(|(r, i)| c.sides(r, i) == [Side::In(lone), Side::In(1 - lone)])).expect("a draw where they meet");
    let at = c.next().unwrap();
    let smiths = (0..2).find(|&s| c.side(at.0, at.1, s) == Side::In(lone)).unwrap();
    // the bracket: each team's two faces (four characters played, all four shown)
    let mut shown = c.clone();
    for e in 0..2 {
        shown.set_played(e, (2 * e, 0));
        shown.set_partner(e, (2 * e + 1, 0));
    }
    m.tour.cup = Some(shown);
    m.tour.revealed = None;
    let t = pointer::tests::text_with_mods(0);
    let quads = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0).out;
    for ch in 0..4 {
        assert!(quads.iter().any(|q| q.tex == Tex::Face(Who::Disc(ch))), "character {ch}'s face in the bracket");
    }
    m.tour.cup = Some(c);
    // Play: the select, doubles, the computer-free match's four seats: each team's first open, its second to pick
    m.step(Dev::Keys, pointer::OK);
    assert_eq!((m.screen, m.doubles, m.tour.pick), (Screen::Chars, true, Some(at)));
    let (sl, sp, jl, jp) = (2 * smiths, 2 * smiths + 1, 2 * (1 - smiths), 2 * (1 - smiths) + 1);
    assert_eq!((m.seats[sl], m.seats[sp], m.seats[jl], m.seats[jp]), (Some(Dev::Open), None, Some(Dev::Open), None));
    // B854: each team's label over its pair; B856: each card has its person's name (the computer partner's blank)
    let mut teams = ["Team 1".to_string(), "Team 2".to_string()];
    if (smiths == 1) != (lone == 1) {
        teams.reverse();
    }
    let named = |m: &Menu, p: usize| m.player_name(p);
    assert_eq!((named(&m, sl), named(&m, jl), named(&m, sp), named(&m, jp)), (Some(lone_name.clone()), Some(pair.name.clone()), None, Some(pair.mate.clone())));
    assert_eq!(m.tour_team_names(), Some(teams));
    let pad = |k: u32| Dev::Pad(Entity::from_raw_u32(k).unwrap());
    // the Smiths' person, then the Joneses' two (the second onto their partner seat)
    for d in [pad(1), pad(2), pad(3)] {
        m.step(d, pointer::OK);
    }
    // the third person lands on the first team's second seat; □ moves them over to the other team's when it's theirs
    if m.seats[jp] != Some(pad(3)) {
        assert_eq!(m.seats[sp], Some(pad(3)));
        m.step(pad(3), press(|p| &mut p.page));
    }
    assert_eq!((m.seats[sl], m.seats[jl], m.seats[jp], m.seats[sp]), (Some(pad(1)), Some(pad(2)), Some(pad(3)), None));
    // the Joneses' first person ready: their presses never pick the Smiths' second character
    m.step(pad(2), press(|p| &mut p.right));
    m.step(pad(2), pointer::OK);
    assert!(m.players[jl].ready);
    let before = m.players[sp];
    m.step(pad(2), press(|p| &mut p.right));
    m.step(pad(2), pointer::OK);
    assert!(!m.players[sp].ready && m.players[sp].cursor == before.cursor, "the other team's pick is the Smiths'");
    m.step(pad(3), press(|p| &mut p.right));
    m.step(pad(3), press(|p| &mut p.right));
    m.step(pad(3), pointer::OK);
    assert!(m.players[jp].ready);
    // the Smiths' person: their own character, then their partner's
    m.step(pad(1), press(|p| &mut p.right));
    m.step(pad(1), press(|p| &mut p.right));
    m.step(pad(1), press(|p| &mut p.right));
    m.step(pad(1), pointer::OK);
    assert!(m.players[sl].ready && !m.players[sp].ready);
    for _ in 0..4 {
        m.step(pad(1), press(|p| &mut p.right));
    }
    m.step(pad(1), pointer::OK);
    assert!((0..4).all(|p| m.players[p].ready), "all four picked");
    // ↓ to the strip, Start
    m.step(pad(1), press(|p| &mut p.down));
    assert_eq!(m.screen, Screen::Confirm);
    m.sel = 0;
    let out = m.step(pad(1), pointer::OK);
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!((m.screen, m.tour.playing, m.doubles), (Screen::Playing, Some(at), true));
    let picks: Vec<(usize, usize)> = (0..4).map(|p| (m.players[p].char(), m.players[p].costume)).collect();
    let pads = [1, 2, 3].map(|k| Entity::from_raw_u32(k).unwrap());
    m.tour_seats(&pads);
    let a = m.tour_flags(m.args(&pads));
    let flag = |f: &str| a[a.iter().position(|x| x == f).unwrap() + 1].clone();
    assert!(!a.contains(&"--singles".to_string()));
    assert_eq!(flag("--chars").split(',').count(), 4);
    let mut names = vec![String::new(); 4];
    for (p, &mp) in [0, 2, 1, 3].iter().enumerate() {
        names[mp] = if p == sl { lone_name.clone() } else if p == jl { pair.name.clone() } else if p == jp { pair.mate.clone() } else { String::new() };
    }
    assert_eq!(flag("--names"), names.join(","), "each seat's own person's name; the computer partner's blank");
    // the cup keeps both of each team's characters, and reads back as doubles
    let c = m.tour.cup.as_ref().unwrap();
    assert_eq!(c.faces(lone), [picks[sl], picks[sp]]);
    assert_eq!(c.faces(1 - lone), [picks[jl], picks[jp]]);
    let back = Cup::from_text(&c.to_text()).expect("the saved cup reads back");
    assert!(back.doubles() && back.faces(0) == c.faces(0) && back.faces(1) == c.faces(1));
    // a saved doubles cup resumed from Continue stays doubles
    let mut r = Menu::default();
    r.saved.cup = Some(back);
    r.resume_cup(&mut vec![]);
    assert!(r.screen == Screen::Tournament && r.tour.cup.as_ref().is_some_and(Cup::doubles));
}

/// B855: a doubles cup of four two-person teams: each team's two people join for its first match; in the final the
/// two winners' people are on their own teams' sides again (1P+2P, 3P+4P) with nobody joining, partners as before.
#[test]
fn a_doubles_teams_people_stay_partners() {
    let mut e = crate::play::tournament::Entry::default();
    for team in ["Smiths", "Joneses", "Browns", "Greens"] {
        e.add(team);
    }
    e.rules.doubles = true;
    assert_eq!((e.people(), e.size), (4, 4));
    let mut m = Menu::default();
    m.tour.cup = Some(Cup::draw(e, 7));
    (m.screen, m.tour.page) = (Screen::Tournament, super::tour::Page::Standings);
    let pad = |k: u32| Dev::Pad(Entity::from_raw_u32(k).unwrap());
    // round 1: each match's four people join (the second of each side moving onto their own team's seat with □),
    // everyone picks, Start, the first side wins
    let mut pairs = std::collections::HashMap::new();
    for first in [1, 5] {
        let mut out = vec![];
        m.tour_play(&mut out);
        let at = m.tour.pick.expect("the select for two teams of people");
        assert_eq!((m.screen, m.doubles), (Screen::Chars, true));
        assert_eq!(m.seats, [Some(Dev::Open), None, Some(Dev::Open), None], "a team new to the cup waits for its people");
        let [a, b, c, d] = [first, first + 1, first + 2, first + 3].map(pad);
        // a and c take the teams' first seats, b lands on the first team's second seat, d on the other's
        for dev in [a, c, b, d] {
            m.step(dev, pointer::OK);
        }
        assert_eq!(m.seats, [Some(a), Some(b), Some(c), Some(d)]);
        for p in 0..4 {
            m.players[p].ready = true;
        }
        m.step(a, press(|p| &mut p.down));
        assert_eq!(m.screen, Screen::Confirm);
        m.sel = 0;
        let out = m.step(a, pointer::OK);
        assert!(out.contains(&Effect::Launch), "{out:?}");
        let cup = m.tour.cup.as_ref().unwrap();
        let [Side::In(x), Side::In(y)] = cup.sides(at.0, at.1) else { panic!("two teams") };
        pairs.insert(x, [a, b]);
        pairs.insert(y, [c, d]);
        m.tour_record(at, 0, [1, 0], [[4, 0, 0, 0, 0], [1, 0, 0, 0, 0]], &mut vec![]);
    }
    // the final: both teams' people back on their own side's two seats, nobody joining
    let mut out = vec![];
    m.tour_play(&mut out);
    let at = m.tour.pick.expect("the final's select");
    let cup = m.tour.cup.as_ref().unwrap();
    let [Side::In(x), Side::In(y)] = cup.sides(at.0, at.1) else { panic!("two teams") };
    assert_eq!(m.seats, [Some(pairs[&x][0]), Some(pairs[&x][1]), Some(pairs[&y][0]), Some(pairs[&y][1])], "each team's two people partners on its side");
    // a controller from a beaten team finds no seat to take, and nobody needs □ to reach their partner
    let beaten = (0..4).find(|e| *e != x && *e != y).unwrap();
    let before = m.seats;
    m.step(pairs[&beaten][0], pointer::OK);
    assert_eq!(m.seats, before);
    // they pick and play the final on those seats
    for p in 0..4 {
        m.players[p].ready = true;
    }
    let lead = pairs[&x][0];
    m.step(lead, press(|p| &mut p.down));
    m.sel = 0;
    let out = m.step(lead, pointer::OK);
    assert!(out.contains(&Effect::Launch), "{out:?}");
    assert_eq!(m.seats, before);
}

/// B859a: Who's playing? is a people list: one line per person (no computer lines), a recent name picked with Enter, a
/// person taken off with □ or the line's x; the count says players, cup size and computer players.
#[test]
fn the_people_list_adds_and_removes() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-empty");
    m.screen = Screen::Tournament;
    assert!(m.tour_lines().iter().all(|l| !matches!(l, Line::Name(_))), "nobody listed yet");
    let line = |m: &Menu, l: Line| m.tour_lines().iter().position(|x| *x == l).unwrap();
    m.sel = line(&m, Line::Add);
    m.step(Dev::Keys, pointer::OK);
    for name in ["Ann", "Bo", "Cy", "Di", "Ed"] {
        m.tour.typing.as_mut().expect("typing").1 = name.into();
        m.step(Dev::Keys, pointer::OK);
    }
    m.step(Dev::Keys, press(|p| &mut p.back));
    // a recent name
    m.sel = line(&m, Line::Saved(0));
    let recent = m.tour_saved()[0].clone();
    m.step(Dev::Keys, pointer::OK);
    let e = &m.tour.entry;
    assert_eq!(e.people_names().len(), 6);
    assert!(e.people_names().contains(&recent));
    assert_eq!(m.tour_lines().iter().filter(|l| matches!(l, Line::Name(_))).count(), 6, "one line per person");
    assert_eq!(super::tour_screen::count_line(&m.tour.entry), "6 players · 8-player cup · 2 byes");
    // doubles: the same six, three teams
    m.sel = line(&m, Line::Format);
    for k in [press(|p| &mut p.ok), press(|p| &mut p.down), press(|p| &mut p.ok)] {
        m.step(Dev::Keys, k);
    }
    assert!(m.tour.entry.rules.doubles);
    assert_eq!(m.tour.entry.people_names().len(), 6, "the list stays");
    assert_eq!(super::tour_screen::count_line(&m.tour.entry), "6 players · 3 teams · 4-team cup · 1 bye");
    // □ on a person: off the list (in doubles the rest close up)
    m.sel = line(&m, Line::Name(1));
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!(m.tour.entry.people_names(), ["Ann", "Cy", "Di", "Ed", recent.as_str()]);
    // the line's x: one tap
    let x = pointer::tests::hits(&m).0.into_iter().find(|h| matches!(h.act, pointer::Act::Row(r, k) if r == line(&m, Line::Name(0)) && k.page)).expect("the x on a person's line");
    m.point(Dev::Keys, x.act, true);
    assert_eq!(m.tour.entry.people_names(), ["Cy", "Di", "Ed", recent.as_str()]);
}

/// B859a: Draw shows the drawn cup (teams and first matches) before it starts: △ / Re-draw draws again, ○ / Change
/// players goes back to the list as it was, Start begins the cup.
#[test]
fn the_drawn_cup_redraws_and_starts() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-doubles-six");
    m.screen = Screen::Tournament;
    let before = m.tour.entry.clone();
    m.sel = m.tour_lines().iter().position(|l| *l == Line::Draw).unwrap();
    m.step(Dev::Keys, pointer::OK);
    assert!(m.tour.preview.is_some() && m.tour.cup.is_none());
    assert_eq!(m.tour_legend().iter().map(|l| l.1).collect::<Vec<_>>(), ["Move", "Choose", "Re-draw", "Change players"]);
    let drawn = |m: &Menu| m.tour.preview.as_ref().map(|c| (c.lines.clone(), c.entry.clone()));
    let first = drawn(&m);
    let mut redrawn = false;
    for _ in 0..20 {
        m.step(Dev::Keys, press(|p| &mut p.name));
        redrawn |= drawn(&m) != first;
    }
    assert!(redrawn, "△ draws again");
    m.step(Dev::Keys, press(|p| &mut p.back));
    assert!(m.tour.preview.is_none() && m.tour.page == super::tour::Page::Setup);
    assert_eq!(m.tour.entry, before, "the list as it was");
    assert_eq!(m.tour_lines()[m.sel], Line::Draw);
    m.step(Dev::Keys, pointer::OK);
    // → Re-draw → Change players → round to Start
    for want in [1, 2, 0] {
        m.step(Dev::Keys, press(|p| &mut p.right));
        assert_eq!(m.sel, want);
    }
    let out = m.step(Dev::Keys, pointer::OK);
    assert!(out.contains(&Effect::TourSave));
    assert!(m.tour.preview.is_none() && m.tour.cup.is_some() && m.tour.page == super::tour::Page::Standings);
}

/// B866: an online host's doubles people list keeps each lobby person on their machine through removals, renames and
/// singles ↔ doubles (a friend on their own machine keeps their own line), and a lobby person's line (by person, not
/// team) is the one without an x that □ won't take off.
#[test]
fn an_online_friend_on_a_doubles_line_survives_a_removal_above() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-empty");
    m.screen = Screen::Tournament;
    (m.tour.online, m.net.hosting) = (true, true);
    let e = &mut m.tour.entry;
    e.rules.doubles = true;
    let on = |n: &str, p: &str| (n.to_string(), p.to_string());
    assert!(e.set_people_on(&[on("Cy", ""), on("Ed", ""), on("Fay", ""), on("Gus", ""), on("Bo", "p2"), on("Di", "")]));
    // the typed names on the host's machine pair up; Bo, on p2, keeps their own line
    assert_eq!(e.people_names(), ["Cy", "Ed", "Fay", "Gus", "Bo", "Di"]);
    let line = |m: &Menu, l: Line| m.tour_lines().iter().position(|x| *x == l).unwrap();
    let x_on = |m: &Menu, k: usize| pointer::tests::hits(m).0.into_iter().any(|h| matches!(h.act, pointer::Act::Row(r, p) if r == line(m, Line::Name(k)) && p.page));
    // Cy, above the friend, taken off: the typed names close up around Bo, who stays on p2
    m.sel = line(&m, Line::Name(0));
    m.step(Dev::Keys, press(|p| &mut p.page));
    let e = &m.tour.entry;
    assert_eq!(e.people_names(), ["Ed", "Fay", "Gus", "Di", "Bo"]);
    let teams: Vec<_> = e.entrants.iter().filter(|x| x.human()).map(|x| (x.name.as_str(), x.peer.as_str(), x.mate.as_str())).collect();
    assert_eq!(teams, [("Ed", "", "Fay"), ("Gus", "", "Di"), ("Bo", "p2", "")], "Bo keeps their machine");
    // Bo is person 4 on team 2: the x goes by person (an entrant index would hide Gus's and show Bo's)
    assert!(!x_on(&m, 4), "the lobby person has no x");
    assert!((0..4).all(|k| x_on(&m, k)), "typed people have one");
    m.sel = line(&m, Line::Name(4));
    m.step(Dev::Keys, press(|p| &mut p.page));
    assert_eq!(m.tour.entry.people_names(), ["Ed", "Fay", "Gus", "Di", "Bo"], "□ doesn't take a lobby person off");
    // a rename and singles ↔ doubles keep the machine too
    assert!(m.tour.entry.rename_person(3, "Dee"));
    assert!(m.tour.entry.toggle_doubles() && m.tour.entry.toggle_doubles());
    assert_eq!(m.tour.entry.people_on(), [on("Ed", ""), on("Fay", ""), on("Gus", ""), on("Dee", ""), on("Bo", "p2")]);
    // the host's own lobby person (on the host's machine) leads a team with a typed name
    assert!(m.tour.entry.set_people_on(&[on("Cy", ""), on("Ann", "host")]));
    let ann = &m.tour.entry.entrants[0];
    assert_eq!((ann.name.as_str(), ann.peer.as_str(), ann.mate.as_str()), ("Ann", "host", "Cy"));
}

/// F64: wide, → on a person moves the cursor across to the panel's row nearest its height, and ← on Draw back to the
/// people list's line nearest Draw's (the hand lands at the height nearest where it was); B885: ← on a rule goes back
/// too; narrow, ← → on a person leave the cursor where it is.
#[test]
fn right_crosses_to_the_panel_and_left_back() {
    let t = pointer::tests::text_with_mods(0);
    let hand = |m: &Menu| drawn(m, &t, &Bindings::default(), &[], 0, 0.0).out.iter().find(|q| q.tex == Tex::Cursor).map(|q| q.dst[1]).expect("the hand");
    let people = |l: Line| matches!(l, Line::Name(_) | Line::Add | Line::Saved(_));
    // the line `from`'s hand is nearest of `among`'s
    let nearest = |m: &mut Menu, to: usize, at: f32, among: &[usize]| {
        let was = m.sel;
        m.sel = to;
        let gap = (hand(m) - at).abs();
        for &p in among {
            m.sel = p;
            assert!(gap <= (hand(m) - at).abs() + 0.01, "line {to} at {gap} from the hand, line {p} nearer");
        }
        m.sel = was;
    };
    for sample in ["tour-setup", "tour-big"] {
        let mut m = Menu::default();
        super::tour::sample(&mut m, sample);
        (m.screen, m.tour.page, m.tour.cup) = (Screen::Tournament, super::tour::Page::Setup, None);
        let lines = m.tour_lines();
        let (list, panel): (Vec<usize>, Vec<usize>) = (0..lines.len()).partition(|&i| people(lines[i]));
        let draw = lines.iter().position(|l| *l == Line::Draw).unwrap();
        for name in list.iter().copied().filter(|&i| matches!(lines[i], Line::Name(_))) {
            m.sel = name;
            let at = hand(&m);
            m.step(Dev::Keys, press(|p| &mut p.right));
            assert!(panel.contains(&m.sel), "{sample}: → on {:?} lands on the panel, not {:?}", lines[name], lines[m.sel]);
            let to = m.sel;
            nearest(&mut m, to, at, &panel);
        }
        // ← on Draw: back to the list's nearest line, and → from there returns to Draw
        m.sel = draw;
        let at = hand(&m);
        m.step(Dev::Keys, press(|p| &mut p.left));
        assert!(list.contains(&m.sel), "{sample}: ← on Draw lands on the people list, not {:?}", lines[m.sel]);
        let back = m.sel;
        nearest(&mut m, back, at, &list);
        if sample == "tour-big" {
            m.step(Dev::Keys, press(|p| &mut p.right));
            assert_eq!(m.sel, draw, "→ returns to Draw");
        }
        // B885: ← on every rule goes back to the list too; B877: without stepping it
        let was = m.tour.entry.rules.sets;
        for rule in panel.iter().copied().filter(|&i| i != draw) {
            m.sel = rule;
            m.step(Dev::Keys, press(|p| &mut p.left));
            assert!(list.contains(&m.sel), "{sample}: ← on {:?} lands on the people list, not {:?}", lines[rule], lines[m.sel]);
        }
        assert_eq!(m.tour.entry.rules.sets, was, "← doesn't step Sets");
    }
    // narrow: one list, → on a person stays on it
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-setup");
    m.screen = Screen::Tournament;
    m.grid.view = [0.0, 0.0, 400.0, 448.0];
    assert!(super::tour_screen::sides(&m).is_none(), "narrow is one list");
    m.sel = 0;
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert_eq!(m.sel, 0);
}

/// B1090b: an empty Who's playing? at every Menu Size and shape, the cursor on each line (so the list scrolls): the
/// "Add a name" hint (outlined words) never lands on a rule row, and narrow, the open dropdown ends above the count's
/// line at the foot.
#[test]
fn empty_setup_hint_and_footer_stay_clear() {
    let t = pointer::tests::text_with_mods(0);
    let ring = crate::play::glyph_sheet::glyphs().outlined;
    for aspect in [16.0 / 9.0, 4.0 / 3.0, 21.0 / 9.0, 9.0 / 19.5] {
        for k in [1.0, 1.2, 1.5] {
            let mut m = Menu::default();
            super::tour::sample(&mut m, "tour-empty");
            (m.screen, m.tour.page, m.tour.cup) = (Screen::Tournament, super::tour::Page::Setup, None);
            m.grid = Grid::fit_at(aspect, k);
            let lines = m.tour_lines();
            let narrow = super::tour_screen::sides(&m).is_none();
            for sel in 0..lines.len() {
                m.sel = sel;
                m.listing = None;
                let d = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0);
                let rules: Vec<[f32; 4]> = d.hits.iter().filter_map(|h| match h.act {
                    pointer::Act::Row(i, p) if p == pointer::OK && !matches!(lines.get(i), Some(Line::Name(_) | Line::Add | Line::Saved(_) | Line::Draw) | None) => Some(h.rect),
                    _ => None,
                }).collect();
                let words: Vec<[f32; 4]> = d.out.iter().filter(|q| q.tex == Tex::Font && q.src[1] > ring / 2.0 && q.alpha > 0.0).map(|q| q.dst).collect();
                for w in &words {
                    let (cx, cy) = (w[0] + w[2] / 2.0, w[1] + w[3] / 2.0);
                    assert!(!rules.iter().any(|r| (r[0]..r[0] + r[2]).contains(&cx) && (r[1]..r[1] + r[3]).contains(&cy)), "{aspect} {k} on {:?}: outlined words {w:?} on a rule row", lines[sel]);
                }
                // narrow, the foot's count is the lowest outlined line; a rule's open list ends above it
                let Some((now, _)) = m.tour_rule_at(lines[sel]).filter(|_| narrow) else { continue };
                let foot = words.iter().map(|w| w[1] + w[3] / 2.0).fold(f32::MIN, f32::max);
                m.listing = Some(now);
                let picks: Vec<[f32; 4]> = pointer::tests::hits(&m).0.into_iter().filter(|h| matches!(h.act, pointer::Act::Row(_, p) if p == pointer::OK)).map(|h| h.rect).collect();
                let bottom = picks.iter().map(|r| r[1] + r[3]).fold(f32::MIN, f32::max);
                assert!(!picks.is_empty() && bottom <= foot - 6.0, "{aspect} {k} {:?}: the list ({bottom}) covers the foot's count ({foot})", lines[sel]);
            }
        }
    }
}

/// B1090a: the Courts and Final court dropdowns list Random and then the eleven courts by name, the same names on the
/// European disc as on the US one (its text table sits 20 entries later from its memory card messages on; the
/// European disc is `fixtures/discs/SCES-54535.iso`, its half skipped without it).
#[test]
fn the_courts_dropdown_lists_the_courts() {
    let Ok(mut iso) = hst_data::fixture::iso() else {
        return hst_data::fixture::skip("no ISO, skipped");
    };
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-setup");
    let words = |msg: Vec<String>, l: Line| super::tour_screen::rule_words(&m, &Text { msg, ..pointer::tests::text_with_mods(0) }, l);
    let us = super::disc_text::messages(&mut iso);
    let names: Vec<String> = (0..COURTS).map(|c| format!("{} {}", us[276 + 2 * c], us[277 + 2 * c])).collect();
    assert!(names.iter().all(|n| !n.trim().is_empty()));
    assert_eq!(words(us.clone(), Line::Courts)[1..], names[..]);
    assert_eq!(words(us.clone(), Line::Final)[1..], names[..]);
    let eu = hst_data::fixture::path("fixtures/discs/SCES-54535.iso");
    if !eu.exists() {
        return eprintln!("skipped: no fixtures/discs/SCES-54535.iso");
    }
    let eu = super::disc_text::messages(&mut hst_data::iso::Iso::open(&eu).unwrap());
    assert_eq!(words(eu.clone(), Line::Courts), words(us.clone(), Line::Courts));
    assert_eq!(words(eu, Line::Final), words(us, Line::Final));
}
