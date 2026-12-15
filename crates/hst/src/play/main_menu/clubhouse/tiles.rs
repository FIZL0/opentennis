//! The Clubhouse's tiles: their names, taglines, colours and drawing, and the chosen one for the zoom.

use super::*;

pub(super) fn name(r: Row) -> &'static str {
    match r {
        Row::Continue => "Continue",
        Row::Local => "Match",
        Row::Tournament => "Tournament",
        Row::Daily => "Daily",
        Row::FindLobby => "Find a lobby",
        Row::JoinCode => "Join by code",
        Row::Switch => "Online",
        Row::Profile => "Profile",
        Row::Gauntlet => "Gauntlet",
        Row::Challenge => "Challenge",
        Row::Online => "Online",
        Row::Mods => "Mods",
        Row::Settings => "Settings",
        Row::Extras => "Donate",
        Row::ModUpdates => "Update mods",
        Row::Update => "Update",
        Row::Quit if cfg!(target_arch = "wasm32") => "Back to launcher",
        Row::Quit => "Quit",
    }
}

/// B805: the Continue tile's line: how many matches are saved, never which (B821: the last match played counts).
pub(in crate::play::main_menu) fn continue_tagline(n: usize) -> String {
    match n {
        0 | 1 => "Pick up where you left off".into(),
        n => format!("{n} saved games to pick up"),
    }
}

/// A tile's line under its name: the saved matches, the update counts where the row has them; F53: a mode
/// tile's, what it does with who's playing (`Party`). F131: a few short words, so the whole line fits beside the
/// tile's icon on any screen (`tests::taglines_fit_beside_their_icons`).
pub(super) fn tagline(m: &Menu, r: Row) -> String {
    use Party::*;
    let party = m.club.party;
    match r {
        Row::Local => match party {
            Solo => "Play the computer",
            Friends => "2 to 4 players",
            Online => return format!("Friends join: {}", crate::net::session_code()),
        }
        .into(),
        Row::Tournament => match party {
            Solo => "Win a cup",
            Friends => "A cup with friends",
            Online => "A cup online",
        }
        .into(),
        // F54: player 2 is your partner against the computer
        Row::Challenge => match party {
            Solo => "Unlock players",
            Friends => "Team up with P2",
            Online => "Team up online",
        }
        .into(),
        Row::Gauntlet => match party {
            Solo => "One loss ends it",
            Friends => "Ladder with P2",
            Online => "Ladder online",
        }
        .into(),
        Row::Daily => match party {
            Solo => "A new run each day",
            Friends => "Today's run with P2",
            Online => "Today's run online",
        }
        .into(),
        // B805: generic, it never names the saved match
        Row::Continue => match m.continue_len() {
            0 | 1 => "Resume your match".into(),
            n => format!("{n} saved games"),
        },
        Row::Online => "Play over the net".into(),
        Row::Mods if super::super::mods_screen::reload_due(m) => "New mods: reload".into(),
        Row::Mods => "Players and courts".into(),
        Row::Settings => "Display, sound, pads".into(),
        Row::Extras => "Support my work".into(),
        Row::ModUpdates => match super::super::mods_screen::updating(m) {
            (n, going) if going == n => format!("Updating {n} mod{}", if n == 1 { "" } else { "s" }),
            (1, _) => "1 mod to update".into(),
            (n, _) => format!("{n} mods to update"),
        },
        Row::Update => "New version out".into(),
        // M203: with Online on, how many are open now (`lobby_count`)
        Row::FindLobby => m.lobby_count_line().unwrap_or_else(|| "See who's hosting".into()),
        Row::JoinCode => "A friend's code".into(),
        Row::Quit | Row::Switch | Row::Profile => String::new(),
    }
}

pub(super) fn hue(r: Row) -> [f32; 3] {
    match r {
        Row::Continue => [70.0, 100.0, 125.0],
        Row::Local => [125.0, 70.0, 45.0],
        Row::Gauntlet => [110.0, 45.0, 60.0],
        Row::Challenge => [60.0, 100.0, 50.0],
        Row::Tournament => [112.0, 88.0, 30.0],
        Row::Daily => [40.0, 96.0, 104.0],
        Row::Online | Row::FindLobby => [50.0, 80.0, 120.0],
        Row::JoinCode => [42.0, 92.0, 108.0],
        Row::Mods => [100.0, 60.0, 115.0],
        Row::Settings => [80.0, 80.0, 90.0],
        _ => [110.0, 95.0, 40.0],
    }
}

/// F47: the chosen tile as the zoom out of it (and back into it) needs it: its box as drawn chosen, its colour and
/// where its name sits; `None` off the Clubhouse's home or with Quit chosen.
pub(in crate::play::main_menu) fn chosen_tile(m: &Menu) -> Option<super::super::slide::Tile> {
    if !on() || m.screen != Screen::Main || m.saved.open {
        return None;
    }
    tile_at(m, m.sel)
}

/// B1115: the tile the menu left home by, for the page on screen now: `Some` of the tile of the home row last chosen
/// (`club_chose`; a tap chooses the row it touched, wherever the cursor was), or of `None` for a row that isn't a tile
/// (a pill, the switch); `None` with no such row known (the slide keeps home's chosen tile).
pub(in crate::play::main_menu) fn opener_tile(m: &Menu) -> Option<Option<super::super::slide::Tile>> {
    let r = m.club.opener.filter(|_| on() && !(m.screen == Screen::Main && !m.saved.open))?;
    // no tile opens Settings: the pill does, and Start from anywhere on home (its opener the tile to come back to)
    if super::super::slide::settings(m.screen) {
        return Some(None);
    }
    let rows = m.main_rows();
    let i = rows.iter().position(|&x| x == r)?;
    Some(tile_at(m, i))
}

/// The tile of home row `sel` as home draws it chosen now, or `None` if that row isn't a tile.
fn tile_at(m: &Menu, sel: usize) -> Option<super::super::slide::Tile> {
    let rows = m.main_rows();
    let sel = sel.min(rows.len().checked_sub(1)?);
    let shown = shown(&rows);
    let k = shown.iter().position(|&(i, _)| i == sel)?;
    let lay = lay(home_view(m), &rows);
    let [x0, y0, w0, h0] = *lay.tiles.get(k)?;
    // its size as drawn chosen (`tiles`; B816b: not grown), and B809: breathing about its centre as drawn this frame
    let grow = 0.0;
    let b = breath(m.add.clock());
    let (w, h) = ((w0 + grow) * b, (h0 + grow) * b);
    let (cx, cy) = (x0 + w0 / 2.0, y0 + h0 / 2.0);
    Some(super::super::slide::Tile {
        rect: [cx - w / 2.0, cy - h / 2.0, w, h],
        hue: hue(shown[k].1),
        name: [x0 + 12.0, y0 + 6.0],
        size: 22.0f32.min(h0 - 12.0),
        label: name(shown[k].1),
    })
}

/// The faces the main screen draws (`home::faces` loads them): none (F53: no player card on home; F25: no mascots).
pub(in crate::play::main_menu) fn faces(_: &Menu) -> Vec<Who> {
    Vec::new()
}

/// The tiles shown (not the toggle or the pills): each with its place in `main_rows`.
pub(super) fn shown(rows: &[Row]) -> Vec<(usize, Row)> {
    rows.iter()
        .copied()
        .enumerate()
        .filter(|&(_, r)| r != Row::Switch && !is_pill(r))
        .collect()
}

/// F53: the pills: Settings, Extras and Quit top right; the chosen one in gold.
pub(super) fn pills(d: &mut Draw, rows: &[Row], sel: usize, lay: &Lay) {
    // F88: the name chip is drawn by `profile::chip`
    for &(i, rect @ [x, y, w, h]) in lay.pills.iter().filter(|p| rows[p.0] != Row::Profile) {
        let on = i == sel;
        d.pill_at(
            rect,
            [
                INK,
                if on { GOLD } else { [80.0, 70.0, 90.0] },
                if on { GOLD } else { [96.0, 84.0, 108.0] },
            ],
            if on { 128.0 } else { 110.0 },
        );
        let ink = if on { INK } else { WHITE };
        // F131: the row's icon left of its words
        let left = pill_icon(d, rows[i], rect, ink);
        let right = x + w - 10.0;
        // B1134: too long for the pill, the words shrink whole rather than squeeze across
        let s = name(rows[i]);
        let size = 18.0 * ((right - left) / d.width(s, 18.0).max(1.0)).min(1.0);
        d.label(s, (left + right) / 2.0, y + (h - size) / 2.0, size, right - left, ink);
        d.hit(rect, pointer::Act::Row(i, pointer::OK));
    }
}

/// B816b: the chosen tile's border round `[x, y, w, h]` (`r`-unit corners): a white edge, then gold over the tile's
/// edge ([`INSET`] in; the fill goes inside it). Its reach out, breathing included, stays inside the gap between tiles.
fn rim(d: &mut Draw, [x, y, w, h]: [f32; 4], r: f32) {
    const PAD: f32 = 4.5;
    const EDGE: f32 = 1.5;
    let out = [x - PAD, y - PAD, w + 2.0 * PAD, h + 2.0 * PAD];
    solid(d, out, r + PAD, WHITE);
    let [ox, oy, ow, oh] = out;
    solid(d, [ox + EDGE, oy + EDGE, ow - 2.0 * EDGE, oh - 2.0 * EDGE], r + PAD - EDGE, GOLD);
}

/// B816b: how far the chosen tile's gold border reaches over its own edge.
const INSET: f32 = 2.0;

/// One filled rounded quad.
fn solid(d: &mut Draw, rect: [f32; 4], r: f32, rgb: [f32; 3]) {
    d.q(Tex::Solid, [0.0; 4], rect, rgb, 128.0);
    d.out.last_mut().unwrap().round = [r; 4];
}

/// The tiles: the chosen one inside a white-edged gold border of its own rounded shape (B816b); a press squashes it. The words
/// stay put on the tile's resting box whatever it does (F25).
pub(super) fn tiles(
    d: &mut Draw,
    m: &Menu,
    _text: &Text,
    rows: &[Row],
    sel: usize,
    lay: &Lay,
    t: f32,
) {
    let shown = shown(rows);
    let rects = lay.tiles.as_slice();
    let press = m.club.press.map(|(_, row, s)| (row, (s / PRESS).min(1.0)));
    const R: f32 = 14.0;
    for (&(i, row), &[x0, y0, w0, h0]) in shown.iter().zip(rects) {
        let on = i == sel;
        // B816b: the chosen tile keeps its size (its border marks it, inside the gap)
        let grow = 0.0;
        // a press squashes the tile (wider, lower) and lets it spring back
        let squash = press
            .filter(|p| p.0 == i)
            .map_or(0.0, |(_, f)| (f * std::f32::consts::PI).sin());
        let (sw, sh) = (grow + 10.0 * squash, grow - 12.0 * squash);
        let [x, y, w, h] = [x0 - sw / 2.0, y0 - sh / 2.0, w0 + sw, h0 + sh];
        let drawn = d.mark();
        if on {
            // B816b: the chosen tile: one clean border, a white edge round a gold band, and the tile's fill inside it,
            // each one filled shape (no thin outlines between them to shimmer as the tile breathes)
            rim(d, [x, y, w, h], R);
            solid(d, [x + INSET, y + INSET, w - 2.0 * INSET, h - 2.0 * INSET], R - INSET, hue(row));
        } else {
            d.box3([x, y, w, h], R, [Some(INK), Some(WHITE), Some(hue(row))], 128.0);
        }
        // B806: the chosen tile and its rim breathe about the tile's centre (the words stay put, F25)
        if on {
            d.scale_since(drawn, [x + w / 2.0, y + h / 2.0], breath(t));
            super::super::home::breathing(drawn.0..d.out.len());
        }
        // the words on the resting box: same size and place hovered, pressed or not
        let parts = parts(d, row, [x0, y0, w0, h0]);
        // F131: the tile's icon, faint white at its right, under its words
        if let Some((icon, at)) = parts.icon {
            d.ui_icon(icon, at, WHITE, ICON_ALPHA);
        }
        d.outlined(|d| d.text(name(row), x0 + 12.0, y0 + 6.0, parts.size, WHITE));
        if parts.lines > 0 {
            para(
                d,
                &tagline(m, row),
                x0 + 12.0,
                y0 + h0 - 4.0 - TAG_PITCH * parts.lines as f32,
                parts.tag_w,
                TAG_SIZE,
                parts.lines,
                [122.0; 3],
            );
        }
        d.hit([x, y, w, h], pointer::Act::Row(i, pointer::OK));
    }
}

/// F131: a tile's icon's opacity (128 opaque): translucent white, ~40 %.
const ICON_ALPHA: f32 = 51.0;
/// The taglines' size and line pitch.
pub(super) const TAG_SIZE: f32 = 9.5;
const TAG_PITCH: f32 = 12.8;
/// B1083: the tagline's room beside a tile's icon, at least: Find a lobby's longest count line ("Looking for
/// lobbies...") on one line. A tile too narrow for that and a 16 px icon shows none.
const TAG_ROOM: f32 = 96.0;
/// B1083: a tile's icon's side, as a share of the tile's height (44 px on a full-size 60 px tile).
pub(super) const ICON_SHARE: f32 = 44.0 / 60.0;

/// Where a tile's parts go on its resting box.
pub(super) struct Parts {
    /// Its name's size.
    pub(super) size: f32,
    /// F131: its icon and the square it fills (`[x, y, side]`), where there's room for one (16 px at least).
    pub(super) icon: Option<(super::super::ui_icons::UiIcon, [f32; 3])>,
    /// The tagline's width and how many lines of it show (none on a short tile).
    pub(super) tag_w: f32,
    pub(super) lines: usize,
}

/// A tile's name, icon and tagline room on `[x0, y0, w0, h0]`: the name top left, the icon at the right, as tall as
/// the tile allows (B1083: the same on every tile that size), the tagline along the foot up to the icon.
pub(super) fn parts(d: &Draw, row: Row, [x0, y0, w0, h0]: [f32; 4]) -> Parts {
    let size = 22.0f32.min(h0 - 12.0);
    // F53: a narrow tile (three across on a short view) fits its name
    let size = size * ((w0 - 24.0) / d.width(name(row), size).max(1.0)).min(1.0);
    let lines = ((h0 - 12.0 - size) / TAG_PITCH).floor().clamp(0.0, 2.0) as usize;
    // B1083: one share of the tile's height on every tile, whatever its name, with `TAG_ROOM` left beside it, centred
    // at its right (a long name runs over it: it's faint)
    let side = (h0 * ICON_SHARE).min(w0 - 12.0 - TAG_ROOM - 6.0 - 10.0);
    let at = [x0 + w0 - 10.0 - side, y0 + (h0 - side) / 2.0, side];
    let icon = (at[2] >= 16.0).then(|| (super::super::ui_icons::UiIcon::of(row), at));
    let tag_w = icon.map_or(w0 - 24.0, |(_, [x, ..])| x - 6.0 - (x0 + 12.0));
    Parts { size, icon, tag_w, lines }
}

/// F131: a top-bar pill's icon side (menu px).
pub(super) const PILL_ICON: f32 = 16.0;

/// F131: row `r`'s icon in `ink` at the left of its pill `[x, y, w, h]`; where its words start.
pub(super) fn pill_icon(d: &mut Draw, r: Row, [x, y, _, h]: [f32; 4], ink: [f32; 3]) -> f32 {
    let side = PILL_ICON.min(h - 8.0);
    d.ui_icon(super::super::ui_icons::UiIcon::of(r), [x + 9.0, y + (h - side) / 2.0, side], ink, 128.0);
    x + 9.0 + side + 5.0
}
