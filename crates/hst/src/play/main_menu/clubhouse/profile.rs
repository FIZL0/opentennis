//! F88 (concept K20, option A): the name chip on home's top bar and its Profile pop-up. The chip is a pill left of
//! Settings: a dot and your online name (`online.txt`'s: the one Settings › Online & Mods and the Daily challenge edit),
//! or Set your name in gold while it is still the default one. ✕ or a tap opens the Profile pop-up over home: Name
//! (the same name keys as Settings' Name row) and More
//! online settings (Settings › Online & Mods). ○ or a tap off the box closes it.

use super::super::names::default_name;
use super::*;

/// The pop-up's rows.
const NAME: usize = 0;
/// F113: Account (its own pop-up, `account.rs`).
const ACCOUNT: usize = 1;
const MORE: usize = 2;
const ROWS: usize = 3;
/// F122: the make-an-account ribbon's height in the pop-up while there's no account.
const RIBBON: f32 = 34.0;

/// The chip's words and whether they're the ask (Set your name, in gold): the name, else (still the default one, or
/// not read yet) the ask.
pub(super) fn chip_words(m: &Menu) -> (String, bool) {
    match m.net.cfg.as_ref().map(|c| c.name.trim().to_string()) {
        Some(n) if !default_name(&n) => (n, false),
        _ => ("Set your name".into(), true),
    }
}

impl Menu {
    /// Every frame: `online.txt` read for the chip while home is up and it isn't yet.
    pub(in crate::play::main_menu) fn profile_due(&mut self, out: &mut Vec<Effect>) {
        // F113: the account's name kept online
        self.account_code_due(out);
        // F114: campaign progress and stats kept in the account's cloud save
        super::super::cloud_save::due(self);
        if on() && self.screen == Screen::Main && self.net.cfg.is_none() {
            out.push(Effect::Online(super::super::online::Fx::Cfg));
        }
    }

    /// ✕ on the chip: the Profile pop-up, on Name.
    pub(super) fn profile_open(&mut self, out: &mut Vec<Effect>) {
        self.club.profile = Some(NAME);
        out.push(Effect::Online(super::super::online::Fx::Cfg));
        out.push(Effect::Sound(2));
    }

    /// A press while the Profile pop-up is up (it takes them all): ↑↓ a row, ✕ on Name types it,
    /// ✕ on More online settings opens Settings › Online & Mods, ○ closes it. Whether it was up.
    pub(super) fn profile_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(row) = self.club.profile else { return false };
        if k.up || k.down {
            let mut r = row;
            super::super::step_rows(k, ROWS, &mut r, out);
            self.club.profile = Some(r);
        } else if k.back {
            self.club.profile = None;
            out.push(Effect::Sound(1));
        } else if k.ok && row == NAME && self.online_rows_locked() {
            out.push(Effect::Sound(1));
        } else if k.ok && row == NAME {
            self.name_keys_from_home(out);
        } else if k.ok && row == ACCOUNT {
            self.account_code_open(out);
        } else if k.ok && row == MORE {
            self.club.profile = None;
            self.go_tab(Screen::ModSettings, out);
        }
        true
    }

    /// Out of the name's keys opened from the pop-up: home again, the pop-up up on Name.
    pub(in crate::play::main_menu) fn home_name_back(&mut self) {
        (self.screen, self.sel) = (Screen::Main, self.main_at(Row::Profile));
        self.club.profile = Some(NAME);
    }

    /// Home as it is under the name's keys opened from the pop-up (the pop-up comes back when they close).
    pub(in crate::play::main_menu) fn under_home_name(&self) -> Menu {
        let mut m = Menu { screen: Screen::Main, sel: self.main_at(Row::Profile), ..self.clone() };
        m.club.profile = None;
        m
    }

    /// The pop-up's legend.
    pub(in crate::play::main_menu) fn profile_legend(&self) -> Option<Vec<(super::super::legend::Act, &'static str)>> {
        use super::super::legend::Act as L;
        let row = self.club.profile?;
        if let Some(v) = self.account_code_legend() {
            return Some(v);
        }
        let mut v = vec![(L::UpDown, "Move")];
        match row {
            NAME => v.push((L::Ok, "Edit")),
            _ => v.push((L::Ok, "Open")),
        }
        v.push((L::Back, "Close"));
        Some(v)
    }
}

/// The chip: a pill like the others, a dot at its left (lit while Online is on), the name or (gold) Set your name.
pub(super) fn chip(d: &mut Draw, m: &Menu, rows: &[Row], sel: usize, lay: &Lay) {
    let Some(&(i, rect @ [x, y, w, h])) = lay.pills.iter().find(|p| rows.get(p.0) == Some(&Row::Profile)) else { return };
    let on = i == sel;
    d.pill_at(rect, [INK, if on { GOLD } else { [80.0, 70.0, 90.0] }, if on { GOLD } else { [96.0, 84.0, 108.0] }], if on { 128.0 } else { 110.0 });
    let r = h - 14.0;
    let lit = m.club.party == Party::Online;
    d.disc([x + 8.0, y + 7.0, r, r], INK);
    d.disc([x + 10.0, y + 9.0, r - 4.0, r - 4.0], if lit { [40.0, 118.0, 60.0] } else { [52.0, 50.0, 58.0] });
    let (words, ask) = chip_words(m);
    let ink = match (on, ask) {
        (true, _) => INK,
        (false, true) => GOLD,
        (false, false) => WHITE,
    };
    let left = x + 8.0 + r + 6.0;
    let room = x + w - 10.0 - left;
    d.label(&words, left + room / 2.0, y + (h - 16.0) / 2.0, 16.0, room, ink);
    d.hit(rect, pointer::Act::Row(i, pointer::OK));
    make_one_dot(d, rect);
}

/// F122: a red dot on the chip's top right corner while there's no account (the ask to make one).
fn make_one_dot(d: &mut Draw, [x, y, w, _]: [f32; 4]) {
    if crate::net::account::current().is_none() {
        d.disc([x + w - 9.0, y - 3.0, 12.0, 12.0], INK);
        d.disc([x + w - 7.0, y - 1.0, 8.0, 8.0], [128.0, 46.0, 38.0]);
    }
}

/// F122: the gold ribbon over the Profile pop-up's rows while there's no account.
fn make_one_ribbon(d: &mut Draw, rect @ [x, y, w, h]: [f32; 4]) {
    d.box3(rect, 8.0, [Some(INK), Some(INK), Some(GOLD)], 128.0);
    d.label("Make an account to save your progress on any install", x + w / 2.0, y + (h - 11.0) / 2.0, 11.0, w - 16.0, INK);
}

/// The Profile pop-up over home: its rows (Name with its value), a line under them, home dimmed.
pub(super) fn popup(d: &mut Draw, m: &Menu) {
    let Some(row) = m.club.profile else { return };
    d.anchor = super::super::Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = super::super::Anchor::Centre;
    d.popup(Some(pointer::Act::Press(Press { back: true, ..Press::default() })));
    let cfg = m.net.cfg.clone().unwrap_or_default();
    let name = if default_name(&cfg.name) { "Set your name".to_string() } else { cfg.name.trim().to_string() };
    // F122: the account's tag, or the ask to make one (with the ribbon over the rows)
    let tag = crate::net::account::current().map(|a| a.tag());
    let account = tag.as_ref().map_or_else(|| "Account: make one >".to_string(), |t| format!("Account: {t} >"));
    let rows = [format!("Name: {name}"), account, "More online settings >".to_string()];
    let (sw, sh) = (300.0, 74.0 + 40.0 * ROWS as f32 + 18.0);
    let [sx, sy] = [320.0 - sw / 2.0, 224.0 - sh / 2.0];
    // the ribbon grows the box upward, so the rows stay where they are
    let ribbon = if tag.is_none() { RIBBON } else { 0.0 };
    d.box3([sx, sy - ribbon, sw, sh + ribbon], 14.0, [Some(INK), Some(WHITE), Some(super::super::CREAM)], 128.0);
    d.label("Profile", sx + sw / 2.0, sy - ribbon + 14.0, 14.0, sw - 20.0, super::super::BROWN);
    if tag.is_none() {
        make_one_ribbon(d, [sx + 12.0, sy + 36.0 - ribbon, sw - 24.0, RIBBON - 8.0]);
    }
    for (i, words) in rows.iter().enumerate() {
        let rect = [sx + 10.0, sy + 40.0 + 40.0 * i as f32, sw - 20.0, 32.0];
        super::super::side_button(d, rect, words, row == i, false);
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
    }
    let help = match row {
        _ if m.online_rows_locked() => "Change these outside a lobby or a match's setup.",
        NAME => "Other players and the Daily leaderboard see this name.",
        ACCOUNT => "Optional: keep your name, progress and leaderboard ID on any install.",
        _ => "Relay, Chat and Netplay delay in Settings.",
    };
    d.label(help, sx + sw / 2.0, sy + sh - 30.0, 10.0, sw - 20.0, super::super::BROWN);
    super::account::popup(d, m);
}
