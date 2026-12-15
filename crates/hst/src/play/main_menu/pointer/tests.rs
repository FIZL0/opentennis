use super::super::{Bindings, Text, drawn};
use super::*;
use super::system::splash_middle;

/// A stand-in for the disc's words with `n` mods' grades, every glyph 16 wide (so words cost their quads).
pub(in crate::play::main_menu) fn text_with_mods(n: usize) -> Text {
    let glyphs = (' '..='~').chain("·…–—".chars()).map(|c| (c, (0.0, 0.0, 16.0))).collect();
    Text { msg: Vec::new(), glyphs, grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: vec![(0, [3; 5]); n] }
}

/// The screen's hits as drawn, and what a press outside them does.
pub(in crate::play::main_menu) fn hits(m: &Menu) -> (Vec<Hit>, Option<Act>) {
    let t = text_with_mods(m.mods.len());
    let d = drawn(m, &t, &Bindings::default(), &[], 0, 0.0);
    (d.hits, d.outside)
}

/// The act under the 640×448 point (x, y) on a 4:3 window.
pub(in crate::play::main_menu) fn act_at(m: &Menu, x: f32, y: f32) -> Option<Act> {
    hit_at(&hits(m).0, Vec2::new(x / 640.0, y / 448.0), 4.0 / 3.0, 1.0, SLOP)
}

/// A tap at (x, y), or outside: what `pointer` sends `step`.
fn tap(m: &mut Menu, x: f32, y: f32) -> Vec<Effect> {
    let (h, outside) = hits(m);
    let a = hit_at(&h, Vec2::new(x / 640.0, y / 448.0), 4.0 / 3.0, 1.0, SLOP_TOUCH).or(outside).unwrap_or_else(|| panic!("nothing at {x},{y} on {:?}", m.screen));
    m.point(Dev::Keys, a, true)
}

/// The middle of row `i`'s hit area (the main screen's tile or pill for it).
fn row_centre(m: &Menu, i: usize) -> (f32, f32) {
    let h = hits(m).0.into_iter().find(|h| matches!(h.act, Act::Row(r, _) if r == i)).unwrap_or_else(|| panic!("no row {i} on {:?}", m.screen));
    (h.rect[0] + h.rect[2] / 2.0, h.rect[1] + h.rect[3] / 2.0)
}

/// The task's test: main menu → character select → the match starting, by taps alone.
#[test]
fn taps_from_main_menu_to_match() {
    let mut m = Menu::default();
    let (x, y) = row_centre(&m, m.main_at(super::super::home::Row::Local));
    tap(&mut m, x, y); // Local: its mode list (F8)
    assert_eq!(m.screen, Screen::Mode);
    tap(&mut m, 320.0, 150.0); // Singles
    assert_eq!(m.screen, Screen::Chars);
    // F81: the mode pill over the roster is the Mode button: a tap opens the Mode menu, ○ leaves the roster as it was
    let (h, _) = hits(&m);
    let pill = h.iter().find(|h| h.act == Act::Press(super::super::mode_local::TAP)).expect("the Mode button").rect;
    tap(&mut m, pill[0] + pill[2] / 2.0, pill[1] + pill[3] / 2.0);
    assert!(m.mode_local.is_some(), "the Mode menu");
    m.step(Dev::Keys, Press { back: true, ..Press::default() });
    assert!(m.mode_local.is_none() && !m.doubles && m.screen == Screen::Chars);
    // a face (B296: roster cell 1 + its place in the disc grid, after the Random card) in 1P's column (B368): 1P
    // moves there and is ready; B828a: 2P stays an open slot, no computer pick asked
    let [x, y, w, h] = m.tile_rect(0, 6).unwrap();
    tap(&mut m, x + w / 2.0, y + h / 2.0);
    assert!(m.players[0].ready && m.players[0].cursor == 5);
    assert!(m.open(1) && !m.players[1].ready && m.screen == Screen::Chars);
    // the court picker (B450: a panel of cards over the players): a card hovers it, a tap off (the Start button)
    // puts it back, the hovered card again keeps it
    let centre = |[x, y, w, h]: [f32; 4]| (x + w / 2.0, y + h / 2.0);
    let (cx, cy) = centre(super::super::confirm::rects(&m)[1]);
    tap(&mut m, cx, cy); // Select Court (from the select: onto the strip)
    assert_eq!((m.screen, m.picking), (Screen::Confirm, Some(m.court)));
    let was = m.court;
    let card = |m: &Menu| centre(super::super::court_picker::shown(m)[3].2);
    let (px, py) = card(&m);
    tap(&mut m, px, py);
    assert_eq!(m.court, super::super::STRIP[2]);
    let (sx, sy) = centre(super::super::confirm::rects(&m)[0]);
    tap(&mut m, sx, sy); // off the panel
    assert_eq!((m.picking, m.court), (None, was));
    tap(&mut m, cx, cy);
    let (px, py) = card(&m);
    tap(&mut m, px, py);
    let (px, py) = card(&m);
    tap(&mut m, px, py);
    assert!(m.picking.is_none() && m.court == super::super::STRIP[2]);
    let [x, y, w, h] = super::super::confirm::rects(&m)[0];
    let fx = tap(&mut m, x + w / 2.0, y + h / 2.0); // Start the match!
    assert!(fx.contains(&Effect::Launch), "{fx:?}");
    // the open slot filled with its automatic computer pick
    assert!(m.players[1].ready && !m.players[1].random);
}

/// The mouse: hovering moves the cursor (no press), the click then chooses; graphics values step both ways.
#[test]
fn hover_then_click_and_arrows() {
    let mut m = Menu::default();
    // the Settings tile (F22: the Clubhouse's; B297: the list's pill)
    let settings = m.main_at(super::super::home::Row::Settings);
    let (x, y) = row_centre(&m, settings);
    let a = act_at(&m, x, y).unwrap();
    assert_eq!(m.point(Dev::Keys, a, false), [Effect::Sound(0)]);
    assert_eq!((m.screen, m.sel), (Screen::Main, settings));
    m.point(Dev::Keys, a, true);
    assert_eq!(m.screen, Screen::Display);
    // B294: the Graphics tab, then its VSync value's arrows (an On/Off row: more choices are a dropdown)
    use super::super::options::{Opt, boxes, page, page_row};
    let tab = hits(&m).0.into_iter().find(|h| h.act == Act::Tab(1)).unwrap().rect;
    tap(&mut m, tab[0] + tab[2] / 2.0, tab[1] + tab[3] / 2.0);
    assert_eq!(m.screen, Screen::Graphics);
    let v = m.settings.value(Opt::Vsync);
    let n = page(Screen::Graphics).len();
    let [x, y, w, h] = page_row(Screen::Graphics, boxes(&m.grid, n).0, n, 5, 0).unwrap();
    // an On/Off row flips on each tap, anywhere on it, nothing to confirm (user 2026-10-21)
    tap(&mut m, x + w - 20.0, y + h / 2.0);
    assert_eq!((m.sel, m.editing.is_some()), (5, false));
    assert_ne!(m.settings.value(Opt::Vsync), v);
    tap(&mut m, x + 40.0, y + h / 2.0);
    assert!(m.editing.is_none() && m.settings.value(Opt::Vsync) == v);
    // Controls: a row starts a rebind (its label: in the column already chosen)
    let mut c = Menu { screen: Screen::Controls, ..default() };
    let t = super::super::options::table(&c.grid);
    let [x, y, _, h] = t.row(2);
    tap(&mut c, x + 40.0, y + h / 2.0);
    assert_eq!(c.rebinding, Some(2));
    // B609: the banner's square resets them all instead
    c.rebinding = None;
    let [x, y, w, h] = super::super::options::reset_button(&c.grid);
    assert!(tap(&mut c, x + w / 2.0, y + h / 2.0).contains(&Effect::AskResetControls));
    assert_eq!(c.rebinding, None);
}

/// Hit rects follow their quads: on 16:9 the select (B296) reaches past the middle 4:3 to the window's sides,
/// 1P's column's Random card left of it (B368); an unjoined seat's column is an empty card with no tiles (B828b: the
/// open card's own tap, adding a computer).
#[test]
fn wide_window_hits() {
    let m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], grid: super::super::Grid::fit(16.0 / 9.0), ..default() };
    let h = hits(&m).0;
    let at = |x: f32, y: f32| hit_at(&h, Vec2::new(0.5 + (x - 320.0) / 640.0 * 0.75, y / 448.0), 16.0 / 9.0, 1.0, SLOP);
    let cell = |p, k| m.tile_rect(p, k).unwrap();
    for (p, k) in [(0, 0), (0, 10), (1, 0), (1, 10)] {
        let [x, y, w, hh] = cell(p, k);
        assert_eq!(at(x + w / 2.0, y + hh / 2.0), Some(if p == 0 { Act::Cell(p, k) } else { Act::Grid(1) }));
    }
    assert!(cell(0, 0)[0] + cell(0, 0)[2] < 0.0, "left of the 4:3 screen");
    assert!(cell(1, 0)[0] > 320.0, "2P's column right of the middle");
    assert_eq!(at(-200.0, 300.0), None, "off the window");
}

/// Popups: a tap off the mods' Reload / Later popup does nothing (B387: only Later closes it); Later closes it.
#[test]
fn taps_outside_popups() {
    let mut m = Menu::default();
    m.add.ask = Some(0);
    assert_eq!(hits(&m).1, None);
    let fx = m.point(super::super::Dev::Keys, Act::Row(1, OK), true);
    assert_eq!((m.add.ask, m.screen), (None, Screen::Main));
    assert_eq!(fx.last(), Some(&Effect::Sound(1)));
}

/// The newer-version popup on Online: a tap off it closes it on the main menu; Play anyway goes online.
#[test]
fn stale_popup() {
    let keys = super::super::Dev::Keys;
    let mut m = Menu { stale: (Some(0), true), ..default() };
    assert!(hits(&m).1.is_some());
    m.point(keys, hits(&m).1.unwrap(), true);
    assert_eq!((m.stale.0, m.screen), (None, Screen::Main));
    m.stale.0 = Some(0);
    m.step(keys, Press { down: true, ..default() });
    m.step(keys, OK);
    // F57: going online opens the list menu's Online page
    assert_eq!((m.stale.0, m.screen, m.net.hosts), (None, Screen::Online, Some(0)));
}

/// The system itself: a window, a finger down and up on a row, a drag, a click off everything.
#[test]
fn touches_and_clicks_reach_pending() {
    use bevy::input::touch::{TouchInput, TouchPhase};
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.init_resource::<Pending>().add_systems(Update, pointer);
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(16)));
    let win = app.world_mut().spawn((Window { resolution: (800, 448).into(), ..default() }, PrimaryWindow)).id();
    // one row in the middle of the 4:3 screen; a press outside is Back
    app.insert_resource(Hits(vec![Hit { rect: [220.0, 100.0, 200.0, 40.0], anchor: Anchor::Centre, act: Act::Row(3, OK) }], Some(press(|k| k.back = true))));
    app.update();
    let touch = |app: &mut App, phase, x: f32, y: f32| {
        app.world_mut().write_message(TouchInput { phase, position: Vec2::new(x, y), window: win, force: None, id: 7 });
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0)
    };
    // 4:3 screen 597 px wide, 101 px in: the row's middle at x 400, y 120
    // B1078: nothing selected as the finger goes down (it may be a drag)
    assert_eq!(touch(&mut app, TouchPhase::Started, 400.0, 120.0), []);
    assert_eq!(touch(&mut app, TouchPhase::Ended, 400.0, 120.0), [(Act::Row(3, OK), true)]);
    assert_eq!(touch(&mut app, TouchPhase::Started, 400.0, 300.0), []);
    assert_eq!(touch(&mut app, TouchPhase::Ended, 400.0, 300.0), [(press(|k| k.back = true), true)]);
    // a drag up 50 px: one step down (B1078: a row's height, `DRAG` with one row drawn), no tap
    touch(&mut app, TouchPhase::Started, 400.0, 300.0);
    // (B1091: a pull up the list, a row's worth)
    assert!(matches!(touch(&mut app, TouchPhase::Moved, 400.0, 250.0)[..], [(Act::Pull(pull::Pull { rows: 1, .. }), true)]));
    // (held still before it lifts: no flick left going)
    for _ in 0..10 {
        assert_eq!(touch(&mut app, TouchPhase::Moved, 400.0, 250.0), []);
    }
    assert_eq!(touch(&mut app, TouchPhase::Ended, 400.0, 250.0), []);
    // a finger down and up within one frame still taps
    app.world_mut().write_message(TouchInput { phase: TouchPhase::Started, position: Vec2::new(400.0, 120.0), window: win, force: None, id: 8 });
    app.world_mut().write_message(TouchInput { phase: TouchPhase::Ended, position: Vec2::new(400.0, 120.0), window: win, force: None, id: 8 });
    app.update();
    assert!(app.world().resource::<Pending>().0.contains(&(Act::Row(3, OK), true)), "{:?}", app.world().resource::<Pending>().0);
}

/// The tests that drive the mouse through `pointer`, one at a time (one toggles the shared `MOUSE_IDLE`).
pub(in crate::play::main_menu) static MOUSE_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// B233: a resting mouse that jitters (sub-pixel moves every frame) over Copy Link, or over E on the name
/// entry, doesn't pull the pad's cursor back: → from Copy Link stays on Leave while the code fills in, and the
/// pad walks the whole entry grid.
#[test]
fn resting_mouse_keeps_the_pads_cursor() {
    let _one = MOUSE_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.init_resource::<Pending>().init_resource::<Hits>().add_systems(Update, pointer);
    // the mouse counts 0.6 s after the last touch: past that from the first frame
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(250)));
    // T151: the whole window at Menu Size 1, not the process-wide ones parallel tests change
    app.insert_resource(PinnedView(1.0));
    (0..4).for_each(|_| app.update());
    // 4:3, so a 640×448 point (x, y) is at (x, y × 480 / 448)
    let win = app.world_mut().spawn((Window { resolution: (640, 480).into(), ..default() }, PrimaryWindow)).id();
    // one frame with the mouse at `at` (+ a jitter) over `m`'s hits, its acts played as the menu's step does
    let frame = |app: &mut App, m: &mut Menu, at: Vec2, n: usize| {
        let (h, outside) = hits(m);
        app.insert_resource(Hits(h, outside));
        let p = Vec2::new(at.x + 0.25 * (n % 2) as f32, (at.y + 0.25 * (n % 3) as f32) * 480.0 / 448.0);
        app.world_mut().get_mut::<Window>(win).unwrap().set_cursor_position(Some(p));
        app.update();
        for (a, tap) in std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0) {
            m.point(Dev::Keys, a, tap);
        }
    };
    let centre = |m: &Menu, i: usize| {
        let r = hits(m).0.into_iter().find(|h| h.act == Act::Row(i, OK)).unwrap().rect;
        Vec2::new(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)
    };
    let right = Press { right: true, ..default() };
    // the host's lobby: the mouse moved onto Copy Link selects it, then the pad's → to Public holds
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::online::sample(&mut m);
    (m.net.hosting, m.sel) = (true, 0);
    // the four cards (0–3), the settings (4–10), the code (11), Copy Link (12) Public (13)
    let copy = 12;
    let at = centre(&m, copy);
    frame(&mut app, &mut m, at, 0);
    assert_eq!(m.sel, copy, "hovering selects");
    m.step(Dev::Keys, right);
    assert_eq!(m.sel, copy + 1);
    for n in 1..30 {
        if n == 10 {
            m.net.code = "filled in".into();
        }
        frame(&mut app, &mut m, at, n);
        assert_eq!(m.sel, copy + 1, "frame {n}");
    }
    // the name entry (B441: the keyboard popup) with the mouse resting on E: the pad walks every key and button
    let mut m = Menu { screen: Screen::Code, sel: 4, net: super::super::online::View { naming: true, ..default() }, ..default() };
    let at = centre(&m, 4);
    // the popup's 40 keys, ten a row, then Space Delete Clear Save
    let keys = 40;
    let mut seen = std::collections::BTreeSet::new();
    for n in 0..(keys + 4) * 2 {
        frame(&mut app, &mut m, at, n);
        seen.insert(m.sel);
        let row_end = if m.sel < keys { m.sel % 10 == 9 } else { m.sel == keys + 3 };
        // → along the row (it wraps), then ↓ at its end
        m.step(Dev::Keys, right);
        if row_end {
            // the row's first key (↓ from the wide keys lands on the second)
            frame(&mut app, &mut m, at, n);
            seen.insert(m.sel);
            m.step(Dev::Keys, Press { down: true, ..default() });
        }
    }
    assert_eq!(seen, (0..keys + 4).collect(), "every key and button reached");
    // the host's lobby, the mouse resting on 1P's seat: ↓ hides it (a key press) and reaches Leave lobby; the
    // compositor's leave / enter and a stray motion waking it don't pull the cursor back to the seat
    let mut m = Menu { screen: Screen::Lobby, ..default() };
    super::super::online::sample(&mut m);
    (m.net.hosting, m.sel) = (true, 0);
    let at = centre(&m, 0);
    frame(&mut app, &mut m, at, 0);
    assert_eq!(m.sel, 0);
    MOUSE_IDLE.store(true, Ordering::Relaxed);
    m.step(Dev::Keys, Press { down: true, ..default() });
    let mode = m.sel;
    assert_ne!(mode, 0);
    for n in 1..4 {
        frame(&mut app, &mut m, at, n);
    }
    MOUSE_IDLE.store(false, Ordering::Relaxed);
    app.world_mut().get_mut::<Window>(win).unwrap().set_cursor_position(None);
    app.update();
    for n in 4..10 {
        frame(&mut app, &mut m, at, n);
        assert_eq!(m.sel, mode, "frame {n}");
    }
    // moving onto another row still hovers it
    let other = centre(&m, 1);
    frame(&mut app, &mut m, other, 0);
    assert_eq!(m.sel, 1);
}

/// B748: the splash's tap counts in the middle 75% of the screen only, both ways; edges and corners don't.
#[test]
fn splash_tap_only_in_the_middle() {
    let size = Vec2::new(852.0, 393.0);
    assert!(splash_middle(size / 2.0, size));
    assert!(splash_middle(size * 0.13, size) && splash_middle(size * 0.87, size));
    for p in [Vec2::new(20.0, 196.0), Vec2::new(840.0, 196.0), Vec2::new(426.0, 10.0), Vec2::new(426.0, 385.0), Vec2::new(5.0, 5.0), size * 0.12] {
        assert!(!splash_middle(p, size), "{p}");
    }
    let mut m = Menu { screen: Screen::Press, ..default() };
    assert!(m.splash_open());
    m.quit = Some(1);
    assert!(!m.splash_open());
    (m.quit, m.p1) = (None, Some(Dev::Keys));
    assert!(!m.splash_open());
}

/// F31a: on the local doubles Ready to play? screen a finger drags 3P's card (a human's, on a pad) onto 2P's slot (a
/// computer player's): the two players swap, the pad going with its player; dragged off every slot it goes back, and
/// a press that never moves is the plain tap (F124: that player's pick opens again). The mouse's drag sends the same carry and landing. Every aspect.
#[test]
fn dragging_a_player_card_swaps_two_slots() {
    use super::super::CONFIRM_ROWS;
    use bevy::input::touch::{TouchInput, TouchPhase};
    let pad = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    let fresh = |a: f32| {
        let mut m = Menu { screen: Screen::Confirm, doubles: true, seats: [Some(Dev::Keys), None, Some(pad), None], bots: [false, true, false, false], ..default() };
        for (p, pl) in m.players.iter_mut().enumerate() {
            (pl.cursor, pl.ready) = (p * 3 + 1, true);
        }
        m.grid = super::super::Grid::fit(a);
        m
    };
    for (w, h) in [(1280, 720), (1680, 1050), (1024, 768), (2520, 1080), (720, 1280), (1600, 400)] {
        let a = w as f32 / h as f32;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        app.init_resource::<Pending>().init_resource::<Hits>().add_systems(Update, pointer);
        let win = app.world_mut().spawn((Window { resolution: (w, h).into(), ..default() }, PrimaryWindow)).id();
        let mut m = fresh(a);
        let picks = m.players;
        // a slot's card's middle in window px (`to_menu`'s inverse)
        let (share, vshare) = widescreen::menu_shares(a, widescreen::menu_scale());
        let px = |m: &Menu, p: usize| {
            let [x, y, cw, ch] = m.confirm_geo().plates[p];
            let [mx, my] = [x + cw / 2.0, y + ch / 2.0];
            Vec2::new((mx * share / 6.4 + 50.0 * (1.0 - share)) / 100.0 * w as f32, (my * vshare / 4.48 + 50.0 * (1.0 - vshare)) / 100.0 * h as f32)
        };
        // one touch event, the frame's acts played as the menu's step does (the menu put back into the system)
        let touch = |app: &mut App, m: &mut Menu, phase, at: Vec2| {
            let (hs, outside) = hits(m);
            app.insert_resource(Hits(hs, outside));
            app.insert_resource(m.clone());
            app.world_mut().write_message(TouchInput { phase, position: at, window: win, force: None, id: 3 });
            app.update();
            let acts = std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
            for &(act, tap) in &acts {
                m.point(Dev::Keys, act, tap);
            }
            acts
        };
        let (from, to) = (px(&m, 2), px(&m, 1));
        touch(&mut app, &mut m, TouchPhase::Started, from);
        // a few px is still a press; past them the card lifts and follows the finger, 2P's slot ringed
        let acts = touch(&mut app, &mut m, TouchPhase::Moved, from + Vec2::new(1.0, 0.0));
        assert!(acts.is_empty() && m.carry.is_none(), "{a}: {acts:?}");
        let half = from.lerp(to, 0.5);
        let acts = touch(&mut app, &mut m, TouchPhase::Moved, half);
        assert!(matches!(acts[..], [(Act::Carry(2, ..), true)]), "{a}: {acts:?}");
        assert_eq!((m.carry, m.drag.map(|d| d.from)), (Some(2), Some(2)), "{a}");
        touch(&mut app, &mut m, TouchPhase::Moved, to);
        assert_eq!(m.carry_over(), Some(1), "{a}");
        let acts = touch(&mut app, &mut m, TouchPhase::Ended, to);
        assert!(matches!(acts[..], [(Act::Land(2, _), true)]), "{a}: {acts:?}");
        assert_eq!((m.carry, m.drag), (None, None), "{a}");
        assert_eq!(m.seats, [Some(Dev::Keys), Some(pad), None, None], "{a}");
        assert_eq!(m.bots, [false, false, true, false], "{a}");
        assert_eq!([m.players[1], m.players[2]], [picks[2], picks[1]], "{a}");
        assert_eq!((m.sel, m.driven(pad)), (CONFIRM_ROWS + 1, Some(1)), "{a}");
        // dragged off every slot (to the screen's corner): back where it was
        let corner = Vec2::new(1.0, 1.0);
        let one = px(&m, 1);
        touch(&mut app, &mut m, TouchPhase::Started, one);
        touch(&mut app, &mut m, TouchPhase::Moved, corner);
        assert_eq!(m.carry, Some(1), "{a}");
        touch(&mut app, &mut m, TouchPhase::Ended, corner);
        assert_eq!((m.carry, m.sel, m.seats), (None, CONFIRM_ROWS + 1, [Some(Dev::Keys), Some(pad), None, None]), "{a}");
        // F124: a press that never moves is the tap, ✕: that card picked again at once, nothing picked up
        let four = px(&m, 3);
        assert_eq!(touch(&mut app, &mut m, TouchPhase::Started, four), [], "{a}");
        let acts = touch(&mut app, &mut m, TouchPhase::Ended, four);
        assert!(matches!(acts[..], [(_, true)]), "{a}: {acts:?}");
        assert_eq!((m.carry, m.drag, m.screen, m.players[3].ready), (None, None, Screen::Chars, false), "{a}");
        // the mouse's drag: the same carry and landing; 1P's slot never left without a controller
        let mut m = fresh(a);
        let at = |p: usize| {
            let [x, y, cw, ch] = m.confirm_geo().plates[p];
            [x + cw / 2.0, y + ch / 2.0]
        };
        let (c0, c1, c2) = (at(0), at(1), at(2));
        assert_eq!((m.lifts(CONFIRM_ROWS + 2), m.lifts(CONFIRM_ROWS + 1)), (Some(2), Some(1)), "{a}");
        m.point(Dev::Keys, Act::Carry(1, c1, c0), true);
        assert_eq!(m.player_target(1, c0), None, "{a}: a computer player onto 1P's slot");
        m.point(Dev::Keys, Act::Land(1, c0), true);
        assert_eq!((m.seats, m.bots), ([Some(Dev::Keys), None, Some(pad), None], [false, true, false, false]), "{a}");
        m.point(Dev::Keys, Act::Carry(2, c2, c1), true);
        m.point(Dev::Keys, Act::Land(2, c1), true);
        assert_eq!((m.seats, m.bots), ([Some(Dev::Keys), Some(pad), None, None], [false, false, true, false]), "{a}");
    }
}

/// F31a: the mouse through `pointer`: held on 3P's card on the local doubles Ready to play? screen, a move of a few px
/// is still a press, past them the card lifts and follows it, and letting go on 2P's slot swaps the two players, the
/// pad going with its player. Every aspect.
#[test]
fn the_mouse_drags_a_player_card() {
    use super::super::CONFIRM_ROWS;
    use bevy::input::ButtonState;
    use bevy::input::mouse::MouseButtonInput;
    let _one = MOUSE_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let pad = Dev::Pad(Entity::from_raw_u32(5).unwrap());
    for (w, h) in [(1280, 720), (1024, 768), (2520, 1080), (720, 1280)] {
        let a = w as f32 / h as f32;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        app.init_resource::<Pending>().init_resource::<Hits>().add_systems(Update, pointer);
        // the mouse counts 0.6 s after the last touch: past that from the first frame
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(250)));
        // T151: the whole window at Menu Size 1, not the process-wide ones parallel tests change
        app.insert_resource(PinnedView(1.0));
        (0..4).for_each(|_| app.update());
        let win = app.world_mut().spawn((Window { resolution: (w, h).into(), ..default() }, PrimaryWindow)).id();
        let mut m = Menu { screen: Screen::Confirm, doubles: true, seats: [Some(Dev::Keys), None, Some(pad), None], bots: [false, true, false, false], ..default() };
        for (p, pl) in m.players.iter_mut().enumerate() {
            (pl.cursor, pl.ready) = (p * 3 + 1, true);
        }
        m.grid = super::super::Grid::fit(a);
        let (share, vshare) = widescreen::menu_shares(a, widescreen::menu_scale());
        let px = |m: &Menu, p: usize| {
            let [x, y, cw, ch] = m.confirm_geo().plates[p];
            let [mx, my] = [x + cw / 2.0, y + ch / 2.0];
            Vec2::new((mx * share / 6.4 + 50.0 * (1.0 - share)) / 100.0 * w as f32, (my * vshare / 4.48 + 50.0 * (1.0 - vshare)) / 100.0 * h as f32)
        };
        // one frame with the mouse at `at` (the button pressed or let go first), its acts played on the menu
        let frame = |app: &mut App, m: &mut Menu, at: Vec2, button: Option<ButtonState>| {
            let (hs, outside) = hits(m);
            app.insert_resource(Hits(hs, outside));
            app.insert_resource(m.clone());
            app.world_mut().get_mut::<Window>(win).unwrap().set_cursor_position(Some(at));
            if let Some(state) = button {
                app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state, window: win });
            }
            app.update();
            let acts = std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
            for &(act, tap) in &acts {
                m.point(Dev::Keys, act, tap);
            }
            acts
        };
        let (from, to) = (px(&m, 2), px(&m, 1));
        frame(&mut app, &mut m, from, None);
        frame(&mut app, &mut m, from, Some(ButtonState::Pressed));
        assert!(frame(&mut app, &mut m, from + Vec2::new(1.0, 0.0), None).is_empty() && m.carry.is_none(), "{a}");
        let acts = frame(&mut app, &mut m, from.lerp(to, 0.5), None);
        assert!(matches!(acts[..], [(Act::Carry(2, ..), true)]), "{a}: {acts:?}");
        frame(&mut app, &mut m, to, None);
        assert_eq!((m.carry, m.carry_over()), (Some(2), Some(1)), "{a}");
        let acts = frame(&mut app, &mut m, to, Some(ButtonState::Released));
        assert!(matches!(acts[..], [(Act::Land(2, _), true)]), "{a}: {acts:?}");
        assert_eq!((m.carry, m.drag, m.sel), (None, None, CONFIRM_ROWS + 1), "{a}");
        assert_eq!((m.seats, m.bots), ([Some(Dev::Keys), Some(pad), None, None], [false, false, true, false]), "{a}");
        assert_eq!(m.driven(pad), Some(1), "{a}");
    }
}

/// B828b: doubles, 1P (the keyboard) ready alone: hovering an open "✕ Add CPU" card does nothing; a click or tap on
/// one adds a computer player there and opens its pick for 1P, as ✕ up on it does.
#[test]
fn click_on_an_open_card_adds_a_computer() {
    let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), None, None, None], ..Menu::default() };
    m.step(Dev::Keys, Press { right: true, ..Press::default() });
    m.step(Dev::Keys, OK);
    assert!(m.players[0].ready && m.add_com_slot(2));
    let card = hits(&m).0.into_iter().find(|h| h.act == Act::Grid(2)).expect("3P's open card takes taps").rect;
    let (x, y) = (card[0] + card[2] / 2.0, card[1] + card[3] / 2.0);
    let a = act_at(&m, x, y).expect("an act on the open card");
    assert_eq!(a, Act::Grid(2));
    assert!(m.point(Dev::Keys, a, false).is_empty() && m.add_com_slot(2), "hovering does nothing");
    let fx = tap(&mut m, x, y);
    assert!(fx.contains(&Effect::Sound(2)), "{fx:?}");
    assert!(m.bots[2] && !m.players[2].ready && !m.add_com_slot(2));
    assert_eq!((m.screen, m.driven(Dev::Keys)), (Screen::Chars, Some(2)), "its pick open for 1P");
    // its face picked by tap, 1P back on its own card
    let [x, y, w, h] = m.tile_rect(2, 6).unwrap();
    tap(&mut m, x + w / 2.0, y + h / 2.0);
    assert!(m.players[2].ready);
    assert_eq!(m.driven(Dev::Keys), Some(0));
}

/// B964: a click that opens another window (Save Bug Report's folder, a link) takes the focus before the button comes
/// up, so the game never hears the release: the next click must still act, not be lost to a button held down.
#[test]
fn a_click_after_the_window_lost_focus_acts() {
    use bevy::input::ButtonState;
    use bevy::input::mouse::MouseButtonInput;
    use bevy::window::WindowFocused;
    let _one = MOUSE_TESTS.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
    app.init_resource::<Pending>().init_resource::<Hits>().add_systems(Update, pointer);
    app.add_message::<WindowFocused>();
    // the mouse counts 0.6 s after the last touch: past that from the first frame
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(250)));
    // T151: the whole window at Menu Size 1, not the process-wide ones parallel tests change
    app.insert_resource(PinnedView(1.0));
    (0..4).for_each(|_| app.update());
    let win = app.world_mut().spawn((Window { resolution: (800, 448).into(), ..default() }, PrimaryWindow)).id();
    app.insert_resource(Hits(vec![Hit { rect: [220.0, 100.0, 200.0, 40.0], anchor: Anchor::Centre, act: Act::Row(3, OK) }], None));
    app.world_mut().get_mut::<Window>(win).unwrap().set_cursor_position(Some(Vec2::new(400.0, 120.0)));
    app.update();
    std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
    let press = |app: &mut App| {
        app.world_mut().write_message(MouseButtonInput { button: MouseButton::Left, state: ButtonState::Pressed, window: win });
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0)
    };
    assert_eq!(press(&mut app), [(Act::Row(3, OK), true)]);
    // another window takes the focus; the release goes to it
    app.world_mut().write_message(WindowFocused { window: win, focused: false });
    app.update();
    app.update();
    app.world_mut().write_message(WindowFocused { window: win, focused: true });
    app.update();
    std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
    assert_eq!(press(&mut app), [(Act::Row(3, OK), true)]);
}

/// F124: on the local doubles character select (the keyboard 1P, ready; pads on 2P and 4P; 3P a computer player,
/// ready) a finger's tap on 3P's card opens its pick for 1P, nothing picked up; a tap on another person's card does
/// nothing; a drag of 4P's card onto 2P's swaps the two players, pads and picks with them. Every aspect.
#[test]
fn a_tap_on_a_select_card_opens_its_pick_and_a_drag_swaps_two() {
    use bevy::input::touch::{TouchInput, TouchPhase};
    let [pb, pc] = [6, 7].map(|n| Dev::Pad(Entity::from_raw_u32(n).unwrap()));
    for (w, h) in [(1280, 720), (1024, 768), (2520, 1080), (720, 1280)] {
        let a = w as f32 / h as f32;
        let mut m = Menu { screen: Screen::Chars, doubles: true, seats: [Some(Dev::Keys), Some(pb), None, Some(pc)], bots: [false, false, true, false], ..default() };
        for (p, pl) in m.players.iter_mut().enumerate() {
            (pl.cursor, pl.random, pl.ready) = (p * 3 + 1, false, p != 1);
        }
        m.grid = super::super::Grid::fit(a);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
        app.init_resource::<Pending>().init_resource::<Hits>().add_systems(Update, pointer);
        app.insert_resource(PinnedView(1.0));
        let win = app.world_mut().spawn((Window { resolution: (w, h).into(), ..default() }, PrimaryWindow)).id();
        let (share, vshare) = widescreen::menu_shares(a, 1.0);
        // a point on slot `q`'s card that takes its tap (not one of its tiles or pills), in window px
        let spot = |m: &Menu, q: usize| {
            let hs = hits(m).0;
            let [x, y, cw, ch] = m.card_rects()[q];
            let to_win = |mx: f32, my: f32| Vec2::new((mx * share / 6.4 + 50.0 * (1.0 - share)) / 100.0 * w as f32, (my * vshare / 4.48 + 50.0 * (1.0 - vshare)) / 100.0 * h as f32);
            (1..40)
                .map(|i| (x + cw / 2.0, y + ch * i as f32 / 40.0))
                .find(|&(mx, my)| {
                    let v = to_win(mx, my) / Vec2::new(w as f32, h as f32);
                    hit_at(&hs, v, a, 1.0, 0.0) == Some(Act::Grid(q))
                })
                .map(|(mx, my)| to_win(mx, my))
                .unwrap_or_else(|| panic!("{a}: no tap spot on card {q}"))
        };
        let touch = |app: &mut App, m: &mut Menu, phase, at: Vec2| {
            let (hs, outside) = hits(m);
            app.insert_resource(Hits(hs, outside));
            app.insert_resource(m.clone());
            app.world_mut().write_message(TouchInput { phase, position: at, window: win, force: None, id: 4 });
            app.update();
            let acts = std::mem::take(&mut app.world_mut().resource_mut::<Pending>().0);
            let mut fx = Vec::new();
            for &(act, tap) in &acts {
                fx.extend(m.point(Dev::Keys, act, tap));
            }
            fx
        };
        // the tap on 3P's card: its pick open for 1P
        let three = spot(&m, 2);
        touch(&mut app, &mut m, TouchPhase::Started, three);
        touch(&mut app, &mut m, TouchPhase::Ended, three);
        assert_eq!((m.carry, m.drag, m.players[2].ready, m.driven(Dev::Keys)), (None, None, false, Some(2)), "{a}");
        m.players[2].ready = true;
        m.com_cursor.by[2] = None;
        // another person's card: a buzz, nothing changes
        let picks = m.players;
        let four = spot(&m, 3);
        touch(&mut app, &mut m, TouchPhase::Started, four);
        let fx = touch(&mut app, &mut m, TouchPhase::Ended, four);
        assert!(fx.contains(&Effect::Sound(1)) && m.players == picks && m.carry.is_none(), "{a}: {fx:?}");
        // the drag: 4P's card onto 2P's, past a few px it lifts and follows the finger
        let two = spot(&m, 1);
        touch(&mut app, &mut m, TouchPhase::Started, four);
        touch(&mut app, &mut m, TouchPhase::Moved, four.lerp(two, 0.5));
        assert_eq!((m.carry, m.drag.map(|d| d.from)), (Some(3), Some(3)), "{a}");
        touch(&mut app, &mut m, TouchPhase::Moved, two);
        assert_eq!(m.carry_over(), Some(1), "{a}");
        touch(&mut app, &mut m, TouchPhase::Ended, two);
        assert_eq!((m.carry, m.drag, m.card_hover), (None, None, None), "{a}");
        assert_eq!(m.seats, [Some(Dev::Keys), Some(pc), None, Some(pb)], "{a}");
        assert_eq!([m.players[1], m.players[3]], [picks[3], picks[1]], "{a}");
    }
}
