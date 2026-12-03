//! B803: the saved tournament on the main menu's Continue screen: its own card after the saved matches' (a gold band
//! with "Tournament" and the Ready chip, the next round and match, how many are still in), under it the navy bar of
//! the round, the match and the field, and Resume, which opens the cup's Standings at its next match. △ deletes the
//! saved cup after the same confirm as a match's. The Singles / Doubles / Tournament list only ever says "Tournament".

use super::continue_screen::{CARD_W, FACT_H, HEAD_H, READY, fit, fit_centred};
use super::frame::{self, Cell, Geo, Thumb};
use super::{Draw, Effect, Menu, Tex, WHITE, pointer};
use crate::play::tournament::{Cup, Side};

/// The card's band: the Continue tab's gold.
const BAND: [f32; 3] = [128.0, 105.0, 31.0];

impl Menu {
    /// The Continue screen's cards: B821: the last match played, then the saved matches, then the saved tournament.
    pub(super) fn continue_len(&self) -> usize {
        self.rematch_len() + self.saved.list.len() + usize::from(self.saved.cup.is_some())
    }

    /// Whether Continue card `i` is the saved tournament's.
    pub(super) fn cup_at(&self, i: usize) -> bool {
        self.saved.cup.is_some() && i == self.rematch_len() + self.saved.list.len()
    }

    /// The tournament's card chosen: its Standings, at the match it's up to.
    pub(super) fn resume_cup(&mut self, out: &mut Vec<Effect>) {
        let Some(cup) = self.saved.cup.clone() else { return };
        self.saved.open = false;
        self.tour.online = false;
        self.tour.cup = Some(cup);
        self.tour_open(out);
    }

    /// The tournament's card deleted: the saved cup, and the menu's copy of it, gone.
    pub(super) fn delete_cup(&mut self) {
        self.saved.cup = None;
        if !self.tour.online {
            self.tour.cup = None;
        }
        if !cfg!(test) {
            super::tour::forget();
        }
    }
}

/// The cup's next round's name ("Semifinals").
pub(super) fn round(c: &Cup) -> String {
    c.next().map(|(r, _)| c.round_name(r)).unwrap_or_default()
}

/// The cup's next match's sides ("Sam vs Ana"), or "To be decided" before both are known.
pub(super) fn next_match(c: &Cup) -> String {
    match c.next().map(|(r, i)| c.sides(r, i)) {
        Some([Side::In(a), Side::In(b)]) => format!("{} vs {}", c.name(a), c.name(b)),
        _ => "To be decided".into(),
    }
}

/// "3 of 5": still in of everyone drawn (F68: a bye's line isn't anyone).
pub(super) fn still_in(c: &Cup) -> String {
    format!("{} of {}", c.still_in(), drawn(c))
}

/// F68: how many are on the cup's lines (fewer than its size when it has byes).
fn drawn(c: &Cup) -> usize {
    c.lines.iter().flatten().count()
}

/// "Round 2 of 3".
fn round_of(c: &Cup) -> String {
    format!("{} of {}", c.next().map_or(c.rounds(), |(r, _)| r + 1), c.rounds())
}

/// The tournament's card `ch` high from `[x, y]` at its design size, the match cards' frame and fact boxes.
pub(super) fn card(d: &mut Draw, c: &Cup, on: bool, [x, y, ch]: [f32; 3]) {
    use super::home::{MUTED, ON, PAPER};
    d.box3([x, y, CARD_W, ch], 12.0, [Some(super::INK), Some(if on { ON } else { WHITE }), Some(PAPER)], 128.0);
    d.box3([x + 3.0, y + 3.0, CARD_W - 6.0, HEAD_H], 9.0, [None, None, Some(BAND)], 128.0);
    d.q(Tex::Solid, [0.0; 4], [x, y + 3.0 + HEAD_H, CARD_W, 2.0], super::INK, 128.0);
    let words = "Ready";
    let cw = d.width(words, 10.0) + 14.0;
    let chip_x = x + CARD_W - 9.0 - cw;
    d.box3([chip_x, y + 3.0 + (HEAD_H - 15.0) / 2.0, cw, 15.0], 6.0, [Some(super::INK), None, Some(READY)], 128.0);
    d.label(words, chip_x + cw / 2.0, y + 3.0 + (HEAD_H - 10.0) / 2.0 - 0.5, 10.0, cw - 8.0, WHITE);
    d.outlined(|d| fit(d, if c.doubles() { "Doubles Tournament" } else { "Tournament" }, x + 10.0, y + 3.0 + (HEAD_H - 14.0) / 2.0, 14.0, chip_x - x - 16.0, WHITE));
    // the middle: the next round big, its match under it, the field under that
    let top = y + 5.0 + HEAD_H;
    let room = ch - (3.0 + HEAD_H + 2.0 + 6.0 + FACT_H + 6.0);
    let cy = top + room / 2.0;
    let cx = x + CARD_W / 2.0;
    d.outlined(|d| fit_centred(d, &round(c), cx, cy - 34.0, 24.0, CARD_W - 20.0, WHITE));
    let pill = [x + 14.0, cy - 2.0, CARD_W - 28.0, 22.0];
    frame::rounded(d, pill, pill[3] / 2.0, frame::NAVY, 128.0);
    fit_centred(d, &next_match(c), cx, pill[1] + 5.0, 12.0, pill[2] - 12.0, WHITE);
    fit_centred(d, &format!("{} {}", drawn(c), if c.doubles() { "teams" } else { "players" }), cx, cy + 28.0, 10.0, CARD_W - 20.0, MUTED);
    let facts = [("ROUND", round_of(c)), ("STILL IN", still_in(c))];
    let fw = (CARD_W - 12.0 - 4.0) / 2.0;
    for (n, (label, value)) in facts.iter().enumerate() {
        let r = [x + 6.0 + (fw + 4.0) * n as f32, y + ch - 6.0 - FACT_H, fw, FACT_H];
        d.box3(r, 6.0, [Some(super::INK), Some(PAPER), Some(PAPER)], 128.0);
        fit(d, label, r[0] + 6.0, r[1] + 3.5, 7.0, fw - 12.0, MUTED);
        fit(d, value, r[0] + 6.0, r[1] + 12.0, 10.5, fw - 12.0, super::INK);
    }
}

/// The tournament's navy bar (round, next match, field) in `bar` and its Resume button in `start`.
pub(super) fn foot_bar(d: &mut Draw, m: &Menu, c: &Cup, sel: usize, bar: [f32; 4], start: [f32; 4]) {
    let mut g: Geo = frame::foot(bar, true);
    let cell = |label, value| Cell { label, value, arrows: false, sel: false, thumb: Thumb::None };
    let cells = [cell("ROUND", round(c)), cell("NEXT MATCH", next_match(c)), cell("STILL IN", still_in(c))];
    let shares = [1.1, 1.6, 0.8];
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
    frame::start(d, &g, "Resume", &format!("at the {}", round(c).to_lowercase()), true, true);
    d.hit(start, pointer::Act::Row(sel, pointer::OK));
}

#[cfg(test)]
mod tests {
    use super::super::continue_screen::tests::{head, with_saves};
    use super::super::continue_screen::Card;
    use super::super::{Dev, Effect, Press, Screen};
    use super::*;
    use crate::play::save_game::Mode;
    use crate::play::tournament::{Entry, Score};

    /// A drawn cup of four, its first semifinal played.
    fn cup() -> Cup {
        let mut c = Cup::draw(Entry::with_names(&["Sam", "Ana", "Bo", "Jo"]), 3);
        let at = c.next().unwrap();
        c.record(at, Score { winner: 0, won: [1, 0], bye: false, games: [6, 2] });
        c
    }

    fn ok() -> Press {
        Press { ok: true, ..Default::default() }
    }

    #[test]
    fn a_saved_cup_alone_resumes_from_continue() {
        let mut m = with_saves(0);
        assert!(!m.main_rows().contains(&super::super::home::Row::Continue));
        let c = cup();
        m.saved.cup = Some(c.clone());
        assert!(m.main_rows().contains(&super::super::home::Row::Continue));
        let mut out = vec![];
        m.continue_chosen(Dev::Keys, &mut out);
        assert_eq!(m.screen, Screen::Tournament);
        assert_eq!((m.tour.page, m.tour.cup.as_ref()), (super::super::tour::Page::Standings, Some(&c)));
        assert_eq!(m.tour.cup.as_ref().and_then(Cup::next), c.next(), "at the round it was saved at");
    }

    #[test]
    fn the_cup_is_a_card_after_the_matches() {
        let mut m = with_saves(2);
        m.saved.cup = Some(cup());
        assert_eq!(m.continue_len(), 3);
        let mut out = vec![];
        m.continue_chosen(Dev::Keys, &mut out);
        assert!(m.saved.open);
        // → → onto the cup's card, ✕ resumes it
        for _ in 0..2 {
            m.continue_step(Dev::Keys, Press { right: true, ..Default::default() }, &mut out);
        }
        assert!(m.cup_at(m.sel));
        m.continue_step(Dev::Keys, ok(), &mut out);
        assert!(!m.saved.open && m.screen == Screen::Tournament && m.tour.cup.is_some());
        assert!(!out.contains(&Effect::Launch), "the Standings, not a match");
    }

    #[test]
    fn deleting_the_cup_card_keeps_the_matches() {
        let mut m = with_saves(1);
        m.saved.list.push(Card::new("b.save".into(), head(Mode::Local, 1)));
        m.saved.cup = Some(cup());
        m.tour.cup = m.saved.cup.clone();
        let mut out = vec![];
        m.continue_chosen(Dev::Keys, &mut out);
        m.sel = 2;
        m.continue_step(Dev::Keys, Press { card: true, ..Default::default() }, &mut out);
        m.continue_step(Dev::Keys, Press { left: true, ..ok() }, &mut out);
        assert_eq!((m.saved.cup.is_none(), m.tour.cup.is_none(), m.saved.list.len(), m.sel), (true, true, 2, 1));
    }

    #[test]
    fn card_words() {
        let c = cup();
        assert_eq!(round(&c), c.round_name(0));
        assert!(next_match(&c).contains(" vs "), "{}", next_match(&c));
        assert_eq!(still_in(&c), "3 of 4");
    }
}
