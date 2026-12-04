//! F77 (concept K17, option A): the Join by code page. The code's four big letter boxes over the keys (the on-screen
//! keyboard's rows and wide keys, `osk`, so typing, Paste and the pad's moves are the popup's were), Back top right;
//! once four letters are in, the lobby they find as a match card (`match_card`), the same card Find a lobby shows:
//! on a wide view beside the keys with the yellow Join button under it, on a narrow one in the letter keys' place
//! (the wide keys' Join takes it). Laid out at a fixed size, as the popup was, so a bigger Menu Size grows it. The code is looked up as soon as it's whole
//! (`to_peek`, the network's `Cmd::Peek`): "Looking up", then the card, or "No lobby under that code".

use super::super::match_card::{self, H, W};
use super::super::osk::{self, DONE, KEYS, SPACE};
use super::super::pointer::{Act, OK, press};
use super::super::{Draw, GOLD, INK, Menu, Screen, Tex, WHITE};
use crate::net::{Cmd, Listing, Online, SHORT, is_short};

/// The page's band colour (the Online screens').
const BAND: [f32; 3] = [32.0, 67.0, 98.0];
/// The key block as laid out before it's fitted: key size, gap; the letter boxes' size and gap.
const KW: f32 = 34.0;
const KH: f32 = 26.0;
const KG: f32 = 4.0;
const BOX_W: f32 = 48.0;
const BOX_H: f32 = 44.0;
const BOX_GAP: f32 = 10.0;
/// The block's width (ten keys) and the keys' top under the boxes (the block ends above the hint line at the
/// biggest Menu Size on a 4:3 view).
const BLOCK_W: f32 = 10.0 * KW + 9.0 * KG;
const KEYS_Y: f32 = 52.0;
/// The Join button's height, the most the card grows, the least room beside the keys that shows it there.
const JOIN_H: f32 = 40.0;
const MAX_SCALE: f32 = 1.4;
const SIDE_MIN: f32 = 150.0;
const PANEL: [f32; 3] = [34.0, 31.0, 38.0];
const TILE: [f32; 3] = [50.0, 46.0, 56.0];
const LIGHT: [f32; 3] = [100.0, 96.0, 104.0];
const ON: [f32; 3] = [236.0, 200.0, 60.0];
const OFF: [f32; 3] = [70.0, 70.0, 80.0];

/// Join by code's lookup of one code: `id` None while it's out; then the host's endpoint ID (empty: a lobby the ID
/// couldn't be read from), or None for no open lobby under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Peek {
    pub code: String,
    pub id: Option<Option<String>>,
}

/// The code to look up now: Join by code's whole code, not looked up yet.
pub(super) fn to_peek(m: &Menu) -> Option<String> {
    let typing = m.screen == Screen::Code && !m.net.url && !m.net.naming;
    let code = &m.net.entry;
    (typing && is_short(code) && m.net.peek.as_ref().is_none_or(|p| &p.code != code)).then(|| code.clone())
}

/// M202: the whole `code` looked up with no network running: one starts (this player's Online settings) and gets the
/// lookup; the next frames' polls hear its answer.
pub(super) fn peek_offline(m: &mut Menu, code: String, iso: &str, commands: &mut bevy::prelude::Commands) {
    m.net.peek = Some(Peek { code: code.clone(), id: None });
    let cfg = m.net.cfg.clone().unwrap_or_else(|| Online::load(iso));
    let (courts, seat) = (Cmd::Courts(m.court_mod_ids()), Cmd::Seat(None));
    commands.queue(move |w: &mut bevy::prelude::World| super::start_or_send(w, cfg, [courts, seat, Cmd::Peek(code)]));
}

/// What the lookup found for the code typed.
#[derive(Debug, PartialEq)]
enum Found<'a> {
    /// Fewer than four letters.
    Typing,
    Looking,
    None,
    /// A lobby Find listed too (its card has the host and seats), or one only the code knows.
    Listed(&'a Listing),
    Code,
}

fn found(m: &Menu) -> Found<'_> {
    let code = &m.net.entry;
    if !is_short(code) {
        return Found::Typing;
    }
    match m.net.peek.as_ref().filter(|p| &p.code == code).map(|p| &p.id) {
        None | Some(None) => Found::Looking,
        Some(Some(None)) => Found::None,
        Some(Some(Some(id))) => match m.net.list.iter().find(|l| (!id.is_empty() && &l.id == id) || &l.code == code) {
            Some(l) => Found::Listed(l),
            None => Found::Code,
        },
    }
}

/// Where the page's parts go: Back, the block's top left, the card's room beside it (None on a narrow view: the card
/// goes in the letter keys' place).
struct Page {
    back: [f32; 4],
    block: [f32; 2],
    side: Option<[f32; 4]>,
}

fn geo(m: &Menu) -> Page {
    let (top, foot) = super::super::home::span(&m.grid);
    let [vl, _, vr, vb] = m.grid.view;
    let (l, r) = (vl + 16.0, vr - 16.0);
    let foot = foot.min(vb + 8.0);
    let y = top - 8.0;
    let back = [r - 78.0, y, 78.0, 26.0];
    let room = r - l - BLOCK_W - 24.0;
    if room >= SIDE_MIN {
        Page { back, block: [l, y], side: Some([l + BLOCK_W + 24.0, back[1] + back[3] + 8.0, room, foot - 4.0 - (back[1] + back[3] + 8.0)]) }
    } else {
        Page { back, block: [l + (r - l - BLOCK_W) / 2.0, y], side: None }
    }
}

/// The page.
pub(super) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    d.wall(super::super::WALL);
    d.title_bar("Join by code", BAND);
    d.anchor = super::super::Anchor::Centre;
    let g = geo(m);
    // Back (○)
    d.pill_at(g.back, [INK, WHITE, OFF], 128.0);
    d.label("< Back", g.back[0] + g.back[2] / 2.0, g.back[1] + 5.5, 15.0, g.back[2] - 12.0, WHITE);
    d.hit(g.back, press(|k| k.back = true));
    let f = found(m);
    // narrow: a lobby found takes the letter keys' place
    let carded = g.side.is_none() && matches!(f, Found::Listed(_) | Found::Code);
    let hand = keys(d, m, g.block, carded);
    match g.side {
        Some(side) => {
            let card_room = [side[0], side[1] + 22.0, side[2], (side[3] - 22.0 - JOIN_H - 10.0).max(0.0)];
            let heading = if matches!(f, Found::Listed(_) | Found::Code) { "Found it" } else { "The lobby" };
            d.outlined(|d| d.centred(heading, side[0] + side[2] / 2.0, side[1], 14.0, WHITE));
            let rect = card(d, m, &f, card_room);
            join(d, m, &f, [side[0], rect[1] + rect[3] + 10.0, side[2], JOIN_H]);
        }
        None if carded => {
            let [x, y] = g.block;
            _ = card(d, m, &f, [x, y + KEYS_Y, BLOCK_W, 4.0 * (KH + KG) - KG]);
        }
        None => {}
    }
    if let Some(r) = hand {
        d.q(Tex::Cursor, [0.0, 0.0, 64.0, 32.0], [r[0] - 18.0 + hand_x, r[1] + r[3] / 2.0 - 9.0, 36.0, 18.0], WHITE, 128.0);
    }
    let info = match f {
        _ if !m.net.status.is_empty() => m.net.status.clone(),
        Found::Typing => "Type the host's 4 letters, or Paste their link.".into(),
        Found::Looking => format!("Looking up {}...", m.net.entry),
        Found::None => "Nobody's hosting under that code: check the letters with the host. Join still tries.".into(),
        Found::Listed(l) => format!("{}'s lobby ({} open): Join, then you pick your characters.", l.name, l.open()),
        Found::Code => "Found it: Join, then you pick your characters.".into(),
    };
    d.info(&info);
}

/// The letter boxes and the keys from `o` (`carded`: the wide keys only, a card in the letter keys' place); the chosen
/// key's box.
fn keys(d: &mut Draw, m: &Menu, o: [f32; 2], carded: bool) -> Option<[f32; 4]> {
    let mobile = osk::mobile();
    let at = if mobile && m.sel < SPACE { DONE } else { m.sel };
    let [x, y] = o;
    let cx = x + BLOCK_W / 2.0;
    // the four boxes, the next one to type rimmed gold
    let letters: Vec<char> = m.net.entry.chars().collect();
    let bw = SHORT as f32 * BOX_W + (SHORT - 1) as f32 * BOX_GAP;
    let bx = cx - bw / 2.0;
    let whole = is_short(&m.net.entry);
    for i in 0..SHORT {
        let r = [bx + i as f32 * (BOX_W + BOX_GAP), y, BOX_W, BOX_H];
        let next = i == letters.len().min(SHORT) && !whole;
        d.box3(r, 10.0, [Some(INK), Some(if next { GOLD } else { LIGHT }), Some(PANEL)], 128.0);
        if let Some(c) = letters.get(i).filter(|_| letters.len() <= SHORT) {
            d.centred(&c.to_string(), r[0] + BOX_W / 2.0, r[1] + 7.0, 30.0, WHITE);
        }
    }
    // a pasted link or anything longer: the text itself over the boxes
    if letters.len() > SHORT {
        d.pill_at([x, y + 8.0, BLOCK_W, 28.0], [INK, GOLD, [20.0, 18.0, 24.0]], 128.0);
        d.label(&m.net.entry, cx, y + 15.0, 13.0, BLOCK_W - 20.0, WHITE);
    }
    if mobile {
        d.hit([bx, y, bw, BOX_H], Act::Row(osk::FIELD, OK));
    }
    let mut hand = None;
    for (r, row) in KEYS.iter().enumerate().filter(|_| !mobile && !carded) {
        for (c, ch) in row.chars().enumerate() {
            let k = r * 10 + c;
            let rect = [x + c as f32 * (KW + KG), y + KEYS_Y + r as f32 * (KH + KG), KW, KH];
            d.box3(rect, 6.0, [Some(INK), Some(if k == at { WHITE } else { LIGHT }), Some(if k == at { GOLD } else { TILE })], 128.0);
            d.centred(&ch.to_uppercase().to_string(), rect[0] + KW / 2.0, rect[1] + 5.0, 16.0, if k == at { INK } else { WHITE });
            d.hit(rect, Act::Row(k, OK));
            if k == at {
                hand = Some(rect);
            }
        }
    }
    let ww = (BLOCK_W - 3.0 * KG) / 4.0;
    let wy = y + KEYS_Y + if mobile { 0.0 } else { 4.0 * (KH + KG) };
    for (i, word) in ["Paste", "Delete", "Clear", "Join"].iter().enumerate() {
        let k = SPACE + i;
        let rect = [x + i as f32 * (ww + KG), wy, ww, KH];
        let fill = if k == at { GOLD } else { [70.0, 66.0, 76.0] };
        d.box3(rect, 6.0, [Some(INK), Some(if k == at { WHITE } else { LIGHT }), Some(fill)], 128.0);
        d.label(word, rect[0] + ww / 2.0, rect[1] + 6.0, 13.0, ww - 8.0, if k == at { INK } else { WHITE });
        d.hit(rect, Act::Row(k, OK));
        if k == at {
            hand = Some(rect);
        }
    }
    hand
}

/// The lobby's card in `room` (or, with none found yet, how the lookup goes in its outline); the card's box.
fn card(d: &mut Draw, m: &Menu, f: &Found, room: [f32; 4]) -> [f32; 4] {
    let text = d.text;
    let (_, s, [cx, cy]) = match_card::grid(1, 1, MAX_SCALE, room);
    let rect = [cx, cy, W * s, H * s];
    let c = match f {
        Found::Listed(l) => Some(match_card::of_listing(text, m, l)),
        Found::Code => Some(match_card::of_code(&m.net.entry)),
        _ => None,
    };
    if let Some(c) = c {
        let mark = d.mark();
        match_card::draw(d, m, &c, m.sel == DONE, [cx, cy]);
        d.scale_since(mark, [cx, cy], s);
        d.hit(rect, Act::Row(DONE, OK));
        return rect;
    }
    d.box3(rect, 12.0 * s, [Some(INK), Some(LIGHT), Some(PANEL)], 90.0);
    let (big, small) = match f {
        Found::Looking => (format!("Looking up {}", m.net.entry), "A new lobby can take a moment to show."),
        Found::None => ("No lobby under that code".into(), "Check the letters with the host."),
        _ => ("Type the code".into(), "The lobby shows here."),
    };
    let (mx, mid) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);
    if *f == Found::Looking {
        super::spinner(d, m.net.spin, mx, mid - 30.0 * s, 10.0 * s);
    }
    d.label(&big, mx, mid - 8.0 * s, 16.0 * s, rect[2] - 16.0, WHITE);
    d.label(small, mx, mid + 14.0 * s, 12.0 * s, rect[2] - 16.0, [190.0; 3]);
    rect
}

/// The yellow Join button across `r` (as wide as a full-size card at most): yellow once a whole code or a link is in.
fn join(d: &mut Draw, m: &Menu, f: &Found, r: [f32; 4]) {
    let ok = is_short(&m.net.entry) || crate::net::code_in(&m.net.entry).is_some();
    let jw = r[2].min(W * 1.2);
    let rect = [r[0] + (r[2] - jw) / 2.0, r[1], jw, r[3]];
    let on = m.sel == DONE;
    let fill = match (ok, on) {
        (true, true) => ON,
        (true, false) => [200.0, 168.0, 50.0],
        _ => [80.0, 78.0, 70.0],
    };
    d.box3(rect, 12.0, [Some(INK), Some(if on { WHITE } else { LIGHT }), Some(fill)], 128.0);
    // the lobby under the word (nothing yet: the word alone, greyed)
    let small = match f {
        Found::Listed(l) => Some(format!("{}'s lobby · {} open", l.name, l.open())),
        _ if ok => Some(format!("Lobby {}", m.net.entry)),
        _ => None,
    };
    let ink = if ok { INK } else { [140.0; 3] };
    let mx = rect[0] + jw / 2.0;
    d.label("Join ▶", mx, rect[1] + if small.is_some() { 4.0 } else { 11.0 }, 18.0, jw - 16.0, ink);
    if let Some(small) = small {
        d.label(&small, mx, rect[1] + 24.0, 11.0, jw - 16.0, ink);
    }
    d.hit(rect, Act::Row(DONE, OK));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::main_menu::online::View;

    fn listing(id: &str) -> Listing {
        Listing { id: id.into(), name: "SUNNY".into(), doubles: false, court: 0, taken: 1, seats: 2, time: 0, code: String::new(), build: crate::handshake::build().into(), rules: String::new(), ..Default::default() }
    }

    #[test]
    fn a_whole_code_is_looked_up_once_and_its_answer_picks_the_card() {
        let mut m = Menu { screen: Screen::Code, net: View { entry: "AB2".into(), ..Default::default() }, ..Default::default() };
        assert_eq!((to_peek(&m), found(&m)), (None, Found::Typing));
        m.net.entry.push('3');
        assert_eq!(to_peek(&m).as_deref(), Some("AB23"));
        m.net.peek = Some(Peek { code: "AB23".into(), id: None });
        assert_eq!((to_peek(&m), found(&m)), (None, Found::Looking));
        m.net.peek.as_mut().unwrap().id = Some(None);
        assert_eq!(found(&m), Found::None);
        m.net.peek.as_mut().unwrap().id = Some(Some("abc".into()));
        assert_eq!(found(&m), Found::Code);
        m.net.list = vec![listing("abc")];
        assert!(matches!(found(&m), Found::Listed(l) if l.name == "SUNNY"));
        // another code typed: looked up again; the name's keys never are
        m.net.entry = "CD45".into();
        assert_eq!((to_peek(&m).as_deref(), found(&m)), (Some("CD45"), Found::Looking));
        m.net.naming = true;
        assert_eq!(to_peek(&m), None);
    }

    /// M202: offline, the whole code's lookup is queued once (a network to start), and the page shows "Looking up".
    #[test]
    fn an_offline_lookup_is_queued_once() {
        let mut m = Menu { screen: Screen::Code, net: View { entry: "AB23".into(), cfg: Some(Online::default()), ..Default::default() }, ..Default::default() };
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let world = bevy::prelude::World::new();
        let mut commands = bevy::prelude::Commands::new(&mut queue, &world);
        let code = to_peek(&m).unwrap();
        peek_offline(&mut m, code, "", &mut commands);
        assert!(!queue.is_empty());
        assert_eq!((to_peek(&m), found(&m)), (None, Found::Looking));
    }

    /// The keys, the card's room and Back inside the view at every Menu Size and aspect; the card beside the keys
    /// only with room for it.
    #[test]
    fn the_page_fits_each_aspect() {
        for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 9.0 / 19.5] {
            for k in [1.0, 1.25, 1.5] {
                let grid = crate::play::main_menu::Grid::fit_at(aspect, k);
                let m = Menu { screen: Screen::Code, grid, ..Default::default() };
                let g = geo(&m);
                let [l, t, r, b] = grid.view;
                let [x, y] = g.block;
                let tag = format!("{aspect} {k}");
                assert!(x >= l && x + BLOCK_W <= r && y >= t && y + KEYS_Y + 5.0 * (KH + KG) <= b - 30.0, "{tag}: keys at {x},{y} in {:?}", grid.view);
                assert!(g.back[0] + g.back[2] <= r && g.back[0] >= x + (BLOCK_W + SHORT as f32 * BOX_W + 3.0 * BOX_GAP) / 2.0, "{tag}: Back {:?}", g.back);
                if let Some(s) = g.side {
                    assert!(s[0] >= x + BLOCK_W && s[0] + s[2] <= r && s[2] >= SIDE_MIN && s[3] >= 120.0, "{tag}: side {s:?}");
                }
            }
        }
    }
}
