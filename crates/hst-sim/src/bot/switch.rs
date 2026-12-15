//! F112b: switching sides in a doubles rally. Partners keep their own halves (F112a), until a ball sends one of them
//! across: a lob over the net player that the back partner runs over to take, or any ball one of them takes well over
//! on the other's half. The one that crosses now covers the half it went to; the other, once it sees its partner
//! going across (a few ticks late, as a person notices), goes over to the half its partner left, so the court stays
//! covered and the one left behind doesn't chase back for the same ball. After the team has hit back and the ball is
//! going away, both go back to their own halves.
//!
//! A partner pulled wide for a ball leaves the middle open: the other steps across toward the centre line to cover it
//! and goes back to the middle of its half once its partner is back in.
//!
//! The same rules hold beside a person, who may not switch or go back when a bot would: a bot only follows its
//! partner across once it sees it actually going, and after going back it watches its partner; one that stays on the
//! bot's own half keeps it, and the bot keeps the other half from then on.

use super::partner::{self, Call, Reach};
use crate::ball::V3;
use crate::lines::SINGLES_SIDELINE;

/// A partner's half across the court through a doubles point. One per bot per match, started at each serve.
#[derive(Clone, Copy, Debug, Default)]
pub struct Switch {
    /// The half (the sign of x) it started the point on: the one it goes back to.
    own: f32,
    /// The half it covers now.
    half: f32,
    /// Team shots since the switch (the ball turning from coming to going away).
    shots: u32,
    /// The ball was coming to the team the tick before.
    coming: bool,
    /// Ticks it has seen its partner going across for a ball on its half.
    seen: u32,
    /// Its partner's x the tick before.
    mate_was: Option<f32>,
    /// Ticks since it went back to its own half (`None`: not watching its partner go back).
    back: Option<u32>,
    /// Its partner is pulled wide: it covers the middle.
    pulled: bool,
    /// It switched on this ball already: one switch a ball, so a call made again as the read firms up doesn't swing
    /// it back.
    this_ball: bool,
}

impl Switch {
    /// A ball met this far (m) over the centre line on the other half is the other half's: taking it is a switch.
    pub const CROSS: f32 = 1.2;
    /// It follows its partner across after seeing it go for this many ticks.
    pub const NOTICE: u32 = 6;
    /// Moving slower than this (m/tick) across the court is not going anywhere.
    const MOVING: f32 = 0.02;
    /// A partner that meets the ball further out than this (m from the centre line) is pulled wide.
    pub const WIDE: f32 = SINGLES_SIDELINE;
    /// How far (m) it steps in from the middle of its half toward the centre line to cover for a partner pulled wide.
    pub const SHIFT: f32 = 1.8;
    /// A partner pulled wide is back in once it stands within this (m) of the centre line.
    pub const BACK_IN: f32 = partner::MIDDLE + 1.0;
    /// They go back to their own halves once the team has hit this many shots since the switch.
    pub const RESET: u32 = 1;
    /// After going back, a partner still on its half after this many ticks (time to walk across and then some), and
    /// not heading back to its own, keeps it.
    pub const STAYED: u32 = 90;
    /// A partner standing this far (m) over the centre line is on that half.
    const ON: f32 = 1.0;
    /// A partner this much (m) further over on its half than it is, and still coming, has crossed onto it.
    const SWAPPED: f32 = 2.0;

    /// Before the serve: its own half is the side of its partner it stands on.
    pub fn start(&mut self, me: V3, mate: V3) {
        let own = if me[0] < mate[0] || (me[0] == mate[0] && me[0] < 0.0) { -1.0 } else { 1.0 };
        *self = Switch { own, half: own, ..Switch::default() };
    }

    /// The half (−1 or 1) it covers now.
    pub fn half(&self) -> f32 {
        self.half
    }

    /// Whether it is on the other half from the one it started the point on.
    pub fn switched(&self) -> bool {
        self.half != self.own
    }

    /// Whether it is covering for a partner pulled wide.
    pub fn pulled(&self) -> bool {
        self.pulled
    }

    /// Its spot between shots (x, z): the middle of the half it covers (`partner::cover`), or in toward the centre line
    /// while its partner is pulled wide.
    pub fn cover(&mut self, me: V3, mate: V3, end: f32, depth: f32, them_x: f32) -> [f32; 2] {
        if self.half == 0.0 {
            self.start(me, mate);
        }
        let mut at = partner::cover(self.half, end, depth, them_x);
        if self.pulled {
            at[0] -= self.half * Self::SHIFT;
        }
        at
    }

    /// One rally tick: the bot at `me`, its partner at `mate`, its call on the coming ball and how each of them gets to
    /// it (`reads`, from `partner::Share`), whether it goes for its ball (`takes`: it called it and can reach it), and
    /// whether the ball is coming to the team (`coming`; `None`: it doesn't see the ball, and keeps what it last saw).
    pub fn tick(&mut self, me: V3, mate: V3, call: Option<Call>, reads: Option<(Reach, Reach)>, takes: bool, coming: Option<bool>) {
        if self.half == 0.0 {
            self.start(me, mate);
        }
        let coming = coming.unwrap_or(self.coming);
        let moved = self.mate_was.replace(mate[0]).map_or(0.0, |was| mate[0] - was);
        // the team hit it: the ball was coming and now goes away
        if self.coming && !coming && self.switched() {
            self.shots += 1;
        }
        self.coming = coming;
        if !coming {
            (self.seen, self.this_ball) = (0, false);
        }
        match if self.this_ball { (None, None) } else { (call, reads) } {
            // it takes a ball well over on the other half: that half is its now
            (Some(Call::Mine), Some((mine, _))) if takes && mine.to[0] * self.half < -Self::CROSS => self.flip(),
            (Some(Call::Yours), Some((_, theirs))) => {
                if theirs.to[0] * self.half > Self::CROSS {
                    // its partner's ball is well over on its half: once it sees the partner going, it goes the other way
                    self.seen = if moved * self.half > Self::MOVING { self.seen + 1 } else { self.seen };
                    if self.seen >= Self::NOTICE {
                        self.flip();
                    }
                } else if theirs.to[0] * -self.half > Self::WIDE {
                    self.pulled = true;
                }
            }
            _ => {}
        }
        // a partner (a person, say) that came over onto its half and keeps coming has taken it
        if !self.this_ball && (me[0] - mate[0]) * self.half < -Self::SWAPPED && moved * self.half > Self::MOVING {
            self.flip();
        }
        if self.pulled && !coming && mate[0] * -self.half < Self::BACK_IN {
            self.pulled = false;
        }
        // the team hit back and the ball goes away: back to its own half
        if self.switched() && self.shots >= Self::RESET && !coming {
            (self.half, self.shots, self.pulled, self.back) = (self.own, 0, false, Some(0));
        }
        if let Some(t) = self.back {
            // a partner that stays on its half after it went back keeps it: it takes the other one for good
            self.back = (t + 1 < Self::STAYED).then_some(t + 1);
            let heading_back = moved * self.half < -Self::MOVING;
            if self.back.is_none() && !heading_back && mate[0] * self.half > Self::ON && me[0] * self.half < mate[0] * self.half {
                self.own = -self.own;
                self.half = self.own;
            }
        }
    }

    fn flip(&mut self) {
        (self.half, self.shots, self.seen, self.pulled, self.back, self.this_ball) = (-self.half, 0, 0, false, None, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach(x: f32, z: f32) -> Reach {
        Reach { to: [x, z], ticks: 30.0, run: 2.0, in_time: true }
    }

    /// The back player (left) takes a lob over the net player (right); the net player follows across, both go back
    /// after the team's shot.
    #[test]
    fn a_lob_over_the_net_player_switches_them_and_they_go_back() {
        let (mut back, mut net) = (Switch::default(), Switch::default());
        let (mut b, mut n) = ([-2.6, 0.0, 11.0], [2.6, 0.0, 4.3]);
        back.start(b, n);
        net.start(n, b);
        let meet = reach(2.4, 11.5);
        back.tick(b, n, Some(Call::Mine), Some((meet, reach(2.6, 4.3))), true, Some(true));
        assert!(back.switched());
        // the net player sees the back player go across only after a few ticks
        net.tick(n, b, Some(Call::Yours), Some((reach(2.6, 4.3), meet)), false, Some(true));
        for k in 0..Switch::NOTICE {
            b[0] += 0.07;
            net.tick(n, b, Some(Call::Yours), Some((reach(2.6, 4.3), meet)), false, Some(true));
            assert_eq!(net.switched(), k + 1 == Switch::NOTICE);
        }
        // the team hits back: both go back to their own halves
        n[0] = -2.6;
        back.tick(b, n, None, None, false, Some(false));
        net.tick(n, b, None, None, false, Some(false));
        assert!(!back.switched() && !net.switched());
        assert_eq!((back.half(), net.half()), (-1.0, 1.0));
    }

    #[test]
    fn a_partner_that_stands_still_is_not_followed() {
        let mut s = Switch::default();
        let (me, mate) = ([2.6, 0.0, 4.3], [-2.6, 0.0, 11.0]);
        s.start(me, mate);
        for _ in 0..20 {
            s.tick(me, mate, Some(Call::Yours), Some((reach(2.6, 4.3), reach(2.4, 11.5))), false, Some(true));
        }
        assert!(!s.switched());
    }

    #[test]
    fn it_covers_the_middle_for_a_partner_pulled_wide() {
        let mut s = Switch::default();
        let (me, mut mate) = ([2.6, 0.0, 11.0], [-2.6, 0.0, 11.0]);
        s.start(me, mate);
        let normal = s.cover(me, mate, 1.0, 11.0, 0.0);
        s.tick(me, mate, Some(Call::Yours), Some((reach(2.6, 11.0), reach(-5.0, 11.0))), false, Some(true));
        assert!(s.pulled());
        let middle = s.cover(me, mate, 1.0, 11.0, 0.0);
        assert!((normal[0] - middle[0] - Switch::SHIFT).abs() < 1e-5);
        // still pulled while its partner is out there, back to its half once the partner is back in
        mate[0] = -5.0;
        s.tick(me, mate, None, None, false, Some(false));
        assert!(s.pulled());
        mate[0] = -2.6;
        s.tick(me, mate, None, None, false, Some(false));
        assert!(!s.pulled());
    }

    #[test]
    fn a_partner_that_stays_over_keeps_the_half() {
        let mut s = Switch::default();
        let (mut me, mate) = ([-2.6, 0.0, 11.0], [2.6, 0.0, 4.3]);
        s.start(me, mate);
        s.tick(me, mate, Some(Call::Mine), Some((reach(2.4, 11.5), reach(2.6, 4.3))), true, Some(true));
        me[0] = 2.4;
        // the team hits back: it goes back, but its partner (a person) stays on its half
        let stays = [-2.6, 0.0, 4.3];
        s.tick(me, stays, None, None, false, Some(false));
        assert!(!s.switched());
        for _ in 0..Switch::STAYED {
            s.tick(me, stays, None, None, false, Some(false));
        }
        assert_eq!(s.half(), 1.0);
        assert!(!s.switched(), "the half it keeps is its own now");
    }
}
