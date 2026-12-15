//! B1078: a finger's drag and flick on a menu, as a phone scrolls. Past `SLOP_DRAG` a press is a drag (never a tap):
//! it locks to one way and the list under it follows the finger, a row for each row's height it goes (the height
//! measured from the screen's own rows, `pitch`; the menus' lists scroll whole rows). Let go while moving, it keeps
//! going at the finger's speed and slows away (`Fling`); a finger down on it stops it, and that touch chooses nothing.

use super::*;

/// How far (448-high px) a finger goes before its press is a drag.
pub(super) const SLOP_DRAG: f32 = 8.0;
/// How fast (448-high px a second) a finger must be moving as it lifts for the list to keep going.
const FLING_MIN: f32 = 250.0;
/// A flick's slowing: its speed falls to 1/e in this long (s).
const EASE: f32 = 0.35;
/// A flick ends below this speed (448-high px a second).
const FLING_STOP: f32 = 25.0;
/// The finger's speed as it lifts: measured over this last stretch of the drag (s).
const SAMPLE: f32 = 0.1;

/// What a drag moves: a select column's grid (it scrolls, the cursor stays), else the screen's list (its cursor).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Target {
    Column(usize),
    List,
}

/// One way of scrolling: what, which way, a row's height that way (448-high px), how far it has gone and how many
/// rows it has moved so far.
#[derive(Clone, Copy, Debug)]
struct Run {
    target: Target,
    vertical: bool,
    pitch: f32,
    total: f32,
    sent: i32,
    /// B1091: a list's drag up and down (B1113: or across): the pull it sends (`pull::Pull`, its distance in menu
    /// units), the 448-high px to a menu unit that way and the distance last sent.
    pull: Option<(pull::Pull, f32, f32)>,
}

impl Run {
    /// The acts that bring the rows moved up to `total`, the nearest whole row to where the finger has pulled it.
    fn catch_up(&mut self) -> Vec<Act> {
        if self.pitch <= 0.0 {
            return Vec::new();
        }
        let want = (self.total / self.pitch).round() as i32;
        let n = want - std::mem::replace(&mut self.sent, want);
        // B1091: a list's pull carries the finger's distance (a list with its own scroll position follows it pixel
        // for pixel) and the whole rows it went (one without steps its cursor)
        if let Some((p, vshare, last)) = self.pull.as_mut() {
            if self.total == *last {
                return Vec::new();
            }
            *last = self.total;
            return vec![Act::Pull(pull::Pull { moved: self.total / *vshare, rows: -n, ..*p })];
        }
        if n == 0 {
            return Vec::new();
        }
        // the finger pulls the list: down / right brings the rows above / left of it into view
        match (self.target, self.vertical) {
            (Target::Column(p), _) => vec![Act::Scroll(p, -n)],
            (Target::List, v) => {
                let k = Press { up: v && n > 0, down: v && n < 0, left: !v && n > 0, right: !v && n < 0, ..Press::default() };
                vec![Act::Drag(k); n.unsigned_abs() as usize]
            }
        }
    }
}

/// A finger dragging.
pub(super) struct Drag {
    run: Run,
    /// Where (448-high px from the press) it became a drag, less the slop: the list moves from there.
    origin: Vec2,
    /// The last `SAMPLE` s of (time, distance along its way).
    samples: Vec<(f32, f32)>,
}

impl Drag {
    /// A drag of `target` begun `moved` (448-high px) from where the finger went down, at `now`, on a screen whose
    /// rows are `pitch` apart (each way; 0 where they don't lie that way). It goes the way the finger went, up and down
    /// on a select column; a list's rows lying only the other way don't move.
    /// B1091: `at`, where the finger went down (a fraction of the view), on a view of `aspect` at Menu Size `k`.
    pub(super) fn new(target: Target, pitch: Vec2, moved: Vec2, now: f32, (at, aspect, k): (Vec2, f32, f32)) -> Self {
        let vertical = matches!(target, Target::Column(_)) || moved.y.abs() >= moved.x.abs();
        let pitch = if vertical { pitch.y } else { pitch.x };
        // (B1113: across too, for a row of cards side by side: 448-high px to the menus' 640-wide units)
        let pull = (target == Target::List).then(|| {
            let (share, vshare) = widescreen::menu_shares(aspect, k);
            let per = if vertical { vshare } else { share * aspect * 448.0 / 640.0 };
            (pull::Pull { drag: pull::next_gen(), p: at, aspect, k, moved: 0.0, rows: 0, across: !vertical }, per, 0.0)
        });
        Drag { run: Run { target, vertical, pitch, total: 0.0, sent: 0, pull }, origin: moved.normalize_or_zero() * SLOP_DRAG, samples: vec![(now, 0.0)] }
    }

    /// The finger now `moved` from where it went down: the rows the list moves.
    pub(super) fn to(&mut self, moved: Vec2, now: f32) -> Vec<Act> {
        let d = moved - self.origin;
        self.run.total = if self.run.vertical { d.y } else { d.x };
        self.samples.push((now, self.run.total));
        let keep = self.samples.iter().rposition(|s| now - s.0 > SAMPLE).unwrap_or(0);
        self.samples.drain(..keep);
        self.run.catch_up()
    }

    /// The finger lifted at `now` on screen `screen`: the flick it leaves going, if it was still moving.
    pub(super) fn release(self, now: f32, screen: Option<Screen>) -> Option<Fling> {
        let (t0, d0) = self.samples.first().copied()?;
        let dt = now - t0;
        if dt <= 0.0 {
            return None;
        }
        let v = (self.run.total - d0) / dt;
        (v.abs() >= FLING_MIN && self.run.pitch > 0.0).then_some(Fling { run: self.run, v, screen })
    }
}

/// A list still going after a flick, slowing: its speed (448-high px a second) and the screen it was flicked on.
pub(super) struct Fling {
    run: Run,
    v: f32,
    screen: Option<Screen>,
}

impl Fling {
    /// `dt` s on: the rows it moves, and whether it's still going (it stops on another screen, or slowed right down).
    pub(super) fn advance(&mut self, dt: f32, screen: Option<Screen>) -> (Vec<Act>, bool) {
        if screen != self.screen {
            return (Vec::new(), false);
        }
        let fall = (-dt / EASE).exp();
        self.run.total += self.v * EASE * (1.0 - fall);
        self.v *= fall;
        (self.run.catch_up(), self.v.abs() >= FLING_STOP)
    }
}

/// How far apart (448-high px, down and across) the rows a drag of `target` moves lie on the screen `hits` (a view
/// of `aspect` at Menu Size `k`): the select column's tiles, else the list's rows and tiles. A list of rows that only
/// stack has none across (sideways moves nothing, so a drag never turns a Settings value); none drawn, `DRAG` each way.
pub(super) fn pitch(hits: &[Hit], target: Target, aspect: f32, k: f32) -> Vec2 {
    let (share, vshare) = widescreen::menu_shares(aspect, k);
    let ours = |a: &Act| match target {
        Target::Column(p) => matches!(a, Act::Cell(q, _) if *q == p),
        Target::List => matches!(a, Act::Row(..) | Act::Tile(_)),
    };
    // each one's top left, 448-high px from the view's
    let at: Vec<Vec2> = hits
        .iter()
        .filter(|h| ours(&h.act))
        .map(|h| {
            let (left, _) = widescreen::place(h.rect[0], h.rect[2], share, h.anchor);
            let (top, _) = widescreen::vplace_in(h.rect[1], h.rect[3], vshare, h.anchor);
            Vec2::new(left / 100.0 * aspect * 448.0, top / 100.0 * 448.0)
        })
        .collect();
    if at.len() < 2 {
        return Vec2::splat(DRAG);
    }
    // the usual gap between neighbouring lines (a screen can mix rows of more than one height)
    let usual = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        let mut gaps: Vec<f32> = v.windows(2).map(|w| w[1] - w[0]).collect();
        gaps.sort_by(f32::total_cmp);
        gaps.get(gaps.len() / 2).copied().unwrap_or(f32::INFINITY)
    };
    let down = usual(at.iter().map(|a| a.y).collect());
    // across: between ones on the same line
    let across = at.iter().map(|a| usual(at.iter().filter(|b| (b.y - a.y).abs() < 1.0).map(|b| b.x).collect())).fold(f32::INFINITY, f32::min);
    let fin = |g: f32| if g.is_finite() { g } else { 0.0 };
    match target {
        Target::Column(_) => Vec2::new(0.0, if down.is_finite() { down } else { DRAG }),
        Target::List => Vec2::new(fin(across), fin(down)),
    }
}
