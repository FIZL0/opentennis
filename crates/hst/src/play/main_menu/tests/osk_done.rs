//! Menu tests: the on-screen keyboard's Done key and Start (B802).
use super::*;

/// A pad's Start: ✕ and the name press at once, as `step_sys` reads it.
fn start() -> Press {
    Press { ok: true, name: true, ..Press::default() }
}

/// The Online menu's name popup, "ANN" typed on the keys, the cursor left on N.
fn naming() -> Menu {
    let mut m = Menu { screen: Screen::Code, ..Menu::default() };
    m.net.naming = true;
    m.net.cfg = Some(Default::default());
    m.net.entry.clear();
    for at in [20, 35, 35] {
        m.sel = at;
        m.step(Dev::Keys, pointer::OK);
    }
    assert_eq!(m.net.entry, "ANN");
    m
}

/// Start from a letter key and ✕ on the Done key (Save) both keep the typed name and close the keyboard; Start doesn't
/// type the key under the cursor.
#[test]
fn start_and_done_key_accept() {
    let mut m = naming();
    let did = m.step(Dev::Keys, start());
    assert_eq!(m.screen, Screen::ModSettings, "Start closes the keyboard");
    assert_eq!(m.net.cfg.as_ref().unwrap().name, "ANN", "Start keeps the text as typed");
    assert!(did.contains(&Effect::Sound(2)));

    let mut m = naming();
    m.sel = osk::DONE;
    m.step(Dev::Keys, pointer::OK);
    assert_eq!(m.screen, Screen::ModSettings, "the Done key closes the keyboard");
    assert_eq!(m.net.cfg.as_ref().unwrap().name, "ANN");

    // a blank name: Start does nothing but the refusal sound, the keyboard stays
    let mut m = naming();
    m.net.entry.clear();
    let did = m.step(Dev::Keys, start());
    assert_eq!(m.screen, Screen::Code);
    assert_eq!(did.last(), Some(&Effect::Sound(1)));
}

/// The tournament's player names: Start on any key is Next name, as the Done key: the name goes in, the next is blank.
#[test]
fn start_takes_the_tournament_name() {
    for (sel, k) in [(osk::START, start()), (osk::DONE, pointer::OK)] {
        let mut m = Menu::default();
        super::tour::sample(&mut m, "tour-keys");
        m.screen = Screen::Tournament;
        m.sel = sel;
        m.step(Dev::Keys, k);
        assert!(m.tour.entry.entrants.iter().any(|e| e.name == "Mo"), "{sel}");
        assert_eq!(m.tour.typing.as_ref().map(|t| t.1.as_str()), Some(""), "{sel}: the next name's keys");
    }
}

/// The legend shows Start Done on every key, but not on the Done key while the text can't be taken (Start does
/// nothing there).
#[test]
fn legend_start_done() {
    use super::legend::Act as L;
    for done in [Some("Save"), None] {
        assert!(osk::legend(osk::START, done).contains(&(L::Go, "Done")));
    }
    assert!(osk::legend(osk::DONE, Some("Save")).contains(&(L::Go, "Done")));
    assert!(!osk::legend(osk::DONE, None).iter().any(|a| a.0 == L::Go));
}

/// Join by Code: Start from a letter joins the typed code, as Join (the Done key) does; a short code isn't joined.
#[test]
fn start_joins_the_code() {
    for (sel, k) in [(osk::START, start()), (osk::DONE, pointer::OK)] {
        let mut m = Menu { screen: Screen::Code, ..Menu::default() };
        m.net.entry = "AB23".into();
        m.sel = sel;
        m.step(Dev::Keys, k);
        assert_eq!((m.net.paste.as_str(), m.net.go), ("AB23", Some(online::Go::Code)), "{sel}");
    }
    let mut m = Menu { screen: Screen::Code, ..Menu::default() };
    m.net.entry = "AB".into();
    m.step(Dev::Keys, start());
    assert_eq!((m.screen, m.net.go), (Screen::Code, None));
}

/// A click or tap on the Done key (its hit, as `osk::draw` lays it) takes the typed name and closes the keyboard;
/// hovering it only puts the cursor there.
#[test]
fn click_on_done() {
    let mut m = naming();
    m.point(Dev::Keys, pointer::Act::Row(osk::DONE, pointer::OK), false);
    assert_eq!((m.screen, m.sel), (Screen::Code, osk::DONE), "hover");
    m.point(Dev::Keys, pointer::Act::Row(osk::DONE, pointer::OK), true);
    assert_eq!(m.screen, Screen::ModSettings, "click");
    assert_eq!(m.net.cfg.as_ref().unwrap().name, "ANN");
}
