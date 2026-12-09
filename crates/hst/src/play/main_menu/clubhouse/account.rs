//! F113: the Profile pop-up's Account code row and its own pop-up over home. The account is optional
//! (`net::account`): without one everything stays on this install, as before. With none, the pop-up offers Make an
//! account code (a fresh code, shown at once) and I have a code (the code keys: typing the code from another install
//! brings its account here, and the name it goes by once found online). With one, it shows the code and the ID's tag
//! the Daily leaderboards show, and offers Enter another code and Stop using this code (pressed twice: the code is the
//! only way back to the account). ○ goes back to the Profile pop-up.

use super::super::names::default_name;
use super::super::online::Fx;
use super::super::osk;
use super::*;
use crate::net::account;

/// The pop-up's rows (either way there are two).
const ROWS: usize = 2;
/// The longest name taken from the account's record: the online name's (Settings' Name keys).
const NAME_MAX: usize = 16;
/// The longest code typed (`HST-` and four groups of four with dashes, a little slack).
const TYPED_MAX: usize = 26;

/// The Account code pop-up's state while it's up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::play::main_menu) struct Pop {
    pub row: usize,
    /// The code keys are up: the code typed so far, and their cursor.
    pub typing: Option<(String, usize)>,
    /// The line under the rows after a press (a code taken or refused).
    pub note: Option<&'static str>,
    /// Stop using this code was pressed once: the next press on it forgets the code.
    pub stopping: bool,
}

/// What the pop-up shows of the account in use: its code and ID tag.
fn shown() -> Option<(String, String)> {
    account::current().map(|a| (a.code(), a.tag()))
}

impl Menu {
    /// ✕ on the Profile pop-up's Account code row: its pop-up, on its first row.
    pub(super) fn account_code_open(&mut self, out: &mut Vec<Effect>) {
        self.club.account = Some(Pop::default());
        out.push(Effect::Sound(2));
    }

    /// The code keys are up over home.
    pub(in crate::play::main_menu) fn account_code_typing(&self) -> bool {
        self.screen == Screen::Main && self.club.account.as_ref().is_some_and(|p| p.typing.is_some())
    }

    /// A row (or, with the code keys up, a key) chosen by the pointer; the one it was on.
    pub(in crate::play::main_menu) fn account_code_choose(&mut self, i: usize) -> Option<usize> {
        let p = self.club.account.as_mut()?;
        Some(match p.typing.as_mut() {
            Some((_, at)) => std::mem::replace(at, i),
            None => std::mem::replace(&mut p.row, i.min(ROWS - 1)),
        })
    }

    /// A press while the pop-up is up (it takes them all); whether it was up.
    pub(super) fn account_code_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(p) = self.club.account.as_mut() else { return false };
        if let Some((text, at)) = p.typing.as_mut() {
            match osk::step(at, k, out) {
                osk::Did::Type(c) => typed(text, c),
                osk::Did::Space => {}
                osk::Did::Delete => _ = text.pop(),
                osk::Did::Clear => text.clear(),
                osk::Did::Close => p.typing = None,
                osk::Did::Done => self.account_code_enter(out),
                osk::Did::Nothing => {}
            }
            return true;
        }
        if k.up || k.down {
            let mut r = p.row;
            super::super::step_rows(k, ROWS, &mut r, out);
            (p.row, p.stopping) = (r, false);
        } else if k.back {
            self.club.account = None;
            out.push(Effect::Sound(1));
        } else if k.ok {
            let has = account::current().is_some();
            match (has, p.row) {
                (false, 0) => {
                    account::make();
                    p.note = Some("Your code is ready. Write it down: it brings this profile to another install.");
                    out.push(Effect::Sound(2));
                }
                (true, 1) if !p.stopping => {
                    p.stopping = true;
                    out.push(Effect::Sound(0));
                }
                (true, 1) => {
                    account::forget();
                    (p.row, p.stopping, p.note) = (0, false, Some("No code now: everything stays on this install."));
                    out.push(Effect::Sound(2));
                }
                _ => {
                    (p.typing, p.stopping) = (Some((String::new(), osk::START)), false);
                    out.push(Effect::Sound(2));
                }
            }
        }
        true
    }

    /// The code keys' Use: the typed code's account in use from now on (its name comes over once found online), or a
    /// buzz and why for anything that isn't a code.
    fn account_code_enter(&mut self, out: &mut Vec<Effect>) {
        let Some(p) = self.club.account.as_mut() else { return };
        let text = p.typing.as_ref().map(|t| t.0.clone()).unwrap_or_default();
        if account::Account::from_code(&text).is_none() {
            if out.last() == Some(&Effect::Sound(2)) {
                out.pop();
            }
            p.note = Some("That isn't an account code: HST and 16 letters or digits.");
            return out.push(Effect::Sound(1));
        }
        account::enter(&text);
        (p.typing, p.row, p.note) = (None, 0, Some("Code taken: your name comes over once it's found online."));
    }

    /// A character typed on the keyboard into the code (`None`: Backspace).
    pub(in crate::play::main_menu) fn account_code_type(&mut self, c: Option<char>) {
        let Some((text, _)) = self.club.account.as_mut().and_then(|p| p.typing.as_mut()) else { return };
        match c {
            Some(c) => typed(text, c),
            None => _ = text.pop(),
        }
    }

    /// Every frame: the account's name kept on its record, and a name found for an entered code made the profile's.
    pub(super) fn account_code_due(&mut self, out: &mut Vec<Effect>) {
        // the tests never reach the network or the player's account
        if cfg!(test) {
            return;
        }
        let Some(cfg) = self.net.cfg.as_mut() else { return };
        let name = cfg.name.trim().to_string();
        if let Some(n) = account::sync(&name, default_name(&name)) {
            cfg.name = n.chars().take(NAME_MAX).collect();
            out.push(Effect::Online(Fx::SaveCfg));
        }
    }

    /// The pop-up's legend (`None`: it isn't up).
    pub(super) fn account_code_legend(&self) -> Option<Vec<(super::super::legend::Act, &'static str)>> {
        use super::super::legend::Act as L;
        let p = self.club.account.as_ref()?;
        if let Some((text, at)) = &p.typing {
            return Some(osk::legend(*at, account::Account::from_code(text).is_some().then_some("Use")));
        }
        Some(vec![(L::UpDown, "Move"), (L::Ok, "Choose"), (L::Back, "Back")])
    }
}

/// `c` onto the code: letters and digits (upper case) and dashes, up to [`TYPED_MAX`].
fn typed(text: &mut String, c: char) {
    if text.chars().count() < TYPED_MAX && (c.is_ascii_alphanumeric() || c == '-') {
        text.push(c.to_ascii_uppercase());
    }
}

/// The pop-up over the Profile pop-up: what the account is (or that there's none), its two rows, the note; the code
/// keys over it while they're up.
pub(super) fn popup(d: &mut Draw, m: &Menu) {
    let Some(p) = m.club.account.as_ref() else { return };
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 48.0);
    d.anchor = Anchor::Centre;
    d.popup(Some(pointer::Act::Press(Press { back: true, ..Press::default() })));
    let acct = shown();
    let lines: Vec<String> = match &acct {
        Some((code, tag)) => vec![format!("Your code: {code}"), format!("Your ID on the leaderboards: {tag}")],
        None => vec!["Optional. No email or password: just a code.".into(), "It keeps your name and leaderboard ID on any install.".into()],
    };
    let rows: [&str; ROWS] = match (&acct, p.stopping) {
        (Some(_), false) => ["Enter another code", "Stop using this code"],
        (Some(_), true) => ["Enter another code", "Press again to stop using it"],
        (None, _) => ["Make an account code", "I have a code"],
    };
    let (sw, sh) = (340.0, 70.0 + 16.0 * lines.len() as f32 + 40.0 * ROWS as f32 + 34.0);
    let [sx, sy] = [320.0 - sw / 2.0, 224.0 - sh / 2.0];
    d.box3([sx, sy, sw, sh], 14.0, [Some(INK), Some(WHITE), Some(super::super::CREAM)], 128.0);
    d.label("Account code", sx + sw / 2.0, sy + 14.0, 14.0, sw - 20.0, super::super::BROWN);
    for (i, l) in lines.iter().enumerate() {
        d.label(l, sx + sw / 2.0, sy + 38.0 + 16.0 * i as f32, 11.0, sw - 24.0, INK);
    }
    let top = sy + 46.0 + 16.0 * lines.len() as f32;
    for (i, words) in rows.iter().enumerate() {
        let rect = [sx + 10.0, top + 40.0 * i as f32, sw - 20.0, 32.0];
        super::super::side_button(d, rect, words, p.row == i && p.typing.is_none(), false);
        if p.typing.is_none() {
            d.hit(rect, pointer::Act::Row(i, pointer::OK));
        }
    }
    let help = p.note.unwrap_or(match (&acct, p.row) {
        (Some(_), 1) => "Write the code down first: it's the only way back to this account.",
        (Some(_), _) => "Keep your code private: anyone with it can play as you.",
        (None, 0) => "Makes a new code for this profile.",
        (None, _) => "Type the code from your other install.",
    });
    d.label(help, sx + sw / 2.0, sy + sh - 28.0, 10.0, sw - 20.0, super::super::BROWN);
    if let Some((text, at)) = &p.typing {
        let full = text.chars().count() >= TYPED_MAX;
        osk::draw(d, text, *at, 0.0, osk::Look { title: Some("Your account code (HST-XXXX-XXXX-XXXX-XXXX)"), space: "Space", done: "Use", full });
    }
}

/// The keyboard while the code keys are up (`names::typing`): letters, digits and Backspace go into the code; Enter
/// (a phone keyboard's Return) puts the cursor on Use, which the menu's OK then takes (a phone's Return taps it).
pub(in crate::play::main_menu) fn account_keys(
    menu: &mut Menu,
    keys: &mut bevy::prelude::ButtonInput<bevy::prelude::KeyCode>,
    typed: &mut bevy::prelude::MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut pending: Option<&mut pointer::Pending>,
) {
    use bevy::input::keyboard::Key;
    let mut done = |menu: &mut Menu, tap: bool| {
        if let Some((_, at)) = menu.club.account.as_mut().and_then(|p| p.typing.as_mut()) {
            *at = osk::DONE;
        }
        if let Some(p) = pending.as_mut().filter(|_| tap) {
            p.0.push((pointer::Act::Row(osk::DONE, pointer::OK), true));
        }
    };
    for e in typed.read().filter(|e| e.state.is_pressed()) {
        match &e.logical_key {
            Key::Character(c) if c.contains(['\n', '\r']) => done(menu, true),
            Key::Character(c) => {
                if !e.repeat {
                    c.chars().for_each(|c| menu.account_code_type(Some(c)));
                }
                keys.clear_just_pressed(e.key_code);
            }
            Key::Space => {
                keys.clear_just_pressed(e.key_code);
            }
            Key::Backspace => {
                menu.account_code_type(None);
                keys.clear_just_pressed(e.key_code);
            }
            Key::Enter => done(menu, false),
            _ => {}
        }
    }
    #[cfg(target_arch = "wasm32")]
    for c in crate::web::typed().chars() {
        match c {
            '\u{8}' => menu.account_code_type(None),
            '\n' => done(menu, true),
            c => menu.account_code_type(Some(c)),
        }
    }
}
