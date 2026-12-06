//! F95: a doubles or team-up Gauntlet's computer teams pair by play style: never two baseliners or two net players.

use super::partner::{TeamStyle, TeamStyles, team_allowed};
use super::tests::ranks;
use super::*;

/// The disc's play styles and AI ranks (none without the disc).
fn disc() -> Option<(TeamStyles, Vec<u8>)> {
    let mut iso = hst_data::fixture::iso().ok()?;
    let data = iso.read("PCDATA/PCDATA.XB").ok()?;
    let pc = hst_data::xb::Archive::parse(&data).ok()?;
    let read = |n: &str| pc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(n)).and_then(|e| pc.read(e).ok()).unwrap_or_default();
    let ranks = hst_sim::ai::AiParams::table(&read("aiparam.csv")).iter().map(|r| r.rank).collect();
    Some((TeamStyles { disc: super::super::styles(&read("tparam.csv")).to_vec(), mods: Vec::new() }, ranks))
}

/// Ladders and style tables to climb: the disc's, and the tests' ladder with lopsided and drawn styles (a mod
/// character among them, a net player).
fn cases() -> Vec<(Vec<Rung>, TeamStyles)> {
    let mut v = Vec::new();
    if let Some((st, r)) = disc() {
        v.push((ladder_of(&r, true), st));
    }
    let mods = [ModFoe { id: "netter".into(), ai_row: 2, costumes: vec![0, 1] }];
    let l = ladder_with(&ranks(), &mods, true);
    let net = vec![("netter".to_string(), 2)];
    let mut lop = vec![1; CHARS];
    lop[5] = 0;
    v.push((l.clone(), TeamStyles { disc: lop, mods: net.clone() }));
    v.push((l.clone(), TeamStyles { disc: (0..CHARS).map(|c| c % 3).collect(), mods: net.clone() }));
    for s in 0..10 {
        let mut d = Dice::new(0xF950 + s);
        let mut disc: Vec<usize> = (0..CHARS).map(|_| d.below(4)).collect();
        disc[d.below(CHARS)] = 0;
        v.push((l.clone(), TeamStyles { disc, mods: net.clone() }));
    }
    v
}

/// The run's next match as `won` moves on to it, drawn by `st`.
fn next(r: &mut Run, l: &[Rung], st: &TeamStyles) {
    r.beaten.push(Beat { rank: r.rank, foe: r.foe.0.clone(), games: [3, 1], pair: r.pair.as_ref().map(|p| p.0.clone()) });
    let at = rung_of(l, r.rank);
    r.rank = l.get(at + 1).or(l.get(at)).map_or(r.rank, |x| x.rank);
    r.draw_foe_styled(l, st);
}

#[test]
fn gauntlet_computer_teams_are_allowed_pairs() {
    for (l, st) in cases() {
        for seed in 0..120u64 {
            let start = seed as usize % l.len();
            let mut runs = [Run::doubles(&l, start, None, None, 3, seed), Run::team(&l, start, (seed as usize % CHARS, 0), 3, seed)];
            for r in &mut runs {
                r.draw_foe_styled(&l, &st);
                for m in 0..12 {
                    let pair = r.pair.clone().expect("a computer pair");
                    let (a, b) = (st.of(&r.foe.0), st.of(&pair.0));
                    assert!(team_allowed(a, b), "seed {seed} match {m}: {:?} {a:?} + {:?} {b:?}", r.foe, pair);
                    assert_ne!(r.foe.0, pair.0, "seed {seed} match {m}: two characters");
                    next(r, &l, &st);
                }
            }
        }
    }
}

#[test]
fn singles_and_unstyled_draws_unchanged() {
    // a singles run draws as before; with no styles read, a doubles run draws its pair as before too
    let l = ladder_of(&ranks(), true);
    for seed in 0..50 {
        let mut a = Run::new(&l, 1, Some(Char::Disc(0)), 3, seed);
        let b = a.clone();
        a.draw_foe_styled(&l, &TeamStyles { disc: vec![2; CHARS], mods: Vec::new() });
        assert_eq!(a.foe, b.foe);
        let mut c = Run::doubles(&l, 1, None, None, 3, seed);
        let d = c.clone();
        c.draw_foe_styled(&l, &TeamStyles::default());
        assert_eq!((c.foe, c.pair), (d.foe, d.pair));
    }
    assert_eq!(TeamStyles::default().of(&Char::Mod("x".into())), TeamStyle::AllRound);
}
