//! F53 (concept K10, option 1) brought who's playing to the Clubhouse; F77 (concept K17, option A) made it the Online
//! toggle top left: off, the mode tiles play here (a second controller joins on the character select); on, they play
//! in a lobby, and the toggle shows the session's code, the one every lobby it hosts gives friends. L1 / R1 (Q / E on the
//! keyboard) flip it from anywhere on home, ✕ on it or a tap too; ↑ from the top tiles reaches it. A page a mode tile
//! opens names who's playing in a chip on its title band (`chip`); F87: with Online on, "Joinable:" and the code.

use super::*;

/// Who's playing, as the switch over the tiles has it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::main_menu) enum Party {
    /// Just me: one player against the computer.
    #[default]
    Solo,
    /// Friends here: two to four players on this device's pads.
    Friends,
    /// Online: over the internet or this network, in a lobby.
    Online,
}

impl Party {
    /// Its words on the switch and on a page's chip.
    pub(in crate::play::main_menu) fn words(self) -> &'static str {
        match self {
            Party::Solo => "Local",
            Party::Friends => "Friends here",
            Party::Online => "Online",
        }
    }
}

/// The mode tiles' names, whose pages wear the who's-playing chip.
pub(super) const MODES: [Row; 5] = [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily];

/// The chip a page opened from the Clubhouse tile `label` shows on its title band: who's playing, for a mode tile.
pub(in crate::play::main_menu) fn chip(m: &Menu, label: Option<&'static str>) -> Option<&'static str> {
    let label = label?;
    (on() && MODES.iter().any(|&r| name(r) == label)).then(|| m.party_chip())
}

impl Menu {
    /// F87: who's playing in the chip's words: with Online on, "Joinable: " and the session's code (the one the
    /// lobby it hosts gives friends) until a lobby someone else hosts is joined (that lobby says Online); otherwise
    /// Local.
    pub(in crate::play::main_menu) fn party_chip(&self) -> &'static str {
        match self.club.party {
            Party::Online if self.net.room.is_none() || self.net.hosting => joinable(&crate::net::session_code()),
            Party::Online => Party::Online.words(),
            // B1158: Friends here lives only on Challenge's match list (its □ toggle); the chip says Local
            Party::Solo | Party::Friends => Party::Solo.words(),
        }
    }
}

/// F87: "Joinable: CODE", kept for the frames that draw it (the chip's words live as long as the menu; one per code).
fn joinable(code: &str) -> &'static str {
    static WORDS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let want = format!("Joinable: {code}");
    let mut all = WORDS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(w) = all.iter().find(|w| **w == want) {
        return w;
    }
    let w: &'static str = Box::leak(want.into_boxed_str());
    all.push(w);
    w
}

impl Menu {
    /// F53: who's playing, as the home screen's switch has it.
    pub(in crate::play::main_menu) fn party(&self) -> Party {
        self.club.party
    }

    /// F77: the Online toggle flipped (L1 / R1, Q / E, ✕ on it, a tap): the tiles' taglines follow; turned off, the
    /// network is let go (the session's code stays for the next time it's on).
    pub(in crate::play::main_menu) fn party_flip(&mut self, out: &mut Vec<Effect>) {
        // B929: switched off, the kept lobby is left: asked first while another person is in it
        if self.club.party == Party::Online && self.kept_with_others() {
            // on Cancel (B831: a stray ✕ never leaves)
            self.club.off_ask = Some(OFF_ROWS.len() - 1);
            out.push(Effect::Sound(2));
            return;
        }
        // the lobby told before the network goes, so its guests see it gone at once
        if self.lobby_kept() {
            out.push(Effect::Online(super::super::online::Fx::Net(crate::net::Cmd::Leave)));
        }
        self.kept_drop();
        let to = if self.club.party == Party::Online { Party::Solo } else { Party::Online };
        self.party_set(to, out);
        if to == Party::Solo {
            out.push(Effect::Online(super::super::online::Fx::Off));
        }
    }

    /// B929: one press while the Leave the lobby? ask (the Online toggle switched off) is up: it takes them all. ↑↓ a
    /// row, ✕ Leave (Online off, the lobby left) or Cancel, ○ Cancel. Whether it was up.
    pub(super) fn off_ask_step(&mut self, k: Press, out: &mut Vec<Effect>) -> bool {
        let Some(row) = self.club.off_ask.as_mut() else { return false };
        if k.up || k.down {
            super::super::step_rows(k, OFF_ROWS.len(), row, out);
        } else if k.ok || k.back {
            let leave = k.ok && *row == 0;
            self.club.off_ask = None;
            // B950: from Find a lobby: Leave leaves the lobby and opens the list, Online still on
            if let Some(dev) = self.club.find_ask.take() {
                if leave {
                    self.find_leave(dev, out);
                } else {
                    out.push(Effect::Sound(1));
                }
            } else if leave {
                // nobody else is asked about now: the lobby left (told first), Online off
                out.push(Effect::Online(super::super::online::Fx::Net(crate::net::Cmd::Leave)));
                self.kept_drop();
                self.party_flip(out);
            } else {
                out.push(Effect::Sound(1));
            }
        }
        true
    }

    /// B950: Find a lobby pressed by `dev` with others in the kept lobby: Leave / Cancel asked first, the cursor on Cancel.
    pub(super) fn find_ask(&mut self, dev: Dev, out: &mut Vec<Effect>) {
        (self.club.off_ask, self.club.find_ask) = (Some(OFF_ROWS.len() - 1), Some(dev));
        out.push(Effect::Sound(2));
    }

    /// B950: the ask's Leave from Find a lobby: the kept lobby left (told first), then the lobby list opened.
    fn find_leave(&mut self, dev: Dev, out: &mut Vec<Effect>) {
        out.push(Effect::Online(super::super::online::Fx::Net(crate::net::Cmd::Leave)));
        self.kept_drop();
        self.club_open(dev, Row::FindLobby, out);
    }

    /// Who's playing set to `to`: the hover kept on its row. Whether it changed.
    pub(super) fn party_set(&mut self, to: Party, out: &mut Vec<Effect>) -> bool {
        if to == self.club.party {
            return false;
        }
        let row = self.main_rows().get(self.sel).copied();
        self.club.party = to;
        let rows = self.main_rows();
        self.sel = row.and_then(|r| rows.iter().position(|&x| x == r)).unwrap_or_else(|| self.main_at(Row::Switch));
        out.push(Effect::Sound(0));
        true
    }
}

/// B929: the ask's rows when the Online toggle is switched off with others in the kept lobby; Leave is the first.
const OFF_ROWS: [&str; 2] = ["Leave", "Cancel"];

/// B929: the Leave the lobby? ask over the Clubhouse, dimming it (a press off the box: Cancel).
pub(super) fn off_ask_draw(d: &mut Draw, m: &Menu) {
    let Some(row) = m.club.off_ask else { return };
    let help = match (m.club.find_ask.is_some(), m.net.hosting) {
        (false, true) => "Online off: the lobby closes for everyone in it.",
        (false, false) => "Online off: your seats open for others.",
        // B950: Find a lobby leaves the kept lobby to look for others
        (true, true) => "Find a lobby: your lobby closes for everyone in it.",
        (true, false) => "Find a lobby: your seats open for others.",
    };
    super::super::online::leave_popup(d, &OFF_ROWS, help, row);
}

/// The toggle's words: "Online off", or "Online" and the session's code.
pub(super) fn words(m: &Menu) -> String {
    if m.club.party == Party::Online { format!("Online {}", crate::net::session_code()) } else { "Online off".into() }
}

/// The toggle: a pill top left, yellow in a gold ring while on (white-edged and lifted while the hover is on it), muted
/// while off; a light at its left lit while on, the button that flips it at its right (L1, Q on the keyboard; none
/// on touch).
pub(super) fn draw(d: &mut Draw, m: &Menu, lay: &Lay, focused: bool, _t: f32) {
    let on = m.club.party == Party::Online;
    let [x, y, w, h] = lay.toggle;
    let y = if focused { y - LIFT } else { y };
    if focused {
        let pad = 4.5;
        d.pill_at([x - pad, y - pad, w + 2.0 * pad, h + 2.0 * pad], [WHITE, GOLD, GOLD], 128.0);
    } else if on {
        d.pill_at([x - 3.0, y - 3.0, w + 6.0, h + 6.0], [GOLD, GOLD, GOLD], 128.0);
    }
    let fill = match (on, focused) {
        (true, true) => BRIGHT,
        (true, false) => YELLOW,
        (false, true) => [90.0, 86.0, 100.0],
        _ => MUTED,
    };
    d.pill_at([x, y, w, h], [INK, WHITE, fill], 128.0);
    // F131: the Online icon at its left, ink on the lit pill
    let left = pill_icon(d, Row::Switch, [x, y, w, h], if on { INK } else { WHITE });
    // the button, where there's one
    let key = match m.lead() {
        _ if super::super::osk::mobile() => None,
        Some(Dev::Keys) => Some("Q"),
        _ => Some("L1"),
    };
    let mut right = x + w - 8.0;
    if let Some(k) = key {
        let kw = d.width(k, 12.0) + 10.0;
        right -= kw;
        d.box3([right, y + (h - 18.0) / 2.0, kw, 18.0], 4.0, [Some(INK), Some(KEY), Some(KEY)], 128.0);
        d.label(k, right + kw / 2.0, y + (h - 18.0) / 2.0 + 2.5, 12.0, kw - 4.0, INK);
        right -= 6.0;
    }
    let words = words(m);
    d.label(&words, (left + right) / 2.0, y + (h - 15.0) / 2.0, 15.0, right - left, if on { INK } else { WHITE });
    d.hit([x, y, w, h], pointer::Act::Tab(0));
}

const YELLOW: [f32; 3] = [128.0, 108.0, 37.0];
const MUTED: [f32; 3] = [70.0, 67.0, 80.0];
/// B816b: the toggle on while the hover is on it: brighter, and lifted this far.
const BRIGHT: [f32; 3] = [128.0, 124.0, 72.0];
const LIFT: f32 = 4.0;
/// The button's grey.
const KEY: [f32; 3] = [122.0, 119.0, 124.0];

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> Menu {
        let mut m = Menu { screen: Screen::Main, ..Default::default() };
        m.sel = m.main_at(Row::Local);
        m
    }

    #[test]
    fn the_toggle_flips_and_lets_the_network_go_when_off() {
        let mut m = home();
        let mut out = Vec::new();
        m.party_flip(&mut out);
        assert_eq!(m.party(), Party::Online);
        assert!(matches!(out[..], [Effect::Sound(0)]), "{out:?}");
        let code = words(&m);
        assert!(code.starts_with("Online ") && code.len() == "Online ".len() + 4, "{code}");
        m.party_flip(&mut out);
        assert_eq!(m.party(), Party::Solo);
        assert!(out.contains(&Effect::Online(super::super::super::online::Fx::Off)));
        assert_eq!(words(&m), "Online off");
        m.party_flip(&mut out);
        assert_eq!(words(&m), code, "the same code the next time it's on");
    }

    #[test]
    fn find_and_mods_are_tiles_whatever_the_toggle() {
        let mut m = home();
        let mut out = Vec::new();
        for _ in 0..2 {
            let rows = m.main_rows();
            let shown: Vec<Row> = shown(&rows).into_iter().map(|p| p.1).collect();
            assert_eq!(shown[shown.len() - 2..], [Row::FindLobby, Row::Mods]);
            m.party_flip(&mut out);
        }
        m.sel = m.main_at(Row::Mods);
        m.party_flip(&mut out);
        assert_eq!(m.main_rows()[m.sel], Row::Mods, "the hover stays put");
    }

    #[test]
    fn only_mode_pages_wear_the_chip() {
        let mut m = home();
        assert_eq!(chip(&m, Some("Gauntlet")), Some("Local"));
        // B1158: Friends here (Challenge's toggle) never reaches the chip
        m.club.party = Party::Friends;
        assert_eq!(chip(&m, Some("Match")), Some("Local"));
        assert_eq!(chip(&m, Some("Continue")), None);
        assert_eq!(chip(&m, None), None);
    }
}
