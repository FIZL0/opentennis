//! The match statistics (`hst_sim::stats`), counted over the match, and the original's stats screen at its end
//! (textures `result_status00`/`01` from `AZUMA/PRIZE/OTHER.XB0`, coordinates on the 640×448 screen): a column
//! per player under a header pill (face, slot label) and a column of row names, the 9 rows' values (the best of
//! each row on the player's pill colour, but net play and forehand rates), the longest rally and the match time
//! on the bar below. The winner's header pulses white.
//!
//! Behind the columns a dark sprite (`i_pause_result_15`), the row names plain; each player's rank (`inpane_dani`,
//! in the rank colour) under the slot label.
//!
//! F1 (ours, user concept 2026-11-21 "End screen"): the original's result screen had two pages (the final board under
//! the "Game, Set, Match!" model, then this one). Ours is one screen over a flat dim: "GAME, SET, MATCH!" in gold, the
//! stats board widget ([`board`]: the final set scores in the board's own frame over this board, "Stats" in its
//! yellow) at full size in the middle, and the what-next pills in a row under it ([`next`], M196); ←→ choose, from
//! tick 120 ✕ picks. Its button prompts are our key legend (M14), not the original's PS2-glyph bar.
//!
//! The match pauses on it; a pill fades to black over 60 ticks and goes back to the menu, as the pause menu's
//! "Return to the Menu" did, which then does what the pill said ([`next::take`]). `HST_STATS=<seconds>` ends the match
//! (as it stands) after that long, for `--shot`; `HST_STATS_PAGE=1` skips the ceremony.
//!
//! Before it, the original's first state: the winners' ceremony ([`ceremony`]), the banner already up.

mod board;
mod cells;
mod ceremony;
pub(super) use ceremony::END_JINGLE;
mod dissolve;
mod hold;
pub mod next;
/// F2: the stats board on the pause screen.
pub mod pause_board;
pub(super) mod plate;
mod values;
/// F23: player `i`'s character in words, for the career stats.
pub(super) use plate::character as character_name;

use bevy::prelude::*;
use hst_data::{iso::Iso, xb::Archive};
use hst_sim::score::{Event, Score};
use hst_sim::serve::{self, Balloon};
use hst_sim::stats::Table;
use std::time::Duration;

use super::panel::{self, Colours};
use super::popups;
use super::{Game, Pads, Phase};
use crate::Args;

/// From `AZUMA/PRIZE/OTHER.XB0`, then `AZUMA/INPANE/INPANE.XB0`.
const TEXTURES: [&str; 5] =
    ["/result_status00.tm2", "/result_status01.tm2", "/keyassign_inpane.tm2", "/result_gameset05.tm2", "/eff/confetti.tm2"];
const INPANE: [&str; 3] = ["/i_pause_result_15.tm2", "/2d/info.tm2", "/inpane_team.tm2"];
/// The confetti piece's index in [`Art`].
const CONFETTI: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tex {
    Frame,
    Text,
    /// The dark sprite behind the columns.
    Back,
    Face(usize),
    Rank,
    /// The ceremony's "NARROW WIN" etc. rows and the team name plate.
    Gameset,
    Team,
    /// Our own pill sheet ([`super::menu_art::pill_layers`]), behind the team's name.
    Pill,
    /// M196: what-next's words, [`next::LABELS`] then [`next::NOTES`]; B764: then the "Game, Set, Match!" banner's
    /// art (the model's own texture).
    Own(u8),
    /// B764: the result board's sheets (`popups::Art`, `result_gameset00`–`03`): frame, stripes and plate ring; the
    /// settled games' green digits; the orange digits; the sets-won digits and "Set".
    Board(u8),
    /// The board's slot labels (`inpane_p`), which the plates' names take the place of.
    Slot,
    /// B764: player `p`'s plate name (the stats header's) and, F3, character name (the score board's): [`plate::Words`].
    Name(usize),
    Chara(usize),
    /// F101: player `p`'s name on the stats header's ribbon, "Stats" over the header and the last row's name
    /// ([`plate::Words`]).
    Ribbon(usize),
    Title,
    Rating,
    /// F105b: [`plate::HANDICAP`], under a handicapped player's tag.
    Handicap,
    /// B764: the pause menu's pointing hand ([`next::Pointer`]).
    Hand,
    /// B822: the in-match sweet-spot balloon (`BalloonArt`'s), before the Sweet Spot Hits row's name.
    Sweet,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Quad {
    tex: Tex,
    src: [f32; 4],
    dst: [f32; 4],
    rgb: [f32; 3],
    alpha: f32,
}

const WHITE: [f32; 3] = [128.0; 3];
/// B764: the header is this much taller than the original's 40 (F101: the face and its tag over the name ribbon),
/// the rows and the bar this much lower. B970: no taller than the ring and the ribbon need, so the rows get the room.
const HEAD: i32 = 26;
/// B970: the face's ring box in the header (the board's 48-px ring art drawn this size), its top, and how much of
/// the box the ring's circle fills from its left (the art's circle is 44 px, against the box's left edge).
/// F115: 38 at 83, 3 px in from the column's end (`RING_IN`), so the ring stays inside the frame's edge and over the
/// name ribbon.
const RING: f32 = 38.0;
const RING_TOP: f32 = 83.0;
const RING_IN: f32 = 3.0;
const RING_CIRCLE: f32 = RING * 44.0 / 48.0;
/// B822: the Sweet Spot Hits row (of the nine), and its balloon's box: where the disc sheet's note icon stood before
/// the name (its row's x 0..22, y 2..24), the balloon art's whole 64×64.
const SWEET_ROW: i32 = 5;
const SWEET_ICON: [i32; 4] = [0, 2, 22, 22];

/// B822: whether the stats sheet is ours (its note icon erased, `menu_art`), so the balloon goes in its place.
#[derive(Resource)]
struct SweetOurs(bool);

/// B822: the balloon's picture, while the stats sheet is ours and the match's balloons are loaded.
fn sweet_image(balloons: Option<&super::BalloonArt>, ours: Option<&SweetOurs>) -> Option<Handle<Image>> {
    balloons.filter(|_| ours.is_some_and(|o| o.0)).map(|b| b.0[Balloon::Sweet as usize].clone())
}

/// The struck shot's counts: shot number, contact branch, the forehand side, the sweet balloon, the net distance.
pub(super) fn hit(g: &mut Game, who: usize, branch: u8, grade: u8, offset: i32) {
    let sweet = serve::balloon(grade, offset, branch == hst_sim::shot::branch::DIVE) == Some(Balloon::Sweet);
    let (forehand, z) = (!g.players[who].backhand, g.players[who].pos[2]);
    g.match_stats.hit(who, g.shots, g.score.server as usize, branch, forehand, sweet, z);
}

pub(super) fn point(g: &mut Game, call: u8, winner: Option<usize>) {
    let server = g.score.server as usize;
    g.match_stats.point(call, winner, g.shots, server, g.rally.faults);
}

/// A game (or tiebreak) won by `team`: its final points.
pub(super) fn scored(g: &mut Game, before: &Score, event: Option<Event>, team: usize) {
    if matches!(event, Some(Event::Game | Event::Set)) {
        let mut points = before.points;
        points[team] += 1;
        g.match_stats.game(points);
    }
}

pub(super) fn match_over(g: &mut Game) {
    super::player_stats::ended(g, g.post_winner.clamp(0, 1) as usize);
    let mut table = g.match_stats.finish(g.post_winner.clamp(0, 1) as usize);
    table.score = g.score.clone();
    g.match_stats = hst_sim::stats::Stats::new();
    g.match_stats.result = Some(table);
    *ceremony::ENDING.lock().unwrap() = Some((g.score.swapped, g.rng.sound.clone()));
    ceremony::start_tail();
}

/// What the stats screen shows.
struct View<'a> {
    table: &'a Table,
    players: usize,
    slots: [usize; 4],
    pill: [[u8; 3]; 4],
    ranks: [Option<usize>; 4],
    rank_rgb: [[u8; 3]; 4],
    /// The winner's header alpha (pulsing).
    pulse: i32,
    /// B764: the rules' sets to win (the score board's length) and each player's plate words' widths (name, pill).
    sets_to_win: i32,
    words: [Option<plate::Sizes>; 4],
}

fn layout(v: &View) -> Vec<Quad> {
    let mut out = Vec::new();
    let mut q = |tex, src: [i32; 4], dst: [i32; 4], rgb: [f32; 3], alpha: i32| {
        out.push(Quad { tex, src: src.map(|c| c as f32), dst: dst.map(|c| c as f32), rgb, alpha: alpha as f32 })
    };
    let (n, t) = (v.players, v.table);
    let singles = n < 3;
    let rgb = |c: [u8; 3]| c.map(f32::from);

    // F115: singles as wide as doubles (each player's column its team's two), so the boards and the bar share one width
    let [fl, fr] = cells::FRAME;
    let hh = 40 + HEAD;
    q(Tex::Back, [0, 0, 8, 8], [fl + cells::EDGE, 80, fr - fl - 2 * cells::EDGE, 256 + HEAD], WHITE, board::BACK_ALPHA as i32);
    // the bar below: longest rally, match time (B764: the digits the result board's, as every value); F115: the
    // frame's width
    let (bar, by) = (352 + HEAD, 359 + HEAD);
    q(Tex::Frame, [0, 472, 16, 40], [fl, bar, 16, 40], WHITE, 128);
    q(Tex::Frame, [16, 472, 16, 40], [fl + 16, bar, fr - fl - 32, 40], WHITE, 128);
    q(Tex::Frame, [32, 472, 16, 40], [fr - 16, bar, 16, 40], WHITE, 128);
    let rally = t.longest_rally.min(999);
    q(Tex::Text, [0, 320, 104, 24], [88, by, 104, 24], WHITE, 128);
    // F101: the digits tight ([`values`])
    let mut cells = Vec::new();
    values::left(&mut cells, &rally.to_string(), 216.0, by as f32);
    q(Tex::Text, [0, 344, 80, 24], [352, by, 80, 24], WHITE, 128);
    // M176: in the match's own ticks a second
    let [h, m, sec] = hst_sim::stats::hms_at(t.frames, crate::match_speed::current());
    values::left(&mut cells, &format!("{:02}:{:02}:{:02}", h % 100, m % 100, sec % 100), 440.0, by as f32);
    // each player's header pill, in the player's stripe
    for p in 0..n {
        let vv = 0x110 + 0x28 * p as i32;
        let (x, pw) = cells::head(singles, p);
        // B970: only the pill's striped end, across the whole header: its plain half disc (where the original's
        // portrait sat) left out, so the stripes run on under the face's ring
        let su = if p & 1 == 0 { 25 } else { 1 };
        q(Tex::Frame, [su, vv, 6, 40], [x, 80, pw, hh], WHITE, 128);
    }
    let (wl, wr) = cells::team(singles, t.winner.min(1));
    q(Tex::Frame, [44, 308, 4, 4], [wl as i32, 80, (wr - wl) as i32, hh], WHITE, v.pulse);
    // each row's best (fewest missed shots and double faults, the most of the rest) on its players' colours; F115:
    // each in its cell, inside the frame
    for r in (0..9).filter(|r| !(6..=7).contains(r)) {
        let who = if r == 8 { n.min(2) } else { n };
        let vals: Vec<f32> = (0..who).map(|p| t.rows[p][r]).collect();
        let best = if (2..=3).contains(&r) {
            vals.iter().copied().fold(f32::MAX, f32::min)
        } else {
            vals.iter().copied().fold(f32::MIN, f32::max)
        };
        let ties = (0..n).filter(|&p| t.rows[p][r] == best).count();
        if ties == n {
            continue;
        }
        for p in (0..who).filter(|&p| vals[p] == best) {
            let (a, b) = if r == 8 { cells::team(singles, p) } else { cells::cell(singles, p) };
            q(Tex::Frame, [49, 273, 6, 8], [a as i32, 120 + HEAD + 24 * r as i32, (b - a) as i32, 24], rgb(v.pill[p]), 128);
        }
    }
    // the column frames and their dividers; B764: each frame's header part (its first 48 px) taller by `HEAD`, the
    // rows' part as it is, so its row lines stay on the rows. F115: the header part's corners (its edge too) their own
    // size, only the part under them taller, so the edge's inner line stays where the header starts
    let fx = fl;
    let c = cells::CORNER;
    let mut frame = |u: i32, uw: i32, x: i32, w: i32| {
        q(Tex::Frame, [u, 0, uw, c], [x, 72, w, c], WHITE, 128);
        q(Tex::Frame, [u, c, uw, 48 - c], [x, 72 + c, w, 48 - c + HEAD], WHITE, 128);
        q(Tex::Frame, [u, 48, uw, 224], [x, 120 + HEAD, w, 224], WHITE, 128);
    };
    frame(0, 16, fx, 16);
    if singles {
        frame(16, 8, fx + 16, 184);
    } else {
        frame(16, 8, fx + 16, 88);
        frame(16, 8, fx + 104, 96);
    }
    let i = fx + 200;
    frame(29, 6, i, 176);
    if singles {
        frame(16, 8, i + 176, 184);
    } else {
        frame(16, 8, i + 176, 88);
        frame(16, 8, i + 264, 96);
    }
    frame(40, 16, i + 360, 16);
    for (k, x) in [136, 232, 406, 504].into_iter().enumerate() {
        if singles && (k == 0 || k == 3) {
            continue;
        }
        let h = if k == 0 || k == 3 { 232 } else { 256 };
        q(Tex::Frame, [40, 273, 2, 14], [x, 80, 2, h + HEAD], WHITE, 128);
    }
    // F101: "Stats" in the plate tag's lettering over the header's middle, and the row names (the last one's ours,
    // its unit in the value column)
    let title = plate::label_set(plate::TITLE).centred([232.0, 80.0, 176.0, (40 + HEAD) as f32]);
    let mut words = vec![Quad { tex: Tex::Title, src: [0.0; 4], dst: title, rgb: WHITE, alpha: 128.0 }];
    for k in 0..8 {
        q(Tex::Text, [0, 104 + 24 * k, 160, 24], [240, 120 + HEAD + 24 * k, 160, 24], WHITE, 128);
    }
    let rating = plate::label_set(plate::RATING).centred([240.0, (120 + HEAD + 24 * 8) as f32, 160.0, 24.0]);
    words.push(Quad { tex: Tex::Rating, src: [0.0; 4], dst: rating, rgb: WHITE, alpha: 128.0 });
    let [ix, iy, iw, ih] = SWEET_ICON;
    q(Tex::Sweet, [0, 0, 64, 64], [240 + ix, 120 + HEAD + 24 * SWEET_ROW + iy, iw, ih], WHITE, 128);
    // the values (F101: tight, the units small after them); F134b: each centred in its cell, Match Rating on its team
    let mut values = Vec::new();
    for r in 0..9 {
        let y = (120 + HEAD + 24 * r as i32) as f32;
        for p in 0..n {
            let v = t.rows[p][r];
            // F134b: each value (and its unit) centred in its cell
            let cell = cells::cell(singles, p);
            match r {
                0 => values::centre(&mut values, &(v as u32).min(999).to_string(), Some(values::Unit::Mph), cell, y),
                1..=4 => values::centre(&mut values, &(v as u32).min(9999).to_string(), None, cell, y),
                5..=7 => values::centre(&mut values, &values::rate(v), Some(values::Unit::Percent), cell, y),
                _ if p < 2 => values::centred(&mut values, &(v as u32).min(999).to_string(), values::Unit::Pts, cells::team(singles, p), y),
                _ => {}
            }
        }
    }
    // F115: the frame's rows part ends on the sheet's row over the header pills: half a texel short, so the
    // filtering draws no strip of the pills under the frame
    for f in out.iter_mut().filter(|f| f.tex == Tex::Frame && f.src[1] == 48.0 && f.src[3] == 224.0) {
        f.src[3] -= 0.5;
    }
    out.extend(plates(v, singles));
    out.extend(values);
    out.extend(words);
    out.extend(cells);
    out
}

/// The header's plates (F101, concept K22 option B): each player's face in the board's white ring at the column's
/// outer end, the seat's tag ("1P".."4P", a CPU's "COM", its rank under it in the rank colour) beside it on the
/// stripes, and under them the name ribbon: a darker band of the player's stripes with the player's name (else the
/// character's, [`plate`]). F115: each column [`cells::head`]'s. F134b: tag and rank centred beside the face, readable
/// ([`cells::tag_room`], [`cells::rank_label`]).
fn plates(v: &View, singles: bool) -> Vec<Quad> {
    let mut out = Vec::new();
    let q = |tex, src: [f32; 4], dst: [f32; 4], rgb: [f32; 3]| Quad { tex, src, dst, rgb, alpha: 128.0 };
    let [ribbon_y, ribbon_h] = plate::HEAD_RIBBON;
    for p in 0..v.players.min(4) {
        let left = p & 1 == 0;
        let (cx, pw) = cells::head(singles, p);
        let (cx, pw) = (cx as f32, pw as f32);
        // B970: the circle (not its box) in from the column's outer end by as much on both sides, so the two faces
        // mirror; F115: `RING_IN`, clear of the frame's edge
        let ring = [if left { cx + RING_IN } else { cx + pw - RING_IN - RING_CIRCLE }, RING_TOP];
        let k = RING / 48.0;
        out.push(q(Tex::Board(0), [80.0, 0.0, 48.0, 48.0], [ring[0], ring[1], RING, RING], WHITE));
        out.push(q(Tex::Face(p), [0.0, 0.0, 64.0, 64.0], [ring[0] + 2.0 * k, ring[1] + 2.0 * k, 64.0 * k, 64.0 * k], WHITE));
        // F134b: the tag (and the rank or the handicap mark under it) centred in the room beside the face, at a
        // readable size
        let room = cells::tag_room(singles, p);
        // F105b: a handicapped player's plate says so under the tag, where a computer's rank goes
        let handicap = v.words[p].is_some_and(|w| w.handicap);
        let rank = v.ranks[p].filter(|_| !handicap);
        // the tag (and the rank or the handicap mark under it) about the circle's middle
        let mid = RING_TOP + RING_CIRCLE / 2.0;
        let tag_y = if rank.is_some() || handicap { mid - TAG_LIFT } else { mid };
        if handicap {
            let size = plate::label_set(plate::HANDICAP).size;
            let [x, y, w, h] = cells::centred(room, mid + 10.0, size, size[1]);
            out.push(q(Tex::Handicap, [0.0; 4], [x, y, w, h], [255.0, 160.0, 90.0]));
        }
        let tag = v.words[p].map(|w| cells::centred(room, tag_y, w.tag, TAG_H));
        if let Some(r) = rank {
            let (src, dst) = cells::rank_label(r, room, RANK_CAP, RANK_BASELINE);
            out.push(q(Tex::Rank, src, dst, v.rank_rgb[p].map(f32::from)));
        }
        let (Some(words), Some(tag)) = (v.words[p], tag) else { continue };
        // F134b: white, as the name under it: the stripes' own colour on the stripes didn't read
        out.push(q(Tex::Name(p), [0.0; 4], tag, WHITE));
        // the ribbon across the column, under a light rule
        let band = [cx, 80.0 + ribbon_y, pw, ribbon_h];
        out.push(q(Tex::Board(0), [1.0 + 16.0 * p as f32 + 7.0, 41.0, 1.0, 1.0], band, RIBBON_SHADE));
        out.push(Quad { alpha: 96.0, ..q(Tex::Board(0), [97.0, 17.0, 2.0, 2.0], [band[0], band[1], band[2], 2.0], WHITE) });
        let [w, h] = plate::head_room(singles);
        out.push(q(Tex::Ribbon(p), [0.0; 4], words.head.centred([cx + (pw - w) / 2.0, band[1] + 2.0 + (ribbon_h - 2.0 - h) / 2.0, w, h]), WHITE));
    }
    out
}

/// F134b: the header tag's height (its words' box, outline included; shrunk only to fit its room), how far above the
/// circle's middle it sits over a rank or handicap mark, and the rank label's capitals' height and baseline.
const TAG_H: f32 = 20.0;
const TAG_LIFT: f32 = 8.0;
const RANK_CAP: f32 = 10.0;
const RANK_BASELINE: f32 = 115.0;

/// F101: the header ribbon's darker shade of the stripes (the board cards' ribbons' too).
const RIBBON_SHADE: [f32; 3] = [72.0; 3];

/// The winner's header pulse: 0 up to 102 and back over 21 ticks each way.
#[derive(Default)]
struct Pulse {
    down: bool,
    c: i32,
}

impl Pulse {
    fn advance(&mut self) {
        self.c -= 1;
        if self.c < 0 {
            (self.c, self.down) = (0x14, !self.down);
        }
    }

    fn step(&mut self) -> i32 {
        let a = if self.down { self.c * 0x66 / 0x14 } else { 0x66 - self.c * 0x66 / 0x14 };
        self.advance();
        a
    }
}

/// The sheets, and the system sounds' bank (the slide and Continue sounds).
#[derive(Resource)]
struct Art(Vec<Handle<Image>>, Option<std::sync::Arc<crate::audio::SoundBank>>);
#[derive(Component)]
struct Slot(usize);
#[derive(Component)]
pub struct Root;
/// The whole window's fade to black after Continue (a `Root` too, so the pause screen leaves it up with the HUD hidden).
#[derive(Component)]
struct Fade;
/// B630: the fade to black covers the whole window, the safe area's strips and a fixed Aspect Ratio's bars too, over
/// everything but the loading screen. B657: its copy only past the view (`BleedOutside`, so the strips darken as fast as
/// the rest), and over the key legend's strip (z 30) too.
const FADE_BLEED: hst_base::widescreen::Bleed = hst_base::widescreen::Bleed { order: (1 << 20) + 0x1000, on: true };
const POOL: usize = 400;
/// F1: the end screen's flat dim over the match (a `Root` too, hidden with the HUD by the pause screen), the whole
/// window as the fade to black, under the screen.
#[derive(Component)]
struct Dim;
const DIM_BLEED: hst_base::widescreen::Bleed = hst_base::widescreen::Bleed { order: (1 << 20) + 0x0f00, on: true };
/// Its colour (the concept's: a slate blue, 85 %).
const DIM: Color = Color::srgba(0.239, 0.282, 0.337, 0.85);

/// The "Game, Set, Match!" model.
#[derive(Resource)]
struct Banner(hst_sim::effect::Effect, crate::effects::Shown<crate::effects::OnTop>);
/// B756: the banner's space, a child of the match camera scaled as the umpire's calls' (`popups::CallSpace`), so it
/// lands where the overlay camera drew it with no second 3D camera running through the ceremony and the result page.
#[derive(Component)]
struct BannerSpace;
/// The banner's blended draws sort after every scene draw, as the umpire's calls'.
const BANNER_SORT: f32 = 1e5;
/// Its scale and the screen point it stands on (page 0 at x 0).
const BANNER_SCALE: f32 = 1.7;
const BANNER_AT: [f32; 2] = [321.0, 53.0];

#[derive(Resource, Default)]
struct Screen {
    pulse: Pulse,
    /// The winner's header alpha this tick.
    alpha: i32,
    acc: f32,
    open: bool,
    timer: i32,
    /// Ticks into the fade to black after a pill.
    leaving: Option<i32>,
    /// M196: the pill chosen, the left stick's last x and y.
    sel: usize,
    stick_x: f32,
    stick_y: f32,
}

impl Screen {
    fn opened() -> Self {
        Screen { open: true, pulse: Pulse { down: false, c: 0x14 }, ..default() }
    }

    /// A tick.
    fn step(&mut self) {
        self.alpha = self.pulse.step();
        self.timer += 1;
    }

    /// The pills take ✕ (the original's two seconds before its screen took one).
    fn ready(&self) -> bool {
        self.timer >= 120
    }

    /// `by` pills on from the one chosen (clamped); whether it moved.
    fn choose(&mut self, by: i32, n: usize) -> bool {
        let k = (self.sel as i32 + by).clamp(0, n as i32 - 1) as usize;
        std::mem::replace(&mut self.sel, k) != k
    }
}

pub fn plugin(app: &mut App) {
    dissolve::plugin(app);
    super::player_stats::plugin(app);
    // F75: a controller's Start on the end screen joins the next match or hands its seat back
    app.add_systems(Update, next::drop_in_press);
    hold::plugin(app);
    app.init_resource::<Screen>()
        .init_resource::<Serving>()
        .init_resource::<plate::Words>()
        .init_resource::<next::Hits>()
        .init_resource::<pause_board::PauseBoard>()
        .add_systems(Update, plate::refresh.before(draw).in_set(pause_board::Build))
        .add_systems(Update, pause_board::build.after(plate::refresh).in_set(pause_board::Build))
        .add_systems(PostStartup, setup.after(super::setup))
        .add_systems(FixedUpdate, tick.after(super::simulate))
        .add_systems(FixedUpdate, ceremony::tail.after(super::simulate))
        .add_systems(Update, (ceremony::begin, step, pool, draw, draw_banner).chain())
        .add_systems(Update, banner_space.after(ceremony::show))
        .add_systems(Update, ceremony::warm.before(ceremony::begin))
        .add_systems(Update, legend.after(step))
        .add_systems(Update, ceremony::pose.after(crate::character::animate).after(crate::character::uv_offsets).before(crate::character::texture_faces))
        .add_systems(PostUpdate, ceremony::hide.before(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate))
        // in Update after the match camera: written in PostUpdate the fov never reached the camera's clip matrix (B246)
        .add_systems(Update, ceremony::show.after(crate::character::animate))
        .add_systems(Update, ceremony::uncull.after(ceremony::begin));
}

/// M14: the end screen's legend: ↑↓ choose a pill (B764: stacked as the pause menu's), OK from tick 120.
fn legend(screen: Res<Screen>, dissolve: Res<dissolve::Dissolve>, last: Res<super::legend::Last>, mut out: ResMut<super::legend::Legend>) {
    use super::legend::{Act, item};
    if !screen.open || screen.leaving.is_some() || dissolve.fading() {
        return;
    }
    let mut v = vec![item(Act::UpDown, "Choose", &["W", "S"])];
    if screen.ready() {
        v.push(item(Act::Ok, "OK", &["Enter", "J"]));
    }
    out.one(*last, v);
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    args: Res<Args>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<crate::effects::OnTop>>,
    mut bindposes: ResMut<Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
) {
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let mut art = Vec::new();
    let mut banner = None;
    for (xb, names) in [("AZUMA/PRIZE/OTHER.XB0", &TEXTURES[..]), ("AZUMA/INPANE/INPANE.XB0", &INPANE[..])] {
        let data = iso.read(xb).expect("archive on disc");
        let arc = Archive::parse(&data).expect("xb archive");
        for name in names {
            // the Japanese disc keeps the info sheet in another folder
            let e = super::release_art::entry(&arc, name).unwrap_or_else(|| panic!("{name} in {xb}"));
            let bytes = arc.read(e).expect("archive bytes");
            if name.ends_with("/result_status01.tm2") {
                commands.insert_resource(SweetOurs(super::menu_art::rebuilds(&bytes, name)));
            }
            art.push(super::menu_art::image(&mut images, &bytes, name));
        }
        if xb.contains("PRIZE") {
            // game space (y down) → Bevy, as the call models, in front of the match camera (`banner_space`)
            let space = commands.spawn((BannerSpace, Transform::default(), Visibility::default())).id();
            let root = commands.spawn((Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::PI)), Visibility::default(), ChildOf(space))).id();
            let (mut effect, shown) = crate::effects::model(&arc, "azuma/inpane/mdl/i_gameset_00", &mut commands, root, &mut meshes, &mut materials, &mut images, &mut bindposes)
                .expect("i_gameset_00");
            effect.hold = true;
            for h in &shown.materials {
                if let Some(mut m) = materials.get_mut(h) {
                    m.base.depth_bias = BANNER_SORT;
                }
            }
            commands.entity(root).insert_recursive::<Children>((bevy::light::NotShadowCaster, bevy::light::NotShadowReceiver));
            commands.insert_resource(Banner(effect, shown));
            // B764: the model's own art, flat, for the end screen's banner
            let get = |n: &str| arc.entries.iter().find(|e| e.name.replace('\\', "/").to_ascii_lowercase().ends_with(n)).and_then(|e| arc.read(e).ok());
            let mtl = get("i_gameset_00.mtl").and_then(|m| hst_data::mtl::parse(&m, get("i_gameset_00.mti").as_deref()).ok()).expect("i_gameset_00 art");
            // F52: keyed as texture packs know it, so a pack's banner (hst_hd's) shows in its place
            banner = Some(crate::textures::add_mtl(&mut images, crate::character::texture_image(&mtl.textures[0]), &mtl.textures[0]));
        }
    }
    art.push(super::menu_art::pill_layers(&mut images));
    // M196: the what-next pills' words and notes (`Tex::Own`)
    for s in next::LABELS {
        art.push(super::word_label::label(&mut iso, &mut images, s));
    }
    for s in next::NOTES {
        art.push(super::word_label::label_w(&mut iso, &mut images, s, next::NOTE_W));
    }
    // F100: the end screen's Game, Set, Match! is the disc's own picture (or a texture pack's), as the ceremony's rows are
    art.extend(banner);
    let bank = crate::audio::SoundBank::load(&mut iso, "SND/SE/SYS/SYS_SE00.XB", "data/sound/SE/sys/sys_se00.hd");
    commands.insert_resource(Art(art, bank.map(std::sync::Arc::new)));
    commands
        // left/top in percent too: a `Bleed` copy needs all four
        .spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(0.0), top: Val::Percent(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::NONE), GlobalZIndex(31), Fade, Root, FADE_BLEED, hst_base::widescreen::BleedOutside));
    // F1: the flat dim under the end screen, the whole window
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: Val::Percent(0.0), top: Val::Percent(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        BackgroundColor(Color::NONE),
        GlobalZIndex(10),
        Dim,
        Root,
        DIM_BLEED,
        hst_base::widescreen::BleedOutside,
    ));
    commands
        .spawn((super::widescreen::screen_43(), GlobalZIndex(11), Root))
        .with_children(|p| {
            // the quads go in ahead of these while the screen is up (`pool`)
            super::name_tags::pool(p, super::name_tags::RESULT);
        });
}

/// P39: the screen's quads once the match has a result (the ceremony, then the pages), none in play: UI layout walks
/// hidden nodes too.
fn pool(mut commands: Commands, g: Res<Game>, root: Query<Entity, (With<Root>, Without<Fade>, Without<Dim>)>, slots: Query<Entity, With<Slot>>) {
    for r in &root {
        crate::ui_pool::keep(&mut commands, r, g.match_stats.result.is_some(), slots, POOL, |i| (Slot(i), crate::ui_pool::quad()));
    }
}

/// The last tick was in the serve.
#[derive(Resource, Default, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Serving(bool);

/// A frame of the match: its time, a new serve, the serve's speed the frame after it is struck.
fn tick(mut g: ResMut<Game>, mut serving: ResMut<Serving>) {
    let (g, serving) = (&mut *g, &mut serving.0);
    g.match_stats.tick();
    let serve = g.phase == Phase::Serve;
    if serve && !*serving {
        g.match_stats.serve();
    }
    *serving = serve;
    if g.shots == 1 && g.phase == Phase::Rally {
        g.match_stats.serve_speed(g.build.kmh(g.flight.ball.vel));
    }
}

/// Opens the screen when a match has ended (holding the match's fixed clock) and steps it at 60 Hz: → / ← (✕ to the
/// unseen stats page) slide, ✕ from tick 120 with the stats page seen closes it.
#[allow(clippy::too_many_arguments)]
fn step(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    mut fixed: ResMut<Time<Fixed>>,
    mut g: ResMut<Game>,
    mut screen: ResMut<Screen>,
    mut pads: ResMut<Pads>,
    mut banner: Option<ResMut<Banner>>,
    sounds: Option<Res<Art>>,
    sound: Option<Res<crate::audio::Sound>>,
    (gallery, mut exit, mouse, touches, window, np, hits): (
        Option<Res<crate::audio::GalleryBank>>,
        MessageWriter<AppExit>,
        Res<ButtonInput<MouseButton>>,
        Res<Touches>,
        Query<&Window, With<bevy::window::PrimaryWindow>>,
        Option<Res<super::netplay::Netplay>>,
        Res<next::Hits>,
    ),
    mut cer: Option<ResMut<ceremony::Ceremony>>,
    mut dissolve: ResMut<dissolve::Dissolve>,
    mut commands: Commands,
    mut auto: Local<bool>,
) {
    if !*auto
        && std::env::var("HST_STATS").ok().and_then(|s| s.parse::<f32>().ok()).is_some_and(|t| time.elapsed_secs() >= t)
    {
        *auto = true;
        let g = &mut *g;
        let winner = (g.score.games[1] > g.score.games[0]) as i32;
        g.post_winner = winner;
        match_over(g);
        // the ceremony begins next frame
        return;
    }
    if g.match_stats.result.is_none() {
        return;
    }
    if let Some(c) = cer.as_mut().filter(|c| c.running()) {
        if c.t == 0 {
            if let Some(b) = banner.as_mut() {
                b.0.start();
            }
            fixed.set_timestep(Duration::from_secs(1 << 20));
        }
        screen.acc += time.delta_secs() * 60.0;
        let bank = gallery.as_deref().and_then(|b| b.0.as_ref());
        while screen.acc >= 1.0 && c.running() {
            screen.acc -= 1.0;
            ceremony::tick(c, g.players.len() as u32, g.stage, sound.as_deref(), bank);
            if let Some(b) = banner.as_mut() {
                b.0.tick();
            }
        }
        if c.running() {
            return;
        }
    }
    if !screen.open && cer.is_none() && ceremony::pending() {
        return; // the ceremony begins once the match's last frame is held
    }
    if !screen.open {
        // the ceremony's last frame dissolves into the end screen
        if cer.is_some() && !dissolve.cut(&mut commands, dissolve::TO_PAGE, true) {
            return;
        }
        info!("result screen opens");
        *screen = Screen::opened();
        // ponytail: the fixed clock runs on but never reaches a step, as the pause menu
        fixed.set_timestep(Duration::from_secs(1 << 20));
    }
    let any = |b: GamepadButton| gamepads.iter().filter(|g| super::controls::readable(g)).any(|p| p.just_pressed(b));
    // a click or tap picks the pill under it; off them it does nothing
    let point = crate::widescreen::pointer_press(&window, &mouse, &touches).0;
    let confirm = keys.any_just_pressed([KeyCode::Enter, KeyCode::Space, KeyCode::KeyJ]) || any(GamepadButton::South);
    // the left stick as a d-pad: a push past half way
    let x = gamepads.iter().filter(|g| super::controls::readable(g)).filter_map(|p| p.get(GamepadAxis::LeftStickX)).find(|x| x.abs() >= 0.5).unwrap_or(0.0);
    let pushed = |s: f32| x * s >= 0.5 && screen.stick_x * s < 0.5;
    let right = keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) || any(GamepadButton::DPadRight) || pushed(1.0);
    let left = keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) || any(GamepadButton::DPadLeft) || pushed(-1.0);
    screen.stick_x = x;
    let play = |key: u8| {
        if let (Some(s), Some(b)) = (&sound, sounds.as_deref().and_then(|a| a.1.as_ref())) {
            s.play_menu(b, key);
        }
    };
    for s in &mut pads.slots {
        s.shot = None;
        s.serve = false;
    }
    // M196: ←→ (↑↓ too) choose, a press picks; nothing under the dissolve or the fade
    let online = np.is_some();
    let updown = next::updown(&keys, &gamepads, &mut screen.stick_y);
    let n = next::pills(online).len();
    if !dissolve.fading() && screen.leaving.is_none() {
        let by = right as i32 - left as i32 + updown;
        if by != 0 && screen.choose(by, n) {
            play(0);
        }
        let hit = point.and_then(|p| next::pill_at(&hits, p));
        if let Some(k) = hit {
            screen.sel = k;
        }
        if (confirm || hit.is_some()) && screen.ready() {
            let pick = next::pills(online)[screen.sel.min(n - 1)];
            play(2);
            info!("result screen: {pick:?}");
            next::choose(pick);
            screen.leaving = Some(0);
        }
    }
    screen.acc += time.delta_secs() * 60.0;
    while screen.acc >= 1.0 {
        screen.acc -= 1.0;
        screen.step();
        if let Some(t) = &mut screen.leaving {
            *t += 1;
            if *t >= 60 {
                exit.write(AppExit::Success);
            }
        }
        if let Some(b) = banner.as_mut() {
            b.0.tick();
        }
        // the figures and the confetti go on behind the screen
        if let Some(c) = cer.as_mut() {
            ceremony::tick(c, g.players.len() as u32, g.stage, sound.as_deref(), gallery.as_deref().and_then(|b| b.0.as_ref()));
        }
    }
}

/// The ceremony's quads, then the end screen's ([`next::fit`] to the screen); the dim and the fade to black.
#[allow(clippy::too_many_arguments)]
fn draw(
    g: Res<Game>,
    pads: Res<Pads>,
    screen: Res<Screen>,
    cer: Option<Res<ceremony::Ceremony>>,
    art: Option<Res<Art>>,
    panel_art: Option<Res<panel::Art>>,
    colours: Option<Res<Colours>>,
    (names, mut plates): (Option<Res<super::name_tags::Names>>, ResMut<super::name_tags::Plates>),
    mut q: Query<(&Slot, &mut ImageNode, &mut Node, &mut Visibility, Option<&ChildOf>)>,
    parents: Query<&ComputedNode>,
    mut fade: Query<&mut BackgroundColor, (With<Fade>, Without<Dim>)>,
    mut dim: Query<&mut BackgroundColor, (With<Dim>, Without<Fade>)>,
    np: Option<Res<super::netplay::Netplay>>,
    (board_art, words, pointer, mut hits, window): (
        Option<Res<popups::Art>>,
        Res<plate::Words>,
        Option<Res<next::Pointer>>,
        ResMut<next::Hits>,
        Query<&Window, With<bevy::window::PrimaryWindow>>,
    ),
    (balloons, sweet_ours): (Option<Res<super::BalloonArt>>, Option<Res<SweetOurs>>),
) {
    let sweet = sweet_image(balloons.as_deref(), sweet_ours.as_deref());
    for mut c in &mut fade {
        c.set_if_neq(BackgroundColor(Color::BLACK.with_alpha(screen.leaving.map_or(0.0, |t| (t as f32 / 60.0).min(1.0)))));
    }
    let shown = screen.open && g.match_stats.result.is_some();
    for mut c in &mut dim {
        c.set_if_neq(BackgroundColor(if shown { DIM } else { Color::NONE }));
    }
    let (Some(art), Some(panel_art), Some(colours), Some(board_art)) = (art, panel_art, colours, board_art) else {
        return;
    };
    let n = g.players.len();
    let slot = |i: usize| if i < n { pads.slot_of(i, n).unwrap_or(4) } else { 4 };
    let mut quads = Vec::new();
    if let Some(table) = g.match_stats.result.as_ref().filter(|_| screen.open) {
        quads = board::widget(&View {
            table,
            players: n,
            slots: std::array::from_fn(slot),
            pill: colours.0,
            // COM players show their AI row's rank, as the panel; humans none
            ranks: std::array::from_fn(|i| (i < n && slot(i) == 4).then(|| g.players[i].ai.rank as usize)),
            rank_rgb: colours.1,
            pulse: screen.alpha,
            sets_to_win: g.rules.sets,
            words: std::array::from_fn(|p| if p < n { words.widths(p) } else { None }),
        }, board::Kind::End);
        let (all, mut rects) = next::compose(quads, np.is_some(), screen.sel);
        quads = all;
        next::fit(&mut quads, &mut rects, next::visible(crate::widescreen::window_aspect(&window)));
        hits.0 = rects;
    } else if let Some(c) = cer.filter(|_| g.match_stats.result.is_some()) {
        quads = ceremony::quads(&c.plan, n > 2);
    }
    // B371: named players' slot labels give way to their names
    let label = |q: &Quad| match q.tex {
        Tex::Text if q.src[0] == 0.0 && q.src[2] == 48.0 && q.src[1] >= 392.0 => Some(((q.src[1] - 392.0) / 24.0) as usize),
        _ => None,
    };
    let slots: Vec<usize> = (0..n).map(slot).collect();
    plates.0[super::name_tags::RESULT] = super::name_tags::take(&mut quads, names.as_deref(), &slots, 0.0, label, |q| (q.dst, q.src, q.rgb, q.alpha));
    for (Slot(i), mut img, mut node, mut vis, up) in &mut q {
        let Some(quad) = quads.get(*i) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        img.image = match quad.tex {
            Tex::Frame => art.0[0].clone(),
            Tex::Text => art.0[1].clone(),
            Tex::Gameset => art.0[3].clone(),
            Tex::Back => art.0[5].clone(),
            Tex::Team => art.0[7].clone(),
            Tex::Pill => art.0[8].clone(),
            Tex::Own(k) => art.0[9 + k as usize].clone(),
            Tex::Face(p) => panel_art.0[panel::FACES + p].clone(),
            Tex::Rank => panel_art.0[6].clone(),
            Tex::Board(k) => board_art.0[5 + k as usize].clone(),
            Tex::Slot => panel_art.0[1].clone(),
            Tex::Name(_) | Tex::Chara(_) | Tex::Ribbon(_) | Tex::Title | Tex::Rating | Tex::Handicap => words.image(quad.tex).unwrap_or_default(),
            Tex::Sweet => match &sweet {
                Some(h) => h.clone(),
                None => {
                    vis.set_if_neq(Visibility::Hidden);
                    continue;
                }
            },
            Tex::Hand => match &pointer {
                Some(h) => h.0.clone(),
                None => {
                    vis.set_if_neq(Visibility::Hidden);
                    continue;
                }
            },
        };
        let [u, v, w, h] = quad.src;
        // B160: a face is its whole image (INPANE's 64×64, or a baked one's larger square); our words and the hand too
        img.rect = (!matches!(quad.tex, Tex::Face(_) | Tex::Name(_) | Tex::Chara(_) | Tex::Ribbon(_) | Tex::Title | Tex::Rating | Tex::Handicap | Tex::Hand | Tex::Sweet)).then(|| Rect::new(u, v, u + w, v + h));
        let [r, g, b] = quad.rgb.map(|c| c / 128.0);
        img.color = Color::srgba(r, g, b, quad.alpha / 128.0);
        let [x, y, w, h] = quad.dst;
        let px = up.and_then(|u| parents.get(u.parent()).ok()).map_or(Vec2::ZERO, ComputedNode::size);
        crate::play::widescreen::put_snapped(&mut node, x / 6.4, y / 4.48, w / 6.4, h / 4.48, px);
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// The banner over the result page, where the page is: a screen point turned into the overlay camera's plane 10 in
/// front of it.
fn draw_banner(
    g: Res<Game>,
    screen: Res<Screen>,
    cer: Option<Res<ceremony::Ceremony>>,
    banner: Option<Res<Banner>>,
    mut q: Query<(&mut Visibility, &mut bevy::mesh::morph::MorphWeights)>,
    mut joints: Query<&mut Transform>,
    mut materials: ResMut<Assets<crate::effects::OnTop>>,
) {
    let Some(banner) = banner else { return };
    let (effect, shown) = (&banner.0, &banner.1);
    // F1: the end screen has its own words over the dim
    let during = cer.is_some() && !screen.open && g.match_stats.result.is_some();
    let x = during.then_some(0);
    // M98: no banner with the HUD off
    let x = x.filter(|_| !super::no_hud::OFF.load(std::sync::atomic::Ordering::Relaxed));
    let Some(x) = x else {
        if let Ok((mut v, _)) = q.get_mut(shown.root) {
            *v = Visibility::Hidden;
        }
        return;
    };
    crate::effects::pose(effect, shown, &mut q, &mut joints, &mut materials);
    let w = 2.0 * popups::CALL_DISTANCE * popups::CALL_FOV_DEG.to_radians().tan();
    let at = Vec3::new(
        (BANNER_AT[0] + x as f32 - 320.0) * w / 640.0,
        (BANNER_AT[1] - 224.0) * w * 0.75 / 448.0,
        popups::CALL_DISTANCE,
    );
    if let Ok(mut t) = joints.get_mut(shown.root) {
        *t = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)).with_scale(Vec3::splat(BANNER_SCALE));
    }
}

/// B756: the banner's space follows the match camera as the umpire's calls' does: its child, x and y scaled by the
/// match camera's half-angle tangent over the overlay camera's, z kept, so the banner keeps its pixels and size.
fn banner_space(
    mut commands: Commands,
    window: Query<&Window>,
    camera: Query<(Entity, &Projection), With<crate::Orbit>>,
    mut space: Query<(Entity, &mut Transform, Option<&ChildOf>), With<BannerSpace>>,
) {
    let (Ok((cam, proj)), Ok((e, mut t, parent))) = (camera.single(), space.single_mut()) else { return };
    if parent.is_none_or(|p| p.parent() != cam) {
        commands.entity(cam).add_child(e);
    }
    let Projection::Perspective(p) = proj else { return };
    let aspect = window.single().map_or(4.0 / 3.0, crate::play::widescreen::scene_aspect);
    let k = (p.fov / 2.0).tan() / (popups::CALL_FOV_DEG.to_radians().tan() * super::SHOWN_ASPECT.max(1.0 / aspect));
    let scale = Vec3::new(k, k, 1.0);
    if t.scale != scale {
        t.scale = scale;
    }
}

impl super::snapshot::Wire for Serving {}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn table() -> Table {
        let mut rows = [[0.0; 9]; 4];
        rows[0] = [161.0 * 0.62137, 24.0, 3.0, 1.0, 2.0, 37.5, 0.0, 60.0, 64.0];
        rows[1] = [149.0 * 0.62137, 18.0, 7.0, 1.0, 0.0, 12.25, 10.0, 55.0, 36.0];
        Table { rows, longest_rally: 7, frames: 60 * 754, winner: 0, score: Default::default() }
    }

    /// B822: the sweet-spot balloon, once, over the Sweet Spot Hits row name's erased note icon (its row's x 0..22,
    /// y 2..24), after the name so it draws over it, whole.
    #[test]
    fn sweet_balloon() {
        let t = table();
        let v = View { table: &t, players: 2, slots: [0, 4, 4, 4], pill: [[128; 3]; 4], ranks: [None; 4], rank_rgb: [[128; 3]; 4], pulse: 0, sets_to_win: 1, words: [None; 4] };
        let quads = layout(&v);
        let sweet: Vec<_> = quads.iter().enumerate().filter(|(_, q)| q.tex == Tex::Sweet).collect();
        assert_eq!(sweet.len(), 1);
        let (i, q) = sweet[0];
        assert_eq!((q.src, q.dst), ([0.0, 0.0, 64.0, 64.0], [240.0, (242 + HEAD) as f32, 22.0, 22.0]));
        let name = quads.iter().position(|q| q.tex == Tex::Text && q.src == [0.0, 224.0, 160.0, 24.0]).unwrap();
        assert!(name < i && quads[name].dst[1] + 2.0 == q.dst[1]);
    }

    /// Singles: the values' digits tight (F101) and centred in their cells (F134b), the bests highlighted, ties not.
    #[test]
    fn singles() {
        // T145: the match time is in the match's own ticks a second (`match_speed::current`, process-wide); the
        // European-disc tests set it to 50 while they hold this turn, so wait for it to read the 60 Hz clock
        let _turn = super::super::fifty_hz::EU_DISC.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(crate::match_speed::current(), 60);
        let t = table();
        let rank_rgb = [[127, 105, 112], [82, 107, 121], [0; 3], [0; 3]];
        let pill = [[98, 46, 61], [33, 74, 97], [0; 3], [0; 3]];
        let v = View { table: &t, players: 2, slots: [0, 4, 4, 4], pill, ranks: [None, Some(5), None, None], rank_rgb, pulse: 51, sets_to_win: 1, words: [Some(plate::Sizes::sample()); 4] };
        let quads = layout(&v);
        let at = |x: i32, y: i32| quads.iter().filter(|q| q.dst[0] == x as f32 && q.dst[1] == y as f32).map(|q| q.src).collect::<Vec<_>>();
        // the cell at (x, y) holds digit d
        let digit = |x: i32, y: i32, d: u32| at(x, y + HEAD) == vec![[d as f32 * 16.0, 0.0, 16.0, 24.0]];
        // F134b: each value and its unit centred in its cell (F115: the left cell 40..232, the right 408..600), the
        // digits tight (F101). Fastest serve: 161 km/h is 100 mph; points won 24; 12.25 %
        let has = |want: &dyn Fn(&mut Vec<Quad>)| {
            let mut w = Vec::new();
            want(&mut w);
            w.iter().all(|w| quads.iter().any(|q| q.tex == w.tex && q.src == w.src && q.dst == w.dst))
        };
        let y = |r: i32| (120 + HEAD + 24 * r) as f32;
        assert!(has(&|w| values::centre(w, "100", Some(values::Unit::Mph), (40.0, 232.0), y(0))));
        assert!(has(&|w| values::centre(w, "24", None, (40.0, 232.0), y(1))));
        assert!(has(&|w| values::centre(w, "12.2", Some(values::Unit::Percent), (408.0, 600.0), y(5))));
        let digits: Vec<_> = quads.iter().filter(|q| q.tex == Tex::Text && q.dst[1] == y(1) && q.dst[0] < 232.0 && q.dst[3] == 24.0).map(|q| q.dst[0]).collect();
        assert!(digits.len() == 2 && ((digits[0] + digits[1] + 15.0) / 2.0 - 136.0).abs() < 1e-3, "{digits:?}");
        // highlights: player 0 for points (row 1), missed (2); double faults tie (3); never net play (6)
        let lit = |r: i32| quads.iter().filter(|q| q.src == [49.0, 273.0, 6.0, 8.0] && q.dst[1] == (120 + HEAD + 24 * r) as f32).map(|q| q.dst[0]).collect::<Vec<_>>();
        assert_eq!(lit(1), vec![40.0]);
        assert_eq!(lit(2), vec![40.0]);
        assert!(lit(3).is_empty());
        assert!(lit(6).is_empty());
        // 12:34 match time: 00:12:34, in the bar
        assert!(digit(489, 359, 2) && digit(510, 359, 3));
        assert!(quads.len() <= POOL);
        // B765: the values in the sheet's white digits, none in the board's orange outlined ones
        assert!(!quads.iter().any(|q| q.tex == Tex::Board(2)));
        // the dark background; the COM's rank under its "COM", in the room beside the face
        assert_eq!((quads[0].tex, quads[0].alpha), (Tex::Back, board::BACK_ALPHA));
        let ranks: Vec<_> = quads.iter().filter(|q| q.tex == Tex::Rank).map(|q| (q.src, q.dst, q.rgb)).collect();
        let (src, dst) = cells::rank_label(5, cells::tag_room(true, 1), RANK_CAP, RANK_BASELINE);
        assert_eq!(ranks, vec![(src, dst, [82.0, 107.0, 121.0])]);
        // F134b: the tag white, centred over its rank, clear of the face's ring
        let tag = quads.iter().find(|q| q.tex == Tex::Name(1)).unwrap();
        assert!(tag.rgb == WHITE && (tag.dst[0] + tag.dst[2] / 2.0 - (dst[0] + dst[2] / 2.0)).abs() < 1e-3, "{tag:?}");
        assert!(tag.dst[0] + tag.dst[2] <= 600.0 - RING_IN - RING && tag.dst[3] == TAG_H && tag.dst[1] >= 80.0, "{tag:?}");
        assert!(tag.dst[1] + tag.dst[3] <= dst[1] + dst[3] - RANK_CAP, "the rank's capitals under the tag: {tag:?} {dst:?}");
        // each plate: the ring, the face in it, the tag and the name ribbon (the board's own name words only on the
        // score board)
        for p in 0..2 {
            assert_eq!(quads.iter().filter(|q| matches!(q.tex, Tex::Name(k) | Tex::Face(k) | Tex::Ribbon(k) if k == p)).count(), 3);
            assert!(!quads.iter().any(|q| matches!(q.tex, Tex::Chara(_))));
        }
        assert_eq!(quads.iter().filter(|q| q.tex == Tex::Board(0) && q.src == [80.0, 0.0, 48.0, 48.0]).count(), 2);
        // F101: "Stats" in our lettering, centred over the header; the sheet's "Stats" and "Match Rating/100 pts" gone
        let title: Vec<_> = quads.iter().filter(|q| q.tex == Tex::Title).collect();
        assert!(title.len() == 1 && (title[0].dst[0] + title[0].dst[2] / 2.0 - 320.0).abs() < 1e-3, "{title:?}");
        assert!(!quads.iter().any(|q| q.tex == Tex::Text && (q.src[1] == 64.0 || q.src[1] == 296.0) && q.src[2] == 160.0));
        assert_eq!(quads.iter().filter(|q| q.tex == Tex::Rating).count(), 1);
        // the ribbons under the rings, inside the header
        for r in quads.iter().filter(|q| matches!(q.tex, Tex::Ribbon(_))) {
            assert!(r.dst[1] >= RING_TOP + RING_CIRCLE && r.dst[1] + r.dst[3] <= (120 + HEAD) as f32 + 1.0, "{r:?}");
        }
        // B970: the two faces' circles mirror each other about the screen's middle, the same size and height
        let rings: Vec<_> = quads.iter().filter(|q| q.tex == Tex::Board(0) && q.src == [80.0, 0.0, 48.0, 48.0]).map(|q| q.dst).collect();
        assert!((rings[0][0] + (rings[1][0] + RING_CIRCLE) - 640.0).abs() < 1e-3, "{rings:?}");
        assert!(rings[0][1] == rings[1][1] && rings[0][2] == rings[1][2]);
        // B970: each header pill is only its striped end, across its whole column (under the ring too)
        let pills: Vec<_> = quads.iter().filter(|q| q.tex == Tex::Frame && q.dst[1] == 80.0 && q.src[3] == 40.0).map(|q| (q.src[0], q.dst)).collect();
        assert_eq!(pills, vec![(25.0, [40.0, 80.0, 192.0, (40 + HEAD) as f32]), (1.0, [408.0, 80.0, 192.0, (40 + HEAD) as f32])]);
        assert!(quads.iter().filter(|q| q.dst[0] == 240.0 && q.dst[1] >= 120.0 && q.dst[3] == 24.0).all(|q| q.rgb == WHITE));
    }

    /// F105b: a handicapped player's plate says so under its tag, in the room beside the face (a computer's rank
    /// gives way to it); nobody handicapped, no mark.
    #[test]
    fn a_handicapped_player_is_marked() {
        let t = table();
        let plain = plate::Sizes::sample();
        let marked = plate::Sizes { handicap: true, ..plain };
        let v = View { table: &t, players: 2, slots: [0, 4, 4, 4], pill: [[128; 3]; 4], ranks: [None, Some(5), None, None], rank_rgb: [[128; 3]; 4], pulse: 0, sets_to_win: 1, words: [Some(plain), Some(marked), None, None] };
        let quads = layout(&v);
        let marks: Vec<_> = quads.iter().filter(|q| q.tex == Tex::Handicap).collect();
        assert_eq!(marks.len(), 1, "{marks:?}");
        let [x, y, w, h] = marks[0].dst;
        let room = cells::tag_room(true, 1);
        assert!(x >= room[0] && x + w <= room[1] + 1e-3, "beside 2P's face: {:?}", marks[0].dst);
        assert!(y > RING_TOP + RING_CIRCLE / 2.0 && h > 4.0, "under the tag: {:?}", marks[0].dst);
        assert!(!quads.iter().any(|q| q.tex == Tex::Rank), "the rank gives way");
        let v = View { words: [Some(plain); 4], ..v };
        assert!(!layout(&v).iter().any(|q| q.tex == Tex::Handicap));
    }

    /// The player on the left half: the rank in the room right of the face.
    #[test]
    fn rank_left() {
        let t = table();
        let v = View { table: &t, players: 2, slots: [4, 0, 4, 4], pill: [[0; 3]; 4], ranks: [Some(2), None, None, None], rank_rgb: [[1; 3]; 4], pulse: 0, sets_to_win: 1, words: [None; 4] };
        let q = layout(&v).into_iter().find(|q| q.tex == Tex::Rank).unwrap();
        assert_eq!((q.src, q.dst), cells::rank_label(2, cells::tag_room(true, 0), RANK_CAP, RANK_BASELINE));
        assert!(q.dst[0] >= 40.0 + RING_IN + RING);
    }

    /// One screen: the pills take ✕ from tick 120; choosing stops at the row's ends.
    #[test]
    fn choose() {
        let mut s = Screen::opened();
        for _ in 0..119 {
            s.step();
        }
        assert!(!s.ready());
        s.step();
        assert!(s.ready());
        assert!(!s.choose(-1, 3));
        assert!(s.choose(1, 3) && s.choose(1, 3));
        assert!(!s.choose(1, 3));
        assert_eq!(s.sel, 2);
    }

    #[test]
    fn doubles_fits() {
        // the whole end screen: the widget (five sets), its banner and the pills
        let mut t = table();
        t.score.set = 5;
        t.score.set_games[0] = [6, 4, 6, 3, 7];
        t.score.set_games[1] = [4, 6, 3, 6, 6];
        let v = View { table: &t, players: 4, slots: [0, 4, 4, 4], pill: [[128; 3]; 4], ranks: [Some(0); 4], rank_rgb: [[128; 3]; 4], pulse: 0, sets_to_win: 3, words: [Some(plate::Sizes::sample()); 4] };
        let (quads, _) = next::compose(board::widget(&v, board::Kind::End), true, 0);
        assert!(quads.len() <= POOL, "{}", quads.len());
    }

    #[test]
    fn pulse() {
        let mut p = Pulse { down: false, c: 0x14 };
        let a: Vec<i32> = (0..44).map(|_| p.step()).collect();
        assert_eq!((a[0], a[20], a[21], a[41], a[42]), (0, 102, 102, 0, 0));
    }
}
