//! F29: Mod opponents on the Setup page: on, a run meets mod characters at the rungs their AI skill fits; off, disc
//! characters only; the run keeps the choice.

use super::*;

use super::tests::ranks;
use super::tests_mods::menu_with_mods;

/// Every computer player a run from the bottom meets, won through to the top (`seed`'s draws).
fn met(m: &mut Menu, seed: u64) -> Vec<(u8, (Char, usize))> {
    let mut out = Vec::new();
    m.gauntlet.run = None;
    m.gauntlet_begin(&mut out);
    let l = m.gauntlet_ladder();
    let r = m.gauntlet.run.as_mut().unwrap();
    r.seed = seed;
    r.draw_foe(&l);
    let mut v = Vec::new();
    for _ in 0..l.len() {
        v.push((r.rank, r.foe.clone()));
        r.won(&l, [4, 1]);
    }
    v
}

#[test]
fn gauntlet_mod_opponents_on_meet_mods_at_their_skill() {
    let mut m = menu_with_mods();
    m.gauntlet.rules.mods = false;
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    // the Setup strip's Mod opponents cell: off at first, ✕ turns it on
    let at = m.gauntlet_setup_rows().iter().position(|r| r.0 == SetupRow::Mods).expect("cell with a mod installed");
    m.sel = at;
    m.step(Dev::Keys, Press { ok: true, ..default() });
    assert!(m.gauntlet.rules.mods);
    let mut seen = 0;
    for seed in 0..40 {
        for (rank, (c, k)) in met(&mut m, seed) {
            if let Char::Mod(id) = &c {
                assert_eq!(id, "hst_m", "no joke characters or costume packs");
                // the rung its AI row and costume rank it at: harder each win as a disc character's would be
                assert_eq!(rank, super::super::com_rank(&ranks(), 3, k, false) as u8, "costume {k}");
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "a run with Mod opponents on meets a mod character");
    // the run keeps it, saved and read back
    let r = m.gauntlet.run.clone().unwrap();
    assert!(r.rules.mods);
    let back: Run = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
    assert!(back.rules.mods);
}

#[test]
fn gauntlet_mod_opponents_off_meets_disc_characters_only() {
    let mut m = menu_with_mods();
    m.gauntlet.rules.mods = false;
    for seed in 0..40 {
        assert!(met(&mut m, seed).iter().all(|(_, (c, _))| matches!(c, Char::Disc(_))), "seed {seed}");
    }
    // a run under way keeps its own choice, whatever the Setup page has now
    m.gauntlet.rules.mods = true;
    assert!(m.gauntlet_ladder().iter().all(|r| r.picks.iter().all(|p| matches!(p.0, Char::Disc(_)))));
    // no mod character installed: no cell
    let mut m = Menu::default();
    set_ranks(&ranks());
    assert!(m.gauntlet_setup_rows().iter().all(|r| r.0 != SetupRow::Mods));
    m.gauntlet.rules.mods = true;
    assert!(m.gauntlet_mod_foes().is_empty());
}

#[test]
fn gauntlet_runs_saved_before_mod_opponents_keep_meeting_mods() {
    // a run kept before the choice (no rules, or rules without it) met mod characters: it still does
    let old = r#"{"seed":1,"start":3,"rank":4,"you":[3,0],"foe":[4,1],"games":4,"beaten":[]}"#;
    assert!(serde_json::from_str::<Run>(old).unwrap().rules.mods);
    let f28 = r#"{"seed":1,"start":3,"rank":4,"you":[3,0],"foe":[4,1],"games":4,"beaten":[],"rules":{"sets":1}}"#;
    assert!(serde_json::from_str::<Run>(f28).unwrap().rules.mods);
    // a new run with it off (or on) reads back as it was
    for mods in [false, true] {
        let mut r: Run = serde_json::from_str(old).unwrap();
        r.rules = RunRules { mods, ..default() };
        let back: Run = serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
        assert_eq!(back.rules.mods, mods);
    }
    // the Setup page starts with it off
    assert!(!Menu::default().gauntlet.rules.mods);
}
