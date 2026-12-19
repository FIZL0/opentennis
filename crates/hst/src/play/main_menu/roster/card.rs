//! Open-seat and compact (online) cards, join bars and the COM lines.

#[allow(unused_imports)]
use super::*;

/// B434: an open seat's card `[x, y, w, h]`: empty, dashed and dimmer than a computer player's, seat `p`'s number in
/// the middle over "Press ✕ to join" (`join`: a device here can take it; the keyboard's Enter works but isn't shown,
/// the keyboard being 1P's if anyone's), else "Waiting for a player".
pub(super) fn open_seat(d: &mut Draw, m: &Menu, s: &Seat, card: [f32; 4], p: usize, join: bool) {
    open_seat_saying(d, m, s, card, p, join, "Waiting for a player");
}

/// [`open_seat`] with its own words for "Waiting for a player" (wrapped to the card).
pub(super) fn open_seat_saying(d: &mut Draw, m: &Menu, s: &Seat, card: [f32; 4], p: usize, join: bool, wait: &str) {
    open_seat_words(d, m, s, card, p, join, wait, false);
}

/// [`open_seat_saying`]; `adds`: a tap on the card adds a computer player (the "Add CPU" card).
#[allow(clippy::too_many_arguments)]
fn open_seat_words(d: &mut Draw, m: &Menu, s: &Seat, card: [f32; 4], p: usize, join: bool, wait: &str, adds: bool) {
    let [x, _, w, _] = card;
    rounded(d, card, 14.0, s.tile, 100.0);
    dashed(d, card, 14.0, 2.0, s.soft, s.tile);
    let (max, size) = (w - 24.0 * PX, 17.0 * PY);
    // B975: the words wrapped by their drawn width (one line wherever they fit), the seat's number and them kept
    // inside the card
    let lines = if join { Vec::new() } else { wrap_drawn(d, wait, size, max) };
    let rows = lines.len().max(1) as f32;
    let place = open_seat_place(card, size, size * (1.3 * (rows - 1.0) + 1.0), (64.0 * PY).min(w * 0.4));
    let start = d.out.len();
    d.centred(&format!("{}P", p + 1), x + w / 2.0, place.big_y, place.big, s.ring);
    d.out[start..].iter_mut().for_each(|q| q.alpha = 45.0);
    let start = d.out.len();
    if join && tap_joins(m) {
        // F135: on touch the face buttons are put away: a tap on the card is the screen's ✕
        d.label("Tap to join", x + w / 2.0, place.words_y, place.size, max, hex(look::INK));
        d.hit(card, pointer::Act::Press(pointer::OK));
    } else if join && let Some(words) = touch_join_words(m, adds) {
        // F135b: the screen already sits, so no tap can seat another player from it: the words say how one joins
        d.label(words, x + w / 2.0, place.words_y, place.size, max, hex(look::INK));
    } else if join {
        home::press_hint(d, " to join", x + w / 2.0, place.words_y, place.size, max, hex(look::INK));
    } else {
        for (i, l) in lines.iter().enumerate() {
            d.label(l, x + w / 2.0, place.words_y + place.size * 1.3 * i as f32, place.size, max, hex(look::INK));
        }
    }
    d.out[start..].iter_mut().for_each(|q| q.alpha = 110.0);
}

/// F135: whether a tap on an open seat's card joins it: the menus work by taps alone (`title_bar::taps_only`) and the
/// screen has no seat yet (no keyboard or pad seated: on a phone the screen's taps are the keyboard's seat, the
/// on-screen pad its other name), so the tap is the screen's ✕ taking it. With the screen seated, the card keeps the
/// controllers' "Press ✕ to join".
pub(super) fn tap_joins(m: &Menu) -> bool {
    super::super::title_bar::taps_only() && !m.seats.iter().any(|s| matches!(s, Some(Dev::Keys | Dev::Pad(_))))
}

/// F135b: whether the menus work by taps alone and the screen already holds a seat (the keyboard's, or a pad's): then
/// the open cards' ✕ hints have no button on screen to point at.
pub(super) fn touch_seated(m: &Menu) -> bool {
    super::super::title_bar::taps_only() && !tap_joins(m)
}

/// F135b: an open card's words on touch once the screen sits (`touch_seated`), in place of "Press ✕ to join": "Tap to
/// add CPU" where a tap adds a computer player (`adds`), else "Connect a controller to join" (one screen is one seat:
/// another player needs a controller of their own). None when not on touch or the screen has no seat yet.
pub(super) fn touch_join_words(m: &Menu, adds: bool) -> Option<&'static str> {
    touch_seated(m).then_some(if adds { "Tap to add CPU" } else { "Connect a controller to join" })
}

/// B975: where an open seat's card puts its number and its words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct OpenPlace {
    /// The number's top and height.
    pub big_y: f32,
    pub big: f32,
    /// The words' first line's top and their size.
    pub words_y: f32,
    pub size: f32,
}

/// B975: an open seat's number (`big` high at most) over its words (`text_h` high at `size`) in `card`: the number
/// just over the card's middle and the words just under it, as on a tall card; on a short one the number smaller
/// and the two centred together, so neither leaves the card (before, the number rose into the header over the cards
/// and a second line of words fell out of the bottom).
pub(super) fn open_seat_place([_, y, _, h]: [f32; 4], size: f32, text_h: f32, big: f32) -> OpenPlace {
    let (gap, pad) = (8.0 * PY, 6.0 * PY);
    let cy = y + h / 2.0;
    let room = (h - 2.0 * pad).max(0.0);
    // the words shrink only when not even they fit
    let k = (room / text_h.max(1e-3)).min(1.0);
    let (size, text_h) = (size * k, text_h * k);
    if cy - gap - big >= y + pad && cy + gap + text_h <= y + h - pad {
        return OpenPlace { big_y: cy - gap - big, big, words_y: cy + gap, size };
    }
    let gap = gap.min(((room - text_h) / 2.0).max(0.0));
    let big = big.min((room - text_h - 2.0 * gap).max(0.0));
    let top = cy - (big + 2.0 * gap + text_h) / 2.0;
    OpenPlace { big_y: top, big, words_y: top + big + 2.0 * gap, size }
}

/// `s` broken into lines of whole words, each at most `max` wide at `size` as drawn (a word longer than that alone
/// on its line).
pub(super) fn wrap_drawn(d: &Draw, s: &str, size: f32, max: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in s.split_whitespace() {
        match lines.last_mut() {
            Some(l) if d.width(&format!("{l} {word}"), size) <= max => {
                l.push(' ');
                l.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// B573: computer player `p`'s line under its character on a full card: "COM - Lv 3", its rank for the character
/// (a mod's AI row, the one the match plays it on, as the Gauntlet ladder ranks it) and costume it has now, in this
/// match's singles/doubles.
pub(super) fn com_line(m: &Menu, text: &Text, p: usize) -> String {
    // B800: on the Random card, the difficulty it picked (its drawn pick plays at it)
    if let Some(line) = random_com_line(m, text, p) {
        return line;
    }
    let (who, costume) = m.pick(p);
    let ch = match who {
        Who::Mod(i) => m.mods[i].ai_row,
        Who::Disc(c) => c,
    };
    let rank = super::super::com_rank(&text.ranks, ch, costume, m.doubles);
    format!("COM - {}", super::super::RANK_NAMES.get(rank).copied().unwrap_or("COM").trim_start_matches("Tennis "))
}

/// B800: computer player `p`'s line on the Random card: "COM - Lv 3", the difficulty it picked (the character and
/// costume are drawn at ready among those that play at it); none on Random (the device line, as before) or for a person.
pub(super) fn random_com_line(m: &Menu, _text: &Text, p: usize) -> Option<String> {
    m.random_rank(p).map(|r| format!("COM - {}", super::super::gauntlet::rank_name(r)))
}

/// An open seat's line on the online select.
pub(in crate::play::main_menu) fn open_line(m: &Menu) -> &'static str {
    use super::super::online::{Go, Reach};
    match super::super::online::reach(&m.net) {
        // B526: a browser's LAN lobby says how it's joined
        _ if m.lan_host() => super::super::online::HOST_LAN,
        Reach::Up => "Waiting for a player",
        // B545: a guest still on its way in: the host's seats aren't known yet (not a lobby friends can't join)
        Reach::Connecting if !m.net.hosting && m.net.go == Some(Go::Quick) => "Finding a lobby...",
        Reach::Connecting if !m.net.hosting => "Joining the lobby...",
        // B519: nobody can take it till the relay's up
        _ => "Not open yet: friends can join once the relay is up",
    }
}

/// M120: seat `p`'s compact card online (another machine's player or the computer's; an open seat is the open card):
/// the header band (the player's name over "Online" and their ping, their platform and input after it: M95), the
/// figure full width, the character's name and play style, its hand and costume, then the roster card's stats where a
/// local card has its grid, and along the foot what it is and where they are.
#[allow(clippy::too_many_arguments)]
pub(super) fn compact_card(d: &mut Draw, m: &Menu, text: &Text, s: &Seat, card: [f32; 4], p: usize, f: super::super::online::Facts, mine: bool) {
    let [x, y, w, h] = card;
    if mine {
        d.hit(card, pointer::Act::Grid(p));
    }
    let com = f.rank.is_some();
    if com {
        rounded(d, card, 14.0, s.bg, 128.0);
        dashed(d, card, 14.0, look::RIM, hex(look::INK), s.bg);
    } else {
        ringed(d, card, 14.0, look::RIM, hex(look::INK), s.bg);
    }
    let pl = m.players[p];
    let who = m.who(p);
    let name = match who {
        _ if pl.random => "Random".to_string(),
        Who::Mod(i) => m.mods[i].name.clone(),
        Who::Disc(ch) => m.remote_mod_name(p).unwrap_or(CHAR_NAMES[ch]).to_string(),
    };
    let sub = match f.ping {
        Some(ms) => super::super::online::ping_line(ms, f.path),
        None if com => m.contest_owner(p).map_or("Computer", |o| o.1).into(),
        None if m.online() => "Online".into(),
        None => "This machine".into(),
    };
    // concept: the host's △ on the focused card: a computer's Remove, a guest's Kick; F33: locally 1P's □ Remove
    let (side, glyph) = super::super::card_remove::hint(m, p, com).unwrap_or(("", None));
    // F135a: this machine's seat names itself here too, as on the full card (a tap on Rename, or its Start / N)
    let naming = match m.seats[p] {
        _ if !mine || !m.name_hint() => None,
        Some(Dev::Keys) => Some((None, "N")),
        // B1149: no Start key for the on-screen pad's seat on a phone worked by taps (`art_pad`)
        Some(Dev::Pad(e)) => Some((m.art_pad(e), "Start")),
        _ => None,
    };
    let dev_end = band(d, s, [x, y, w, BAND * PY], !com, p, m.player_name(p).as_deref(), &f.owner, &sub, side, glyph, false, naming);
    let (ix, iw) = (x + PAD * PX, w - 2.0 * PAD * PX);
    let mut cy = y + (BAND + PAD) * PY;
    let foot_h = 30.0 * PY;
    let foot_y = y + h - PAD * PY - foot_h;
    let body = foot_y - cy;
    // the figure, full width, the seat's number faint behind it
    let ph = (body * 0.4).max(60.0 * PY);
    rounded(d, [ix, cy, iw, ph], 10.0, s.tile, 128.0);
    let num = format!("{}P", p + 1);
    let big = (ph * 0.78).min(iw * 0.9 * 32.0 / d.width(&num, 32.0));
    let start = d.out.len();
    d.centred(&num, ix + iw / 2.0, cy + (ph - big) / 2.0, big, s.ring);
    d.out[start..].iter_mut().for_each(|q| q.alpha = 26.0);
    if pl.random {
        let fw = (iw - 8.0 * PX).min((ph - 8.0 * PY) * 92.0 / 68.0);
        d.q(C02, RANDOM_TILE, [ix + (iw - fw) / 2.0, cy + (ph - fw * 68.0 / 92.0) / 2.0, fw, fw * 68.0 / 92.0], WHITE, 128.0);
    } else {
        let k = 0.8 * PX / PY;
        let rw = iw.min(ph * k);
        let rh = rw / k;
        d.q(Tex::Preview(p), [0.0; 4], [ix + (iw - rw) / 2.0, cy + (ph - rh) / 2.0, rw, rh], WHITE, 128.0);
    }
    if let Some(dev) = f.device {
        device_icons(d, dev, dev_end, s, !com);
    }
    cy += ph + ROW_GAP * PY;
    // the character's name and play style, its hand and costume under it (this card has no pills to say them)
    let style_of = |w: Who| match w {
        Who::Mod(i) => text.mods[i].0,
        Who::Disc(ch) => text.style[ch],
    };
    let ns = 24.0 * PY;
    let (ss, sgap) = (16.0 * PY, 8.0 * PX);
    let style = (!pl.random).then(|| STYLE_NAMES[style_of(who).min(3)]);
    let sw = style.map_or(0.0, |st| d.width(st, ss) + sgap);
    let shown = ellipsis(d, &name, ns, (iw - sw).max(iw / 2.0));
    d.text(&shown, ix, cy, ns, hex(look::INK));
    if let Some(st) = style {
        let sx = ix + d.width(&shown, ns) + sgap;
        d.text(&ellipsis(d, st, ss, ix + iw - sx), sx, cy + (ns - ss) * 0.7, ss, s.soft);
    }
    cy += ns + 2.0 * PY;
    let hand = if pl.random { "Hand ?" } else if m.hand(text, p) < 0.0 { "Left" } else { "Right" };
    let costume = match m.random_rank_name(p) {
        Some(r) => r.to_string(),
        None => m.costume_shown(p).map_or("Costume ?".to_string(), |c| format!("Costume {}", c + 1)),
    };
    let hs = 14.0 * PY;
    d.text(&ellipsis(d, &format!("{hand} - {costume}"), hs, iw), ix, cy, hs, s.soft);
    cy += hs + ROW_GAP * PY;
    // a mod this machine lacks: what happens about it
    if let Some(note) = m.remote_mod_note(p) {
        let ns = 12.0 * PY;
        d.label(&ellipsis(d, &note, ns, iw), ix + iw / 2.0, cy, ns, iw, hex(look::INK));
        cy += ns + ROW_GAP * PY;
    }
    // the stats, inset from the card's sides
    let inset = 18.0 * PX;
    stats(d, if pl.random { None } else { Some(super::super::played_grades::played(m, text, p, who)) }, [ix + inset, cy, iw - 2.0 * inset, (foot_y - ROW_GAP * PY - cy).max(0.0)]);
    // the foot: what it is on the left, where they are in a pill on the right
    let what = match (&f.rank, who) {
        (Some(rank), _) => format!("COM - {rank}"),
        (None, Who::Mod(_)) => "Mod".to_string(),
        (None, Who::Disc(_)) if m.remote_mod_name(p).is_some() => "Mod".to_string(),
        (None, Who::Disc(_)) => "Disc character".to_string(),
    };
    let (fill, ink) = match f.state {
        // M122: its machine still downloading a mod: why it isn't ready
        _ if f.fetching.is_some() => (hex(0xffd23f), hex(look::INK)),
        "Ready" => (hex(0x3f9d2e), WHITE),
        "Picking..." => (hex(look::INK), WHITE),
        _ => (s.well, hex(look::INK)),
    };
    let state = f.fetching.map_or_else(|| f.state.to_string(), |pct| format!("Downloading {pct}%"));
    let ps = 14.0 * PY;
    let pw = (d.width(&state, ps) + 20.0 * PX).min(iw * 0.55);
    rounded(d, [ix + iw - pw, foot_y, pw, foot_h], 15.0, fill, 128.0);
    d.label(&state, ix + iw - pw / 2.0, foot_y + (foot_h - ps) / 2.0, ps, pw - 12.0 * PX, ink);
    // B40g3: the host's handicap for this player in a pill left of it (B611: the host's taps step it)
    let left = super::super::handicap::pill(d, m, p, [ix, foot_y, iw - pw - 8.0 * PX, foot_h]);
    let ws = 13.0 * PY;
    let what = ellipsis(d, &what, ws, left.max(0.0));
    d.text(&what, ix, foot_y + (foot_h - ws) / 2.0, ws, s.soft);
}

/// M95: a player's platform and input icons just after the header band's device line (`[right, middle]` from
/// [`band`]), in the band's own colours (`solid`: a human's seat-coloured band).
pub(super) fn device_icons(d: &mut Draw, dev: crate::device::Device, [right, mid]: [f32; 2], s: &Seat, solid: bool) {
    let (fill, ink) = if solid { (s.ring, s.ink) } else { (s.sel, hex(look::INK)) };
    let (k, gap) = (0.8, 7.0 * PX);
    super::super::frame::device_icons(d, dev, right + gap + 41.0 * k * PX, mid, (k * PX, k * PY), ink, fill);
}

/// B481: the button art on computer player `p`'s join bar, if an unseated pad can take the seat: on a local roster
/// each pad's ✕ takes the next computer seat [`Menu::join_seat`] picks (held-open seats first, then in seat order), so
/// the first so many computer cards as there are unseated pads show one, in pad order.
pub(super) fn join_glyph(m: &Menu, p: usize) -> Option<legend::Style> {
    let k = join_place(m, p)?;
    let seated: Vec<Entity> = m.seats.iter().filter_map(|s| if let Some(Dev::Pad(e)) = s { Some(*e) } else { None }).collect();
    legend::unseated_styles(&seated).get(k).copied()
}

/// Computer player `p`'s place in the order unseated pads take the seats in; none where no pad can join. B1172a: a
/// Challenge, Gauntlet or Daily opponent's locked seat is in no pad's order. B1173: nor is a Challenge partner's without
/// Friends here, the only way player 2 gets that seat (`co_op_seat_step`).
fn join_place(m: &Menu, p: usize) -> Option<usize> {
    let alone = m.contest == Some(super::super::contest::Contest::Challenge) && !m.co_op();
    if !m.local_roster() || m.seats[p].is_some() || !m.can_join() || alone {
        return None;
    }
    let n = m.players();
    let mut order = (0..n).filter(|&q| m.seats[q] == Some(Dev::Open)).chain((0..n).filter(|&q| m.seats[q].is_none() && !m.contest_locked(q)));
    order.position(|q| q == p)
}

/// B481: a translucent dark bar across `[x, y, w, h]` (a computer card's preview and stats) with thin gold edges,
/// "<✕> to join" in `style`'s art in the middle (F135b: on touch "A controller can join here", no button), its opacity
/// pulsing slowly.
pub(super) fn join_bar(d: &mut Draw, style: legend::Style, [x, y, w, h]: [f32; 4]) {
    static START: std::sync::OnceLock<bevy::platform::time::Instant> = std::sync::OnceLock::new();
    let t = START.get_or_init(bevy::platform::time::Instant::now).elapsed().as_secs_f32();
    // 2.4 s a breath, between 70% and full
    let k = 0.85 + 0.15 * (t * std::f32::consts::TAU / 2.4).cos();
    let start = d.out.len();
    let bh = (h * 0.24).max(40.0 * PY).min(h);
    let by = y + (h - bh) / 2.0;
    d.q(Tex::Solid, [0.0; 4], [x, by, w, bh], [0.0; 3], 100.0);
    let edge = 1.5 * PY;
    d.q(Tex::Solid, [0.0; 4], [x, by, w, edge], GOLD, 128.0);
    d.q(Tex::Solid, [0.0; 4], [x, by + bh - edge, w, edge], GOLD, 128.0);
    // F135b: on touch no button art: words alone (a tap here can't seat a second player from the same screen)
    if super::super::title_bar::taps_only() {
        let size = (bh * 0.42).min(26.0 * PY);
        let words = "A controller can join here";
        let size = size * ((w - 16.0 * PX) / d.width(words, size).max(1.0)).min(1.0);
        let tx = x + (w - d.width(words, size)) / 2.0;
        d.outlined(|d| d.text(words, tx, by + (bh - size) / 2.0, size, WHITE));
        d.out[start..].iter_mut().for_each(|q| q.alpha *= k);
        return;
    }
    // the button, a little taller than the words, then " to join", the pair centred and shrunk to fit
    let mut size = (bh * 0.42).min(26.0 * PY);
    let tail = " to join";
    let mut ih = size * 1.4;
    let full = legend::ok_aspect(style) * ih + d.width(tail, size);
    let fit = ((w - 16.0 * PX) / full.max(1.0)).min(1.0);
    (size, ih) = (size * fit, ih * fit);
    let iw = legend::ok_aspect(style) * ih;
    let mut cx = x + (w - full * fit) / 2.0;
    let cy = by + bh / 2.0;
    d.q(Tex::Button(style), [0.0; 4], [cx, cy - ih / 2.0, iw, ih], WHITE, 128.0);
    cx += iw;
    d.outlined(|d| d.text(tail, cx, cy - size / 2.0, size, WHITE));
    d.out[start..].iter_mut().for_each(|q| q.alpha *= k);
}

/// B828a: open slot `p`'s card on the local select: the open seat (its number, how a controller joins) with
/// "<✕> Add CPU" under it in 1P's button art, the press that adds a computer player there once 1P is up on the cards.
pub(super) fn add_com_card(d: &mut Draw, m: &Menu, s: &Seat, card: [f32; 4], p: usize) {
    open_seat_words(d, m, s, card, p, true, "Waiting for a player", true);
    // B828b: a click or tap on the open card adds the computer (`Menu::add_com_tap`)
    d.hit(card, pointer::Act::Grid(p));
    // F135b: on touch the card's own words say "Tap to add CPU" (or "Tap to join" while the screen has no seat): no
    // button line under them
    if super::super::title_bar::taps_only() {
        return;
    }
    let [x, y, w, h] = card;
    let style = legend::dev_style(if let Some(Dev::Pad(e)) = m.lead() { Some(e) } else { None });
    let size = 22.0 * PY;
    let ih = size * 1.4;
    let tail = " Add CPU";
    let full = legend::ok_aspect(style) * ih + d.width(tail, size);
    let fit = ((w - 24.0 * PX) / full.max(1.0)).min(1.0);
    let (size, ih) = (size * fit, ih * fit);
    let iw = legend::ok_aspect(style) * ih;
    let cy = y + h / 2.0 + 64.0 * PY;
    let mut cx = x + (w - full * fit) / 2.0;
    d.q(Tex::Button(style), [0.0; 4], [cx, cy - ih / 2.0, iw, ih], WHITE, 128.0);
    cx += iw;
    d.text(tail, cx, cy - size / 2.0, size, hex(look::INK));
}

#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "touch_join_tests.rs"]
mod touch_join_tests;

#[cfg(test)]
#[path = "join_locked_tests.rs"]
mod join_locked_tests;
