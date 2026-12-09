//! F88: home's name chip (left of Settings) and its Profile pop-up: the chip asks for a name while it's the default
//! one, its Name row opens the same name keys as Settings, More online settings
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
    // the background stays home: no slide in (the slide runs only when the page changes)
    use super::super::slide::Page;
    assert_eq!(Page::of(&m), Page { screen: Screen::Main, saved: false }, "no slide over home");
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

/// The pop-up has no Relay row (user 2026-12-06): Name, Account code (F113), then More online settings, which opens
/// Settings › Online & Mods; ◀ ▶ there change nothing.
#[test]
fn profile_more_settings_no_relay() {
    let mut m = home("ROBIN");
    ok(&mut m);
    m.step(Dev::Keys, press(|k| k.down = true));
    m.step(Dev::Keys, press(|k| k.down = true));
    assert_eq!(m.club.profile, Some(2));
    let was = m.net.cfg.clone();
    m.step(Dev::Keys, press(|k| k.right = true));
    assert_eq!((m.net.cfg.clone(), m.club.profile), (was, Some(2)));
    ok(&mut m);
    assert_eq!((m.screen, m.club.profile), (Screen::ModSettings, None));
}

impl Menu {
    fn club_legend_has(&self, w: &str) -> bool {
        self.profile_legend().is_some_and(|v| v.iter().any(|&(_, x)| x == w))
    }
}

/// A tap (or a click) from `dev` at the middle of the hit drawn for `act` on `m`, as `pointer` sends it.
fn tap_on(m: &mut Menu, dev: Dev, act: pointer::Act) -> Vec<Effect> {
    let hits = super::super::pointer::tests::hits(m).0;
    let h = hits.iter().rev().find(|h| h.act == act).unwrap_or_else(|| panic!("no {act:?} drawn"));
    let p = bevy::math::Vec2::new((h.rect[0] + h.rect[2] / 2.0) / 640.0, (h.rect[1] + h.rect[3] / 2.0) / 448.0);
    let a = pointer::hit_at(&hits, p, 4.0 / 3.0, 1.0, 12.0).expect("the tap lands on something");
    assert_eq!(a, act, "the tap lands on what's drawn on top");
    m.point(dev, a, true)
}

/// B981: choosing Name on the Profile pop-up opens the name keys and leaves them open, by ✕ and by a tap alike (the
/// chip and the Name row both tapped), whether the keyboard or a controller (a Steam Deck's) leads the menu, seated or not.
#[test]
fn profile_name_row_opens_the_keys_by_tap_and_ok() {
    let pad = Dev::Pad(bevy::prelude::Entity::PLACEHOLDER);
    for (lead, seat) in [(Dev::Keys, Some(Dev::Keys)), (Dev::Keys, None), (pad, Some(pad)), (pad, None)] {
        let fresh = || {
            let mut m = home("Player");
            (m.p1, m.seats) = (Some(lead), [seat, None, None, None]);
            m
        };
        // ✕ on the chip, ✕ on Name
        let mut m = fresh();
        m.step(lead, press(|k| k.ok = true));
        m.step(lead, press(|k| k.ok = true));
        assert_eq!((m.screen, m.net.naming, m.names.from_home), (Screen::Code, true, true), "{lead:?} {seat:?}: ✕ on Name");
        let mut out = Vec::new();
        m.profile_due(&mut out);
        m.club_return();
        assert_eq!((m.screen, m.net.naming), (Screen::Code, true), "{lead:?} {seat:?}: still open a frame on");
        // a tap on the chip, then on Name (a tap is the lead device's, `pointer::device`)
        let mut m = fresh();
        let chip = pointer::Act::Row(m.main_at(Row::Profile), pointer::OK);
        tap_on(&mut m, lead, chip);
        assert_eq!(m.club.profile, Some(0), "{lead:?} {seat:?}: the chip's tap opens the pop-up");
        tap_on(&mut m, lead, pointer::Act::Row(0, pointer::OK));
        assert_eq!((m.screen, m.net.naming, m.names.from_home), (Screen::Code, true, true), "{lead:?} {seat:?}: a tap on Name");
        m.profile_due(&mut out);
        m.club_return();
        assert_eq!((m.screen, m.net.naming), (Screen::Code, true), "{lead:?} {seat:?}: still open a frame on");
        // drawn over home, the pop-up down under them (it comes back when they close)
        assert_eq!((m.under_keys().screen, m.under_keys().club.profile), (Screen::Main, None), "{lead:?} {seat:?}");
    }
}

/// B981: the live menu, frame by frame as `step_sys` runs it: the pointer system turns a finger's down and up into
/// acts, the menu plays them, then the Clubhouse's per-frame work (a tile's squash firing, `club_return`). A tap on the
/// chip opens the pop-up, a tap on Name opens the name keys, and they stay open frames later.
#[test]
fn profile_name_row_live_taps() {
    use bevy::input::touch::{TouchInput, TouchPhase};
    use bevy::prelude::*;
    use bevy::window::PrimaryWindow;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.init_resource::<pointer::Pending>().init_resource::<pointer::Hits>().add_systems(Update, pointer::pointer);
    // T150: the whole window at 100%, whatever Menu Size the tests beside this one leave in force
    app.insert_resource(pointer::PinnedView(1.0));
    let win = app.world_mut().spawn((Window { resolution: (640, 480).into(), ..default() }, PrimaryWindow)).id();
    let mut m = home("Player");
    m.club.live = true;
    let frame = |app: &mut App, m: &mut Menu, touch: Option<(TouchPhase, pointer::Act)>| {
        let (h, outside) = super::super::pointer::tests::hits(m);
        if let Some((phase, act)) = touch {
            let r = h.iter().rev().find(|x| x.act == act).unwrap_or_else(|| panic!("no {act:?}")).rect;
            let p = Vec2::new(r[0] + r[2] / 2.0, (r[1] + r[3] / 2.0) * 480.0 / 448.0);
            app.world_mut().write_message(TouchInput { phase, position: p, window: win, force: None, id: 1 });
        }
        app.insert_resource(pointer::Hits(h, outside));
        app.insert_resource(super::super::Menu::clone(m));
        app.update();
        let dev = pointer::device(m, &[]);
        for (a, tap) in std::mem::take(&mut app.world_mut().resource_mut::<pointer::Pending>().0) {
            m.point(dev, a, tap);
        }
        if let Some((d, k)) = m.club_due(1.0 / 60.0) {
            m.step(d, k);
        }
        m.club_return();
        let mut out = Vec::new();
        m.profile_due(&mut out);
    };
    (0..3).for_each(|_| frame(&mut app, &mut m, None));
    let chip = pointer::Act::Row(m.main_at(Row::Profile), pointer::OK);
    frame(&mut app, &mut m, Some((TouchPhase::Started, chip)));
    frame(&mut app, &mut m, Some((TouchPhase::Ended, chip)));
    (0..30).for_each(|_| frame(&mut app, &mut m, None));
    assert_eq!((m.screen, m.club.profile), (Screen::Main, Some(0)), "the chip's tap opens the pop-up");
    let name = pointer::Act::Row(0, pointer::OK);
    frame(&mut app, &mut m, Some((TouchPhase::Started, name)));
    frame(&mut app, &mut m, Some((TouchPhase::Ended, name)));
    (0..30).for_each(|_| frame(&mut app, &mut m, None));
    assert_eq!((m.screen, m.net.naming, m.names.from_home), (Screen::Code, true, true), "a tap on Name opens the keys");
}


/// B981: a mouse click through the pointer system, frame by frame as in `profile_name_row_live_taps`: a click on the
/// chip opens the pop-up, a click on Name the name keys, still open frames later.
#[test]
fn profile_name_row_live_clicks() {
    use bevy::prelude::*;
    use bevy::window::PrimaryWindow;
    let _one = super::super::pointer::tests::MOUSE_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.init_resource::<pointer::Pending>().init_resource::<pointer::Hits>().add_systems(Update, pointer::pointer);
    // T150: the whole window at 100%, whatever Menu Size the tests beside this one leave in force
    app.insert_resource(pointer::PinnedView(1.0));
    // the mouse counts 0.6 s after the last touch: past that from the first frame
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(250)));
    (0..4).for_each(|_| app.update());
    let win = app.world_mut().spawn((Window { resolution: (640, 480).into(), ..default() }, PrimaryWindow)).id();
    let mut m = home("Player");
    m.club.live = true;
    let frame = |app: &mut App, m: &mut Menu, click: Option<pointer::Act>| {
        let (h, outside) = super::super::pointer::tests::hits(m);
        use bevy::input::{ButtonState, mouse::MouseButtonInput};
        if app.world().resource::<ButtonInput<MouseButton>>().pressed(MouseButton::Left) {
            app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Released, window: win });
        }
        if let Some(act) = click {
            let r = h.iter().rev().find(|x| x.act == act).unwrap_or_else(|| panic!("no {act:?}")).rect;
            let p = Vec2::new(r[0] + r[2] / 2.0, (r[1] + r[3] / 2.0) * 480.0 / 448.0);
            app.world_mut().get_mut::<Window>(win).unwrap().set_cursor_position(Some(p));
            app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window: win });
        }
        app.insert_resource(pointer::Hits(h, outside));
        app.insert_resource(super::super::Menu::clone(m));
        app.update();
        let dev = pointer::device(m, &[]);
        for (a, tap) in std::mem::take(&mut app.world_mut().resource_mut::<pointer::Pending>().0) {
            m.point(dev, a, tap);
        }
        if let Some((d, k)) = m.club_due(1.0 / 60.0) {
            m.step(d, k);
        }
        m.club_return();
        let mut out = Vec::new();
        m.profile_due(&mut out);
    };
    let chip = pointer::Act::Row(m.main_at(Row::Profile), pointer::OK);
    frame(&mut app, &mut m, Some(chip));
    (0..30).for_each(|_| frame(&mut app, &mut m, None));
    assert_eq!((m.screen, m.club.profile), (Screen::Main, Some(0)), "the chip's click opens the pop-up");
    frame(&mut app, &mut m, Some(pointer::Act::Row(0, pointer::OK)));
    (0..30).for_each(|_| frame(&mut app, &mut m, None));
    assert_eq!((m.screen, m.net.naming, m.names.from_home), (Screen::Code, true, true), "a click on Name opens the keys");
}

/// In a lobby (or a match's setup) the name can't change: ✕ on Name only says no (the pop-up's line says why), and
/// the pop-up stays up. By design, not B981's fault.
#[test]
fn profile_name_row_locked_in_a_lobby() {
    let mut m = home("Player");
    ok(&mut m);
    m.net.go = Some(super::super::online::Go::Host);
    let out = ok(&mut m);
    assert_eq!((m.screen, m.club.profile, m.net.naming), (Screen::Main, Some(0), false));
    assert_eq!(out, [Effect::Sound(1)]);
}

/// F122: with no account the Profile pop-up shows the make-an-account ribbon over its rows, growing the box upward:
/// the rows stay where they are either way, so a tap lands on the same row whether an account was just made or not.
#[test]
fn profile_rows_stay_put_under_the_ribbon() {
    let _one = super::tests_account::ACCOUNT_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = home("ROBIN");
    ok(&mut m);
    let rows = |m: &Menu| -> Vec<[f32; 4]> {
        let (h, _) = super::super::pointer::tests::hits(m);
        (0..3).map(|i| h.iter().rev().find(|x| x.act == pointer::Act::Row(i, pointer::OK)).expect("a row").rect).collect()
    };
    crate::net::account::forget();
    let without = rows(&m);
    crate::net::account::make();
    assert_eq!(rows(&m), without);
    // the Account pop-up's code card has a Copy button of its own (the Copy code row's choice)
    m.step(Dev::Keys, press(|k| k.down = true));
    ok(&mut m);
    let (h, _) = super::super::pointer::tests::hits(&m);
    let copies: Vec<_> = h.iter().filter(|x| x.act == pointer::Act::Row(0, pointer::OK)).map(|x| x.rect).collect();
    assert_eq!(copies.len(), 2, "the card's Copy and the Copy code row (the pop-ups under it take no taps): {copies:?}");
    assert!(copies.iter().any(|r| r[2] < 80.0), "a small Copy button in the card: {copies:?}");
    crate::net::account::forget();
}
