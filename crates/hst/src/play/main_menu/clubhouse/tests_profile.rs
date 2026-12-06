//! F88: home's name chip (left of Settings) and its Profile pop-up: the chip asks for a name while it's the default
//! one, its Name row opens the same name keys as Settings, Relay steps, More online settings
//! opens Settings › Online & Mods.

use super::*;

fn press(f: fn(&mut Press)) -> Press {
    let mut k = Press::default();
    f(&mut k);
    k
}

/// Home on the name chip, the online name `name`.
fn home(name: &str) -> Menu {
    let cfg = crate::net::Online { name: name.into(), ..Default::default() };
    let net = super::super::online::View { cfg: Some(cfg), ..Default::default() };
    let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], net, ..Menu::default() };
    m.sel = m.main_at(Row::Profile);
    m
}

fn ok(m: &mut Menu) -> Vec<Effect> {
    m.step(Dev::Keys, press(|k| k.ok = true))
}

/// The chip is a pill on the top bar just left of Settings, clear of the Online toggle, at every shape of window;
/// it reads Set your name (the ask, gold) while the name is the default one or not read yet, else the name.
#[test]
fn profile_chip_left_of_settings_and_its_words() {
    for aspect in [16.0 / 9.0, 4.0 / 3.0, 844.0 / 390.0, 390.0 / 844.0] {
        let mut m = home("Player");
        m.grid = super::super::Grid::fit_at(aspect, 1.0);
        let rows = m.main_rows();
        let lay = lay(m.club_view(), &rows);
        let at = |r: Row| lay.pills.iter().find(|p| rows[p.0] == r).map(|p| p.1).unwrap();
        let (chip, set) = (at(Row::Profile), at(Row::Settings));
        assert!(chip[0] + chip[2] <= set[0] + 0.01 && (chip[1] - set[1]).abs() < 0.01, "{aspect}: {chip:?} {set:?}");
        assert!(chip[2] > 0.0 && chip[2] / chip[3] > 2.0, "{aspect}: squeezed alike, not stretched: {chip:?}");
        let t = lay.toggle;
        assert!(chip[0] >= t[0] + t[2] || chip[1] >= t[1] + t[3], "{aspect}: over the toggle {chip:?} {t:?}");
    }
    assert_eq!(profile::chip_words(&home("Player")), ("Set your name".into(), true));
    assert_eq!(profile::chip_words(&home("  ")), ("Set your name".into(), true));
    assert_eq!(profile::chip_words(&Menu::default()), ("Set your name".into(), true), "not read yet");
    assert_eq!(profile::chip_words(&home("ROBIN")), ("ROBIN".into(), false));
}

/// ✕ on the chip: the Profile pop-up on Name; ✕ there opens the name keys Settings uses, with the
/// name in them; Save writes it to online.txt and comes back to the pop-up, the chip showing it. ○ closes the pop-up.
#[test]
fn profile_name_row_edits_the_online_name() {
    let mut m = home("Player");
    ok(&mut m);
    assert_eq!((m.screen, m.club.profile), (Screen::Main, Some(0)));
    assert!(m.club_legend_has("Edit"));
    // Start (Settings from home) waits while it's up
    m.step(Dev::Keys, press(|k| k.name = true));
    assert_eq!((m.screen, m.club.profile), (Screen::Main, Some(0)));
    assert!(!m.start_opens_settings());
    ok(&mut m);
    assert_eq!((m.screen, m.net.naming, m.net.url), (Screen::Code, true, false));
    assert_eq!((m.names.from_home, m.net.entry.as_str()), (true, "PLAYER"));
    assert_eq!(m.under_keys().screen, Screen::Main, "drawn over home");
    m.net.entry = "SUNNY".into();
    m.sel = super::super::osk::DONE;
    let out = ok(&mut m);
    assert!(out.contains(&Effect::Online(super::super::online::Fx::SaveCfg)), "{out:?}");
    assert_eq!((m.screen, m.club.profile, m.names.from_home), (Screen::Main, Some(0), false));
    assert_eq!(m.main_rows()[m.sel], Row::Profile);
    assert_eq!(profile::chip_words(&m), ("SUNNY".into(), false));
    m.step(Dev::Keys, press(|k| k.back = true));
    assert_eq!((m.screen, m.club.profile), (Screen::Main, None));
    // ○ out of the keys leaves the name as it was, back on the pop-up
    ok(&mut m);
    ok(&mut m);
    m.step(Dev::Keys, press(|k| k.back = true));
    assert_eq!((m.screen, m.club.profile, m.net.cfg.as_ref().unwrap().name.as_str()), (Screen::Main, Some(0), "SUNNY"));
}

/// Relay steps with ◀ ▶ (and ✕) as on Settings, saved; More online settings opens Settings › Online & Mods.
#[test]
fn profile_relay_and_more_settings() {
    let mut m = home("ROBIN");
    ok(&mut m);
    m.step(Dev::Keys, press(|k| k.down = true));
    assert_eq!(m.club.profile, Some(1));
    let was = m.net.cfg.as_ref().unwrap().relay.clone();
    let out = m.step(Dev::Keys, press(|k| k.right = true));
    assert_ne!(m.net.cfg.as_ref().unwrap().relay, was);
    assert!(out.contains(&Effect::Online(super::super::online::Fx::SaveCfg)), "{out:?}");
    m.step(Dev::Keys, press(|k| k.left = true));
    assert_eq!(m.net.cfg.as_ref().unwrap().relay, was);
    m.step(Dev::Keys, press(|k| k.down = true));
    ok(&mut m);
    assert_eq!((m.screen, m.club.profile), (Screen::ModSettings, None));
}

impl Menu {
    fn club_legend_has(&self, w: &str) -> bool {
        self.profile_legend().is_some_and(|v| v.iter().any(|&(_, x)| x == w))
    }
}
