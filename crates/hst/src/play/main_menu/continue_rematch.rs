//! B821: the last match played this session on the main menu's Continue page, its first card (the old Rematch
//! tile's place): a band with "Rematch" and the Ready chip, Singles or Doubles big, the players in a pill, the court
//! and the length in the fact boxes; under it the navy bar of the court, the umpire, the length and the players, and
//! Rematch, which plays the same setup again (a random court or umpire drawn again, as the tile did). It can't be
//! deleted: it's no save, and goes when another kind of match is set up.

use super::continue_screen::{CARD_W, Card, FACT_H, HEAD_H, READY, fit, fit_centred};
use super::frame::{self, Cell, Geo, Thumb};
use super::{CHAR_NAMES, Draw, Effect, Menu, SETS, Screen, Tex, Text, WHITE, Who, pointer};

/// The card's band: the old Rematch tile's blue.
const BAND: [f32; 3] = [70.0, 100.0, 125.0];

impl Menu {
    /// How many cards the last match puts at the head of the Continue page: one once a local match was played.
    pub(super) fn rematch_len(&self) -> usize {
        usize::from(self.rematch)
    }

    /// Whether Continue card `i` is the last match's.
    pub(super) fn rematch_at(&self, i: usize) -> bool {
        self.rematch && i == 0
    }

    /// Continue card `i`'s place in the saved matches' list (past the last match's card), if it's a saved match's.
    pub(super) fn save_index(&self, i: usize) -> Option<usize> {
        i.checked_sub(self.rematch_len()).filter(|&k| k < self.saved.list.len())
    }

    /// Continue card `i`'s saved match.
    pub(super) fn save_at(&self, i: usize) -> Option<&Card> {
        self.save_index(i).map(|k| &self.saved.list[k])
    }

    /// The last match's card chosen: the same setup again; a random court or umpire is drawn again.
    pub(super) fn rematch_go(&mut self, out: &mut Vec<Effect>) {
        self.roll = std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0u8);
        self.saved.open = false;
        self.screen = Screen::Playing;
        out.extend([Effect::Sound(2), Effect::Launch]);
    }

    /// "Singles" / "Doubles".
    pub(super) fn rematch_mode(&self) -> &'static str {
        if self.doubles { "Doubles" } else { "Singles" }
    }

    /// "Carol vs Kent", "Carol & Jun vs Kent & Lola".
    pub(super) fn rematch_players(&self) -> String {
        let name = |p: usize| match self.pick(p).0 {
            Who::Disc(c) => CHAR_NAMES[c].to_string(),
            Who::Mod(i) => self.mods.get(i).map_or("?".into(), |m| m.name.clone()),
        };
        if self.doubles {
            format!("{} & {} vs {} & {}", name(0), name(1), name(2), name(3))
        } else {
            format!("{} vs {}", name(0), name(1))
        }
    }

    /// "1 set, 6 games" / "Best of 3, 4 games", as a saved match's card says it.
    pub(super) fn rematch_length(&self) -> String {
        let sets = SETS[self.sets.min(SETS.len() - 1)];
        let s = if sets == 1 { "1 set".to_string() } else { format!("Best of {sets}") };
        format!("{s}, {} games", self.games)
    }
}

/// The last match's card `ch` high from `[x, y]` at its design size, the saved matches' frame and fact boxes.
pub(super) fn card(d: &mut Draw, m: &Menu, text: &Text, on: bool, [x, y, ch]: [f32; 3]) {
    use super::home::{MUTED, ON, PAPER};
    d.box3([x, y, CARD_W, ch], 12.0, [Some(super::INK), Some(if on { ON } else { WHITE }), Some(PAPER)], 128.0);
    d.box3([x + 3.0, y + 3.0, CARD_W - 6.0, HEAD_H], 9.0, [None, None, Some(BAND)], 128.0);
    d.q(Tex::Solid, [0.0; 4], [x, y + 3.0 + HEAD_H, CARD_W, 2.0], super::INK, 128.0);
    let words = "Ready";
    let cw = d.width(words, 10.0) + 14.0;
    let chip_x = x + CARD_W - 9.0 - cw;
    d.box3([chip_x, y + 3.0 + (HEAD_H - 15.0) / 2.0, cw, 15.0], 6.0, [Some(super::INK), None, Some(READY)], 128.0);
    d.label(words, chip_x + cw / 2.0, y + 3.0 + (HEAD_H - 10.0) / 2.0 - 0.5, 10.0, cw - 8.0, WHITE);
    d.outlined(|d| fit(d, "Rematch", x + 10.0, y + 3.0 + (HEAD_H - 14.0) / 2.0, 14.0, chip_x - x - 16.0, WHITE));
    // the middle: Singles / Doubles big, the players in a pill under it, then what it is
    let top = y + 5.0 + HEAD_H;
    let room = ch - (3.0 + HEAD_H + 2.0 + 6.0 + FACT_H + 6.0);
    let cy = top + room / 2.0;
    let cx = x + CARD_W / 2.0;
    d.outlined(|d| fit_centred(d, m.rematch_mode(), cx, cy - 34.0, 24.0, CARD_W - 20.0, WHITE));
    let pill = [x + 14.0, cy - 2.0, CARD_W - 28.0, 22.0];
    frame::rounded(d, pill, pill[3] / 2.0, frame::NAVY, 128.0);
    fit_centred(d, &m.rematch_players(), cx, pill[1] + 5.0, 12.0, pill[2] - 12.0, WHITE);
    fit_centred(d, "Last match played", cx, cy + 28.0, 10.0, CARD_W - 20.0, MUTED);
    let facts = [("COURT", m.court_short(text, m.court)), ("LENGTH", m.rematch_length())];
    let fw = (CARD_W - 12.0 - 4.0) / 2.0;
    for (n, (label, value)) in facts.iter().enumerate() {
        let r = [x + 6.0 + (fw + 4.0) * n as f32, y + ch - 6.0 - FACT_H, fw, FACT_H];
        d.box3(r, 6.0, [Some(super::INK), Some(PAPER), Some(PAPER)], 128.0);
        fit(d, label, r[0] + 6.0, r[1] + 3.5, 7.0, fw - 12.0, MUTED);
        fit(d, value, r[0] + 6.0, r[1] + 12.0, 10.5, fw - 12.0, super::INK);
    }
}

/// The last match's navy bar (court, umpire, length, players) in `bar` and its Rematch button in `start`.
pub(super) fn foot_bar(d: &mut Draw, m: &Menu, text: &Text, sel: usize, bar: [f32; 4], start: [f32; 4]) {
    let mut g: Geo = frame::foot(bar, true);
    let (court, umpire) = (m.court, m.umpire as usize);
    // a narrow bar drops the pictures (the names keep their room)
    let pics = bar[2] >= 380.0;
    let cells = [
        Cell { label: "COURT", value: m.court_short(text, court), arrows: false, sel: false, thumb: if pics { Thumb::Court(court) } else { Thumb::None } },
        Cell { label: "UMPIRE", value: m.umpire_name(text, umpire), arrows: false, sel: false, thumb: if pics { Thumb::Umpire(umpire) } else { Thumb::None } },
        Cell { label: "LENGTH", value: m.rematch_length(), arrows: false, sel: false, thumb: Thumb::None },
        Cell { label: "PLAYERS", value: m.rematch_players(), arrows: false, sel: false, thumb: Thumb::None },
    ];
    let shares = [1.4, 1.1, 1.3, 1.3];
    let total: f32 = shares.iter().sum();
    let mut at = bar[0];
    g.cells = [[bar[0], bar[1], 0.0, bar[3]]; 6];
    for (k, sh) in shares.iter().enumerate() {
        let w = bar[2] * sh / total;
        g.cells[k] = [at, bar[1], w, bar[3]];
        at += w;
    }
    g.panels = vec![bar];
    g.strip = bar;
    g.start = start;
    g.k = bar[3] / (62.0 * super::roster::PY);
    frame::strip(d, m, &g, &cells);
    frame::start(d, &g, "Rematch", "the same setup again", true, true);
    d.hit(start, pointer::Act::Row(sel, pointer::OK));
}

#[cfg(test)]
mod tests {
    use super::super::continue_screen::tests::with_saves;
    use super::super::home::Row;
    use super::super::{Anchor, Dev, Grid, Press};
    use super::*;

    fn text() -> Text {
        Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() }
    }

    /// `n` saves and a local match played this session (a set umpire: Random is drawn again, as the tile did).
    fn played(n: usize) -> Menu {
        let mut m = with_saves(n);
        (m.rematch, m.court, m.umpire) = (true, 3, 2);
        m
    }

    #[test]
    fn no_rematch_row_on_the_main_menu() {
        for n in [0, 2] {
            let (mut m, mut fresh) = (played(n), with_saves(n));
            // the same rows as before the match, but for Continue (there now with no saves too)
            let mut rows = m.main_rows();
            rows.retain(|&r| r != Row::Continue);
            fresh.saved.list.clear();
            assert_eq!(rows, fresh.main_rows(), "{n} saves");
            assert!(m.main_rows().contains(&Row::Continue), "{n} saves");
            m.rematch = false;
            assert_eq!(m.main_rows().contains(&Row::Continue), n > 0);
        }
        // the Continue tile's line counts it with the saved games
        assert_eq!((played(2).continue_len(), with_saves(2).continue_len()), (3, 2));
        assert_eq!(super::super::clubhouse::continue_tagline(played(2).continue_len()), "3 saved games to pick up");
    }

    #[test]
    fn continue_lists_the_last_match_first_and_starts_it() {
        let mut m = played(2);
        m.players.iter_mut().for_each(|p| p.ready = true);
        let before = m.args(&[]);
        let mut out = vec![];
        m.sel = m.main_at(Row::Continue);
        m.continue_chosen(Dev::Keys, &mut out);
        assert!(m.saved.open && m.sel == 0 && m.rematch_at(0));
        assert_eq!((m.save_at(1).map(|c| c.path.clone()), m.save_at(0).is_none()), (Some(m.saved.list[0].path.clone()), true));
        // △ on it: nothing to delete
        m.continue_step(Dev::Keys, Press { card: true, ..Default::default() }, &mut out);
        assert_eq!(m.saved.ask, None);
        out.clear();
        m.continue_step(Dev::Keys, Press { ok: true, ..Default::default() }, &mut out);
        assert_eq!((m.screen, m.saved.open, out.as_slice()), (Screen::Playing, false, [Effect::Sound(2), Effect::Launch].as_slice()));
        assert_eq!(m.args(&[]), before, "the same setup as the old Rematch tile");
        assert_eq!(super::super::continue_screen::launch_flags(&m, &[]), None, "the menu's setup, no save's");
    }

    #[test]
    fn the_saves_follow_it() {
        let mut m = played(2);
        let mut out = vec![];
        m.continue_chosen(Dev::Keys, &mut out);
        // → onto the first save, △ and Delete delete that save
        m.continue_step(Dev::Keys, Press { right: true, ..Default::default() }, &mut out);
        let second = m.saved.list[1].path.clone();
        m.continue_step(Dev::Keys, Press { card: true, ..Default::default() }, &mut out);
        m.continue_step(Dev::Keys, Press { left: true, ok: true, ..Default::default() }, &mut out);
        assert_eq!((m.saved.list.len(), m.saved.list[0].path.clone(), m.sel), (1, second, 1));
        // only the last match left: Continue starts it at once
        let mut m = played(0);
        m.continue_chosen(Dev::Keys, &mut out);
        assert_eq!((m.screen, m.saved.open), (Screen::Playing, false));
    }

    /// Its card is drawn first and a tap on it picks it, at 16:9 and 4:3.
    #[test]
    fn its_card_is_first_on_the_page() {
        let text = text();
        for aspect in [16.0 / 9.0, 4.0 / 3.0] {
            let mut m = played(2);
            m.grid = Grid::fit_at(aspect, 1.0);
            m.saved.open = true;
            let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
            super::super::continue_screen::layout(&mut d, &m, &text, 0.0);
            let cards: Vec<[f32; 4]> = (0..3)
                .map(|i| d.hits.iter().find(|h| matches!(h.act, pointer::Act::Row(k, _) if k == i)).expect("a card").rect)
                .collect();
            // reading order: along a row, then the next row down
            let before = |a: [f32; 4], b: [f32; 4]| a[1] + 1.0 < b[1] || (a[1] - b[1]).abs() <= 1.0 && a[0] < b[0];
            assert!(before(cards[0], cards[1]) && before(cards[1], cards[2]), "{aspect}: {cards:?}");
        }
    }
}
