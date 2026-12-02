//! F53 (concept K10, option 1): the who's-playing switch over the Clubhouse's tiles: Just me, Friends here or Online,
//! which changes what each mode tile does (its tagline says). L1 / R1 flip it from anywhere on home; ↑ from the top
//! tiles reaches it and ←→ move along it there; a tap on a part picks it. A page a mode tile opens names who's playing
//! in a chip on its title band (`chip`).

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
    pub(super) const ALL: [Party; 3] = [Party::Solo, Party::Friends, Party::Online];

    /// Its words on the switch and on a page's chip.
    pub(in crate::play::main_menu) fn words(self) -> &'static str {
        match self {
            Party::Solo => "Just me",
            Party::Friends => "Friends here",
            Party::Online => "Online",
        }
    }

    /// The next one along (`by` 1) or back (-1), stopping at the ends.
    fn step(self, by: i32) -> Self {
        let i = Party::ALL.iter().position(|&p| p == self).unwrap_or(0) as i32;
        Party::ALL[(i + by).clamp(0, 2) as usize]
    }
}

/// The mode tiles' names, whose pages wear the who's-playing chip.
pub(super) const MODES: [Row; 5] = [Row::Local, Row::Tournament, Row::Challenge, Row::Gauntlet, Row::Daily];

/// The chip a page opened from the Clubhouse tile `label` shows on its title band: who's playing, for a mode tile.
pub(in crate::play::main_menu) fn chip(m: &Menu, label: Option<&'static str>) -> Option<&'static str> {
    let label = label?;
    (on() && MODES.iter().any(|&r| name(r) == label)).then(|| m.club.party.words())
}

impl Menu {
    /// F53: who's playing, as the home screen's switch has it.
    pub(in crate::play::main_menu) fn party(&self) -> Party {
        self.club.party
    }

    /// The switch moved `by` one along (L1 / R1, or ←→ on it): the tiles' taglines follow. Whether it moved.
    pub(super) fn party_step(&mut self, by: i32, out: &mut Vec<Effect>) -> bool {
        let to = self.club.party.step(by);
        self.party_set(to, out)
    }

    /// The switch set to `to` (a tap on its part): the hover kept on its row (online's pills come and go under the
    /// tiles). Whether it changed.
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

    /// A tap on the switch's part `i`.
    pub(in crate::play::main_menu) fn party_tap(&mut self, i: usize, out: &mut Vec<Effect>) {
        if let Some(&p) = Party::ALL.get(i) {
            self.party_set(p, out);
        }
    }
}

/// The switch: three parts, the chosen one yellow in a gold ring, the others muted; the L1 / R1 keys either side where
/// they fit. B816b: while the hover is on it, the chosen part itself stands out (no band behind the strip): lifted, in
/// a wider white-edged gold ring, a brighter yellow; the ring stays inside the gap to the next part.
pub(super) fn draw(d: &mut Draw, m: &Menu, lay: &Lay, focused: bool, _t: f32) {
    for (k, (&[x, y, w, h], p)) in lay.switch.iter().zip(Party::ALL).enumerate() {
        let on = p == m.club.party;
        let lift = if on && focused { LIFT } else { 0.0 };
        let y = y - lift;
        if on && focused {
            let pad = 4.5;
            d.pill_at([x - pad, y - pad, w + 2.0 * pad, h + 2.0 * pad], [WHITE, GOLD, GOLD], 128.0);
        } else if on {
            d.pill_at([x - 3.0, y - 3.0, w + 6.0, h + 6.0], [GOLD, GOLD, GOLD], 128.0);
        }
        let fill = match (on, focused) {
            (true, true) => BRIGHT,
            (true, false) => YELLOW,
            _ => MUTED,
        };
        d.pill_at([x, y, w, h], [INK, WHITE, fill], 128.0);
        d.label(p.words(), x + w / 2.0, y + (h - 16.0) / 2.0, 16.0, w - 16.0, if on { INK } else { WHITE });
        d.hit([x, y, w, h], pointer::Act::Tab(k));
    }
    if let Some(keys) = lay.keys {
        for ([x, y, w, h], word) in keys.into_iter().zip(["L1", "R1"]) {
            d.box3([x, y, w, h], 4.0, [Some(INK), Some([122.0, 119.0, 124.0]), Some([122.0, 119.0, 124.0])], 128.0);
            d.label(word, x + w / 2.0, y + 3.0, 13.0, w - 4.0, INK);
        }
    }
}

const YELLOW: [f32; 3] = [128.0, 108.0, 37.0];
const MUTED: [f32; 3] = [70.0, 67.0, 80.0];
/// B816b: the chosen part while the hover is on the switch: brighter, and lifted this far.
const BRIGHT: [f32; 3] = [128.0, 124.0, 72.0];
const LIFT: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn home() -> Menu {
        let mut m = Menu { screen: Screen::Main, ..Default::default() };
        m.sel = m.main_at(Row::Local);
        m
    }

    #[test]
    fn the_switch_steps_and_stops_at_its_ends() {
        let mut m = home();
        let mut out = Vec::new();
        assert!(!m.party_step(-1, &mut out));
        assert!(m.party_step(1, &mut out));
        assert_eq!(m.party(), Party::Friends);
        assert!(m.party_step(1, &mut out));
        assert!(!m.party_step(1, &mut out));
        assert_eq!((m.party(), out.len()), (Party::Online, 2));
    }

    #[test]
    fn online_brings_its_pills_and_keeps_the_hover() {
        let mut m = home();
        let mut out = Vec::new();
        assert!(!m.main_rows().contains(&Row::FindLobby));
        m.party_tap(2, &mut out);
        let rows = m.main_rows();
        assert!(rows.contains(&Row::FindLobby) && rows.contains(&Row::JoinCode));
        assert_eq!(rows[m.sel], Row::Local);
        m.sel = m.main_at(Row::JoinCode);
        m.party_tap(0, &mut out);
        assert_eq!(m.main_rows()[m.sel], Row::Switch, "its pill gone, the hover on the switch");
    }

    #[test]
    fn only_mode_pages_wear_the_chip() {
        let mut m = home();
        assert_eq!(chip(&m, Some("Gauntlet")), Some("Just me"));
        m.club.party = Party::Friends;
        assert_eq!(chip(&m, Some("Match")), Some("Friends here"));
        assert_eq!(chip(&m, Some("Continue")), None);
        assert_eq!(chip(&m, None), None);
    }
}
