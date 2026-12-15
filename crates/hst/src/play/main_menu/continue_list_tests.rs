//! B931: the Continue tile always opens the Continue screen (the list of saved matches), whatever the save count and
//! whether Online is on; picking a save there goes on as before.
use super::tests::{head, with_saves};
use super::*;
use crate::play::main_menu::clubhouse::Party;
use crate::play::main_menu::home::Row;

fn ok() -> Press {
    Press { ok: true, ..Default::default() }
}

/// An online save with its lobby kept (the reported case: a 'Continue' lobby, 'Unfinished match'), on disc in `dir`.
fn online_save(dir: &std::path::Path) -> Card {
    let mut h = head(Mode::Online, 999);
    let mut room = crate::net::Room { doubles: false, seats: vec![None, None], ..Default::default() };
    room.ids.insert("g1".into(), "id-g".into());
    h.setup.lobby = Some(crate::play::save_game::Lobby::of(&room));
    let path = crate::play::save_game::Saves::new(dir).write(&crate::play::save_game::MatchSave { head: h.clone(), state: vec![1, 2, 3] }).unwrap();
    Card { path, head: h, refusal: None }
}

/// The menu with `n` saves, the first the online one, Online switched `party`, the Continue tile chosen.
fn menu(n: usize, party: Party, dir: &std::path::Path) -> Menu {
    let mut m = with_saves(n);
    m.saved.list[0] = online_save(dir);
    if m.party() != party {
        m.sel = m.main_at(Row::Local);
        let mut out = vec![];
        m.club_step(Dev::Keys, Press { next: true, ..Default::default() }, &mut out);
    }
    assert_eq!(m.party(), party);
    m.sel = m.main_at(Row::Continue);
    m
}

#[test]
fn continue_opens_the_list_first() {
    let _saved = super::tests::hosted_save_lock();
    let dir = std::env::temp_dir().join(format!("hst-continue-list-{}", std::process::id()));
    for n in [1, 3] {
        for party in [Party::Solo, Party::Online] {
            let mut m = menu(n, party, &dir);
            let mut out = vec![];
            m.main_step(Dev::Keys, ok(), &mut out);
            assert!(m.saved.open, "{n} saves, {party:?}: the Continue list, not {:?}", m.screen);
            assert_eq!((m.screen, m.sel, out.contains(&Effect::Launch)), (Screen::Main, 0, false), "{n} saves, {party:?}");
        }
    }
    // only a saved tournament, or only the last match played: the list too
    let mut m = with_saves(0);
    m.saved.cup = Some(sample_cup());
    m.continue_chosen(Dev::Keys, &mut vec![]);
    assert!(m.saved.open && m.screen == Screen::Main);
    // picking the save there goes on as before: the online one hosts its lobby
    let mut m = menu(1, Party::Online, &dir);
    let mut out = vec![];
    m.main_step(Dev::Keys, ok(), &mut out);
    m.continue_step(Dev::Keys, ok(), &mut out);
    *crate::play::netplay::SAVED.lock().unwrap() = None;
    assert_eq!((m.screen, m.saved.open), (Screen::Lobby, false));
    // a local one starts its match (unreadable here, so its card says why)
    let mut m = with_saves(1);
    m.sel = m.main_at(Row::Continue);
    m.main_step(Dev::Keys, ok(), &mut out);
    assert!(m.saved.open);
    m.continue_step(Dev::Keys, ok(), &mut out);
    assert_eq!(m.saved.list[0].refusal.as_deref(), Some("Can't read it"));
    let _ = std::fs::remove_dir_all(&dir);
}

fn text() -> Text {
    Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() }
}

/// B1070: a save's card wears the costumes its players picked: a save with outfits [2, 1] draws those costumes' faces
/// and asks `previews.rs` to bake and read them, not each character's first.
#[test]
fn faces_wear_the_saved_outfits() {
    let mut m = with_saves(1);
    m.saved.open = true;
    let plain = super::match_card::of_save(&m, &text(), &m.saved.list[0]);
    m.saved.list[0].head.setup.outfits = vec![2, 1];
    let worn = super::match_card::of_save(&m, &text(), &m.saved.list[0]);
    assert_ne!(plain.score, worn.score, "the card's faces follow the saved outfits");
    let faces: Vec<(Who, usize)> = worn.score.unwrap().players.into_iter().map(|p| p.0).collect();
    assert_eq!(faces, [(Who::Disc(6), 2), (Who::Disc(11), 1)]);
    assert_eq!(m.save_picks(), [(Who::Disc(6), 2), (Who::Disc(11), 1)]);
    // previews bakes and reads those costumes while the screen is up
    assert_eq!(crate::play::main_menu::previews::worn_keys(&m), [(Who::Disc(6), 2), (Who::Disc(11), 1)]);
    // costume 0 is the plain face, read as before
    m.saved.list[0].head.setup.outfits = vec![0, 1];
    assert_eq!(crate::play::main_menu::previews::worn_keys(&m), [(Who::Disc(11), 1)]);
}
