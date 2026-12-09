//! Playstyles: where a human-like computer player stands between its shots.
//!
//! A person who plays tennis well has a place to be after every shot, and goes there before anything else: the spot
//! that splits the angles the opponent can hit from where they are hitting, at the depth their game likes. A
//! baseliner sits behind the middle of its baseline, a serve-and-volleyer follows its serve to the net, an all-court
//! player comes in behind a ball that pulled the opponent short or wide, and a counterpuncher stays deep and central.
//! The bot only leaves that spot for the ball once its eyes have a read of it (`dials::HumanBot`).

use crate::lines::{BASELINE, SERVICE_LINE, SINGLES_SIDELINE};

/// How the bot likes to play: where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// Recovers behind the middle of the baseline, rarely comes in.
    Baseliner,
    /// Serve-and-volley: follows its serve and its approach shots to the net and splits there.
    NetRusher,
    /// Baseline by default, comes in behind a ball that drew the opponent short or pulled them back.
    AllCourt,
    /// Deep and central, gets everything back.
    Counterpuncher,
}

/// What part of the point the bot is in, for where it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// It served: the return is coming.
    Serving,
    /// The opponent serves.
    Returning,
    /// A rally from the back.
    Rally,
    /// It came in: at the net.
    AtNet,
}

impl Style {
    pub const ALL: [Style; 4] = [Style::Baseliner, Style::NetRusher, Style::AllCourt, Style::Counterpuncher];

    /// Its name on the select card.
    pub fn name(self) -> &'static str {
        match self {
            Style::Baseliner => "Baseliner",
            Style::NetRusher => "Serve-and-volley",
            Style::AllCourt => "All-court",
            Style::Counterpuncher => "Counterpuncher",
        }
    }

    /// Its word in a `--human-cpu` flag.
    pub fn word(self) -> &'static str {
        match self {
            Style::Baseliner => "base",
            Style::NetRusher => "net",
            Style::AllCourt => "all",
            Style::Counterpuncher => "counter",
        }
    }

    pub fn from_word(w: &str) -> Option<Style> {
        Style::ALL.into_iter().find(|s| s.word().eq_ignore_ascii_case(w.trim()))
    }

    /// The style a character plays, from the disc's play style for it (0 all-round, 1 baseline, 2 net player, 3 big
    /// server) and its five select grades (serve, stroke, volley, impact, footwork; higher is better): a baseline
    /// player whose footwork outgrades its stroke counterpunches; a big server follows its serve in.
    pub fn pick(disc_style: usize, grades: [u8; 5]) -> Style {
        match disc_style {
            1 if grades[4] > grades[1] => Style::Counterpuncher,
            1 => Style::Baseliner,
            2 | 3 => Style::NetRusher,
            _ => Style::AllCourt,
        }
    }

    /// How far from the net (m, on its own half) it likes to stand in `phase`.
    pub fn depth(self, phase: Phase) -> f32 {
        use Phase::*;
        use Style::*;
        match (self, phase) {
            // a serve-and-volleyer splits as the return is hit, as far in as its first steps after the serve take it
            (NetRusher, Serving) => BASELINE - 2.5,
            (_, AtNet) => Self::NET,
            (Baseliner, _) => BASELINE + 1.2,
            (NetRusher, _) => BASELINE + 0.3,
            (AllCourt, _) => BASELINE + 1.0,
            (Counterpuncher, Returning) => BASELINE + 2.0,
            (Counterpuncher, _) => BASELINE + 2.2,
        }
    }

    /// The net spot's distance from the net (m).
    pub const NET: f32 = 2.8;

    /// The phase after the bot's own shot, hit `met` metres from the net (on its half) from `phase`: a serve-and-
    /// volleyer comes in behind its serve and any ball met inside the baseline, an all-court player behind a ball that
    /// drew it inside the service line, a baseliner only off a really short one; a counterpuncher always goes back.
    /// (Coming in more loses to the stock computer player's lobs: the bot doesn't chase a ball over its head yet.) Anyone at the net who had to hit from deep (lobbed) is back in the rally.
    pub fn after_shot(self, phase: Phase, met: f32, serve: bool) -> Phase {
        if serve {
            return if self == Style::NetRusher { Phase::Serving } else { Phase::Rally };
        }
        let at_net = phase == Phase::AtNet || phase == Phase::Serving && self == Style::NetRusher;
        if at_net && met < SERVICE_LINE + 1.5 && self != Style::Counterpuncher {
            return Phase::AtNet;
        }
        let comes_in = match self {
            Style::NetRusher => met < BASELINE - 1.0,
            Style::AllCourt => met < SERVICE_LINE,
            Style::Baseliner => met < SERVICE_LINE - 1.5,
            Style::Counterpuncher => false,
        };
        if comes_in { Phase::AtNet } else { Phase::Rally }
    }
}

/// The home spot (game x, z) for a bot on the half `side` (the sign of its z) playing `style` in `phase`, with the
/// opponent hitting (or about to hit) from `them` (x, z): on the bot's depth line, on the line that halves the angle
/// between the opponent's two widest shots. From the back those are the two corners of the bot's baseline; at the net
/// the sidelines at the service line (the sharp passing shots); on a return the two corners of the service box it is
/// served into.
pub fn home(style: Style, phase: Phase, side: f32, them: [f32; 2]) -> [f32; 2] {
    let side = if side < 0.0 { -1.0 } else { 1.0 };
    let w = SINGLES_SIDELINE;
    let (a, b) = match phase {
        Phase::AtNet | Phase::Serving if style == Style::NetRusher || phase == Phase::AtNet => {
            ([-w, side * SERVICE_LINE], [w, side * SERVICE_LINE])
        }
        Phase::Returning => {
            // served cross-court: the box on the other side of the centre line from the server
            let cross = if them[0] > 0.0 { -1.0 } else { 1.0 };
            ([0.0, side * SERVICE_LINE], [cross * w, side * SERVICE_LINE])
        }
        _ => ([-w, side * BASELINE], [w, side * BASELINE]),
    };
    let z = side * style.depth(phase);
    [bisect(them, a, b, z).clamp(-w, w), z]
}

/// Where (x) the line from `from` halving the angle between `a` and `b` crosses depth `z`.
fn bisect(from: [f32; 2], a: [f32; 2], b: [f32; 2], z: f32) -> f32 {
    let unit = |p: [f32; 2]| {
        let d = [p[0] - from[0], p[1] - from[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        [d[0] / l, d[1] / l]
    };
    let (u, v) = (unit(a), unit(b));
    let dir = [u[0] + v[0], u[1] + v[1]];
    if dir[1].abs() < 1e-4 {
        return from[0];
    }
    from[0] + dir[0] * (z - from[1]) / dir[1]
}

/// How far (m) the memory may move the home spot toward where the opponent usually hits.
pub const NUDGE: f32 = 0.6;

/// `home` moved sideways by the memory's `lean` (m off the middle toward where the opponent usually hits, already
/// weighed by how sure it is), at most `NUDGE` metres: memory shifts the spot, it never moves the bot off it.
pub fn nudged(home: [f32; 2], lean: Option<f32>) -> [f32; 2] {
    let dx = lean.unwrap_or(0.0).clamp(-NUDGE, NUDGE);
    [(home[0] + dx).clamp(-SINGLES_SIDELINE, SINGLES_SIDELINE), home[1]]
}
