//! Pad bots: computer players that play only through a pad (`pad::VirtualPad`), as a person does. Each tick the
//! match shows a bot what its player can see (`View`) and takes the pad it holds; the bot never sets player or ball
//! state. No Bevy here: `hst-play` builds the view and sends the pad down the same input path a person's seat uses.
//!
//! The stock computer players (`ai`, `aim`, `rally`) are a different thing and stay as the original's.

pub mod dials;
pub mod doubles;
pub mod eyes;
pub mod hands;
pub mod lob;
pub mod head;
pub mod memory;
pub mod pad;
pub mod partner;
pub mod style;
pub mod switch;

use crate::ball::V3;
pub use pad::VirtualPad;

/// Where the point is, as the bot's player sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// Before the serve's contact: the server walks the baseline and tosses.
    Serve,
    /// The ball is in play.
    Rally,
    /// Between points (the call, the scoreboard, changing ends).
    Between,
}

/// What a pad bot sees this tick: the court as a player would, nothing a person couldn't.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// The match tick (60 Hz).
    pub tick: u32,
    pub moment: Moment,
    /// Whether the bot's player serves this point.
    pub serving: bool,
    /// The bot's player on the court (game x, y, z in metres; the net at z = 0).
    pub me: V3,
    /// The ball, and how far it moved since the tick before.
    pub ball: V3,
    pub ball_vel: V3,
    /// The camera looks from the +z end: stick up runs toward −z (`VirtualPad::run`).
    pub flipped: bool,
}

/// What else a player on court knows besides its `View`: where the opponent stands and the score.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Around {
    /// The opponent (in doubles the one nearer the ball), game x, y, z.
    pub them: V3,
    pub score: head::Score,
    /// F112: in doubles, its role this point and where the server and its partner are; `None` in singles.
    pub doubles: Option<doubles::Doubles>,
}

/// A pad bot: looks at the view, works its pad.
pub trait Bot: Send + Sync {
    fn tick(&mut self, view: &View, pad: &mut VirtualPad);

    /// The same with the opponent and the score in sight too; bots that don't think about them just `tick`.
    fn tick_around(&mut self, view: &View, _around: &Around, pad: &mut VirtualPad) {
        self.tick(view, pad);
    }

    /// F112: where the bot means to stand between shots now (game x, z) and the part of the point that spot is for;
    /// `None` for bots without playstyles, or between points.
    fn stance(&self) -> Option<([f32; 2], style::Phase)> {
        None
    }
}

/// The test bot: walks toward the ball on its own half and presses topspin when the ball comes close; serves with
/// two presses (toss, then the hit `SERVE_HIT` ticks later).
#[derive(Clone, Debug, Default)]
pub struct Chaser {
    /// The tick of its last serve press.
    tossed: Option<u32>,
}

impl Chaser {
    /// Ticks from the toss press to the hit press.
    pub const SERVE_HIT: u32 = 30;
    /// Ball within this many metres (along the ground): press a shot.
    pub const REACH: f32 = 3.0;
    /// Closer than this to where it walks: stand.
    const THERE: f32 = 0.3;
}

impl Bot for Chaser {
    fn tick(&mut self, v: &View, pad: &mut VirtualPad) {
        pad.centre();
        match v.moment {
            Moment::Serve if v.serving => {
                let due = self.tossed.is_none_or(|t| v.tick.wrapping_sub(t) >= Self::SERVE_HIT);
                if due && pad.press(pad::CROSS) {
                    self.tossed = Some(v.tick);
                }
            }
            Moment::Rally => {
                self.tossed = None;
                let mine = v.ball[2] * v.me[2] > 0.0;
                // on its own half it chases the ball; while the ball is over the net it lines up with it
                let to = [v.ball[0] - v.me[0], if mine { v.ball[2] - v.me[2] } else { 0.0 }];
                let far = (to[0] * to[0] + to[1] * to[1]).sqrt();
                if far > Self::THERE {
                    pad.run([to[0] / far, to[1] / far], v.flipped);
                }
                let coming = v.ball_vel[2] * v.me[2] > 0.0;
                let (dx, dz) = (v.ball[0] - v.me[0], v.ball[2] - v.me[2]);
                if mine && coming && (dx * dx + dz * dz).sqrt() < Self::REACH {
                    pad.press(pad::CROSS);
                }
            }
            _ => self.tossed = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(moment: Moment, tick: u32) -> View {
        View { tick, moment, serving: true, me: [0.0, 0.0, -11.0], ball: [0.0, 1.0, -11.0], ball_vel: [0.0; 3], flipped: false }
    }

    #[test]
    fn the_chaser_serves_with_two_presses() {
        let (mut b, mut p) = (Chaser::default(), VirtualPad::default());
        let pressed: Vec<u32> = (0..70)
            .filter(|&t| {
                b.tick(&view(Moment::Serve, t), &mut p);
                p.send().buttons & pad::CROSS != 0
            })
            .collect();
        assert_eq!(pressed, [0, 30, 60]);
    }

    #[test]
    fn the_chaser_runs_at_a_coming_ball_and_swings() {
        let (mut b, mut p) = (Chaser::default(), VirtualPad::default());
        let v = View { ball: [2.0, 1.0, -9.0], ball_vel: [0.0, 0.0, -0.3], ..view(Moment::Rally, 0) };
        b.tick(&v, &mut p);
        let s = p.send();
        assert_eq!(s.buttons, pad::CROSS);
        assert!(s.lx > 0x80 && s.ly < 0x80, "{s:?}");
        // the ball over the net: no swing, only lines up
        b.tick(&View { ball: [2.0, 1.0, 5.0], ..v }, &mut p);
        let s = p.send();
        assert_eq!((s.buttons, s.ly), (0, 0x80));
    }
}
