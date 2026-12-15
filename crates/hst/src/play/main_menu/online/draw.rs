use super::*;
use super::super::{legend, look};

pub(in crate::play::main_menu) fn layout(d: &mut Draw, m: &Menu, hand_x: f32) {
    let _room = UnderHeader::set(m);
    match m.screen {
        // F41: the Daily challenge's page
        Screen::Online if m.net.daily.open => super::super::daily_challenge::layout(d, m, hand_x),
        // F55: no Online menu any more (○ goes home)
        // F57: the list menu's Online page
        Screen::Online if m.on_hosts() => hosts::layout(d, m, hand_x),
        Screen::Online => d.frame(8, super::super::WALL),
        // F77: the open lobbies as match cards
        Screen::Lobbies => find_page::layout(d, m, hand_x),
        Screen::Code if m.net.naming && !m.net.url => {
            // B441: the Mods page's keyboard popup (F55: over Settings › Online & Mods, `drawn`)
            let full = m.net.entry.chars().count() >= NAME_MAX;
            osk::draw(d, &m.net.entry, m.sel, hand_x, osk::Look { title: Some("Your name (the other players see it)"), space: "Space", done: "Save", full });
        }
        // F77: Join by code's own page, the lobby's match card once the code finds it
        Screen::Code if !m.net.url => code_page::layout(d, m, hand_x),
        Screen::Code => {
            d.frame(8, super::super::WALL);
            const ON: [f32; 3] = [128.0, 110.0, 40.0];
            const OFF: [f32; 3] = [70.0, 70.0, 80.0];
            let keys = m.keys();
            let (top, rows) = (124.0, keys.len() / 8);
            let grid = !touch_typing();
            // B695: on a short or narrow view the keys close up (`code_fit`), then the whole block shrinks to fit
            let CodeFit { dy, top, pitch, gap, kh, left, across, s } = code_fit(&m.grid, top, if grid { rows } else { 0 });
            let mark = d.mark();
            // B323: the URL so far in the long pill, shrunk to fit, the cursor after it
            d.pill(left + 3.0, 72.0 + dy, 8.0 * across - 6.0, [40.0, 40.0, 50.0]);
            let cursor = if m.net.entry.len() < URL_MAX { "_" } else { "" };
            d.fitted(&format!("{}{cursor}", m.net.entry), 320.0, 78.0 + dy, 26.0, 8.0 * across - 44.0);
            for (i, c) in keys.iter().enumerate().filter(|_| grid) {
                let (x, y, w) = (left + across * (i % 8) as f32 + 3.0, top + pitch * (i / 8) as f32, across - 6.0);
                d.pill_at([x, y, w, kh], [[30.0; 3], WHITE, if m.sel == i { ON } else { OFF }], 128.0);
                d.hit([x, y, w, kh], Act::Row(i, OK));
                let rgb = if m.sel == i { WHITE } else { [100.0; 3] };
                if *c == b' ' {
                    d.centred("Spc", x + w / 2.0, y + (kh - 16.0) / 2.0, 16.0, rgb);
                } else {
                    d.centred(&(*c as char).to_string(), x + w / 2.0, y + (kh - 24.0) / 2.0, 24.0, rgb);
                }
            }
            let buttons = ["Delete", "Paste", "Save", "Back"];
            for (i, l) in buttons.iter().enumerate().filter(|_| grid) {
                let (x, y, w, on) = (left + 2.0 * across * i as f32 + 2.0, top + pitch * rows as f32 + gap, 2.0 * across - 4.0, m.sel == keys.len() + i);
                let dim = i == 2 && crate::net::relay_url(&m.net.entry).is_err();
                d.pill_at([x, y, w, kh], [[30.0; 3], WHITE, if on { ON } else { OFF }], 128.0);
                d.hit([x, y, w, kh], Act::Row(keys.len() + i, OK));
                // B1072: Delete's □ (Tab) and Back's ○ (Esc) before their words
                let key = [look::act_glyph(legend::Act::Page), None, None, look::act_glyph(legend::Act::Back)][i];
                look::keyed_words(d, [x, y, w, kh], key, l, 24.0, if on && !dim { WHITE } else if dim { [60.0; 3] } else { [100.0; 3] });
            }
            d.scale_since(mark, [320.0, 72.0 + dy], s);
            let info = match () {
                _ if !m.net.status.is_empty() => m.net.status.clone(),
                _ if !grid => "Tap to type your own relay's URL (https://...). Return saves it; Back leaves the relay as it was.".into(),
                _ => "Type or Paste your own iroh-relay's URL (https://...). Save uses it; Back leaves the relay as it was.".into(),
            };
            d.info(&info);
        }
        Screen::Lobby => {
            // B449 (ours, the board "Concept v4: Lobby"); M121: with a lobby, `roster::chars` drew it (the select's
            // columns and `lobby::over`); here only a prompt over it
            let room = m.net.room.as_ref();
            let status = status_line(m);
            if !m.net.keep.is_empty() {
                keep_popup(d, &m.net.keep, m.net.ask_row);
                return;
            }
            // F34: the host's Team up menu (the mode pill on from Tournament or a team-up lobby)
            if Menu::draw_team_ask(d, m) {
                return;
            }
            if let Some((name, court)) = m.net.ask.and_then(|h| asked(room?, h)) {
                // a mod this machine doesn't have: its looks, or its donor as a stand-in, asked over the lobby; the gold
                // pill is the cursor, and it has to be answered
                ask_popup(d, name, court, room.map_or(0, |r| r.wait), m.net.ask_row, None);
                return;
            }
            // F43: the host's team Daily challenge page over the lobby
            if m.net.daily.team {
                super::super::daily_challenge::layout(d, m, hand_x);
                return;
            }
            if let Some((title, help)) = m.kick_words() {
                // B523: the host's kick, confirmed (a press off the box: Cancel)
                rows_popup(d, &title, &arrange::KICK_ROWS, &help, m.net.ask_row, Some(Act::Press(Press { back: true, ..Default::default() })));
                return;
            }
            if m.net.leave.is_some() {
                let help = if m.net.hosting { "The lobby closes for everyone in it." } else { "Your seats open for others." };
                rows_popup(d, "Leave the lobby?", m.leave_rows(), help, m.net.ask_row, Some(Act::Press(Press { back: true, ..Default::default() })));
                return;
            }
            if room.is_some() {
                return;
            }
            d.frame(6, super::super::WALL);
            // B236: no lobby yet: what's happening, the spinner turning; or why it stopped
            let sub = "Progress shows below. It gives up on its own if nothing answers.";
            match (m.net.pick_next, m.net.go) {
                (true, _) if m.net.hosting => busy(d, m.net.spin, 230.0, "Creating lobby...", sub),
                (true, Some(Go::Quick)) => busy(d, m.net.spin, 230.0, "Finding a lobby...", sub),
                (true, _) => busy(d, m.net.spin, 230.0, "Joining...", sub),
                _ => failed(d, 230.0, m.net.fail.unwrap_or("The lobby closed"), "Leave to go back (the reason is below)."),
            }
            if let Some(s) = &status {
                d.info(s);
            }
            // B526: a LAN guest's answer, back to the host
            if let Some(k) = m.items().iter().position(|it| *it == Item::Button("Copy Link")) {
                let r = [250.0, 292.0, 140.0, 30.0];
                d.pill_at(r, [super::super::INK, if m.sel == k { super::super::GOLD } else { WHITE }, [90.0, 104.0, 80.0]], 128.0);
                d.label("Copy link", 320.0, r[1] + 6.0, 16.0, 120.0, super::super::INK);
                d.hit(r, Act::Row(k, OK));
            }
            // Leave, the one item (but a LAN guest's Copy Link): Back goes too
            if let Some(k) = m.items().iter().position(|it| *it == Item::Button("Leave")) {
                let r = [250.0, 330.0, 140.0, 30.0];
                d.pill_at(r, [super::super::INK, if m.sel == k { super::super::GOLD } else { WHITE }, [90.0, 104.0, 80.0]], 128.0);
                // B1072: ○ (Esc) leaves too: its key before the words
                look::keyed_words(d, r, look::act_glyph(legend::Act::Back), "Leave lobby", 16.0, super::super::INK);
                d.hit(r, Act::Row(k, OK));
            }
        }
        _ => {}
    }
}

/// What's happening in the lobby (the wait for a mod's answer, a guest being taken out).
pub(in crate::play::main_menu) fn status_line(m: &Menu) -> Option<String> {
    let room = m.net.room.as_ref();
    match () {
        _ if let Some(r) = room.filter(|r| r.wait > 0) => Some(waiting(r)),
        // M122: why a player isn't ready yet: their mods' looks still coming
        _ if let Some(who) = room.filter(|_| !m.net.started).and_then(|r| downloading(m, r)) => Some(format!("Still downloading a mod: {who}.")),
        _ if !m.net.status.is_empty() => Some(m.net.status.clone()),
        // B526: a browser's LAN guest waiting for the host says how its answer gets there
        _ if room.is_none() && shared(&m.net).is_some() => Some(GUEST_LAN.into()),
        _ => None,
    }
}

impl Menu {
    /// B819: how far right the Online lobby's title may reach: short of the first of the top bar's buttons (Copy
    /// link, the host's Public, the code pill). B911: the title tab (`top`) ends before it.
    #[cfg(test)]
    pub(in crate::play::main_menu) fn lobby_title_right(&self) -> f32 {
        let [code, copy, public, _] = self.lobby_bar();
        [code, copy, public].iter().filter(|b| b[2] > 0.0).map(|b| b[0]).fold(f32::MAX, f32::min) - 10.0 * super::super::roster::PX
    }
}

/// B911: the online select's (the lobby's) title tab: what it reads unless a Clubhouse tile opened it (the tab wears
/// the tile's name then, `title_bar::labelled`), and the band's colour (Online's, as Find a lobby's and Join by code's).
pub(in crate::play::main_menu) const LOBBY_TITLE: &str = "Online lobby";
pub(in crate::play::main_menu) const LOBBY_BAND: [f32; 3] = [32.0, 67.0, 98.0];
/// B911: how much taller the online select's top bar is than the local select's (60 mockup px): the shared band and
/// title tab (`look::TOP_BAR`, as the other menu pages) with the lobby's buttons under the band right of the tab.
pub(super) const TALLER: f32 = super::super::look::TOP_BAR - 60.0;

/// B911: the online select's top bar: the shared band and title tab every menu page wears (`title_bar`), so the
/// Clubhouse's zoom morphs its tile into that tab and back out of it; a tap on the tab is Back (B819's back pill's
/// job). No who's-playing chip: the lobby's buttons sit right of the tab (`Menu::lobby_bar`). The relay's notice
/// band, if any, under the top bar.
pub(in crate::play::main_menu) fn top(d: &mut Draw, m: &Menu) {
    use super::super::roster::{MARGIN, PX, PY};
    let [l, t, r, _] = m.grid.view;
    // B933: the name of the Clubhouse tile that opened it (Continue's, for a saved match's lobby), else its own
    let title = m.club.came.map_or(LOBBY_TITLE, super::super::clubhouse::tile_name);
    // B952: under the touch pad's shoulder row on a phone on its side
    super::super::title_bar::dropped(m.pad_drop(), || super::super::title_bar::chipped(None, || d.title_bar(title, LOBBY_BAND)));
    band(d, m, l + MARGIN * PX, t + super::super::look::TOP_BAR * PY + m.pad_drop(), r - l - 2.0 * MARGIN * PX);
}

/// B911: how much further down the online select's columns and lobby rows start than the local select's: its taller
/// top bar and the relay's notice band under it (0 off line).
pub(in crate::play::main_menu) fn top_h(m: &Menu) -> f32 {
    use super::super::roster::{MARGIN, PX, PY};
    let [l, _, r, _] = m.grid.view;
    if !m.online() {
        return 0.0;
    }
    // B936b: and under the touch pad's shoulder row
    TALLER * PY + m.pad_drop() + band_h(m, r - l - 2.0 * MARGIN * PX)
}

/// M121: the lobby around the online select's columns (`lobby::over`).
pub(in crate::play::main_menu) fn lobby_over(d: &mut Draw, m: &Menu) {
    lobby::over(d, m);
}

/// The lobby under the court or umpire picker opened from it: the picker's panel covers the columns.
pub(in crate::play::main_menu) fn lobby_behind(d: &mut Draw, m: &Menu) {
    super::super::look::backdrop(d);
    lobby::over(d, m);
}

/// B519 (M120): whether friends can reach this lobby yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::play::main_menu) enum Reach {
    Connecting,
    Up,
    Offline,
}

pub(in crate::play::main_menu) fn reach(v: &View) -> Reach {
    match () {
        _ if v.room.is_none() && v.fail.is_some() => Reach::Offline,
        _ if !v.hosting => if v.room.is_some() { Reach::Up } else { Reach::Connecting },
        _ if v.joinable => Reach::Up,
        _ if v.cfg.as_ref().is_some_and(|c| c.relay == Relay::Off) => Reach::Offline,
        _ => Reach::Connecting,
    }
}

impl Reach {
    /// The chip's words, its fill, rim, dot and ink (mockup colours).
    pub(super) fn chip(self, hosting: bool) -> (&'static str, [u32; 4]) {
        match self {
            Reach::Connecting if hosting => ("Relay: connecting...", [0xfff3c4, 0xd99a00, 0xf0b400, 0x4a3300]),
            Reach::Connecting => ("Joining...", [0xfff3c4, 0xd99a00, 0xf0b400, 0x4a3300]),
            Reach::Up => ("Online, joinable", [0xdff3d2, 0x3f7d2e, 0x3f9d2e, 0x1f4a14]),
            Reach::Offline => ("Offline", [0xf8d7d7, 0xb8343f, 0xd0404a, 0x5a1218]),
        }
    }
}

/// B519: the plain line under the code while friends can't join (None once they can).
pub(in crate::play::main_menu) fn reach_line(v: &View) -> Option<(&'static str, String)> {
    let why = |dflt: &str| if v.status.is_empty() { dflt.to_string() } else { v.status.clone() };
    match reach(v) {
        Reach::Up => None,
        Reach::Offline if v.room.is_none() => Some(("Offline", why("Couldn't open the lobby."))),
        Reach::Offline => Some(("Relay off: only players on this network can join", "Turn the relay on in Options → Online for friends elsewhere. Pick your player meanwhile.".into())),
        Reach::Connecting if v.hosting => Some((
            "Connecting to the relay: friends can't join yet",
            if v.status.starts_with("Waiting") { v.status.clone() } else { "Copy long code meanwhile: players on this network (or reaching this machine directly) join by it now. Pick your player meanwhile.".into() },
        )),
        Reach::Connecting => Some((if v.go == Some(Go::Quick) { "Finding a lobby..." } else { "Joining the lobby..." }, why("Pick your player meanwhile: your picks go in as you get there."))),
    }
}

/// A padlock, `h` high, its left edge at `x`, centred on `cy`.
pub(in crate::play::main_menu) fn lock(d: &mut Draw, x: f32, cy: f32, h: f32, rgb: [f32; 3]) {
    let (w, t) = (h * 0.72, (h * 0.1).max(1.0));
    let y = cy - h / 2.0;
    super::super::frame::ringed(d, [x + w * 0.2, y, w * 0.6, h * 0.7], w * 0.3, t, rgb, None);
    super::super::frame::rounded(d, [x, y + h * 0.42, w, h * 0.58], h * 0.1, rgb, 128.0);
}

/// B519: the status chip (`h` high, from `x`, centred on `cy`): a dot and its words (B937: the dot alone without
/// `words`). Returns its width.
pub(in crate::play::main_menu) fn chip(d: &mut Draw, v: &View, x: f32, cy: f32, h: f32, words: bool, measure: bool) -> f32 {
    use super::super::frame::hex;
    let (said, [fill, rim, dot, ink]) = reach(v).chip(v.hosting);
    let size = h * 0.52;
    let w = if words { h * 0.4 + h * 0.36 + h * 0.3 + d.width(said, size) + h * 0.45 } else { h * 0.4 + h * 0.36 + h * 0.4 };
    if measure {
        return w;
    }
    let y = cy - h / 2.0;
    super::super::frame::rounded(d, [x, y, w, h], h / 2.0, hex(rim), 128.0);
    super::super::frame::rounded(d, [x + 1.5, y + 1.5, w - 3.0, h - 3.0], h / 2.0 - 1.5, hex(fill), 128.0);
    // the dot pulses while it connects
    let a = if reach(v) == Reach::Connecting { 80.0 + 48.0 * (v.spin * 4.0).sin() } else { 128.0 };
    let r = h * 0.18;
    super::super::frame::rounded(d, [x + h * 0.4, cy - r, 2.0 * r, 2.0 * r], r, hex(dot), a);
    if words {
        d.text(said, x + h * 0.4 + h * 0.36 + h * 0.3, cy - size / 2.0, size, hex(ink));
    }
    w
}

/// B937: how much of the status chip the corner pill keeps.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::play::main_menu) enum ChipFit {
    Words,
    Dot,
    Gone,
}

/// B937: the corner pill fitted to its room: its left edge and width, whether CODE (or LOBBY, ...) shows, the code's
/// own left edge and width, the status chip's form and left edge.
#[derive(Clone, Copy, Debug)]
pub(in crate::play::main_menu) struct CornerFit {
    pub x: f32,
    pub w: f32,
    pub caption: bool,
    pub lock: bool,
    pub value: [f32; 2],
    pub chip: ChipFit,
    pub chip_x: f32,
}

/// The corner pill's caption and value (the code, the lobby's name, ...).
fn corner_words(v: &View) -> (&'static str, String) {
    let caption = if !v.hosting { "LOBBY" } else if v.room.as_ref().is_some_and(|r| r.private) { "PRIVATE" } else if ticket_only(v) { "LINK" } else { "CODE" };
    let value = match () {
        _ if !v.short.is_empty() => v.short.clone(),
        _ if ticket_only(v) => "Ready to share".into(),
        _ if !v.hosting => v.room.as_ref().map(|r| r.name.clone()).unwrap_or_else(|| "...".into()),
        _ => "----".into(),
    };
    (caption, value)
}

/// B937: the corner pill, right-aligned to `right`, `h` high, no further left than `min`. The code always shows whole:
/// short of room the caption goes first, then the status chip's words (its dot stays), then the lock (the dot's colour
/// says it too), then the chip; only then does the code squeeze. None when not even that fits.
pub(in crate::play::main_menu) fn corner_fit(d: &mut Draw, v: &View, right: f32, h: f32, min: f32) -> Option<CornerFit> {
    let up = reach(v) == Reach::Up;
    let (caption, value) = corner_words(v);
    let (cs, vs, pad) = (h * 0.36, h * 0.6, h * 0.4);
    let lock_w = if up { 0.0 } else { h * 0.5 + pad * 0.5 };
    let ch = h * 0.72;
    let cap_w = d.width(caption, cs) + pad * 0.6;
    let val_w = d.width(&value, vs);
    let width = |(cap, lock, chip): (bool, bool, ChipFit), d: &mut Draw| {
        let cw = match chip {
            ChipFit::Words => self::chip(d, v, 0.0, 0.0, ch, true, true) + pad * 0.6,
            ChipFit::Dot => self::chip(d, v, 0.0, 0.0, ch, false, true) + pad * 0.6,
            ChipFit::Gone => pad * 0.1,
        };
        (pad + if lock { lock_w } else { 0.0 } + if cap { cap_w } else { 0.0 } + val_w + cw + pad * 0.5, cw)
    };
    let room = (right - min).max(0.0);
    let steps = [(true, true, ChipFit::Words), (false, true, ChipFit::Words), (false, true, ChipFit::Dot), (false, false, ChipFit::Dot), (false, false, ChipFit::Gone)];
    let fit = steps.into_iter().find(|&s| width(s, d).0 <= room).unwrap_or((false, false, ChipFit::Gone));
    let (caption, lock, chip) = fit;
    let (want, cw) = width(fit, d);
    let w = want.min(room);
    if w < h * 2.0 {
        return None;
    }
    let x = right - w;
    let tx = x + pad + if lock { lock_w } else { 0.0 } + if caption { cap_w } else { 0.0 };
    let chip_x = x + w - pad * 0.5 - cw + pad * 0.6;
    let end = if chip == ChipFit::Gone { x + w - pad * 0.6 } else { chip_x - pad * 0.6 };
    Some(CornerFit { x, w, caption, lock: lock && !up, value: [tx, (end - tx).max(1.0)], chip, chip_x })
}

/// M120/B519: the online select's corner pill, right-aligned to `right` at `y`, `h` high, no further left than `min`:
/// a lock while friends can't join, CODE and the lobby's code (greyed until it's live), the relay chip. Returns its
/// left edge.
pub(in crate::play::main_menu) fn corner(d: &mut Draw, m: &Menu, right: f32, y: f32, h: f32, min: f32) -> f32 {
    use super::super::frame::hex;
    let v = &m.net;
    let Some(f) = corner_fit(d, v, right, h, min) else { return right };
    let up = reach(v) == Reach::Up;
    let (caption, value) = corner_words(v);
    let (cs, vs, pad) = (h * 0.36, h * 0.6, h * 0.4);
    let (x, w) = (f.x, f.w);
    super::super::frame::rounded(d, [x, y, w, h], h / 2.0, WHITE, 128.0);
    super::super::frame::rounded(d, [x + 2.0, y + 2.0, w - 4.0, h - 4.0], h / 2.0 - 2.0, hex(0x1d2a44), 128.0);
    let grey = hex(0x6f6b85);
    if f.lock {
        lock(d, x + pad, y + h / 2.0, h * 0.5, grey);
    }
    if f.caption {
        d.text(caption, f.value[0] - d.width(caption, cs) - pad * 0.6, y + (h - cs) / 2.0, cs, [110.0; 3]);
    }
    super::super::left(d, &value, f.value[0], y + (h - vs) / 2.0, vs, f.value[1], if up { WHITE } else { grey });
    if f.chip != ChipFit::Gone {
        chip(d, v, f.chip_x, y + h / 2.0, h * 0.72, f.chip == ChipFit::Words, false);
    }
    x
}

/// B519 (M120): the select's notice band while friends can't join, `w` wide: its title's and line's wrapped lines
/// (sizes [`BAND_SIZES`]); None once they can.
pub(in crate::play::main_menu) fn band_lines(m: &Menu, w: f32) -> Option<(Vec<String>, Vec<String>)> {
    if !m.online() {
        return None;
    }
    let (title, line) = reach_line(&m.net)?;
    // ponytail: a glyph's advance taken as 0.55 em (wide glyphs squeeze in `left`)
    let py = super::super::roster::PY;
    let cols = |size: f32| ((w - 2.0 * BAND_PAD * py) / (size * py * 0.55)).max(8.0) as usize;
    Some((super::super::wrap(title, cols(BAND_SIZES[0])), super::super::wrap(&line, cols(BAND_SIZES[1]))))
}

pub(super) const BAND_SIZES: [f32; 2] = [17.0, 13.0];
pub(super) const BAND_PAD: f32 = 12.0;

/// The band's height (and the gap under it) for `w`, 0 without one.
pub(in crate::play::main_menu) fn band_h(m: &Menu, w: f32) -> f32 {
    let py = super::super::roster::PY;
    band_lines(m, w).map_or(0.0, |(a, b)| (2.0 * 8.0 + a.len() as f32 * BAND_SIZES[0] * 1.25 + b.len() as f32 * BAND_SIZES[1] * 1.3 + 8.0) * py)
}

/// The band across `[x, y, w]`: amber while it connects, red offline, an icon at the left.
pub(in crate::play::main_menu) fn band(d: &mut Draw, m: &Menu, x: f32, y: f32, w: f32) {
    use super::super::frame::hex;
    let Some((title, line)) = band_lines(m, w) else { return };
    let py = super::super::roster::PY;
    let h = band_h(m, w) - 8.0 * py;
    let (fill, rim, ink) = if reach(&m.net) == Reach::Offline { (0xf8d7d7, 0xb8343f, 0x5a1218) } else { (0xfff3c4, 0xd99a00, 0x4a3300) };
    super::super::frame::rounded(d, [x, y, w, h], 10.0 * py, hex(rim), 128.0);
    super::super::frame::rounded(d, [x + 2.0, y + 2.0, w - 4.0, h - 4.0], 10.0 * py - 2.0, hex(fill), 128.0);
    let mut ty = y + 8.0 * py;
    let tx = x + BAND_PAD * py;
    let max = w - 2.0 * BAND_PAD * py;
    for l in &title {
        super::super::left(d, l, tx, ty, BAND_SIZES[0] * py, max, hex(ink));
        ty += BAND_SIZES[0] * 1.25 * py;
    }
    for l in &line {
        super::super::left(d, l, tx, ty, BAND_SIZES[1] * py, max, hex(ink));
        ty += BAND_SIZES[1] * 1.3 * py;
    }
}

pub(super) fn spinner(d: &mut Draw, t: f32, cx: f32, cy: f32, r: f32) {
    let lead = (t * 8.0).floor() as i32;
    let dot = r * 0.32;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let age = (lead - i).rem_euclid(8) as f32;
        let (x, y) = (cx + r * a.sin(), cy - r * a.cos());
        d.box3([x - dot, y - dot, 2.0 * dot, 2.0 * dot], dot, [None, None, Some(super::super::GOLD)], 128.0 * (1.0 - age / 9.0));
    }
}

/// B236: a box across the middle at `y` (its centre) with a title and a line under it (`room` above them for the
/// spinner).
pub(super) fn panel(d: &mut Draw, y: f32, title: &str, rgb: [f32; 3], line: &str, room: bool) {
    let top = if room { 56.0 } else { 36.0 };
    d.box3([120.0, y - top, 400.0, top + 56.0], 16.0, [Some(super::super::INK), Some(WHITE), Some([40.0, 40.0, 50.0])], 120.0);
    d.outlined(|d| d.label(title, 320.0, y - 10.0, 26.0, 360.0, rgb));
    d.label(line, 320.0, y + 24.0, 16.0, 372.0, [100.0; 3]);
}

/// Something under way: its words, the spinner turning above them.
pub(super) fn busy(d: &mut Draw, t: f32, y: f32, title: &str, line: &str) {
    panel(d, y, title, WHITE, line, true);
    spinner(d, t, 320.0, y - 30.0, 14.0);
}

pub(super) fn notice(d: &mut Draw, y: f32, title: &str, line: &str) {
    panel(d, y, title, super::super::GOLD, line, false);
}

pub(super) fn failed(d: &mut Draw, y: f32, title: &str, line: &str) {
    panel(d, y, title, [128.0, 50.0, 40.0], line, false);
}

/// What the lobby's Copy Link shares: the short code's link, or the browser's LAN offer (nothing else reaches it) or a
/// LAN guest's answer back (B526). The long iroh ticket (B224: useless to type) only as a link while the short code
/// can't be put online (B321, `ticket_only`).
pub(super) fn shared(v: &View) -> Option<String> {
    if !v.short.is_empty() {
        Some(crate::net::link(&v.short))
    } else if ticket_only(v) {
        Some(crate::net::link(&v.code))
    } else {
        (crate::net::rtc::is_offer(&v.code) || crate::net::rtc::is_answer(&v.code)).then(|| v.code.clone())
    }
}

/// B526: how a browser's LAN lobby is joined: the host's open seats say it, a waiting guest's help line.
pub(in crate::play::main_menu) const HOST_LAN: &str = "Copy Link to players; they open it or Paste it. Then Paste the link they send back.";
pub(super) const GUEST_LAN: &str = "Copy Link and send it back to the host: they Paste it in their lobby.";

/// Hosting, the relay not up yet: Copy Link copies the whole ticket (the long code; Join by Code takes it), which
/// reaches this machine without the relay (the same network, or a direct connection).
pub(in crate::play::main_menu) fn long_code(v: &View) -> bool {
    v.hosting && !v.joinable && crate::net::is_ticket(&v.code)
}

/// B321: hosting, and the short code's put failed (it's retried): the code is the whole ticket, shared as a link.
pub(super) fn ticket_only(v: &View) -> bool {
    v.hosting && v.short.is_empty() && crate::net::is_ticket(&v.code)
}

/// Room `r`'s mod with looks `h`: its name, and whether it's the court (else a pick).
pub(super) fn asked(r: &Room, h: u64) -> Option<(&str, bool)> {
    r.mods().find(|(_, w)| w.looks == h).map(|(_, w)| (w.name.as_str(), false)).or_else(|| r.court_mod.as_ref().filter(|c| c.looks == h).map(|c| (c.name.as_str(), true)))
}

/// A mod this machine doesn't have: its looks, or its donor (the court: its layout's disc court) as a stand-in, asked
/// over the screen under it; the gold pill (row `sel`) is the cursor, and it has to be answered (`outside`: what a
/// press off the box does).
pub(super) fn ask_popup(d: &mut Draw, name: &str, court: bool, wait: u32, sel: usize, outside: Option<Act>) {
    let instead = if court { "the match is played on the plain court" } else { "you'll see the character it's based on, recoloured" };
    let help = match wait {
        0 => format!("You don't have this mod. If you don't download it, {instead}."),
        s => format!("The match is waiting for you: choose within {s} s. If you don't download it, {instead}."),
    };
    rows_popup(d, &format!("Download {name}?"), &ASK_ROWS.map(|r| r.0), &help, sel, outside);
}

/// After a match: keep the mods it downloaded (`keep`, by name) or not, over the lobby (○: not this time).
pub(super) fn keep_popup(d: &mut Draw, keep: &[(PathBuf, String)], sel: usize) {
    let names: Vec<&str> = keep.iter().map(|(_, n)| n.as_str()).collect();
    let help = format!("Add {} to your installed mods, so you can pick them yourself?", names.join(", "));
    rows_popup(d, "Keep the mods you downloaded?", &KEEP_ROWS.map(|r| r.0), &help, sel, Some(Act::Press(Press { back: true, ..Default::default() })));
}

/// B929: Leave the lobby? over the Clubhouse (the Online toggle switched off), the screen under it dimmed; a press
/// off the box is ○ (Cancel).
pub(in crate::play::main_menu) fn leave_popup(d: &mut Draw, rows: &[&str], help: &str, sel: usize) {
    d.anchor = super::super::Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = super::super::Anchor::Centre;
    rows_popup(d, "Leave the lobby?", rows, help, sel, Some(Act::Press(Press { back: true, ..Default::default() })));
}

/// B936b: where a prompt over the lobby goes: its box (left, top, width, height) for `rows` rows, centred across the
/// screen and down `room` (top, bottom), shrunk to fit it.
pub(in crate::play::main_menu) fn popup_box(rows: usize, [top, bottom]: [f32; 2]) -> [f32; 4] {
    // B523: as tall as its rows (four: 230)
    let (sw, sh) = (260.0, 70.0 + 40.0 * rows as f32);
    let k = ((bottom - top) / sh).min(1.0);
    let (sw, sh) = (sw * k, sh * k);
    [320.0 - sw / 2.0, (top + bottom) / 2.0 - sh / 2.0, sw, sh]
}

thread_local! {
    /// B936b: the room (top, bottom) `rows_popup` centres its box down: the whole screen but while the lobby draws.
    static POPUP_ROOM: std::cell::Cell<[f32; 2]> = const { std::cell::Cell::new(WHOLE) };
}

const WHOLE: [f32; 2] = [0.0, 448.0];

/// B938: the room (top, bottom) a prompt drawn now centres down (`rows_popup`'s).
pub(super) fn popup_room_now() -> [f32; 2] {
    POPUP_ROOM.get()
}

/// B936b: while it lives, the prompts drawn go under the lobby's header (`Menu::popup_room`).
struct UnderHeader;

impl UnderHeader {
    fn set(m: &Menu) -> UnderHeader {
        POPUP_ROOM.set(if m.online() && m.net.room.is_some() && matches!(m.screen, Screen::Lobby | Screen::Chars) { m.popup_room() } else { WHOLE });
        UnderHeader
    }
}

impl Drop for UnderHeader {
    fn drop(&mut self) {
        POPUP_ROOM.set(WHOLE);
    }
}

impl Menu {
    /// B936b: the room a prompt over the lobby has: from under its header (the top bar, dropped under the touch pad's
    /// shoulder row, and the relay's notice band) to the view's foot.
    pub(in crate::play::main_menu) fn popup_room(&self) -> [f32; 2] {
        use super::super::roster::{MARGIN, PX, PY};
        let [l, t, r, b] = self.grid.view;
        let head = t + super::super::look::TOP_BAR * PY + self.pad_drop() + band_h(self, r - l - 2.0 * MARGIN * PX);
        [head + 4.0, b]
    }
}

/// A centred box: `title`, a pill per row (`sel` gold), two lines of `help` under them.
pub(super) fn rows_popup(d: &mut Draw, title: &str, rows: &[&str], help: &str, sel: usize, outside: Option<Act>) {
    d.popup(outside);
    let [sx, sy, sw, sh] = popup_box(rows.len(), POPUP_ROOM.get());
    // B936b: shrunk to fit under the lobby's header, all of it alike
    let k = sw / 260.0;
    d.box3([sx, sy, sw, sh], 14.0 * k, [Some(super::super::INK), Some(WHITE), Some(super::super::CREAM)], 128.0);
    d.label(title, sx + sw / 2.0, sy + 14.0 * k, 14.0 * k, sw - 20.0 * k, super::super::BROWN);
    for (i, r) in rows.iter().enumerate() {
        let rect = [sx + 10.0 * k, sy + (40.0 + 40.0 * i as f32) * k, sw - 20.0 * k, 32.0 * k];
        super::super::side_button(d, rect, r, sel == i, false);
        d.hit(rect, Act::Row(i, OK));
    }
    for (j, l) in super::super::wrap(help, 44).iter().take(2).enumerate() {
        d.label(l, sx + sw / 2.0, sy + sh - (28.0 - 12.0 * j as f32) * k, 10.0 * k, sw - 20.0 * k, super::super::BROWN);
    }
}

/// B484: the prompt over the select or the confirm (`mod_asking`), dimming what's under it; a press off the box is
/// ○ (a stand-in this time).
pub(in crate::play::main_menu) fn draw_ask_over(d: &mut Draw, m: &Menu) {
    let _room = UnderHeader::set(m);
    mode_menu::draw_page(d, m, POPUP_ROOM.get());
    let Some(room) = m.net.room.as_ref().filter(|_| m.mod_asking()) else { return };
    let Some((name, court)) = m.net.ask.and_then(|h| asked(room, h)) else { return };
    d.anchor = super::super::Anchor::Span;
    d.q(Tex::Solid, [0.0; 4], [0.0, 0.0, 640.0, 448.0], [0.0; 3], 64.0);
    d.anchor = super::super::Anchor::Centre;
    ask_popup(d, name, court, room.wait, m.net.ask_row, Some(Act::Press(Press { back: true, ..Default::default() })));
}

#[cfg(test)]
#[path = "corner_tests.rs"]
mod corner_tests;
