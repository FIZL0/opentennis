//! M196 (ours): what next, at the match's end: Rematch, New Match, Return to the Menu; online Rematch and Back to
//! Lobby. B764: in the pause menu's box on the left of the board widget, with its pills, words, pointing hand and
//! colours, a line under the pills in the box saying what the chosen one does. ↑↓ (←→ too) choose, ✕ picks, a click
//! or tap on a pill picks it.
//!
//! The pick goes to the front-end the match goes back to ([`take`]): the match itself only fades out as Continue
//! did. B834: a Gauntlet run's match ([`set_run`]) has only Next Match and Return to the Menu. B837: a Challenge
//! match ([`set_challenge`]) Next Match and Return to the Menu after a win, Try Again and Return to the Menu after a loss. B894: a Daily challenge match ([`set_daily`]) Next Match and Return to the Menu after a win with tiers
//! left, Return to the Menu only after a loss or the last tier. B946: a cup's match ([`set_cup`]) Next Match only (on to the
//! cup's Standings), never Rematch. Presentation only: nothing here reads or moves the sim, its RNG or the match's clock.

use super::{Quad, Tex, WHITE};
use bevy::prelude::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

/// What the result screen chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The same match again: players, characters, court, umpire, length (online: once everyone is ready).
    Rematch,
    /// The character select, everyone's picks kept; court and rules on the screen after it.
    NewMatch,
    Menu,
    /// Online: the lobby, as it was.
    Lobby,
    /// B834: a Gauntlet run's match: on with the run (its Ladder, or the Run over page after a loss).
    NextMatch,
    /// B837: a lost Challenge match: the same match again, the same picks.
    TryAgain,
}

static NEXT: Mutex<Option<Next>> = Mutex::new(None);
/// B834: the match being played is a Gauntlet run's (offline), set by the front-end at its launch.
static RUN: AtomicBool = AtomicBool::new(false);
/// B837: the match being played is a Challenge match (offline), set by the front-end at its launch.
static CHALLENGE: AtomicBool = AtomicBool::new(false);

/// B894: the match being played is an offline Daily challenge tier's: 0 not one, 1 with tiers after it, 2 the last.
static DAILY: AtomicU8 = AtomicU8::new(0);

/// B849: the online match being played is a Challenge team-up's: 0 not one, 1 on its host, 2 on a guest.
static TEAM: AtomicU8 = AtomicU8::new(0);

/// B849: whether the online match about to start is a Challenge team-up's, and on its host (`Some(true)`) or a guest:
/// the host's result screen then offers Next Match or Try Again, and Back to Lobby; a guest's Back to Lobby only.
pub fn set_team_challenge(host: Option<bool>) {
    TEAM.store(match host {
        None => 0,
        Some(true) => 1,
        Some(false) => 2,
    }, Relaxed);
}

/// B849: `Some(host)` in a Challenge team-up's online match ([`set_team_challenge`]).
fn team() -> Option<bool> {
    match TEAM.load(Relaxed) {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// B849: a Challenge team-up's pills online: the host's after a win (`won`) or a loss, a guest's.
pub fn team_challenge_pills(host: bool, won: bool) -> &'static [Next] {
    match (host, won) {
        (true, true) => &[Next::NextMatch, Next::Lobby],
        (true, false) => &[Next::TryAgain, Next::Lobby],
        (false, _) => &[Next::Lobby],
    }
}

/// B837: whether the match about to start is a Challenge match (its result screen then offers Next Match or Try Again,
/// and Return to the Menu).
pub fn set_challenge(on: bool) {
    CHALLENGE.store(on, Relaxed);
}

/// A Challenge match's outcome for the menu: `Some(won)` in a Challenge match ([`set_challenge`], your side 0 winning
/// by the match's result), or `HST_RESULT_CHALLENGE=won|lost` (a `--shot` of the menu); `None`: not one.
fn challenge() -> Option<bool> {
    shot_outcome().or_else(|| CHALLENGE.load(Relaxed).then(|| super::super::save_game::peek_result().is_some_and(|r| r.winner == 0)))
}

/// `HST_RESULT_CHALLENGE=won|lost`: a `--shot` of a Challenge match's menu after a win or a loss (read once).
fn shot_outcome() -> Option<bool> {
    static ENV: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    *ENV.get_or_init(|| match std::env::var("HST_RESULT_CHALLENGE").as_deref() {
        Ok("won") => Some(true),
        Ok("lost") => Some(false),
        _ => None,
    })
}

/// B946: the match being played is a cup's (a Tournament's, offline or online), set by the front-end every frame
/// (its menu's step runs during the match too).
static CUP: AtomicBool = AtomicBool::new(false);

/// B946: whether the match being played is a cup's: its result screen then offers Next Match only, the cup going on
/// from its Standings (a cup has no Rematch, New Match or Return to the Menu: Quit is on the Standings).
pub fn set_cup(on: bool) {
    CUP.store(on, Relaxed);
}

/// B946: a cup's match's pills, offline or online: Next Match.
pub fn cup_pills() -> &'static [Next] {
    &[Next::NextMatch]
}

/// B894: whether the match about to start is an offline Daily challenge tier's, and `Some(true)` its last tier (its
/// result screen then offers Next Match after a win with tiers left, and Return to the Menu).
pub fn set_daily(last: Option<bool>) {
    DAILY.store(match last {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    }, Relaxed);
}

/// `Some(last)` in an offline Daily challenge tier's match ([`set_daily`]).
fn daily() -> Option<bool> {
    match DAILY.load(Relaxed) {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

/// B894: a Daily challenge tier's pills after a win (`won`) or a loss, on its last tier (`last`) or not: the run goes
/// on only after a win with tiers left; a loss or the last tier ends it (one run a day), so never Rematch or Try Again.
pub fn daily_pills(won: bool, last: bool) -> &'static [Next] {
    if won && !last { &[Next::NextMatch, Next::Menu] } else { &[Next::Menu] }
}

/// B834: whether the match about to start is a Gauntlet run's (its result screen then offers Next Match and Return to
/// the Menu only).
pub fn set_run(on: bool) {
    RUN.store(on, Relaxed);
}

/// A Gauntlet run's match: [`set_run`], or `HST_RESULT_RUN=1` (a `--shot` of the run's result menu).
fn run() -> bool {
    static ENV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    RUN.load(Relaxed) || *ENV.get_or_init(|| std::env::var("HST_RESULT_RUN").is_ok_and(|v| v == "1"))
}

/// The result screen's choice, once (the front-end takes it when the match has come back).
pub fn take() -> Option<Next> {
    NEXT.lock().unwrap().take()
}

pub fn choose(n: Next) {
    *NEXT.lock().unwrap() = Some(n);
}

/// The pills, top to bottom.
pub(super) fn pills(online: bool) -> &'static [Next] {
    pills_in(online, CUP.load(Relaxed))
}

/// [`pills`] in a cup's match (`cup`) or not.
fn pills_in(online: bool, cup: bool) -> &'static [Next] {
    // B946: a cup's match goes on to the cup's Standings, never Rematch
    if cup {
        return cup_pills();
    }
    // B849: a Challenge team-up's online match: your side 0 won or lost, as offline
    if let Some(host) = team().filter(|_| online) {
        return team_challenge_pills(host, shot_outcome().unwrap_or_else(|| super::super::save_game::peek_result().is_some_and(|r| r.winner == 0)));
    }
    if let Some(last) = daily().filter(|_| !online) {
        return daily_pills(shot_outcome().unwrap_or_else(|| super::super::save_game::peek_result().is_some_and(|r| r.winner == 0)), last);
    }
    match challenge() {
        Some(won) if !online => challenge_pills(won),
        _ => pills_for(online, run()),
    }
}

/// B837: an offline Challenge match's pills after a win (`won`) or a loss.
pub fn challenge_pills(won: bool) -> &'static [Next] {
    if won { &[Next::NextMatch, Next::Menu] } else { &[Next::TryAgain, Next::Menu] }
}

/// The pills for an online match or not, a Gauntlet run's (`run`, offline only) or not.
pub fn pills_for(online: bool, run: bool) -> &'static [Next] {
    match (online, run) {
        (true, _) => &[Next::Rematch, Next::Lobby],
        (false, true) => &[Next::NextMatch, Next::Menu],
        (false, false) => &[Next::Rematch, Next::NewMatch, Next::Menu],
    }
}

/// The words on the pills and the notes, in [`label`]'s order: a pill's own (local, online Rematch differs only in its
/// note).
pub(super) const LABELS: [&str; 6] = ["Rematch", "New Match", "Return to the Menu", "Back to Lobby", "Next Match", "Try Again"];
pub(super) const NOTES: [&str; 17] = [
    "Same players, court and rules",
    "Change picks, court or rules",
    "Back to the main menu",
    "Starts when everyone is ready",
    "Back to the lobby",
    "On with the run",
    "Back to the main menu, the run kept",
    "The next match on the list, same picks",
    "Same match, same picks",
    "The next tier: pick your player",
    // F75: a drop-in's notice (`drop_in_note`): seats 2P..4P joined, then handed back
    "2P joins for the next match",
    "3P joins for the next match",
    "4P joins for the next match",
    "2P goes back to the computer",
    "3P goes back to the computer",
    "4P goes back to the computer",
    // B946: a cup's Next Match
    "On to the cup's standings",
];
/// F75: where the drop-in notices start in [`NOTES`].
const DROP_NOTES: usize = 10;
/// B946: a cup's Next Match note in [`NOTES`].
const CUP_NOTE: usize = 16;
/// The notes' sheets are this wide (the pills' are 256).
pub(super) const NOTE_W: usize = 448;

/// Pill `n`'s word and its note, as indices into [`LABELS`] and [`NOTES`].
fn words(n: Next, online: bool) -> (usize, usize) {
    match n {
        Next::Rematch => (0, if online { 3 } else { 0 }),
        Next::NewMatch => (1, 1),
        Next::Menu => (2, if run() && !online { 6 } else { 2 }),
        Next::Lobby => (3, 4),
        Next::NextMatch if CUP.load(Relaxed) => (4, CUP_NOTE),
        Next::NextMatch if daily().is_some() && !online => (4, 9),
        Next::NextMatch => (4, if (challenge().is_some() && !online) || (online && team().is_some()) { 7 } else { 5 }),
        Next::TryAgain => (5, 8),
    }
}

/// B764: the menu box, the pause menu's (its box, pills, words and pointing hand, in its colours): 320 wide, a pill
/// 288 wide every 40 px from 20 below its top, the chosen one's note under them in the box. Laid out with the box's
/// left at x 0 and its top at y 0; [`compose`] puts it left of the board widget.
const BOX_W: f32 = 320.0;
const PILL_X: f32 = 16.0;
const PILL_W: f32 = 288.0;
const PILL_H: f32 = 32.0;
const STEP: f32 = 40.0;
const FIRST: f32 = 20.0;
/// The note: 6 under the last pill, 15 high (its sheet's 32 px row at that height), the box's bottom 20 under it.
const NOTE_GAP: f32 = 6.0;
const NOTE_H: f32 = 15.0;
/// The pause menu's colours: the rims, the box's fill, a chosen and an unchosen pill (the words on an unchosen one).
const INK: [f32; 3] = [15.0; 3];
const PANEL: [f32; 3] = [52.0, 44.0, 36.0];
const CHOSEN: [f32; 3] = [123.0, 105.0, 79.0];
const UNCHOSEN: [f32; 3] = [94.0, 83.0, 70.0];
/// The words' size on a pill (the pause dialog's: 20 of its 32 px high).
const FIT: f32 = 0.625;
/// The gap between the box and the board, and how far left of the box the hand reaches (the pause's: 48 left of the
/// pill, then the 3D hand's own 12).
const GAP: f32 = 24.0;
/// F115: the hand `HAND_IN` further left, its tip clear of the box's edge (the pause dialog's too).
const HAND_ROOM: f32 = 56.0;
const HAND_IN: f32 = 12.0;
/// The screen's margins above and below (the key legend's strip at the bottom), and at the sides.
const MARGIN: [f32; 2] = [6.0, 16.0];
const SIDE: f32 = 8.0;

/// The pause menu's pointing hand (its 3D hand's picture), which the front-end shares: without one the screen has no
/// hand.
#[derive(Resource, Clone)]
pub struct Pointer(pub Handle<Image>);

/// The pills' rects on the screen (640×448) as last drawn, for clicks and taps.
#[derive(Resource, Default)]
pub(super) struct Hits(pub(super) Vec<[f32; 4]>);

fn box_h(n: usize) -> f32 {
    FIRST + STEP * n as f32 - (STEP - PILL_H) + NOTE_GAP + NOTE_H + 20.0
}

/// The pills' rects, in the box's coordinates.
fn rects(online: bool) -> Vec<[f32; 4]> {
    (0..pills(online).len()).map(|k| [PILL_X, FIRST + STEP * k as f32, PILL_W, PILL_H]).collect()
}

/// The menu box with `sel` chosen: the box, the pills (the chosen one bright), their words (the chosen white, the rest
/// dim), the hand at the chosen pill and its note, in the box's coordinates.
pub(super) fn menu(online: bool, sel: usize) -> Vec<Quad> {
    let mut out = Vec::new();
    let opts = pills(online);
    let quad = |tex, src, dst, rgb, alpha| Quad { tex, src, dst, rgb, alpha };
    for (i, rgb) in [INK, WHITE, PANEL].into_iter().enumerate() {
        out.extend(super::super::pill::box_pieces(i, [0.0, 0.0, BOX_W, box_h(opts.len())], 16.0).into_iter().map(|(src, dst)| quad(Tex::Pill, src, dst, rgb, 128.0)));
    }
    for (k, r) in rects(online).into_iter().enumerate() {
        let fill = if k == sel { CHOSEN } else { UNCHOSEN };
        for (i, rgb) in [INK, WHITE, fill].into_iter().enumerate() {
            out.extend(super::super::pill::pill_pieces(i, r).iter().map(|&(src, dst)| quad(Tex::Pill, src, dst, rgb, 128.0)));
        }
    }
    for (k, (&n, r)) in opts.iter().zip(rects(online)).enumerate() {
        let (rgb, alpha) = if k == sel { (WHITE, 128.0) } else { (UNCHOSEN, 64.0) };
        let (w, h) = (256.0 * FIT, 32.0 * FIT);
        let dst = [r[0] + (r[2] - w) / 2.0, r[1] + (r[3] - h) / 2.0, w, h];
        out.push(quad(Tex::Own(words(n, online).0 as u8), [0.0, 0.0, 256.0, 32.0], dst, rgb, alpha));
    }
    if let Some((&n, r)) = opts.get(sel).zip(rects(online).get(sel)) {
        // the hand as the pause menu draws its 3D one: its 64×32 quad 48 left of the pill and 8 down, moved 12 left
        // and 5 up, the picture three times the quad round its middle
        let (x, y) = (r[0] - 48.0 - 12.0 - HAND_IN, r[1] + 8.0 - 5.0);
        out.push(quad(Tex::Hand, [0.0; 4], [x - 64.0, y - 32.0, 192.0, 96.0], WHITE, 128.0));
        let w = NOTE_W as f32 * NOTE_H / 32.0;
        let y = FIRST + STEP * opts.len() as f32 - (STEP - PILL_H) + NOTE_GAP;
        let tex = Tex::Own((LABELS.len() + drop_in_note().unwrap_or(words(n, online).1)) as u8);
        out.push(quad(tex, [0.0, 0.0, NOTE_W as f32, 32.0], [BOX_W / 2.0 - w / 2.0, y, w, NOTE_H], UNCHOSEN.map(|c| c + 24.0), 128.0));
    }
    out
}

/// The end screen: the menu box left of the board widget (`widget`), its middle level with the widget's; all of it
/// and the pills' rects in the widget's coordinates.
pub(super) fn compose(mut widget: Vec<Quad>, online: bool, sel: usize) -> (Vec<Quad>, Vec<[f32; 4]>) {
    let (l, t, _, b) = bounds(&widget);
    let (x, y) = (l - GAP - BOX_W, (t + b) / 2.0 - box_h(pills(online).len()) / 2.0);
    let moved = |[qx, qy, w, h]: [f32; 4]| [qx + x, qy + y, w, h];
    widget.extend(menu(online, sel).into_iter().map(|q| Quad { dst: moved(q.dst), ..q }));
    (widget, rects(online).into_iter().map(moved).collect())
}

/// The quads' extent (left, top, right, bottom), the hand's picture left out but room for the hand itself.
fn bounds(quads: &[Quad]) -> (f32, f32, f32, f32) {
    let mut e = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for q in quads.iter().filter(|q| q.tex != Tex::Hand) {
        let [x, y, w, h] = q.dst;
        e = (e.0.min(x), e.1.min(y), e.2.max(x + w), e.3.max(y + h));
    }
    if quads.iter().any(|q| q.tex == Tex::Hand) {
        e.0 -= HAND_ROOM;
    }
    e
}

/// The 640×448 screen's visible part in a window of `aspect` (the 4:3 screen's units, round its middle).
pub(super) fn visible(aspect: f32) -> Vec2 {
    Vec2::new(640.0 / hst_base::widescreen::share(aspect), 448.0 / hst_base::widescreen::vshare(aspect))
}

/// Fits the end screen (`quads`, `rects`) to the visible part `vis` of the screen at one scale, no larger than its own
/// size, centred: it keeps its shape at any aspect ratio, the room left over goes round it.
pub(super) fn fit(quads: &mut [Quad], rects: &mut [[f32; 4]], vis: Vec2) {
    let (l, t, r, b) = bounds(quads);
    let room = Vec2::new(vis.x - 2.0 * SIDE, vis.y - MARGIN[0] - MARGIN[1]);
    let k = (room.x / (r - l)).min(room.y / (b - t)).min(1.0);
    let x0 = 320.0 - (r - l) * k / 2.0;
    let y0 = 224.0 - vis.y / 2.0 + MARGIN[0] + (room.y - (b - t) * k) / 2.0;
    let map = |[x, y, w, h]: [f32; 4]| [x0 + (x - l) * k, y0 + (y - t) * k, w * k, h * k];
    for q in quads {
        q.dst = map(q.dst);
    }
    for r in rects {
        *r = map(*r);
    }
}

/// F75: the seats (1P..4P) a drop-in may change hands on in a match of `n` players: 2P..nP in a local match; in a
/// Gauntlet run's only a doubles partner's (2P), never the rung's opponents; none in a Challenge or Daily challenge
/// match (their line-up is the challenge's) or online.
pub fn drop_in_open(n: usize, online: bool) -> [bool; 4] {
    let fixed = online || CHALLENGE.load(Relaxed) || daily().is_some() || team().is_some();
    open_seats(n, fixed, run())
}

/// [`drop_in_open`]: `fixed` a line-up nobody joins, `run` a Gauntlet run's (T38: the menu passes its own match's).
pub fn open_seats(n: usize, fixed: bool, run: bool) -> [bool; 4] {
    std::array::from_fn(|s| !fixed && s > 0 && s < n && (!run || n == 4 && s == 1))
}

/// F75: the end screen's last drop-in notice (an index into [`NOTES`]) and when it came.
static NOTICE: Mutex<Option<(usize, std::time::Instant)>> = Mutex::new(None);

/// F75: the note line shows the last drop-in for 3 seconds, in place of the chosen pill's.
fn drop_in_note() -> Option<usize> {
    NOTICE.lock().unwrap().filter(|(_, t)| t.elapsed().as_secs_f32() < 3.0).map(|(k, _)| k)
}

/// F75: one controller's Start on the end screen (`n` players, `open` the seats it may take: [`drop_in_open`]): a
/// controller in no person's seat takes the first computer seat open to it for the next match (`place`: its place in
/// the sorted pad list); a person's (not 1P's) gives theirs back to the computer. The notice it shows (an index into
/// [`NOTES`]), if anything changed.
pub(super) fn drop_in_start(s: &mut super::super::drop_in::Seating, e: Entity, place: usize, n: usize, open: [bool; 4]) -> Option<usize> {
    match (0..n).find(|&k| s.humans[k] && s.pads[k] == Some(e)) {
        Some(k) if open[k] => {
            s.to_computer(k);
            Some(DROP_NOTES + 3 + k - 1)
        }
        Some(_) => None,
        None => {
            let k = (0..n).find(|&k| open[k] && !s.humans[k])?;
            s.to_pad(k, e, place);
            Some(DROP_NOTES + k - 1)
        }
    }
}

/// F75: the end screen's drop-in: a controller's Start (see [`drop_in_start`]) changes who plays the next match
/// (`drop_in::set_next`, for the front-end), with the menu's join or leave sound and a notice on the note line.
#[allow(clippy::too_many_arguments)]
pub(super) fn drop_in_press(
    screen: Option<Res<super::Screen>>,
    gamepads: Query<(Entity, &Gamepad)>,
    g: Option<Res<super::super::Game>>,
    pads: Option<Res<super::super::Pads>>,
    slots: Option<Res<super::super::controls::PadSlots>>,
    np: Option<Res<super::super::netplay::Netplay>>,
    art: Option<Res<super::Art>>,
    sound: Option<Res<crate::audio::Sound>>,
) {
    let (Some(screen), Some(g), Some(pads), Some(slots)) = (screen, g, pads, slots) else { return };
    if !screen.open || screen.leaving.is_some() || pads.autoplay {
        return;
    }
    let n = g.players.len();
    let open = drop_in_open(n, np.is_some());
    if !open.contains(&true) {
        return;
    }
    let mut list: Vec<Entity> = gamepads.iter().filter(|(_, p)| super::super::controls::readable(p)).map(|(e, _)| e).collect();
    list.sort();
    for (e, p) in &gamepads {
        let Some(place) = list.iter().position(|&x| x == e).filter(|_| p.just_pressed(GamepadButton::Start)) else { continue };
        let mut s = super::super::drop_in::peek_next().unwrap_or_else(|| super::super::drop_in::Seating::of(&pads, &slots));
        let Some(note) = drop_in_start(&mut s, e, place, n, open) else { continue };
        info!("result screen: drop-in, people in seats {:?} for the next match", s.humans);
        super::super::drop_in::set_next(s);
        *NOTICE.lock().unwrap() = Some((note, std::time::Instant::now()));
        if let (Some(sd), Some(b)) = (&sound, art.as_deref().and_then(|a| a.1.as_ref())) {
            sd.play_menu(b, if note < DROP_NOTES + 3 { 2 } else { 1 });
        }
    }
}

/// The pill under screen point `p` (640×448).
pub(super) fn pill_at(hits: &Hits, p: Vec2) -> Option<usize> {
    hits.0.iter().position(|&[x, y, w, h]| (x..x + w).contains(&p.x) && (y..y + h).contains(&p.y))
}

/// ↑ (−1) / ↓ (1) this frame: keys, the d-pad, the left stick past half way (`last`: its last y).
pub(super) fn updown(keys: &ButtonInput<KeyCode>, gamepads: &Query<&Gamepad>, last: &mut f32) -> i32 {
    let any = |b: GamepadButton| gamepads.iter().filter(|g| super::super::controls::readable(g)).any(|p| p.just_pressed(b));
    let y = gamepads.iter().filter(|g| super::super::controls::readable(g)).filter_map(|p| p.get(GamepadAxis::LeftStickY)).find(|y| y.abs() >= 0.5).unwrap_or(0.0);
    let pushed = |s: f32| y * s >= 0.5 && *last * s < 0.5;
    let up = keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) || any(GamepadButton::DPadUp) || pushed(1.0);
    let down = keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) || any(GamepadButton::DPadDown) || pushed(-1.0);
    *last = y;
    down as i32 - up as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F75: on the end screen a free controller's Start takes the first computer seat open to it, a person's (not
    /// 1P's) hands it back; a Gauntlet run opens only a doubles partner's seat, a Challenge match none.
    #[test]
    fn drop_in_on_the_end_screen() {
        use super::super::super::{controls::Seat, drop_in::Seating};
        let mut w = World::new();
        let [a, b] = [w.spawn_empty().id(), w.spawn_empty().id()];
        let mut s = Seating { humans: [true, false, false, false], pads: [Some(a), None, None, None], seats: [Some(Seat::Pad(0)), None, None, None] };
        let open = [false, true, true, true];
        assert_eq!(drop_in_start(&mut s, b, 1, 4, open), Some(DROP_NOTES));
        assert_eq!((s.humans, s.pads[1], s.seats[1]), ([true, true, false, false], Some(b), Some(Seat::Pad(1))));
        assert_eq!(NOTES[DROP_NOTES], "2P joins for the next match");
        // 1P's own Start changes nothing; 2P's hands its seat back
        assert_eq!(drop_in_start(&mut s, a, 0, 4, open), None);
        assert_eq!(drop_in_start(&mut s, b, 1, 4, open), Some(DROP_NOTES + 3));
        assert_eq!(NOTES[DROP_NOTES + 3], "2P goes back to the computer");
        assert_eq!((s.humans, s.pads[1]), ([true, false, false, false], None));
        // no seat open: nothing
        assert_eq!(drop_in_start(&mut s, b, 1, 4, [false; 4]), None);
        // which seats open
        assert_eq!(open_seats(4, false, false), open);
        assert_eq!(open_seats(2, false, false), [false, true, false, false]);
        assert_eq!(open_seats(4, true, false), [false; 4]);
        assert_eq!((open_seats(4, false, true), open_seats(2, false, true)), ([false, true, false, false], [false; 4]));
    }

    /// B834: a Gauntlet run's match lists Next Match and Return to the Menu only, other matches their own pills, an
    /// online one its own whatever it is; every pill has its own words and note.
    #[test]
    fn gauntlet_pills() {
        assert_eq!(pills_for(false, true), [Next::NextMatch, Next::Menu]);
        assert_eq!(pills_for(false, false), [Next::Rematch, Next::NewMatch, Next::Menu]);
        assert_eq!(pills_for(true, true), [Next::Rematch, Next::Lobby]);
        assert_eq!(LABELS[words(Next::NextMatch, false).0], "Next Match");
        assert_eq!(LABELS[words(Next::Menu, false).0], "Return to the Menu");
        assert!(words(Next::NextMatch, false).1 < NOTES.len());
    }

    /// B837: a Challenge match lists Next Match and Return to the Menu after a win, Try Again and Return to the Menu
    /// after a loss, each with its own words.
    #[test]
    fn challenge_pills_after_a_win_and_a_loss() {
        assert_eq!(challenge_pills(true), [Next::NextMatch, Next::Menu]);
        assert_eq!(challenge_pills(false), [Next::TryAgain, Next::Menu]);
        assert_eq!(LABELS[words(Next::TryAgain, false).0], "Try Again");
        assert_eq!(NOTES[words(Next::TryAgain, false).1], "Same match, same picks");
    }

    /// B894: a Daily challenge tier lists Next Match and Return to the Menu after a win with tiers left, Return to the
    /// Menu only after a loss or the last tier.
    #[test]
    fn daily_pills_after_win_loss_and_last_tier() {
        assert_eq!(daily_pills(true, false), [Next::NextMatch, Next::Menu]);
        for (won, last) in [(false, false), (false, true), (true, true)] {
            assert_eq!(daily_pills(won, last), [Next::Menu], "{won} {last}");
        }
    }

    /// B849: a Challenge team-up online: the host's menu Next Match or Try Again and Back to Lobby, never Rematch; a
    /// guest's Back to Lobby only.
    #[test]
    fn challenge_team_pills_host_and_guest() {
        assert_eq!(team_challenge_pills(true, true), [Next::NextMatch, Next::Lobby]);
        assert_eq!(team_challenge_pills(true, false), [Next::TryAgain, Next::Lobby]);
        for won in [true, false] {
            assert_eq!(team_challenge_pills(false, won), [Next::Lobby]);
        }
    }

    /// B946: a cup's match offers Next Match only, offline and online, never Rematch; its note says where it goes.
    #[test]
    fn cup_pills_next_match_only() {
        assert_eq!(cup_pills(), [Next::NextMatch]);
        for online in [false, true] {
            assert_eq!(pills_in(online, true), [Next::NextMatch], "online {online}");
        }
        assert!(pills_in(false, false).contains(&Next::Rematch), "a match that isn't a cup's keeps Rematch");
        assert_eq!(NOTES[CUP_NOTE], "On to the cup's standings");
    }

    /// The pills stacked in the box, the hand at the chosen one, the note under them inside the box; fitted with a
    /// board-sized block at 16:9, 4:3 and 21:9, all of it on the screen at one scale, the box left of the board, and a
    /// tap on each pill's middle finds it.
    #[test]
    fn box_fits_beside_the_board() {
        for online in [false, true] {
            let n = pills(online).len();
            let quads = menu(online, 1);
            let boxed = quads.iter().filter(|q| q.tex != Tex::Hand).all(|q| q.dst[0] >= 0.0 && q.dst[0] + q.dst[2] <= BOX_W && q.dst[1] >= 0.0 && q.dst[1] + q.dst[3] <= box_h(n) + 0.01);
            assert!(boxed);
            let hand = quads.iter().find(|q| q.tex == Tex::Hand).unwrap();
            assert_eq!(hand.dst[1] + hand.dst[3] / 2.0, FIRST + STEP + 3.0 + 16.0);
            for aspect in [16.0 / 9.0, 4.0 / 3.0, 21.0 / 9.0] {
                let block = Quad { tex: Tex::Back, src: [0.0; 4], dst: [40.0, 0.0, 560.0, 520.0], rgb: WHITE, alpha: 128.0 };
                let (mut quads, mut rects) = compose(vec![block], online, 0);
                let vis = visible(aspect);
                fit(&mut quads, &mut rects, vis);
                let k = quads[0].dst[2] / 560.0;
                assert!(k > 0.6 && k <= 1.0, "{aspect} {k}");
                for q in quads.iter().filter(|q| q.tex != Tex::Hand) {
                    let [x, y, w, h] = q.dst;
                    assert!(x >= 320.0 - vis.x / 2.0 && x + w <= 320.0 + vis.x / 2.0 + 0.01 && y >= MARGIN[0] - 0.01 && y + h <= 448.0 - MARGIN[1] + 0.01, "{aspect} {:?}", q.dst);
                }
                assert!(rects.iter().all(|r| r[0] + r[2] < quads[0].dst[0]));
                let hits = Hits(rects.clone());
                for (i, r) in rects.iter().enumerate() {
                    assert_eq!(pill_at(&hits, Vec2::new(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0)), Some(i));
                }
                assert_eq!(pill_at(&hits, Vec2::new(quads[0].dst[0] + 10.0, 200.0)), None);
            }
        }
    }
}
