//! F85: the player's name on the Daily challenge's boards. It is the online name (Settings › Online & Mods' Name, kept
//! in online.txt). While it is still the default "Player", a finished run doesn't go onto the board: the name keys
//! come up over the page first, and Save puts the run there under the new name. ○ closes them without a name: the run
//! stays off the board this visit until Refresh asks again. Start (keyboard: N), or a tap on the Leaderboard's name
//! line, changes the name any time from the page; Save also puts the day's finished runs on their boards again under
//! it (a re-post replaces the entry: same id).

use super::super::online::Fx;
use super::super::{Draw, INK, osk, pointer};
use super::*;

/// The longest name (in characters): the board's own cut (`entry_of`) and the online name's.
const NAME_MAX: usize = 16;
/// The name line's height under the Leaderboard.
pub(super) const NAME_H: f32 = 16.0;
/// A Doubles daily partner's word in the team's name (`daily_launch`).
const PARTNERS: [&str; 2] = ["Player 2", "Computer"];

/// The name keys while they're up over the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Naming {
    /// The name so far.
    pub text: String,
    /// The page's row to come back to (the keys' cursor is the menu's `sel` meanwhile).
    pub back: usize,
    /// Opened by a finished run waiting on a name (Save posts it).
    pub ask: bool,
}

impl Menu {
    /// Whether the name the boards would show is still the default one (or blank).
    pub(super) fn daily_name_default(&self) -> bool {
        let n = self.daily_name();
        n.trim().is_empty() || n.trim().eq_ignore_ascii_case(&crate::net::Online::default().name)
    }

    /// The name keys are up over the Daily page.
    pub(in crate::play::main_menu) fn daily_naming(&self) -> bool {
        self.screen == Screen::Online && self.net.daily.open && self.net.daily.naming.is_some()
    }

    /// The page's highlighted row: under the keys, the one they came from.
    pub(super) fn daily_row(&self) -> usize {
        self.net.daily.naming.as_ref().map_or(self.sel, |n| n.back)
    }

    /// The entry the shown run puts on its board now: none while nothing is left to post, or while the name is still
    /// the default one (a Team up lobby's team run goes under its team's names, as before).
    pub(super) fn daily_post(&self) -> Option<Entry> {
        let d = &self.net.daily;
        let kind = d.kind();
        if kind != Kind::Team && self.daily_name_default() {
            return None;
        }
        d.shown().filter(|r| r.over && !r.posted).map(|r| d.entry_of(r, kind, &self.daily_name()))
    }

    /// Before the shown run goes onto its board: the name keys up when the name is still the default one (not after
    /// they were closed this visit, nor over a Team up lobby's page).
    pub(super) fn daily_name_ask(&mut self) {
        let d = &self.net.daily;
        let waits = d.shown().is_some_and(|r| r.over && !r.posted);
        if waits && !d.team && d.naming.is_none() && !d.name_later && self.daily_name_default() {
            self.daily_name_open(true);
        }
    }

    /// The name keys up over the page (`ask`: a run waits on the name; they start blank, else on the name as it is).
    pub(super) fn daily_name_open(&mut self, ask: bool) {
        let text = if self.daily_name_default() { String::new() } else { self.daily_name() };
        self.net.daily.naming = Some(Naming { text, back: self.sel, ask });
        self.sel = osk::START;
    }

    /// A press on the name keys: they type, Delete / Clear, Save (a name that isn't blank or the default one), ○
    /// closes them.
    pub(super) fn daily_name_step(&mut self, k: Press, out: &mut Vec<Effect>) {
        let did = osk::step(&mut self.sel, k, out);
        let Some(n) = self.net.daily.naming.as_mut() else { return };
        match did {
            osk::Did::Type(c) => typed(&mut n.text, c.to_ascii_uppercase()),
            osk::Did::Space => typed(&mut n.text, ' '),
            osk::Did::Delete => _ = n.text.pop(),
            osk::Did::Clear => n.text.clear(),
            osk::Did::Done => self.daily_name_save(out),
            osk::Did::Close => {
                // the run waiting on the name stays off the board until Refresh asks again
                let n = self.net.daily.naming.take().unwrap_or_default();
                self.net.daily.name_later |= n.ask;
                self.sel = n.back;
            }
            osk::Did::Nothing => {}
        }
    }

    /// Save: the name kept (online.txt), the keys down; the day's finished runs onto their boards under it.
    fn daily_name_save(&mut self, out: &mut Vec<Effect>) {
        let Some(text) = self.net.daily.naming.as_ref().map(|n| n.text.trim().to_string()) else { return };
        if !savable(&text) {
            // Save's sound taken back: nothing kept
            if out.last() == Some(&Effect::Sound(2)) {
                out.pop();
            }
            return out.push(Effect::Sound(1));
        }
        let old = self.daily_name();
        self.net.cfg.get_or_insert_with(crate::net::Online::default).name = text.clone();
        out.push(Effect::Online(Fx::SaveCfg));
        let d = &mut self.net.daily;
        let back = d.naming.take().map_or(self.sel, |n| n.back);
        (self.sel, d.name_later) = (back, false);
        // a Doubles daily's team goes by the new name too
        let s = &mut d.saved;
        for run in [s.doubles.as_mut(), s.modded.doubles.as_mut()].into_iter().flatten() {
            if let Some(t) = run.team.as_mut()
                && let Some(p) = PARTNERS.iter().find(|p| *t == team_name(&old, p))
            {
                *t = team_name(&text, p);
            }
        }
        save(&d.saved);
        // the same name: the boards already have it (a run waiting on a name had the default one, never this)
        if text != old {
            self.daily_repost();
        }
    }

    /// The day's finished Singles and Doubles daily runs (Stock and Modded) put on their boards again under the name
    /// (each replaces its entry); the shown board read again.
    fn daily_repost(&mut self) {
        let shown = self.net.daily.modded;
        let name = self.daily_name();
        for modded in [false, true] {
            self.net.daily.modded = modded;
            for kind in [Kind::Singles, Kind::Doubles] {
                let d = &self.net.daily;
                let Some(e) = d.run_of(kind).filter(|r| r.over).map(|r| d.entry_of(r, kind, &name)) else { continue };
                fetch(d.board_of(kind), &d.saved.day, kind == Kind::Doubles, d.stock(kind), Some(e));
            }
        }
        self.net.daily.modded = shown;
        if self.net.daily.shown().is_none_or(|r| !r.over) {
            self.daily_refresh();
        }
    }

    /// A character typed on the keyboard into the name (`None`: Backspace).
    pub(in crate::play::main_menu) fn daily_name_type(&mut self, c: Option<char>) {
        let Some(n) = self.net.daily.naming.as_mut() else { return };
        match c {
            Some(c) => typed(&mut n.text, c),
            None => _ = n.text.pop(),
        }
    }

    /// The name keys' legend.
    pub(super) fn daily_name_legend(&self) -> Vec<(super::super::legend::Act, &'static str)> {
        let ok = self.net.daily.naming.as_ref().is_some_and(|n| savable(n.text.trim()));
        osk::legend(self.sel, ok.then_some("Save"))
    }
}

/// Whether a name may be saved: not blank, not the default one.
fn savable(n: &str) -> bool {
    !n.is_empty() && !n.eq_ignore_ascii_case(&crate::net::Online::default().name)
}

/// `c` onto the name: a space or what the menu font draws, up to [`NAME_MAX`].
fn typed(text: &mut String, c: char) {
    if text.chars().count() < NAME_MAX && (c == ' ' || super::super::FONT.iter().any(|r| r.contains(c))) {
        text.push(c);
    }
}

/// The page, and the name keys over it while they're up (the page drawn on the row they came from).
pub(in crate::play::main_menu) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let Some(n) = m.net.daily.naming.as_ref() else { return super::draw::layout(d, m, hand_x) };
    let under = Menu { sel: n.back, ..m.clone() };
    super::draw::layout(d, &under, hand_x);
    let title = if n.ask { "Your name for the leaderboard (others see it)" } else { "Your name (the leaderboard and other players see it)" };
    let full = n.text.chars().count() >= NAME_MAX;
    osk::draw(d, &n.text, m.sel, hand_x, osk::Look { title: Some(title), space: "Space", done: "Save", full });
}

/// The Leaderboard's name line at `y`: the name the runs go under, a tap (or Start) to change it.
pub(super) fn name_line(d: &mut Draw, m: &Menu, [x, y, w]: [f32; 3]) {
    if m.net.daily.team {
        return;
    }
    let line = if m.daily_name_default() { "Set your name for the leaderboard".to_string() } else { format!("Playing as {}  -  change name", m.daily_name()) };
    d.label(&line, x + w / 2.0, y, 11.0, w, INK);
    d.hit([x, y - 2.0, w, NAME_H], pointer::press(|p| p.name = true));
}


/// The keyboard while the name keys are up (`names::typing`): letters, Space and Backspace go into the name, not to the
/// menu's keys; Enter (a phone keyboard's Return) puts the cursor on Save, which the menu's OK then takes (a phone's
/// Return taps it).
pub(in crate::play::main_menu) fn name_keys(
    menu: &mut Menu,
    keys: &mut bevy::prelude::ButtonInput<bevy::prelude::KeyCode>,
    typed: &mut bevy::prelude::MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut pending: Option<&mut pointer::Pending>,
) {
    use bevy::input::keyboard::Key;
    let mut save = |menu: &mut Menu, tap: bool| {
        menu.sel = osk::DONE;
        if let Some(p) = pending.as_mut().filter(|_| tap) {
            p.0.push((pointer::Act::Row(osk::DONE, pointer::OK), true));
        }
    };
    for e in typed.read().filter(|e| e.state.is_pressed()) {
        match &e.logical_key {
            Key::Character(c) if c.contains(['\n', '\r']) => save(menu, true),
            Key::Character(c) => {
                if !e.repeat {
                    c.chars().for_each(|c| menu.daily_name_type(Some(c)));
                }
                keys.clear_just_pressed(e.key_code);
            }
            Key::Space => {
                menu.daily_name_type(Some(' '));
                keys.clear_just_pressed(e.key_code);
            }
            Key::Backspace => {
                menu.daily_name_type(None);
                keys.clear_just_pressed(e.key_code);
            }
            Key::Enter => save(menu, false),
            _ => {}
        }
    }
    #[cfg(target_arch = "wasm32")]
    for c in crate::web::typed().chars() {
        match c {
            '\u{8}' => menu.daily_name_type(None),
            '\n' => save(menu, true),
            c => menu.daily_name_type(Some(c)),
        }
    }
}
