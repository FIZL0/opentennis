//! The menu's own tests, by area (`tests/`); shared helpers live here.
use super::*;
use Effect::*;

mod online_store;
mod look_settings;
mod com_picks;
mod setup_pickers;
mod devices;
mod layout;
mod roster_mods;
mod hands_pads;
mod osk_done;
mod tour_setup;
mod tour_teams;
mod tour_roster;
mod carry_select;
mod card_remove;
mod remove_square;
mod com_join;
mod carry_picks;
mod release_setup;

fn press(f: impl FnOnce(&mut Press) -> &mut bool) -> Press {
    let mut p = Press::default();
    *f(&mut p) = true;
    p
}

fn fake_mod(donor: usize) -> crate::mods::Mod {
    crate::mods::Mod {
        dir: "mods/x".into(),
        id: "x".into(),
        name: "x".into(),
        source: String::new(),
        costumes: vec![],
        donor,
        hand: 1.0,
        base: donor,
        overrides: vec![],
        ai_row: donor,
        texture_face: false,
        no_face: false,
        voice: "voice/".into(),
        motions: None,
        costume_of: None,
        skeleton: None,
        emotes: None, voice_takes: None,
        upscale: true,
        build: Default::default(),
    }
}

/// B216: 2P a computer player 1P picks for (as an online lobby's), not an open seat's automatic pick.
fn add_com(m: &mut Menu) {
    if m.screen == Screen::Mode {
        m.step(Dev::Keys, press(|p| &mut p.ok)); // F8: Singles on Local's mode list
    }
    assert_eq!(m.screen, Screen::Chars);
    m.bots[1] = true;
}

/// B828a: `dev` adds a computer player on the first open card (as ✕ up on it does) and picks for it.
fn add_next_com(m: &mut Menu, dev: Dev) {
    let q = (0..m.players()).find(|&q| m.add_com_slot(q)).expect("an open card");
    m.add_com_at(q, dev, &mut Vec::new());
}

fn hits_chars(m: &Menu) -> Vec<pointer::Act> {
    pointer::tests::hits(m).0.into_iter().map(|h| h.act).collect()
}
