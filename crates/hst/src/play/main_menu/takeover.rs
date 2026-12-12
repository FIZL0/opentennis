//! M127: the pad takeover prompt. With 1P on the keyboard (and mouse), a button on a pad no seat holds pops
//! "Controller detected / Use it for 1P?" over the menu instead of going nowhere: that pad or the keyboard answers it
//! (a tap or click picks a pill too), and the press that opened it does nothing else. Yes
//! makes the pad 1P (its seat and [`Menu::p1`]: the legend's hints follow it) and frees the keyboard to join as
//! another player, with a short toast saying so; No or Esc keep the keyboard and that pad isn't asked again until
//! it's unplugged or 1P's device changes; [`WAIT`] seconds untouched just close it (the pad's next button asks again). Not on the splash (its first press takes 1P), the screens a press
//! joins a player on (the online lobby and select only when the pad has no open seat to join; the online menus before them do ask), over a paused match (its
//! controller assignment does it there). On a touch page 1P is the screen's taps or the on-screen pad: the prompt
//! asks the same while that is the only human (B247), and Yes hides the on-screen pad (it no longer holds a seat).

use bevy::prelude::*;

use super::{Dev, Draw, Effect, Menu, Press, Screen, Tex, INK, WHITE, frame, pointer};
use hst_base::widescreen::Anchor;

/// Seconds the prompt waits before it keeps the keyboard.
const WAIT: f32 = 4.0;
/// Seconds the toast stays (the last `FADE` of them fading).
const TOAST: f32 = 2.5;
const FADE: f32 = 0.5;
/// Seconds B625's "Updated to …" toast stays.
const UPDATED: f32 = 4.0;

/// The prompt's state, kept in [`Menu`].
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Takeover {
    /// Up: the asking pad, its name, the highlighted pill (0 Yes) and the seconds it has been up (0 on the frame it
    /// opened: that frame's presses are the opening one's).
    ask: Option<Ask>,
    /// The pads that said No: not asked again while they stay plugged in.
    declined: Vec<Entity>,
    /// The toast after Yes, and its seconds left.
    toast: Option<(String, f32)>,
    /// `HST_MENU=takeover` / `takeover-toast` (for `--shot`s, which read no pad): held up, no clock.
    held: bool,
    /// 1P's device last frame: any change of it forgets the pads that said No.
    p1: Option<Dev>,
    /// The on-screen pad (`touch_pad.rs`), while connected: on a touch page it stands for the keyboard.
    touch: Option<Entity>,
}

#[derive(Clone, Debug, PartialEq)]
struct Ask {
    pad: Entity,
    name: String,
    row: usize,
    age: f32,
}

impl Menu {
    /// Whether a pad's button may ask for 1P here: 1P on the keyboard, a local menu with nothing else popped up.
    pub(super) fn takeover_here(&self) -> bool {
        let screens = matches!(
            self.screen,
            Screen::Main | Screen::Display | Screen::Graphics | Screen::Advanced | Screen::Sound | Screen::Controls | Screen::ModSettings | Screen::TouchControls | Screen::Gameplay | Screen::Mode | Screen::Mods | Screen::Extras | Screen::Online | Screen::Lobbies | Screen::Code
        );
        // online, the code typed on the keyboard seats it as 1P: a pad with no open seat to join may still take it over
        let online = matches!(self.screen, Screen::Lobby | Screen::Chars) && self.online() && self.lobby_join_seat().is_none();
        let touch = !super::touch_page() || self.pad_replaces_touch();
        (screens || online)
            && touch
            && self.takeover_reaches(super::WINDOW_FOCUSED.load(std::sync::atomic::Ordering::Relaxed))
            && self.on_keys(self.p1)
            && (self.seats[0].is_none() || self.on_keys(self.seats[0]))
            && !self.paused
            && self.net_pause.is_none()
            && self.rebinding.is_none()
            && self.switch.is_none()
            && self.reset_ask.is_none()
            && self.stale.0.is_none()
            && self.listing.is_none()
            && self.add.ask.is_none()
    }

    /// B796: whether a controller's answer would reach this window: online, not while another window is in front
    /// (B795 drops a pad's presses there), so the prompt doesn't ask (and one up closes) until it's focused again.
    fn takeover_reaches(&self, focused: bool) -> bool {
        super::pad_heard(true, self.online(), focused)
    }

    /// Pad `pad` (named `name`) pressed a button: the prompt opens if it may ask. Returns whether it did.
    fn takeover_open(&mut self, pad: Entity, name: String) -> bool {
        let t = &self.takeover;
        if t.ask.is_some() || t.declined.contains(&pad) || self.seats.contains(&Some(Dev::Pad(pad))) || !self.takeover_here() {
            return false;
        }
        self.takeover.ask = Some(Ask { pad, name, row: 0, age: 0.0 });
        true
    }

    /// Whether `s` is the keyboard (and mouse), or the on-screen pad that stands for it.
    pub(super) fn on_keys(&self, s: Option<Dev>) -> bool {
        s == Some(Dev::Keys) || matches!((s, self.takeover.touch), (Some(Dev::Pad(e)), Some(t)) if e == t)
    }

    /// The on-screen pad, while connected.
    pub(super) fn takeover_touch(&self) -> Option<Entity> {
        self.takeover.touch
    }

    /// B1147: the tests' on-screen pad, as `watch` finds it connected on a phone.
    #[cfg(test)]
    pub(super) fn set_touch_pad(&mut self, pad: Option<Entity>) {
        self.takeover.touch = pad;
    }

    /// Whether the prompt is up.
    pub(super) fn takeover_asking(&self) -> bool {
        self.takeover.ask.is_some()
    }

    /// Whether `dev` is the pad being asked.
    pub(super) fn takeover_asked(&self, dev: Dev) -> bool {
        matches!((dev, &self.takeover.ask), (Dev::Pad(e), Some(a)) if a.pad == e)
    }

    /// One device's press while the prompt is up (it takes every one): the asked pad's or the keyboard's ↑ ↓ ← → move
    /// between Yes and No, OK chooses, Back is No; other pads do nothing. `None`: no prompt up.
    pub(super) fn takeover_step(&mut self, dev: Dev, k: Press) -> Option<Vec<Effect>> {
        let a = self.takeover.ask.as_mut()?;
        let mut out = Vec::new();
        if a.age == 0.0 {
            return Some(out);
        }
        if self.takeover_asked(dev) || self.on_keys(Some(dev)) {
            let a = self.takeover.ask.as_mut().unwrap();
            if k.up || k.down || k.left || k.right {
                a.row = 1 - a.row;
                out.push(Effect::Sound(0));
            } else if k.ok {
                let yes = a.row == 0;
                self.takeover_answer(yes, &mut out);
            } else if k.back {
                self.takeover_answer(false, &mut out);
            }
        }
        Some(out)
    }

    /// A pointer act while the prompt is up: hovering a pill highlights it, a tap or click on it chooses it, a tap
    /// off the popup is No (`Draw::popup`'s outside act). `None`: no prompt up.
    pub(super) fn takeover_point(&mut self, act: pointer::Act, tap: bool) -> Option<Vec<Effect>> {
        let a = self.takeover.ask.as_mut()?;
        let mut out = Vec::new();
        if a.age == 0.0 {
            return Some(out);
        }
        if let pointer::Act::Row(i, _) = act {
            if a.row != i {
                a.row = i;
                out.push(Effect::Sound(0));
            }
            if tap {
                self.takeover_answer(i == 0, &mut out);
            }
        }
        Some(out)
    }

    /// The answer: Yes gives 1P to the pad and frees the keyboard; No keeps it and the pad isn't asked again.
    fn takeover_answer(&mut self, yes: bool, out: &mut Vec<Effect>) {
        let Some(a) = self.takeover.ask.take() else { return };
        if yes {
            let pad = Dev::Pad(a.pad);
            self.p1 = Some(pad);
            if self.on_keys(self.seats[0]) {
                self.seats[0] = Some(pad);
            }
            let free = if super::touch_page() { "" } else { " · keyboard is free" };
            self.takeover.toast = Some((format!("1P: {}{free}", a.name), TOAST));
            out.push(Effect::Sound(2));
        } else {
            self.takeover.declined.push(a.pad);
            out.push(Effect::Sound(1));
        }
    }

    /// 1P's device changed: the pads that said No may ask again.
    fn takeover_follow_p1(&mut self) {
        self.takeover.p1 = self.p1;
        self.takeover.declined.clear();
    }

    /// The clock: the prompt's wait (closed unanswered once it runs out, or gone with its pad), the toast's, and the pads that said
    /// No forgotten once unplugged (`pads`: the connected ones).
    fn takeover_tick(&mut self, dt: f32, pads: &[Entity]) {
        if self.takeover.held {
            return;
        }
        let t = &mut self.takeover;
        t.declined.retain(|e| pads.contains(e));
        if let Some((_, left)) = &mut t.toast {
            *left -= dt;
            if *left <= 0.0 {
                t.toast = None;
            }
        }
        // a screen change under it (the match starting from elsewhere, a lobby link) takes it down unanswered
        if t.ask.as_ref().is_some_and(|a| !pads.contains(&a.pad)) || t.ask.is_some() && !self.takeover_here() {
            self.takeover.ask = None;
            return;
        }
        let Some(a) = &mut self.takeover.ask else { return };
        a.age += dt.max(f32::MIN_POSITIVE);
        if a.age >= WAIT {
            self.takeover.ask = None;
        }
    }
}

/// `HST_MENU=takeover`: the prompt up on the main menu, half its wait gone, for a pad named "Xbox Wireless
/// Controller"; `takeover-toast`: its Yes's toast.
pub(super) fn sample(m: &mut Menu, toast: bool) {
    let name = "Xbox Wireless Controller".to_string();
    m.p1 = Some(Dev::Keys);
    m.takeover.held = true;
    if toast {
        m.takeover.toast = Some((format!("1P: {name} · keyboard is free"), TOAST));
    } else {
        m.takeover.ask = Some(Ask { pad: Entity::PLACEHOLDER, name, row: 0, age: WAIT / 2.0 });
    }
}

/// Runs before the menu's `step`: the clock, then a button (any, d-pad included; not the sticks, which drift) on an
/// unseated pad opens the prompt. The press is then swallowed by [`Menu::takeover_step`] (the prompt's first frame).
pub(super) fn watch(mut menu: ResMut<Menu>, gamepads: Query<(Entity, &Gamepad, Option<&Name>)>, time: Res<Time>) {
    let touch = |n: Option<&Name>| n.is_some_and(|n| crate::play::emote::is_touch(n));
    let found = gamepads.iter().find(|(_, _, n)| touch(*n)).map(|(e, ..)| e);
    if menu.takeover.touch != found {
        menu.takeover.touch = found;
    }
    let mut pads: Vec<_> = gamepads.iter().filter(|(_, g, n)| super::controls::readable(g) && !touch(*n)).map(|(e, _, _)| e).collect();
    pads.sort();
    if menu.takeover.p1 != menu.p1 {
        menu.takeover_follow_p1();
    }
    let t = &menu.takeover;
    if t.ask.is_some() || t.toast.is_some() || !t.declined.is_empty() {
        menu.takeover_tick(time.delta_secs(), &pads);
    }
    if menu.takeover.ask.is_some() {
        return;
    }
    for (i, &e) in pads.iter().enumerate() {
        let Ok((_, g, name)) = gamepads.get(e) else { continue };
        if g.get_just_pressed().next().is_none() {
            continue;
        }
        let name = name.map(|n| n.as_str().trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Controller {}", i + 1));
        if menu.bypass_change_detection().takeover_open(e, name) {
            menu.set_changed();
            return;
        }
    }
}

/// B625: the "Updated to …" toast ([`crate::update::updated`]), once, when the main menu first shows (past the
/// splash); the same pill as Yes's toast, up a little longer.
pub(super) fn updated(mut menu: ResMut<Menu>, mut done: Local<bool>) {
    if *done || menu.screen != Screen::Main {
        return;
    }
    *done = true;
    if let Some(s) = crate::update::updated() {
        menu.takeover.toast = Some((s, UPDATED));
    }
}

/// The prompt's popup: a dimmed menu, the question, Yes and No (the hand on the highlighted one), and the seconds
/// left as a bar running down; pinned to the centre like the other popups, so it keeps its shape at any aspect.
pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    toast(d, m);
    let Some(a) = &m.takeover.ask else { return };
    use super::super::menu::{CHOSEN, PANEL, UNCHOSEN};
    // the page's own hand goes; the popup has its own
    if let Some(i) = d.out.iter().rposition(|q| q.tex == Tex::Cursor) {
        d.out.remove(i);
    }
    // a tap off the popup is No
    d.popup(Some(pointer::Act::Row(1, pointer::OK)));
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0, 0.0, 1.0, 1.0], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 80.0);
    d.anchor = Anchor::Centre;
    let top = 156.0;
    d.box3([160.0, top, 320.0, 158.0], 16.0, [Some(INK), Some(WHITE), Some(PANEL)], 128.0);
    d.outlined(|d| d.label("Controller detected", 320.0, top + 14.0, 22.0, 288.0, WHITE));
    d.outlined(|d| d.label(&format!("Use {} for 1P?", a.name), 320.0, top + 38.0, 18.0, 288.0, WHITE));
    let no = if super::touch_page() { "No, keep touch controls" } else { "No, keep the keyboard" };
    for (k, word) in ["Yes", no].into_iter().enumerate() {
        let y = top + 70.0 + 40.0 * k as f32;
        let on = k == a.row;
        d.pill_at([176.0, y, 288.0, 32.0], [INK, WHITE, if on { CHOSEN } else { UNCHOSEN }], 128.0);
        d.hit([176.0, y, 288.0, 32.0], pointer::Act::Row(k, pointer::OK));
        d.label(word, 320.0, y + 6.0, 20.0, 256.0, if on { WHITE } else { UNCHOSEN.map(|c| c * 1.4) });
    }
    // the time left before it keeps the keyboard
    let left = (1.0 - a.age / WAIT).clamp(0.0, 1.0);
    d.q(Tex::Solid, [0.0; 4], [192.0, top + 146.0, 256.0 * left, 3.0], WHITE, 90.0);
    d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [116.0 + hand_x, top + 70.0 + 40.0 * a.row as f32, 64.0, 32.0], WHITE, 128.0);
}

/// The toast after Yes, a pill at the top of the screen, fading out at the end; it takes no pointer.
fn toast(d: &mut Draw, m: &Menu) {
    let Some((s, left)) = &m.takeover.toast else { return };
    let alpha = 128.0 * (left / FADE).clamp(0.0, 1.0);
    d.anchor = Anchor::Centre;
    let w = (frame_width(d, s) + 40.0).min(560.0);
    d.pill_at([320.0 - w / 2.0, 60.0, w, 32.0], [INK, WHITE, super::super::menu::PANEL], alpha);
    let start = d.out.len();
    frame::dotted(d, s, 320.0, 66.0, 18.0, w - 32.0, WHITE, true);
    for q in &mut d.out[start..] {
        q.alpha = alpha;
    }
}

/// `s`'s width at the toast's size, its "·" drawn as `frame::dotted` draws it.
fn frame_width(d: &Draw, s: &str) -> f32 {
    let parts: Vec<&str> = s.split('·').collect();
    parts.iter().map(|p| d.width(p, 18.0)).sum::<f32>() + 9.0 * (parts.len() - 1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    /// The main menu with 1P on the keyboard.
    fn keys_menu() -> Menu {
        Menu { screen: Screen::Main, p1: Some(Dev::Keys), ..default() }
    }

    fn press(f: impl FnOnce(&mut Press)) -> Press {
        let mut k = Press::default();
        f(&mut k);
        k
    }

    /// B247: the on-screen pad on 1P stands for the keyboard: a real pad asks, the on-screen pad's ✕ answers, and Yes
    /// takes its seat (so it no longer holds one and hides, `touch_seat`)
    #[test]
    fn a_pad_takes_1p_from_the_on_screen_pad() {
        let (t, p) = (pad(4), pad(5));
        let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Pad(t)), seats: [Some(Dev::Pad(t)), None, None, None], ..default() };
        assert!(!m.takeover_here(), "unknown as the on-screen pad: a pad's own seat");
        m.takeover.touch = Some(t);
        assert!(m.takeover_open(p, "Pad".into()));
        m.takeover_tick(0.016, &[t, p]);
        assert_eq!(m.takeover_step(Dev::Pad(t), press(|k| k.ok = true)), Some(vec![Effect::Sound(2)]));
        assert_eq!((m.p1, m.seats[0]), (Some(Dev::Pad(p)), Some(Dev::Pad(p))));
        // the instant switch's rule (screens the prompt doesn't ask on) knows it too, connected and in `pads`
        let mut m = Menu { p1: Some(Dev::Pad(t)), seats: [Some(Dev::Pad(t)), None, None, None], ..default() };
        m.takeover.touch = Some(t);
        m.pad_takes_touch_seat(Dev::Pad(p), &[t, p]);
        assert_eq!((m.p1, m.seats[0]), (Some(Dev::Pad(p)), Some(Dev::Pad(p))));
    }

    #[test]
    fn yes_gives_1p_to_the_pad_and_frees_the_keyboard() {
        let (p, other) = (pad(5), pad(6));
        let mut m = Menu { seats: [Some(Dev::Keys), None, None, None], ..keys_menu() };
        assert!(m.takeover_open(p, "Pad".into()));
        // the opening press goes nowhere, nor the menu's
        let sel = m.sel;
        assert_eq!(m.takeover_step(Dev::Pad(p), press(|k| k.ok = true)), Some(vec![]));
        m.takeover_tick(0.016, &[p, other]);
        // another pad's ✕ / arrows do nothing; the keyboard's arrows move between the pills
        assert_eq!(m.takeover_step(Dev::Pad(other), press(|k| k.ok = true)), Some(vec![]));
        assert_eq!(m.takeover_step(Dev::Pad(other), press(|k| k.down = true)), Some(vec![]));
        for k in [press(|k| k.down = true), press(|k| k.up = true)] {
            assert_eq!(m.takeover_step(Dev::Keys, k), Some(vec![Effect::Sound(0)]));
        }
        assert!(m.takeover_asking());
        assert_eq!(m.takeover_step(Dev::Pad(p), press(|k| k.ok = true)), Some(vec![Effect::Sound(2)]));
        assert_eq!((m.p1, m.seats[0], m.sel), (Some(Dev::Pad(p)), Some(Dev::Pad(p)), sel));
        assert!(!m.seats.contains(&Some(Dev::Keys)));
        assert_eq!(m.takeover.toast.as_ref().map(|t| t.0.as_str()), Some("1P: Pad · keyboard is free"));
        // the toast goes, and with 1P on a pad nothing asks again
        m.takeover_tick(TOAST, &[p, other]);
        assert_eq!(m.takeover.toast, None);
        assert!(!m.takeover_open(other, "Other".into()));
        assert_eq!(m.takeover_step(Dev::Keys, press(|k| k.back = true)), None);
    }

    #[test]
    fn no_and_esc_keep_the_keyboard_until_replugged_the_wait_asks_again() {
        let p = pad(5);
        for how in 0..4 {
            let mut m = keys_menu();
            assert!(m.takeover_open(p, "Pad".into()));
            m.takeover_tick(0.016, &[p]);
            match how {
                0 => drop(m.takeover_step(Dev::Pad(p), press(|k| k.back = true))),
                1 => {
                    // the keyboard picks No as the pad would
                    m.takeover_step(Dev::Keys, press(|k| k.down = true));
                    m.takeover_step(Dev::Keys, press(|k| k.ok = true));
                }
                2 => drop(m.takeover_step(Dev::Keys, press(|k| k.back = true))),
                _ => m.takeover_tick(WAIT, &[p]),
            }
            assert!(!m.takeover_asking(), "{how}");
            assert_eq!(m.p1, Some(Dev::Keys));
            if how == 3 {
                // timed out: the pad's next button asks again
                assert!(m.takeover_open(p, "Pad".into()));
                continue;
            }
            // not again while plugged in; 1P's device changing, or unplugged and back, it asks again
            assert!(!m.takeover_open(p, "Pad".into()));
            m.p1 = Some(Dev::Keys);
            m.takeover_follow_p1();
            assert!(m.takeover_open(p, "Pad".into()));
            m.takeover_answer(false, &mut Vec::new());
            assert!(!m.takeover_open(p, "Pad".into()));
            m.takeover_tick(0.016, &[]);
            assert!(m.takeover_open(p, "Pad".into()));
        }
    }

    #[test]
    fn only_menus_with_1p_on_keys() {
        let p = pad(5);
        let may = |m: Menu| m.clone().takeover_open(p, "Pad".into());
        assert!(may(keys_menu()));
        assert!(may(Menu { screen: Screen::Graphics, ..keys_menu() }));
        // a pad has 1P, or this pad has a seat already
        assert!(!may(Menu { p1: Some(Dev::Pad(pad(9))), ..keys_menu() }));
        assert!(!may(Menu { seats: [Some(Dev::Keys), Some(Dev::Pad(p)), None, None], ..keys_menu() }));
        // the splash, the screens a press joins on, the pause menu, mid-match
        for screen in [Screen::Press, Screen::Assign, Screen::Chars, Screen::Confirm, Screen::Lobby, Screen::Playing] {
            assert!(!may(Menu { screen, ..keys_menu() }), "{screen:?}");
        }
        // the online menus before the lobby ask too
        assert!(may(Menu { screen: Screen::Online, ..keys_menu() }));
        assert!(!may(Menu { paused: true, ..keys_menu() }));
        // online, the keyboard that typed the code holds 1P: a pad with no seat to join asks; one that can join, joins
        for screen in [Screen::Lobby, Screen::Chars] {
            let mut m = Menu { screen, seats: [Some(Dev::Keys), None, None, None], ..keys_menu() };
            m.net.go = Some(super::super::online::Go::Code);
            m.net.me = "me".into();
            m.net.room = Some(crate::net::Room::default());
            assert!(may(m.clone()), "{screen:?}");
            assert!(!may(Menu { doubles: true, seats: [Some(Dev::Keys), Some(Dev::Open), None, None], ..m }), "{screen:?}");
        }
    }

    /// B796: online, a window behind another doesn't ask (a pad's Yes wouldn't reach it); offline it still does.
    #[test]
    fn online_asks_only_in_the_focused_window() {
        let mut m = Menu { screen: Screen::Online, ..keys_menu() };
        assert!(m.takeover_reaches(false), "offline menus hear pads in the background as before");
        m.net.go = Some(super::super::online::Go::Code);
        assert!(m.takeover_reaches(true));
        assert!(!m.takeover_reaches(false));
    }

    #[test]
    fn taps_choose() {
        let p = pad(5);
        let mut m = keys_menu();
        m.takeover_open(p, "Pad".into());
        m.takeover_tick(0.016, &[p]);
        // a hover highlights, a tap on Yes chooses it
        assert_eq!(m.takeover_point(pointer::Act::Row(1, pointer::OK), false), Some(vec![Effect::Sound(0)]));
        assert_eq!(m.takeover_point(pointer::Act::Row(0, pointer::OK), true), Some(vec![Effect::Sound(0), Effect::Sound(2)]));
        assert_eq!(m.p1, Some(Dev::Pad(p)));
        // drawn with its two pills to tap, over everything, at any aspect (centre-pinned)
        let mut m = keys_menu();
        m.takeover_open(p, "Pad".into());
        let (hits, outside) = super::super::pointer::tests::hits(&m);
        assert_eq!(hits.len(), 2);
        assert!(hits.iter().all(|h| h.anchor == Anchor::Centre));
        assert_eq!(outside, Some(pointer::Act::Row(1, pointer::OK)));
    }

    /// B752: the splash taken by a tap (the screen's, the keyboard's seat): the on-screen pad's first press takes 1P
    /// and the tap's seat, then works the main menu (its stick moves the hand), and stays 1P
    #[test]
    fn the_on_screen_pad_takes_what_a_tap_took() {
        let (t, p) = (pad(4), pad(5));
        let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..default() };
        // before the fix: another pad's press, dropped
        assert_eq!(m.step(Dev::Pad(t), press(|k| k.down = true)), vec![]);
        assert_eq!(m.sel, 0);
        m.takeover.touch = Some(t);
        m.touch_pad_takes_taps(Dev::Pad(t));
        assert_eq!((m.p1, m.seats[0]), (Some(Dev::Pad(t)), Some(Dev::Pad(t))));
        assert!(!m.step(Dev::Pad(t), press(|k| k.down = true)).is_empty());
        assert_ne!(m.sel, 0);
        // a real pad does nothing of the kind (it asks, `takeover_open`)
        let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Keys), seats: [Some(Dev::Keys), None, None, None], ..default() };
        m.takeover.touch = Some(t);
        m.touch_pad_takes_taps(Dev::Pad(p));
        assert_eq!((m.p1, m.seats[0]), (Some(Dev::Keys), Some(Dev::Keys)));
        // nor the on-screen pad while a real pad's prompt is up: it answers that as the screen's
        assert!(m.takeover_open(p, "Pad".into()));
        m.touch_pad_takes_taps(Dev::Pad(t));
        assert_eq!(m.p1, Some(Dev::Keys));
        // the on-screen pad already 1P, the keyboard's seat elsewhere (a real keyboard on 2P) is left alone
        let mut m = Menu { screen: Screen::Main, p1: Some(Dev::Pad(t)), seats: [Some(Dev::Pad(t)), Some(Dev::Keys), None, None], ..default() };
        m.takeover.touch = Some(t);
        m.touch_pad_takes_taps(Dev::Pad(t));
        assert_eq!(m.seats, [Some(Dev::Pad(t)), Some(Dev::Keys), None, None]);
    }
}
