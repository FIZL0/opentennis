//! F77 (concept K17, option A, approved 2026-12-04): the match card, one shape wherever a match is shown: a saved match
//! and the last match on the Continue page, an open lobby on Find a lobby, the lobby a code finds on Join by code. A
//! header in the mode's colour with what it is and one chip saying what you can do; the court's photo with the players
//! on it, each side's faces big with their names (an open seat a dashed "+" circle), the score or the lobby's set
//! length between them; two fact boxes at the foot (the court, then when it was saved or who hosts). The chosen card
//! wears the gold rim and lifts a little; one that can't be picked is greyed.

use super::super::menu::saved_board;
use super::continue_screen::{fit, fit_centred};
use super::home::{MUTED, ON, PAPER};
use super::{Draw, INK, Menu, Tex, WHITE, Who, frame};

/// A card's design size (units; the page scales its cards as one to fit).
pub(super) const W: f32 = 240.0;
pub(super) const H: f32 = 168.0;
const HEAD_H: f32 = 24.0;
const FACT_H: f32 = 28.0;
/// How far the chosen card lifts.
const LIFT: f32 = 3.0;

/// The modes' header colours.
pub(super) const LOCAL: [f32; 3] = frame::hex(0x4f8f4a);
pub(super) const ONLINE: [f32; 3] = frame::hex(0x3f76b0);
pub(super) const CUP: [f32; 3] = frame::hex(0xb08a22);
/// The chip's fills: it can be picked, it has room, it can't be picked.
pub(super) const READY: [f32; 3] = [23.0, 84.0, 48.0];
pub(super) const OPEN: [f32; 3] = frame::hex(0x2c7fb8);
pub(super) const STUCK: [f32; 3] = [46.0, 50.0, 58.0];

/// A seat on the card.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Seat {
    /// Nobody in it yet: the dashed "+".
    Open,
    /// Someone: their face where it's known (a lobby's list doesn't say who plays), and their name.
    Taken(Option<Who>, String),
}

/// What a card shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Card {
    /// The header: the mode and kind ("Local singles", "Kaito's lobby").
    pub title: String,
    pub hue: [f32; 3],
    /// The chip: its words and fill.
    pub chip: (String, [f32; 3]),
    /// Each side's seats, the near side (1P's) first.
    pub sides: [Vec<Seat>; 2],
    /// Between the sides: a big line (a score), then small lines.
    pub big: Option<String>,
    pub lines: Vec<String>,
    /// The court value whose photo is behind the players.
    pub court: usize,
    /// The two fact boxes: label, value.
    pub facts: [(&'static str, String); 2],
    /// Greyed: it can't be picked.
    pub dim: bool,
    /// A saved match (B750): the pause menu's score board in the players' and words' place.
    pub score: Option<Score>,
}

/// A saved match's score board (`saved_board`) and, for each of its players in turn, their face, seat tag ("1P",
/// "COM") and name.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Score {
    pub board: saved_board::Board,
    /// B1070: the face with its costume.
    pub players: Vec<((Who, usize), String, String)>,
}

/// The board's sheets as the menu loaded them (`saved_board::SHEETS`, after the courts' pictures).
const fn board_sheet(k: usize) -> Tex {
    Tex::Sheet(super::EXTRA + 2 + super::COURTS + k)
}
/// The board's seat tags' and name pills' words (disc px, scaled with the board).
const TAG_SIZE: f32 = 18.0;
const PILL_SIZE: f32 = 13.0;

/// Draws `c` at its design size from `[x, y]` (chosen: `on`).
pub(super) fn draw(d: &mut Draw, m: &Menu, c: &Card, on: bool, [x, y]: [f32; 2]) {
    let first = d.out.len();
    let y = if on { y - LIFT } else { y };
    d.box3([x, y, W, H], 12.0, [Some(INK), Some(if on { ON } else { WHITE }), Some(PAPER)], 128.0);
    // the header: the mode's colour, an ink rule under it, the chip at its right and the title in what's left
    d.box3([x + 3.0, y + 3.0, W - 6.0, HEAD_H], 9.0, [None, None, Some(c.hue)], 128.0);
    d.q(Tex::Solid, [0.0; 4], [x, y + 3.0 + HEAD_H, W, 2.0], INK, 128.0);
    let (words, fill) = &c.chip;
    let cw = (d.width(words, 10.0) + 14.0).min(W * 0.55);
    let chip_x = x + W - 9.0 - cw;
    d.box3([chip_x, y + 3.0 + (HEAD_H - 15.0) / 2.0, cw, 15.0], 6.0, [Some(INK), None, Some(*fill)], 128.0);
    d.label(words, chip_x + cw / 2.0, y + 3.0 + (HEAD_H - 10.0) / 2.0 - 0.5, 10.0, cw - 8.0, WHITE);
    d.outlined(|d| fit(d, &c.title, x + 10.0, y + 3.0 + (HEAD_H - 14.0) / 2.0, 14.0, chip_x - x - 16.0, WHITE));
    // the court's photo behind the players, darkened a little so the words read
    let court = [x + 6.0, y + 5.0 + HEAD_H + 2.0, W - 12.0, H - (5.0 + HEAD_H + 2.0) - 6.0 - FACT_H - 6.0];
    let pic = d.out.len();
    super::court_picture(d, m, c.court, court);
    d.q(Tex::Solid, [0.0; 4], court, [0.0; 3], 46.0);
    d.out[pic..].iter_mut().for_each(|q| q.round = [8.0; 4]);
    if let Some(sc) = &c.score {
        board(d, sc, court);
    } else {
        players(d, c, court);
    }
    // the facts at the foot
    let fw = (W - 12.0 - 4.0) / 2.0;
    for (n, (label, value)) in c.facts.iter().enumerate() {
        let r = [x + 6.0 + (fw + 4.0) * n as f32, y + H - 6.0 - FACT_H, fw, FACT_H];
        d.box3(r, 6.0, [Some(INK), Some(PAPER), Some(PAPER)], 128.0);
        fit(d, label, r[0] + 6.0, r[1] + 3.5, 7.0, fw - 12.0, MUTED);
        fit(d, value, r[0] + 6.0, r[1] + 12.0, 10.5, fw - 12.0, INK);
    }
    if c.dim {
        d.out[first..].iter_mut().for_each(|q| q.rgb = q.rgb.map(|v| v * 0.55 + 20.0));
    }
}

/// Each side's faces in a column at its end of `court`, the score or the kind between them.
fn players(d: &mut Draw, c: &Card, court: [f32; 4]) {
    let col = 66.0;
    for (k, side) in c.sides.iter().enumerate() {
        let cx = if k == 0 { court[0] + col / 2.0 } else { court[0] + court[2] - col / 2.0 };
        seats(d, side, cx, court[1], court[3], col - 6.0);
    }
    mid_words(d, c, [court[0] + col, court[1], court[2] - 2.0 * col, court[3]]);
}

/// B750: the pause menu's score board across `court` (as wide as it, in the middle of its height), each player's face
/// in its frame, their seat tag beside it and their name on a pill under it.
fn board(d: &mut Draw, sc: &Score, court: [f32; 4]) {
    let b = &sc.board;
    let k = (court[2] / b.size[0]).min(court[3] / b.size[1]);
    let (bx, by) = (court[0] + (court[2] - b.size[0] * k) / 2.0, court[1] + (court[3] - b.size[1] * k) / 2.0);
    let at = |r: [f32; 4]| [bx + r[0] * k, by + r[1] * k, r[2] * k, r[3] * k];
    for p in &b.pieces {
        d.q(board_sheet(p.sheet), p.src, at(p.dst), WHITE, p.alpha);
    }
    for (p, (who, tag, name)) in sc.players.iter().enumerate().take(b.faces.len()) {
        let [fx, fy, fw, fh] = at(b.faces[p]);
        d.q(Tex::Worn(who.0, who.1), [0.0, 0.0, 64.0, 64.0], [fx + fw * 0.06, fy + fh * 0.06, fw * 0.88, fh * 0.88], WHITE, 128.0);
        let [tx, ty, tw, th] = at(b.tags[p]);
        d.outlined(|d| fit_centred(d, tag, tx + tw / 2.0, ty + (th - TAG_SIZE * k) / 2.0, TAG_SIZE * k, tw, WHITE));
        let pill = at(b.pill(p, d.width(name, PILL_SIZE) + 10.0));
        frame::rounded(d, pill, pill[3] / 2.0, frame::NAVY, 128.0);
        fit_centred(d, name, pill[0] + pill[2] / 2.0, pill[1] + (pill[3] - PILL_SIZE * k) / 2.0, PILL_SIZE * k, pill[2] - 3.0 * k, WHITE);
    }
}

/// One side's seats down a column `w` wide centred on `cx`, in the court's height `h` from `top`: a face over its name
/// each, smaller when two share the side.
fn seats(d: &mut Draw, side: &[Seat], cx: f32, top: f32, h: f32, w: f32) {
    let n = side.len().max(1) as f32;
    let name_h = 12.0;
    let face = ((h - 4.0) / n - name_h - 4.0).min(46.0).min(w - 8.0);
    let each = face + name_h + 4.0;
    let y0 = top + (h - each * n) / 2.0;
    for (i, s) in side.iter().enumerate() {
        let fy = y0 + each * i as f32;
        let ring = [cx - face / 2.0, fy, face, face];
        match s {
            Seat::Taken(who, name) => {
                d.disc([ring[0] - 2.0, ring[1] - 2.0, face + 4.0, face + 4.0], WHITE);
                d.disc(ring, frame::NAVY);
                if let Some(w) = who {
                    d.q(Tex::Face(*w), [0.0, 0.0, 64.0, 64.0], [ring[0] + face * 0.06, ring[1] + face * 0.06, face * 0.88, face * 0.88], WHITE, 128.0);
                }
                let pw = (d.width(name, 9.5) + 10.0).min(w);
                let pill = [cx - pw / 2.0, fy + face + 2.0, pw, name_h];
                frame::rounded(d, pill, name_h / 2.0, frame::NAVY, 128.0);
                fit_centred(d, name, cx, pill[1] + 1.5, 9.5, pw - 6.0, WHITE);
            }
            Seat::Open => {
                dashed(d, [cx, fy + face / 2.0], face / 2.0);
                d.outlined(|d| d.centred("+", cx, fy + face / 2.0 - face * 0.28, face * 0.5, WHITE));
                d.outlined(|d| fit_centred(d, "open", cx, fy + face + 2.0, 9.5, w, WHITE));
            }
        }
    }
}

/// A dashed circle of radius `r` about `c`: short white dashes round it.
fn dashed(d: &mut Draw, [cx, cy]: [f32; 2], r: f32) {
    const DASHES: usize = 14;
    let len = std::f32::consts::TAU * r / DASHES as f32 * 0.55;
    for k in 0..DASHES {
        let a = k as f32 / DASHES as f32 * std::f32::consts::TAU;
        let (px, py) = (cx + r * a.cos(), cy + r * a.sin());
        d.q(Tex::Solid, [0.0; 4], [px - len / 2.0, py - 1.0, len, 2.0], WHITE, 110.0);
        d.out.last_mut().unwrap().angle = a + std::f32::consts::FRAC_PI_2;
    }
}

/// The words between the sides: the big line, then the small ones, centred in `[x, y, w, h]`.
fn mid_words(d: &mut Draw, c: &Card, [x, y, w, h]: [f32; 4]) {
    let (big, small) = (20.0, 10.0);
    let total = c.big.as_ref().map_or(0.0, |_| big + 4.0) + small * 1.3 * c.lines.len() as f32;
    let mut at = y + (h - total) / 2.0;
    let cx = x + w / 2.0;
    if let Some(b) = &c.big {
        d.outlined(|d| fit_centred(d, b, cx, at, big, w - 4.0, WHITE));
        at += big + 4.0;
    }
    for (i, l) in c.lines.iter().enumerate() {
        // with no big line the first is the kind ("Doubles"), a size up
        let s = if c.big.is_none() && i == 0 { 14.0 } else { small };
        d.outlined(|d| fit_centred(d, l, cx, at, s, w - 4.0, WHITE));
        at += s * 1.3;
    }
}

/// The page's cards' grid in the room `[x, y, w, h]` for `n` cards, room kept for at least `slots`: how many across,
/// the scale and the first card's corner (the cards there centred in the room, in reading order).
pub(super) fn grid(n: usize, slots: usize, max_scale: f32, [x, y, w, h]: [f32; 4]) -> (usize, f32, [f32; 2]) {
    const GAP: f32 = 8.0;
    let slots = n.max(slots).max(1);
    let fit = |cols: usize| {
        let rows = slots.div_ceil(cols);
        ((w - GAP * (cols - 1) as f32) / cols as f32 / W).min((h - GAP * (rows - 1) as f32) / rows as f32 / H)
    };
    let cols = (2..=slots).fold(1, |best, c| if fit(c) > fit(best) + 0.001 { c } else { best });
    let s = fit(cols).min(max_scale);
    let cols = cols.min(n.max(1));
    let rows = n.max(1).div_ceil(cols);
    let used = [cols as f32 * W * s + (cols - 1) as f32 * GAP, rows as f32 * H * s + (rows - 1) as f32 * GAP];
    (cols, s, [x + (w - used[0]) / 2.0, y + (h - used[1]) / 2.0])
}

/// M205: where a card drawn in `[x, y, w, h]` at scale `s` takes taps: lifted with it when chosen (`on`).
pub(super) fn tap([x, y, w, h]: [f32; 4], on: bool, s: f32) -> [f32; 4] {
    [x, if on { y - LIFT * s } else { y }, w, h]
}

/// Card `i`'s corner in a grid from `grid`.
/// (B1082: the Continue screen lays its cards out itself; only this module's tests still use it.)
#[cfg(test)]
pub(super) fn at((cols, s, [x0, y0]): (usize, f32, [f32; 2]), i: usize) -> [f32; 2] {
    const GAP: f32 = 8.0;
    [x0 + (i % cols) as f32 * (W * s + GAP), y0 + (i / cols) as f32 * (H * s + GAP)]
}

/// A saved match's card: its score, who serves, the court and when it was saved.
pub(super) fn of_save(m: &Menu, text: &super::Text, c: &super::continue_screen::Card) -> Card {
    use crate::play::save_game::Mode;
    let h = &c.head;
    let online = h.mode == Mode::Online;
    let kind = if h.setup.singles { "singles" } else { "doubles" };
    let sides = Menu::save_teams(h).map(|t| t.iter().map(|&p| Seat::Taken(Some(m.save_who(h, p)), m.save_name(h, p))).collect());
    let after = if online { "Open lobby to resume".to_string() } else { format!("{} to serve", m.save_server(h)) };
    Card {
        title: format!("{} {kind}", if online { "Online" } else { "Local" }),
        hue: if online { ONLINE } else { LOCAL },
        chip: c.refusal.as_ref().map_or(("Ready".into(), READY), |r| (r.clone(), STUCK)),
        sides,
        big: Some(h.summary.points_line()),
        lines: vec![h.summary.games_line(), after],
        court: m.save_court(h),
        facts: [("COURT", m.court_short(text, m.save_court(h))), ("SAVED", super::continue_screen::ago(h.saved, super::continue_screen::now()))],
        dim: c.refusal.is_some(),
        score: Some(Score {
            board: saved_board::board(&h.summary, h.setup.sets, h.setup.games, if h.setup.singles { 2 } else { 4 }),
            players: (0..if h.setup.singles { 2 } else { 4 }).map(|p| (m.save_pick(h, p), seat_tag(h, p), m.save_name(h, p))).collect(),
        }),
    }
}

/// Match player `p`'s seat tag in save `h`: "1P".."4P" for a seat with a person at it, "COM" for the computer's.
fn seat_tag(h: &crate::play::save_game::Head, p: usize) -> String {
    if h.setup.humans.get(p) == Some(&true) { format!("{}P", p + 1) } else { "COM".into() }
}

/// The last match played's card: the same players and court again.
pub(super) fn of_rematch(m: &Menu, text: &super::Text) -> Card {
    let seat = |p: usize| {
        let who = m.pick(p).0;
        let name = match who {
            Who::Disc(c) => super::CHAR_NAMES[c].to_string(),
            Who::Mod(i) => m.mods.get(i).map_or("?".into(), |x| x.name.clone()),
        };
        Seat::Taken(Some(who), name)
    };
    let sides = if m.doubles { [vec![seat(0), seat(1)], vec![seat(2), seat(3)]] } else { [vec![seat(0)], vec![seat(1)]] };
    Card {
        title: "Rematch".into(),
        hue: LOCAL,
        chip: ("Ready".into(), READY),
        sides,
        big: None,
        lines: vec![m.rematch_mode().into(), m.rematch_length(), "Last match played".into()],
        court: m.court,
        facts: [("COURT", m.court_short(text, m.court)), ("LENGTH", m.rematch_length())],
        dim: false,
        score: None,
    }
}

/// The saved tournament's card: its next match's players, the round and who's still in.
pub(super) fn of_cup(m: &Menu, c: &crate::play::tournament::Cup) -> Card {
    use crate::play::tournament::Side;
    let sides = match c.next().map(|(r, i)| c.sides(r, i)) {
        Some([Side::In(a), Side::In(b)]) => [vec![Seat::Taken(None, c.name(a))], vec![Seat::Taken(None, c.name(b))]],
        _ => [vec![Seat::Open], vec![Seat::Open]],
    };
    let round = super::continue_cup::round(c);
    Card {
        title: if round.is_empty() { "Tournament".into() } else { format!("Tournament · {round}") },
        hue: CUP,
        chip: ("Ready".into(), READY),
        sides,
        big: None,
        lines: vec![if c.doubles() { "Doubles cup".into() } else { "Singles cup".into() }, super::continue_cup::next_match(c)],
        court: m.court,
        facts: [("ROUND", super::continue_cup::round_of(c)), ("STILL IN", super::continue_cup::still_in(c))],
        dim: false,
        score: None,
    }
}

/// An open lobby's card: its host, the seats taken (M203: each with its character's face where the listing has it)
/// and open, the kind, how many mods it plays with and the court; the host's round trip beside their name once Find's
/// probe answered. Another version's lobby or a full one is greyed.
pub(super) fn of_listing(text: &super::Text, m: &Menu, l: &crate::net::Listing) -> Card {
    let seats = l.seats.max(1);
    // the seats in menu order (1P, 2P, 3P, 4P), the host's first; sides alternate (1P and 3P near)
    let seat = |i: usize| match i {
        0 if l.taken > 0 => Seat::Taken(listed_face(l, 0), l.name.clone()),
        i if i < l.taken => Seat::Taken(listed_face(l, i), format!("{}P", i + 1)),
        _ => Seat::Open,
    };
    let sides = [(0..seats).step_by(2).map(seat).collect(), (1..seats).step_by(2).map(seat).collect()];
    let (chip, dim) = match () {
        _ if !l.same_build() => (("Update needed".to_string(), STUCK), true),
        _ if l.open() == 0 => (("Full".into(), STUCK), true),
        _ => ((format!("{} open", l.open()), OPEN), false),
    };
    Card {
        title: format!("{}'s lobby", l.name),
        hue: ONLINE,
        chip,
        sides,
        big: None,
        lines: [super::rules_note::kind(l.doubles, &l.rules)]
            .into_iter()
            .chain(listed_length(l))
            .chain([if l.same_build() { format!("{} of {} in", l.taken, l.seats) } else { "Other version".into() }])
            .chain(mods_line(l.mods))
            .collect(),
        court: l.court,
        facts: [("COURT", m.court_short(text, l.court)), ("HOST", host_fact(&l.name, m.net.pings.get(&l.id).copied()))],
        dim,
        score: None,
    }
}

/// M203: taken seat `i`'s face as lobby `l` lists it: a disc character's, else none (still picking, Random, a mod).
pub(super) fn listed_face(l: &crate::net::Listing, i: usize) -> Option<Who> {
    l.faces.get(i).map(|&c| c as usize).filter(|&c| c < super::CHAR_NAMES.len()).map(Who::Disc)
}

/// M206: lobby `l`'s set length as its listing says it ("Best of 3, 4 games", "1 set, 6 games": a comma, as the
/// Continue cards say it; the menu font has no middle dot), none where it doesn't say (a build before it, or no room
/// for it on the local network's list).
pub(super) fn listed_length(l: &crate::net::Listing) -> Option<String> {
    let sets = super::SETS[(l.sets as usize).min(super::SETS.len() - 1)];
    let s = if sets == 1 { "1 set".to_string() } else { format!("Best of {sets}") };
    (l.games > 0).then(|| format!("{s}, {} games", l.games))
}

/// M203: a lobby's mods line ("2 mods"), none without any.
fn mods_line(n: u8) -> Option<String> {
    (n > 0).then(|| format!("{n} mod{}", if n == 1 { "" } else { "s" }))
}

/// M203: the Host box's words: the host's name and, once measured, their round trip ("Kaito, 35 ms": a comma, as
/// the set length has it (M208); the menu font has no middle dot).
fn host_fact(name: &str, ping: Option<u32>) -> String {
    ping.map_or_else(|| name.to_string(), |ms| format!("{name}, {ms} ms"))
}

/// A lobby a code found but the list doesn't show: only its code is known till you're in.
pub(super) fn of_code(code: &str) -> Card {
    Card {
        title: format!("Lobby {code}"),
        hue: ONLINE,
        chip: ("Found".into(), OPEN),
        sides: [vec![Seat::Taken(None, "Host".into())], vec![Seat::Open]],
        big: None,
        lines: vec!["Join to see".into(), "who's in".into()],
        court: super::COURTS,
        facts: [("CODE", code.into()), ("HOST", "?".into())],
        dim: false,
        score: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grid_fits_its_room_and_keeps_the_cards_in_it() {
        for (w, h) in [(600.0, 300.0), (300.0, 500.0), (900.0, 260.0)] {
            for n in 1..=6 {
                let g = grid(n, 3, 1.5, [10.0, 20.0, w, h]);
                let (_, s, _) = g;
                for i in 0..n {
                    let [x, y] = at(g, i);
                    assert!(x >= 9.9 && y >= 19.9 && x + W * s <= 10.1 + w && y + H * s <= 20.1 + h, "{w}x{h} {n} {i}");
                }
            }
        }
    }

    /// M203: a lobby's card shows each taken seat's face where the listing has it, its mods and the host's ping.
    #[test]
    fn a_lobby_card_has_faces_mods_and_ping() {
        use crate::net::{Listing, NO_FACE};
        let l = Listing { id: "K".into(), name: "Kaito".into(), doubles: true, taken: 2, seats: 4, faces: vec![3, NO_FACE], mods: 2, build: crate::handshake::build().into(), ..Default::default() };
        let mut m = Menu::default();
        let text = super::super::Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
        let c = of_listing(&text, &m, &l);
        assert_eq!(c.sides[0][0], Seat::Taken(Some(Who::Disc(3)), "Kaito".into()));
        assert_eq!(c.sides[1][0], Seat::Taken(None, "2P".into()), "a seat whose face isn't known shows none");
        assert_eq!((c.sides[0][1].clone(), c.sides[1][1].clone()), (Seat::Open, Seat::Open));
        assert!(c.lines.contains(&"2 mods".to_string()), "{:?}", c.lines);
        assert_eq!(c.facts[1].1, "Kaito");
        m.net.pings.insert("K".into(), 35);
        assert_eq!(of_listing(&text, &m, &l).facts[1].1, "Kaito, 35 ms");
        let plain = Listing { mods: 0, faces: vec![200], ..l };
        assert_eq!(listed_face(&plain, 0), None, "out of the roster: no face");
        assert!(!of_listing(&text, &m, &plain).lines.iter().any(|s| s.contains("mod")));
        assert_eq!(mods_line(1).as_deref(), Some("1 mod"));
    }

    /// M206: a lobby's card shows its set length between the sides, under the kind; a listing without one shows none.
    #[test]
    fn a_lobby_card_has_its_set_length() {
        use crate::net::Listing;
        let l = Listing { id: "K".into(), name: "Kaito".into(), taken: 1, seats: 2, sets: 1, games: 4, build: crate::handshake::build().into(), ..Default::default() };
        let m = Menu::default();
        let text = super::super::Text { msg: Vec::new(), glyphs: Default::default(), grades: [[0; 5]; 14], style: [0; 14], hands: [1.0; 14], ranks: Vec::new(), mods: Vec::new() };
        assert_eq!(of_listing(&text, &m, &l).lines[1], "Best of 3, 4 games");
        assert_eq!(listed_length(&Listing { sets: 0, games: 6, ..l.clone() }).as_deref(), Some("1 set, 6 games"));
        let old = Listing { sets: 0, games: 0, ..l };
        assert!(!of_listing(&text, &m, &old).lines.iter().any(|s| s.contains("games")));
    }

    /// M205: the chosen card's tap area lifts with it, scaled as the card is.
    #[test]
    fn a_chosen_card_is_tapped_where_it_is_drawn() {
        let r = [10.0, 50.0, W * 1.2, H * 1.2];
        assert_eq!(tap(r, false, 1.2), r);
        assert_eq!(tap(r, true, 1.2), [10.0, 50.0 - LIFT * 1.2, W * 1.2, H * 1.2]);
    }

    #[test]
    fn a_few_cards_keep_the_size_of_a_full_page() {
        let room = [0.0, 0.0, 700.0, 300.0];
        assert_eq!(grid(1, 3, 1.5, room).1, grid(3, 3, 1.5, room).1);
    }
}
