//! B832a: Quit on the Ladder and the tournament's Standings, and the Gauntlet's quit pop-up.

use super::tests::ranks;
use super::*;

fn press(f: impl FnOnce(&mut Press)) -> Press {
    let mut p = Press::default();
    f(&mut p);
    p
}

fn back_label(v: &[(super::super::legend::Act, &'static str)]) -> Option<&'static str> {
    v.iter().find(|l| l.0 == super::super::legend::Act::Back).map(|l| l.1)
}

/// The Back legend says Quit on the Ladder and on the Standings (a computer match played out too).
#[test]
fn quit_legends_on_the_ladder_and_the_standings() {
    set_ranks(&ranks());
    let mut m = Menu::default();
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    m.gauntlet_begin(&mut out);
    assert_eq!(m.gauntlet.page, Page::Ladder);
    assert_eq!(back_label(&m.gauntlet_legend()), Some("Quit"));
    m.gauntlet.quit = Some(0);
    assert_eq!(back_label(&m.gauntlet_legend()), Some("Cancel"));
    m.tour.page = super::super::tour::Page::Standings;
    assert_eq!(back_label(&m.tour_legend()), Some("Quit"));
}

/// Quit on the Ladder asks first; Cancel (or Back) stays, Save and Quit keeps the run, Quit without Saving ends it
/// and deletes its save (the save writes no run over the kept one, so the main menu's card no longer lists it). The
/// save is checked through `kept` (what `save` writes): the kept text is shared by every test that opens the Gauntlet.
#[test]
fn gauntlet_quit_without_saving_removes_the_save() {
    set_ranks(&ranks());
    let (back, ok, down) = (press(|p| p.back = true), press(|p| p.ok = true), press(|p| p.down = true));
    let mut m = Menu::default();
    let mut out = Vec::new();
    m.gauntlet_open(&mut out);
    m.gauntlet_begin(&mut out);
    m.screen = Screen::Gauntlet;
    let old = Saved { run: m.gauntlet.run.clone(), ..Default::default() };
    assert!(old.run.is_some());
    // Back: the pop-up; Back again (Cancel) puts it away on the Ladder
    m.step(Dev::Keys, back);
    assert_eq!((m.screen, m.gauntlet.quit), (Screen::Gauntlet, Some(0)));
    m.step(Dev::Keys, back);
    assert_eq!((m.screen, m.gauntlet.page, m.gauntlet.quit), (Screen::Gauntlet, Page::Ladder, None));
    // Cancel chosen: the same
    m.step(Dev::Keys, back);
    m.step(Dev::Keys, down);
    m.step(Dev::Keys, down);
    assert_eq!(m.gauntlet.quit, Some(2));
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.gauntlet.quit), (Screen::Gauntlet, None));
    // Save and Quit: home, the run kept
    m.step(Dev::Keys, back);
    let out = m.step(Dev::Keys, ok);
    assert!(!out.contains(&Effect::GauntletSave));
    assert_eq!((m.screen, m.sel), (Screen::Main, m.main_at(home::Row::Gauntlet)));
    assert!(m.gauntlet.run.is_some() && kept(&m, old.clone()).run == old.run);
    // Quit without Saving: home, the run and its save gone
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Ladder));
    m.step(Dev::Keys, back);
    m.step(Dev::Keys, down);
    let out = m.step(Dev::Keys, ok);
    assert!(out.contains(&Effect::GauntletSave), "{out:?}");
    assert_eq!(m.screen, Screen::Main);
    let written = kept(&m, old);
    assert!(m.gauntlet.run.is_none() && written.run.is_none() && written.doubles_run.is_none());
    // Gauntlet now opens on Setup
    m.step(Dev::Keys, ok);
    assert_eq!((m.screen, m.gauntlet.page), (Screen::Gauntlet, Page::Setup));
}
