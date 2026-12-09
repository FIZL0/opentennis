//! F113: the Profile pop-up's Account row and its own pop-up over home. The account is optional (`net::account`):
//! without one everything stays on this install, as before. F122 (concept K28, option A): the pop-up is called
//! Account. With none, it says what an account keeps and offers Make an account and Import code. With one, the code
//! sits in its own card with a Copy button, the leaderboard ID under it, then Copy code, Import code and a red Remove
//! account. Copy puts the code on the system clipboard (desktop, browser, iOS and Android) and shows Copied for a
//! moment. Import code reads the clipboard: a code there opens the Import code pop-up with it filled in (Use / Type
//! it); with none, the code keys open, whose Paste key reads the clipboard again. Remove account opens its own red
//! pop-up: the code once more with Copy, Keep it (chosen first) and Remove. ○ steps back one pop-up at a time.

use super::super::names::default_name;
use super::super::online::Fx;
use super::super::osk;
use super::*;
use crate::net::account;

/// The longest name taken from the account's record: the online name's (Settings' Name keys).
const NAME_MAX: usize = 16;
/// The longest code typed (`HST-` and four groups of four with dashes, a little slack).
const TYPED_MAX: usize = 26;
/// How long Copied shows, in frames.
const COPIED_FRAMES: u16 = 90;
/// The Remove account pop-up's choices: Keep it, Remove, and the code card's Copy.
const KEEP: usize = 0;
const REMOVE: usize = 1;
const CARD_COPY: usize = 2;
/// The Import code pop-up's choices.
const USE: usize = 0;
const TYPE_IT: usize = 1;
/// The red of Remove account (on the 0–128 scale the menus use).
const RED: [f32; 3] = [104.0, 30.0, 26.0];
const RED_ON: [f32; 3] = [128.0, 44.0, 38.0];
const RED_INK: [f32; 3] = [88.0, 18.0, 14.0];

/// The clipboard read Import code (or the code keys' Paste) asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::play::main_menu) enum Paste {
    #[default]
    No,
    /// Asked this frame (`clip` reads it).
    Ask,
    /// The browser's read is under way: its answer comes a frame or more later.
    Waiting,
}

/// The Account pop-up's state while it's up.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::play::main_menu) struct Pop {
    pub row: usize,
    /// The code keys are up: the code typed so far, and their cursor.
    pub typing: Option<(String, usize)>,
    /// The line under the rows after a press (a code taken or refused).
    pub note: Option<&'static str>,
    /// The Remove account pop-up is up, on this choice.
    pub removing: Option<usize>,
    /// The Import code pop-up is up: the code read off the clipboard, and the choice.
    pub import: Option<(String, usize)>,
    /// Copy was pressed: `clip` writes the code to the clipboard.
    pub copy: bool,
    pub paste: Paste,
    /// Frames Copied still shows.
    pub copied: u16,
}

/// What the pop-up shows of the account in use: its code and ID tag.
fn shown() -> Option<(String, String)> {
    account::current().map(|a| (a.code(), a.tag()))
}

/// The pop-up's rows, with an account or without.
fn rows(has: bool) -> &'static [&'static str] {
    if has { &["Copy code", "Import code", "Remove account"] } else { &["Make an account", "Import code"] }
}

/// A code read off the clipboard (spaces and line ends around it dropped), if it is one.
fn code_in(text: &str) -> Option<String> {
    let t = text.trim();
    account::is_code(t).then(|| t.to_ascii_uppercase())
}

impl Menu {
    /// ✕ on the Profile pop-up's Account row: its pop-up, on its first row.
    pub(super) fn account_code_open(&mut self, out: &mut Vec<Effect>) {
        self.club.account = Some(Pop::default());
        out.push(Effect::Sound(2));
    }

    /// The code keys are up over home.
    pub(in crate::play::main_menu) fn account_code_typing(&self) -> bool {
        self.screen == Screen::Main && self.club.account.as_ref().is_some_and(|p| p.typing.is_some())
    }

    /// A row (or, with the code keys up, a key; with Remove account or Import code up, their choice) chosen by the
    /// pointer; the one it was on.
    pub(in crate::play::main_menu) fn account_code_choose(&mut self, i: usize) -> Option<usize> {
        let n = rows(account::current().is_some()).len();
        let p = self.club.account.as_mut()?;
        Some(if let Some((_, at)) = p.typing.as_mut() {
            std::mem::replace(at, i)
        } else if let Some(r) = p.removing.as_mut() {
            std::mem::replace(r, i.min(CARD_COPY))
        } else if let Some((_, r)) = p.import.as_mut() {
            std::mem::replace(r, i.min(TYPE_IT))
        } else {
            std::mem::replace(&mut p.row, i.min(n - 1))
        })
    }

    /// A press while the pop-up is up (it takes them all); whether it was up.
    pub(super) fn account_code_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let has = account::current().is_some();
        let Some(p) = self.club.account.as_mut() else { return false };
        if let Some((text, at)) = p.typing.as_mut() {
            match osk::step(at, k, out) {
                osk::Did::Type(c) => typed(text, c),
                // the wide key is Paste here
                osk::Did::Space => p.paste = Paste::Ask,
                osk::Did::Delete => _ = text.pop(),
                osk::Did::Clear => text.clear(),
                osk::Did::Close => p.typing = None,
                osk::Did::Done => self.account_code_enter(out),
                osk::Did::Nothing => {}
            }
            return true;
        }
        if let Some(r) = p.removing {
            if k.left || k.right {
                p.removing = Some(if r == KEEP { REMOVE } else { KEEP });
                out.push(Effect::Sound(0));
            } else if k.up || k.down {
                p.removing = Some(if k.up { CARD_COPY } else { KEEP });
                out.push(Effect::Sound(0));
            } else if k.back || k.ok && r == KEEP {
                p.removing = None;
                out.push(Effect::Sound(1));
            } else if k.ok && r == CARD_COPY {
                p.copy = true;
                out.push(Effect::Sound(2));
            } else if k.ok {
                account::forget();
                (p.removing, p.row, p.note) = (None, 0, Some("Account removed: everything stays on this install."));
                out.push(Effect::Sound(2));
            }
            return true;
        }
        if let Some((code, r)) = p.import.as_mut() {
            if k.left || k.right || k.up || k.down {
                *r = if *r == USE { TYPE_IT } else { USE };
                out.push(Effect::Sound(0));
            } else if k.back {
                p.import = None;
                out.push(Effect::Sound(1));
            } else if k.ok && *r == USE {
                let code = std::mem::take(code);
                p.import = None;
                self.account_code_take(&code, out);
            } else if k.ok {
                let code = std::mem::take(code);
                (p.import, p.typing) = (None, Some((code, osk::DONE)));
                out.push(Effect::Sound(2));
            }
            return true;
        }
        if k.up || k.down {
            super::super::step_rows(k, rows(has).len(), &mut p.row, out);
        } else if k.back {
            self.club.account = None;
            out.push(Effect::Sound(1));
        } else if k.ok {
            match (has, p.row) {
                (false, 0) => {
                    account::make();
                    p.note = Some("Your account is ready. Copy the code and keep it: it brings this profile to another install.");
                }
                (true, 0) => p.copy = true,
                (true, 2) => p.removing = Some(KEEP),
                _ => p.paste = Paste::Ask,
            }
            out.push(Effect::Sound(2));
        }
        true
    }

    /// The code keys' Use: the typed code's account taken, or a buzz and why for anything that isn't a code.
    fn account_code_enter(&mut self, out: &mut Vec<Effect>) {
        let Some(p) = self.club.account.as_mut() else { return };
        let text = p.typing.as_ref().map(|t| t.0.clone()).unwrap_or_default();
        if !account::is_code(&text) {
            if out.last() == Some(&Effect::Sound(2)) {
                out.pop();
            }
            p.note = Some("That isn't an account code: HST and 16 letters or digits.");
            return out.push(Effect::Sound(1));
        }
        self.account_code_take(&text, out);
    }

    /// Code `text` (already checked) in use from now on: its name comes over once found online.
    fn account_code_take(&mut self, text: &str, out: &mut Vec<Effect>) {
        let Some(p) = self.club.account.as_mut() else { return };
        account::enter(text);
        (p.typing, p.row, p.note) = (None, 0, Some("Code taken: your name and progress come over once it's found online."));
        if out.last() != Some(&Effect::Sound(2)) {
            out.push(Effect::Sound(2));
        }
    }

    /// The clipboard's answer to Import code or the keys' Paste (`None`: no text on it). `again`: the browser wants
    /// another tap before it lets the game read it (iOS Safari).
    pub(in crate::play::main_menu) fn account_pasted(&mut self, text: Option<String>, again: bool, out: &mut Vec<Effect>) {
        let Some(p) = self.club.account.as_mut() else { return };
        p.paste = if again { Paste::Waiting } else { Paste::No };
        let code = text.as_deref().and_then(code_in);
        match (code, p.typing.as_mut()) {
            _ if again => {
                p.note = Some("Tap again to let the game read the clipboard.");
                return;
            }
            (Some(c), Some((t, at))) => (*t, *at) = (c, osk::DONE),
            (None, Some(_)) => {
                p.note = Some("No account code on the clipboard: copy yours, or type it.");
                return out.push(Effect::Sound(1));
            }
            (Some(c), None) => p.import = Some((c, USE)),
            (None, None) => {
                p.typing = Some((String::new(), osk::START));
                p.note = Some("No account code on the clipboard: type it, or copy it and press Paste.");
            }
        }
        out.push(Effect::Sound(2));
    }

    /// The clipboard's answer to Copy: whether the code went on it, or (`None`) the browser's own card took it.
    pub(in crate::play::main_menu) fn account_copied(&mut self, done: Option<bool>) {
        let Some(p) = self.club.account.as_mut() else { return };
        p.copy = false;
        match done {
            Some(true) => p.copied = COPIED_FRAMES,
            Some(false) => p.note = Some("Couldn't reach the clipboard: write the code down instead."),
            None => p.note = Some("Tap Copy on the code's card to put it on the clipboard."),
        }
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
            return Some(osk::legend(*at, account::is_code(text).then_some("Use")));
        }
        if p.removing.is_some() || p.import.is_some() {
            return Some(vec![(L::Move, "Move"), (L::Ok, "Choose"), (L::Back, "Back")]);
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

/// A button in Remove account's red (`on`: chosen, a white ring).
fn red_button(d: &mut Draw, [x, y, w, h]: [f32; 4], label: &str, on: bool) {
    d.pill_at([x, y, w, h], [INK, if on { GOLD } else { [100.0; 3] }, if on { RED_ON } else { RED }], 128.0);
    let size = (h * 0.55).min(24.0);
    d.label(label, x + w / 2.0, y + (h - size) / 2.0, size, w - h * 0.6, WHITE);
}

/// The code in its card (cream, a brown ring) with a Copy button at its right; a tap on Copy is choice `copy`.
fn code_card(d: &mut Draw, [x, y, w, h]: [f32; 4], code: &str, copy: usize, live: bool) {
    d.box3([x, y, w, h], 8.0, [Some(super::super::BROWN), Some([122.0, 106.0, 60.0]), Some([128.0, 124.0, 108.0])], 128.0);
    let (bw, bh) = (54.0, h - 12.0);
    let b = [x + w - bw - 6.0, y + 6.0, bw, bh];
    d.label(code, x + (w - bw - 6.0) / 2.0, y + (h - 14.0) / 2.0, 14.0, w - bw - 22.0, INK);
    d.pill_at(b, [INK, INK, [40.0, 36.0, 46.0]], 128.0);
    d.label("Copy", b[0] + bw / 2.0, b[1] + (bh - 11.0) / 2.0, 11.0, bw - 8.0, WHITE);
    if live {
        d.hit(b, pointer::Act::Row(copy, pointer::OK));
    }
}

/// Home dimmed under a pop-up, and the pop-up's tap-off (○).
fn dim(d: &mut Draw, alpha: f32) {
    d.anchor = Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], alpha);
    d.anchor = Anchor::Centre;
    d.popup(Some(pointer::Act::Press(Press { back: true, ..Press::default() })));
}

/// Two choices side by side at `y` in a box `[sx, sw]` wide; the second red when `red`.
fn pair(d: &mut Draw, sx: f32, sw: f32, y: f32, words: [&str; 2], at: usize, red: bool) {
    let w = (sw - 30.0) / 2.0;
    for (i, words) in words.into_iter().enumerate() {
        let rect = [sx + 10.0 + (w + 10.0) * i as f32, y, w, 32.0];
        if red && i == 1 {
            red_button(d, rect, words, at == i);
        } else {
            super::super::side_button(d, rect, words, at == i, false);
        }
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
    }
}

/// The Account pop-up over the Profile pop-up: what an account is (or its code card and leaderboard ID), its rows, the
/// line under them, Copied for a moment; Remove account or Import code over it while one is up, the code keys over
/// all while they're up.
pub(super) fn popup(d: &mut Draw, m: &Menu) {
    let Some(p) = m.club.account.as_ref() else { return };
    dim(d, 48.0);
    let acct = shown();
    let over = p.typing.is_some() || p.removing.is_some() || p.import.is_some();
    let names = rows(acct.is_some());
    // the head: the code card and the ID, or two lines on what an account keeps
    let head = 64.0;
    let (sw, sh) = (340.0, 40.0 + head + 40.0 * names.len() as f32 + 34.0);
    let [sx, sy] = [320.0 - sw / 2.0, 224.0 - sh / 2.0];
    d.box3([sx, sy, sw, sh], 14.0, [Some(INK), Some(WHITE), Some(super::super::CREAM)], 128.0);
    d.label("Account", sx + sw / 2.0, sy + 14.0, 14.0, sw - 20.0, super::super::BROWN);
    match &acct {
        Some((code, tag)) => {
            code_card(d, [sx + 14.0, sy + 36.0, sw - 28.0, 36.0], code, 0, !over);
            d.label(&format!("Leaderboard ID: {tag}"), sx + sw / 2.0, sy + 80.0, 11.0, sw - 24.0, INK);
        }
        None => {
            let lines = ["Keeps your name, progress, stats and leaderboard ID.", "No email or password: just a code."];
            for (i, l) in lines.iter().enumerate() {
                d.label(l, sx + sw / 2.0, sy + 46.0 + 18.0 * i as f32, 11.0, sw - 24.0, INK);
            }
        }
    }
    let top = sy + 40.0 + head;
    for (i, words) in names.iter().enumerate() {
        let rect = [sx + 10.0, top + 40.0 * i as f32, sw - 20.0, 32.0];
        if *words == "Remove account" {
            red_button(d, rect, words, p.row == i && !over);
        } else {
            super::super::side_button(d, rect, words, p.row == i && !over, false);
        }
        if !over {
            d.hit(rect, pointer::Act::Row(i, pointer::OK));
        }
    }
    let help = p.note.unwrap_or(match (&acct, p.row) {
        (Some(_), 1) | (None, 1) => "Import: paste or type the code from your other install.",
        (Some(_), 2) => "Copy the code first: it's the only way back to this account.",
        (Some(_), _) => "Keep your code private: anyone with it can play as you.",
        (None, _) => "Makes a new code for this profile.",
    });
    d.label(help, sx + sw / 2.0, sy + sh - 28.0, 10.0, sw - 20.0, super::super::BROWN);
    if p.copied > 0 {
        let w = 80.0;
        d.pill_at([320.0 - w / 2.0, sy + sh + 8.0, w, 22.0], [INK, INK, [30.0, 26.0, 36.0]], 128.0);
        d.label("Copied", 320.0, sy + sh + 13.0, 12.0, w - 12.0, WHITE);
    }
    if let (Some(r), Some((code, _))) = (p.removing, &acct) {
        remove_popup(d, code, r);
    }
    if let Some((code, r)) = &p.import {
        import_popup(d, code, *r);
    }
    if let Some((text, at)) = &p.typing {
        let full = text.chars().count() >= TYPED_MAX;
        osk::draw(d, text, *at, 0.0, osk::Look { title: Some("Your account code (HST-XXXX-XXXX-XXXX-XXXX)"), space: "Paste", done: "Use", full });
    }
}

/// Remove account?, in red over the Account pop-up: what removing does, the code again with Copy, Keep it and Remove.
fn remove_popup(d: &mut Draw, code: &str, at: usize) {
    dim(d, 64.0);
    let (sw, sh) = (320.0, 186.0);
    let [sx, sy] = [320.0 - sw / 2.0, 224.0 - sh / 2.0];
    d.box3([sx, sy, sw, sh], 14.0, [Some(INK), Some(WHITE), Some(super::super::CREAM)], 128.0);
    d.label("Remove account?", sx + sw / 2.0, sy + 14.0, 14.0, sw - 20.0, RED_INK);
    let lines = ["This install forgets the account. The code is", "the only way back, so copy it first."];
    for (i, l) in lines.iter().enumerate() {
        d.label(l, sx + sw / 2.0, sy + 38.0 + 15.0 * i as f32, 11.0, sw - 24.0, INK);
    }
    code_card(d, [sx + 14.0, sy + 76.0, sw - 28.0, 36.0], code, CARD_COPY, true);
    if at == CARD_COPY {
        let b = [sx + sw - 14.0 - 60.0, sy + 79.0, 57.0, 30.0];
        d.box3(b, 14.0, [Some(GOLD), None, None], 128.0);
    }
    pair(d, sx, sw, sy + sh - 52.0, ["Keep it", "Remove"], at, true);
}

/// Import code, over the Account pop-up: the code read off the clipboard, Use and Type it.
fn import_popup(d: &mut Draw, code: &str, at: usize) {
    dim(d, 64.0);
    let (sw, sh) = (320.0, 170.0);
    let [sx, sy] = [320.0 - sw / 2.0, 224.0 - sh / 2.0];
    d.box3([sx, sy, sw, sh], 14.0, [Some(INK), Some(WHITE), Some(super::super::CREAM)], 128.0);
    d.label("Import code", sx + sw / 2.0, sy + 14.0, 14.0, sw - 20.0, super::super::BROWN);
    let field = [sx + 20.0, sy + 38.0, sw - 40.0, 30.0];
    d.box3(field, 6.0, [Some(INK), Some([118.0, 116.0, 124.0]), Some([124.0, 122.0, 128.0])], 128.0);
    d.label(code, sx + sw / 2.0, sy + 46.0, 14.0, sw - 56.0, INK);
    d.label("Pasted from your clipboard.", sx + sw / 2.0, sy + 76.0, 11.0, sw - 24.0, INK);
    pair(d, sx, sw, sy + 96.0, ["Use", "Type it"], at, false);
    d.label("Your name and progress come over once it's found online.", sx + sw / 2.0, sy + sh - 28.0, 10.0, sw - 20.0, super::super::BROWN);
}

/// Copy, Import code's clipboard read and Copied's time, each frame the pop-up is up (before the menu's step, so the
/// browser's clipboard answer comes here while Import code waits for it, not to Join by Code).
fn clip(mut menu: bevy::prelude::ResMut<Menu>, mut clipboard: Option<bevy::prelude::ResMut<bevy::clipboard::Clipboard>>, _main: bevy::ecs::system::NonSendMarker) {
    let Some(p) = menu.club.account.as_ref() else { return };
    let (copy, paste, copied) = (p.copy, p.paste, p.copied);
    if copied > 0 {
        menu.club.account.as_mut().unwrap().copied = copied - 1;
    }
    if copy {
        let done = account::current().map_or(Some(false), |a| write(&a.code(), clipboard.as_deref_mut()));
        menu.account_copied(done);
    }
    // the press already sounded (the answer's own sound is the step's, for the tests)
    let mut out = Vec::new();
    match paste {
        Paste::No => {}
        #[cfg(not(target_arch = "wasm32"))]
        Paste::Ask | Paste::Waiting => menu.account_pasted(read(clipboard.as_deref_mut()), false, &mut out),
        #[cfg(target_arch = "wasm32")]
        Paste::Ask => match crate::web::take_pasted() {
            // a Ctrl+V on the page
            Some(t) if code_in(&t).is_some() => menu.account_pasted(Some(t), false, &mut out),
            _ => {
                menu.club.account.as_mut().unwrap().paste = Paste::Waiting;
                crate::web::read_clipboard();
            }
        },
        #[cfg(target_arch = "wasm32")]
        Paste::Waiting => {
            if let Some((text, again)) = crate::web::clipboard_read() {
                menu.account_pasted(text, again, &mut out);
            }
        }
    }
}

/// `text` onto the system clipboard: `Some(true)` done, `Some(false)` failed, `None` the browser's card holds it for
/// a tap of its own (B464: iOS Safari writes it only inside a tap's own event).
fn write(text: &str, clipboard: Option<&mut bevy::clipboard::Clipboard>) -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    if crate::web::copy_sheet(text) {
        return None;
    }
    #[cfg(target_os = "ios")]
    return Some(crate::ios::clip_set(text) || clipboard.is_some_and(|c| c.set_text(text.to_owned()).is_ok()));
    #[cfg(target_os = "android")]
    return Some(crate::android::clip_set(text) || clipboard.is_some_and(|c| c.set_text(text.to_owned()).is_ok()));
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    Some(clipboard.is_some_and(|c| c.set_text(text.to_owned()).is_ok()))
}

/// The system clipboard's text (a desktop's answers at once; iOS and Android are asked directly).
#[cfg(not(target_arch = "wasm32"))]
fn read(clipboard: Option<&mut bevy::clipboard::Clipboard>) -> Option<String> {
    #[cfg(target_os = "ios")]
    if let Some(t) = crate::ios::clip_get() {
        return Some(t);
    }
    #[cfg(target_os = "android")]
    if let Some(t) = crate::android::clip_get() {
        return Some(t);
    }
    clipboard.and_then(|c| c.fetch_text().poll_result()).and_then(Result::ok)
}

/// F122: the Account pop-up's clipboard system.
pub(in crate::play::main_menu) fn plugin(app: &mut bevy::prelude::App) {
    use bevy::prelude::*;
    app.add_systems(Update, (clip.before(super::super::step), shot_demo));
}

/// `HST_MENU=main HST_ACCOUNT_SHOT=<profile, account, remove, import or copied>` (for `--shot`s): home with the
/// Profile pop-up up, the Account pop-up over it, and Remove account, Import code (a made-up code) or Copied over that.
/// It shows the account in use and never changes it.
fn shot_demo(mut menu: bevy::prelude::ResMut<Menu>, mut done: bevy::prelude::Local<bool>) {
    if *done || menu.screen != Screen::Main {
        return;
    }
    *done = true;
    let Ok(v) = std::env::var("HST_ACCOUNT_SHOT") else { return };
    menu.club.profile = Some(1);
    let has = account::current().is_some();
    let p = match v.as_str() {
        "account" => Pop::default(),
        "remove" if has => Pop { row: 2, removing: Some(KEEP), ..Pop::default() },
        "import" => Pop { row: 1, import: Some(("HST-7K2M-QX9P-4RTA-81ZC".into(), USE)), ..Pop::default() },
        "copied" => Pop { copied: u16::MAX, ..Pop::default() },
        _ => return,
    };
    menu.club.account = Some(p);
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
