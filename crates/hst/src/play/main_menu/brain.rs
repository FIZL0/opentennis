//! F71f: a computer player's brain on the character select: the stock CPU (the default, untouched) or the
//! Human-like CPU (`hst_sim::bot::dials`) at one of its levels. B / L3, or a tap right of the middle of the card's
//! level line, steps it on; Shift+B, or a tap left of it, steps it back (a pad has no free button for back). The
//! match gets it as `--human-cpu` (`hst_play::play::bot_pad`).

use hst_sim::bot::dials::Level;
use hst_sim::bot::style::Style;

use super::Menu;

/// F112: each seat's playstyle as its card last showed it, for the match's flags (the disc's styles and grades it is
/// picked from live with the screens' text, which the match start doesn't have).
static SHOWN: std::sync::Mutex<[Option<Style>; 4]> = std::sync::Mutex::new([None; 4]);

/// F112: the playstyle a Human-like CPU plays as `who`: from its play style and grades (`Style::pick`).
pub(super) fn style_for(text: &super::Text, who: super::Who) -> Style {
    Style::pick(super::frame::style_of(text, who), super::grades_of(text, who))
}

/// F112: the card's line for player `p`'s Human-like CPU at `level` playing `style` ("Pro - Baseliner"; the footer and the picker say it is the Human-like CPU),
/// noted for the match's flags.
pub(super) fn card_words(p: usize, level: Level, style: Style) -> String {
    if let Some(s) = SHOWN.lock().unwrap_or_else(|e| e.into_inner()).get_mut(p) {
        *s = Some(style);
    }
    format!("{} - {}", level.name(), style.name())
}

/// F150: two seats swapped players: their shown playstyles go with them, so a Start before the next redraw still
/// gives each seat its own.
pub(super) fn swap_shown(p: usize, q: usize) {
    let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if p < shown.len() && q < shown.len() {
        shown.swap(p, q);
    }
}

/// The brain after `b`: Stock CPU, then each Human-like level in order, then Stock CPU again.
pub(super) fn next(b: Option<Level>) -> Option<Level> {
    match b {
        None => Some(Level::ALL[0]),
        Some(l) => Level::ALL.iter().position(|&x| x == l).and_then(|i| Level::ALL.get(i + 1)).copied(),
    }
}

/// The brain before `b`: [`next`] backwards.
pub(super) fn prev(b: Option<Level>) -> Option<Level> {
    match b {
        None => Level::ALL.last().copied(),
        Some(l) => Level::ALL.iter().position(|&x| x == l).and_then(|i| i.checked_sub(1)).map(|i| Level::ALL[i]),
    }
}

/// The card's words for brain `b` (the card itself shows `card_words`; the cycle test reads these).
#[cfg(test)]
fn words(b: Option<Level>) -> String {
    b.map_or("Stock CPU".into(), |l| format!("Human-like {}", l.name()))
}

impl Menu {
    /// Whether player `p` is a computer player whose brain can be picked: on this machine (online plays the stock
    /// CPU only) and not ready yet.
    pub(super) fn brain_open(&self, p: usize) -> bool {
        p < self.players() && self.seats[p].is_none() && !self.online() && !self.players[p].ready
    }

    /// Player `p`'s brain as the match will get it: a person's or an online seat's is always the stock one.
    pub(super) fn brain(&self, p: usize) -> Option<Level> {
        self.human_cpu[p].filter(|_| p < self.players() && self.seats[p].is_none() && !self.online())
    }

    /// The match's `--human-cpu` (seats in menu order, as `--pads`), with seeds from the dice thrown at Start (`roll`)
    /// so a recorded session plays the same.
    pub(super) fn human_cpu_flags(&self) -> Vec<String> {
        let seed = self.roll;
        let seats: Vec<_> = (0..self.players()).filter_map(|p| self.brain(p).map(|l| (p, l, Some(seed ^ (p as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15))))).collect();
        let shown = *SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        let styles: Vec<_> = seats.iter().filter_map(|&(p, _, _)| shown[p].map(|st| (p, st))).collect();
        let flag = hst_play::play::bot_pad::with_styles(&hst_play::play::bot_pad::human_cpu_flag(&seats), &styles);
        if seats.is_empty() { vec![] } else { vec!["--human-cpu".into(), flag] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;

    #[test]
    fn cycles_stock_then_levels() {
        let mut b = None;
        let mut seen = vec![];
        for _ in 0..Level::ALL.len() + 2 {
            seen.push(words(b));
            b = next(b);
        }
        assert_eq!(seen, ["Stock CPU", "Human-like Club", "Human-like Pro", "Human-like Ace", "Stock CPU"]);
        assert_eq!(b, Some(Level::Club));
        // back is the same ring the other way round
        let mut b = None;
        for _ in 0..Level::ALL.len() + 1 {
            assert_eq!(next(prev(b)), b);
            b = prev(b);
        }
        assert_eq!(prev(None), Some(Level::Ace));
        assert_eq!(prev(Some(Level::Club)), None);
    }

    #[test]
    fn shift_b_and_taps_step_it_both_ways() {
        use super::super::{Dev, Player, Screen, pointer};
        let mut m = Menu { screen: Screen::Chars, seats: [Some(Dev::Keys), None, None, None], bots: [false, true, false, false], ..default() };
        m.players[0].ready = true;
        m.players[1] = Player { random: false, ..Player::fresh() };
        assert_eq!(m.driven(Dev::Keys), Some(1), "1P picks for the computer player");
        let tap = |a: pointer::Act| match a {
            pointer::Act::Press(k) => k,
            _ => unreachable!(),
        };
        m.step(Dev::Keys, tap(pointer::press(|k| k.brain_back = true)));
        assert_eq!(m.human_cpu[1], Some(Level::Ace), "back from Stock CPU is the sharpest");
        m.step(Dev::Keys, tap(pointer::press(|k| k.brain_back = true)));
        assert_eq!(m.human_cpu[1], Some(Level::Pro));
        m.step(Dev::Keys, tap(pointer::press(|k| k.brain = true)));
        m.step(Dev::Keys, tap(pointer::press(|k| k.brain = true)));
        assert_eq!(m.human_cpu[1], None);
    }

    #[test]
    fn only_a_local_computer_gets_one() {
        let mut m = Menu { seats: [Some(super::super::Dev::Keys), None, None, None], ..default() };
        m.human_cpu = [Some(Level::Ace), Some(Level::Pro), None, None];
        assert!(m.brain_open(1) && !m.brain_open(0));
        assert_eq!(m.brain(0), None, "a person's seat plays itself");
        let f = m.human_cpu_flags();
        assert_eq!(f[0], "--human-cpu");
        let seats = hst_play::play::bot_pad::human_cpus(&f[1]);
        assert_eq!(seats.iter().map(|s| (s.0, s.1)).collect::<Vec<_>>(), [(1, Level::Pro)]);
        assert!(m.args(&[]).windows(2).any(|w| w[0] == "--human-cpu"));
        m.human_cpu[1] = None;
        assert!(!m.args(&[]).iter().any(|a| a == "--human-cpu"), "the stock CPU adds nothing");
        // the brain goes with its computer player when cards swap
        m.human_cpu[2] = Some(Level::Club);
        m.swap_players(1, 2);
        assert_eq!(m.human_cpu[1], Some(Level::Club));
    }
}
