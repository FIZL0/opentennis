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
    let row = m.tour_lines().iter().position(|l| *l == Line::Name(15)).unwrap();
    (m.tour.row_back, m.sel, m.tour.typing) = (row, osk::START, Some((15, String::new(), true)));
    assert_eq!(super::tour_screen::list_row(&m), row);
    let before = page_under_keys(&m);
    for k in [press(|p| &mut p.down), press(|p| &mut p.down), press(|p| &mut p.down), press(|p| &mut p.right), pointer::OK, press(|p| &mut p.up), pointer::OK, press(|p| &mut p.page)] {
        m.step(Dev::Keys, k);
        assert!(m.tour.typing.is_some());
        assert_eq!(super::tour_screen::list_row(&m), row);
        assert_eq!(page_under_keys(&m), before, "the page moved under the keys at key {}", m.sel);
    }
}

/// ← → step the rule under the cursor; a tap on its stepper's right half steps it on, the left half back.
#[test]
fn left_right_step_a_rule() {
    let mut m = Menu::default();
    super::tour::sample(&mut m, "tour-setup");
    m.screen = Screen::Tournament;
    let sets = m.tour_lines().iter().position(|l| *l == Line::Sets).unwrap();
    m.sel = sets;
    let was = m.tour.entry.rules.sets;
    m.step(Dev::Keys, press(|p| &mut p.right));
    let next = m.tour.entry.rules.sets;
    assert_ne!(next, was, "→ steps Sets");
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert_eq!(m.tour.entry.rules.sets, was, "← steps it back");
    // the pointer: the row's stepper halves
    let halves: Vec<_> = pointer::tests::hits(&m).0.into_iter().filter(|h| matches!(h.act, pointer::Act::Row(r, k) if r == sets && (k.left || k.right))).collect();
    assert_eq!(halves.len(), 2, "the stepper's two halves");
    let right = halves.iter().find(|h| matches!(h.act, pointer::Act::Row(_, k) if k.right)).unwrap();
    m.sel = 0;
    m.point(Dev::Keys, right.act, true);
    assert_eq!((m.sel, m.tour.entry.rules.sets), (sets, next), "a tap on > picks the row and steps it");
    let left = halves.iter().find(|h| matches!(h.act, pointer::Act::Row(_, k) if k.left)).unwrap();
    m.point(Dev::Keys, left.act, true);
    assert_eq!(m.tour.entry.rules.sets, was);
}

/// F61: Tournament → Matches: Doubles → two teams named, the draw size down to 4 → Draw: the bracket names the teams
/// (and computer teams) with both of a team's faces. The two teams' match opens a four-seat select: the Smiths' one
/// person picks both their characters (never the other team's), the Joneses' two people one each (the second moving
/// onto their team's seat with □); Start plays it as
/// doubles with all four seats picked and the team names over the people. The cup keeps both of each team's
/// characters and reads back as doubles.
#[test]
fn a_doubles_cup_from_setup_to_its_first_match() {
    let mut m = Menu::default();
    m.tour_open(&mut vec![]);
    assert_eq!((m.screen, m.tour.page), (Screen::Tournament, super::tour::Page::Setup));
    let line = |m: &Menu, l: Line| m.tour_lines().iter().position(|x| *x == l).unwrap();
    m.sel = line(&m, Line::Format);
    m.step(Dev::Keys, press(|p| &mut p.right));
    assert!(m.tour.entry.rules.doubles, "→ on Matches: Doubles");
    for team in ["Smiths", "Joneses"] {
        m.sel = line(&m, Line::Add);
        m.step(Dev::Keys, pointer::OK);
        m.tour.typing.as_mut().expect("typing").1 = team.into();
        m.step(Dev::Keys, pointer::OK);
        m.step(Dev::Keys, press(|p| &mut p.back));
    }
    m.sel = line(&m, Line::Size);
    m.step(Dev::Keys, press(|p| &mut p.left));
    assert_eq!((m.tour.entry.people(), m.tour.entry.size), (2, 4));
    let out = m.step(Dev::Keys, press(|p| &mut p.name));
    assert!(out.contains(&Effect::TourSave));
    let c = m.tour.cup.clone().expect("drawn");
    assert!(c.doubles());
    let names: Vec<String> = (0..4).map(|e| c.name(e)).collect();
    assert_eq!(names, ["Smiths", "Joneses", "Computer Team 1", "Computer Team 2"]);
    // the same entry drawn so the two teams meet first (the menu's own seed is random)
    let c = (0..200).map(|seed| Cup::draw(c.entry.clone(), seed)).find(|c| c.next().is_some_and(|(r, i)| matches!(c.sides(r, i), [Side::In(0), Side::In(1)] | [Side::In(1), Side::In(0)]))).expect("a draw where they meet");
    let at = c.next().unwrap();
    let smiths = (0..2).find(|&s| c.side(at.0, at.1, s) == Side::In(0)).unwrap();
    // the bracket: each team's two faces (eight characters played, all eight shown)
    let mut shown = c.clone();
    for e in 0..4 {
        shown.set_played(e, (2 * e, 0));
        shown.set_partner(e, (2 * e + 1, 0));
    }
    m.tour.cup = Some(shown);
    m.tour.revealed = None;
    let t = pointer::tests::text_with_mods(0);
    let quads = drawn(&m, &t, &Bindings::default(), &[], 0, 0.0).out;
    for ch in 0..8 {
        assert!(quads.iter().any(|q| q.tex == Tex::Face(Who::Disc(ch))), "character {ch}'s face in the bracket");
    }
    m.tour.cup = Some(c);
    // Play: the select, doubles, the computer-free match's four seats: each team's first open, its second to pick
    m.step(Dev::Keys, pointer::OK);
    assert_eq!((m.screen, m.doubles, m.tour.pick), (Screen::Chars, true, Some(at)));
    let (sl, sp, jl, jp) = (2 * smiths, 2 * smiths + 1, 2 * (1 - smiths), 2 * (1 - smiths) + 1);
    assert_eq!((m.seats[sl], m.seats[sp], m.seats[jl], m.seats[jp]), (Some(Dev::Open), None, Some(Dev::Open), None));
    // B854: the cards say 1P–4P, each team's name over its pair
    let mut teams = ["Smiths".to_string(), "Joneses".to_string()];
    if smiths == 1 {
        teams.reverse();
    }
    assert_eq!((m.player_name(sl), m.player_name(jl), m.tour_team_names()), (None, None, Some(teams)));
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
        names[mp] = if p == sp { String::new() } else if p / 2 == smiths { "Smiths".into() } else { "Joneses".into() };
    }
    assert_eq!(flag("--names"), names.join(","), "the team's name over each person, not the Smiths' computer partner");
    // the cup keeps both of each team's characters, and reads back as doubles
    let c = m.tour.cup.as_ref().unwrap();
    assert_eq!(c.faces(0), [picks[sl], picks[sp]]);
    assert_eq!(c.faces(1), [picks[jl], picks[jp]]);
    let back = Cup::from_text(&c.to_text()).expect("the saved cup reads back");
    assert!(back.doubles() && back.faces(0) == c.faces(0) && back.faces(1) == c.faces(1));
    // a saved doubles cup resumed from Continue stays doubles
    let mut r = Menu::default();
    r.saved.cup = Some(back);
    r.resume_cup(&mut vec![]);
    assert!(r.screen == Screen::Tournament && r.tour.cup.as_ref().is_some_and(Cup::doubles));
}
