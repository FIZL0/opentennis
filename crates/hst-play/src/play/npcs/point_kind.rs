//! The scoreboard's point kind for a decided point (B848): 0 none, 1 service ace, 2 return winner, 3 smash, 4 counter.
//! Court 2's plane and court 1's landing mark act after a game or set won on a plain call only when it isn't 0.
//!
//! The kind reads the point's shot count, who won, whether the ball struck a player, and the scoreboard's record of
//! the last two shots (each its hitter, branch and the hitter's counter flag at contact):
//! - one shot: an ace (1) for the server;
//! - two shots: a return winner (2) for the receiver, or the server's ace (1) when the return erred;
//! - three shots lost by the last hitter: a return winner (2), still credited to that last hitter;
//! - three or more won by the last hitter (or a body hit): the latest shot's smash (3) or counter (4);
//! - four or more lost by the last hitter: the shot before's (the winning side's last) smash (3) or counter (4).
//!
//! A counter wins over a smash. A side whose player the ball struck earns nothing. A net cord landing in is never named.

use hst_sim::judge::Call;

/// One shot of the scoreboard's record: the hitter (player index), the branch (0 serve, 1 ground, 2 volley, 3 dive,
/// 4 smash; 5 none yet) and whether it was a counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Shot {
    pub hitter: usize,
    pub branch: u8,
    pub counter: bool,
}

/// The decided point as the scoreboard sees it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Decided {
    /// Shots played in the point, the serve included.
    pub shots: i32,
    /// The umpire's ball call of the point (only a net cord landing in matters).
    pub call: Call,
    /// The server's player index.
    pub server: usize,
    /// The team that won the point.
    pub winner: i32,
    /// The player the ball struck, if any.
    pub body_hit: Option<i32>,
    /// The latest shot and the one before.
    pub record: [Shot; 2],
}

/// The point kind (0 to 4) of a decided point.
pub(super) fn kind(p: &Decided) -> u8 {
    if p.call == Call::NetIn {
        return 0;
    }
    let team = |i: usize| i as i32 & 1;
    // a side whose player the ball struck earns nothing
    let credit = |i: usize| p.body_hit.is_none_or(|b| b & 1 != team(i));
    let [latest, before] = p.record;
    let error = p.body_hit.is_none() && team(latest.hitter) != p.winner;
    let finish = |s: Shot| match () {
        _ if !credit(s.hitter) => 0,
        _ if s.counter => 4,
        _ if s.branch == 4 => 3,
        _ => 0,
    };
    match (p.shots, error) {
        (1, _) | (2, true) => if credit(p.server) { 1 } else { 0 },
        (2, false) | (3, true) => if credit(latest.hitter) { 2 } else { 0 },
        (3.., false) => finish(latest),
        (4.., true) => finish(before),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(hitter: usize, branch: u8, counter: bool) -> Shot {
        Shot { hitter, branch, counter }
    }

    /// A point of `shots` won by `winner`, with the record `latest`, `before`, server 0.
    fn p(shots: i32, winner: i32, latest: Shot, before: Shot) -> Decided {
        Decided { shots, call: Call::In, server: 0, winner, body_hit: None, record: [latest, before] }
    }

    const NONE: Shot = Shot { hitter: 0, branch: 5, counter: false };

    #[test]
    fn aces_and_returns() {
        // an ace, and a double fault: kind 1 whoever won
        assert_eq!(kind(&p(1, 0, shot(0, 0, false), NONE)), 1);
        assert_eq!(kind(&p(1, 1, shot(0, 0, false), NONE)), 1);
        // a return winner, and a return error (the server's ace)
        assert_eq!(kind(&p(2, 1, shot(1, 1, false), shot(0, 0, false))), 2);
        assert_eq!(kind(&p(2, 0, shot(1, 1, false), shot(0, 0, false))), 1);
        // three shots, the last hitter (the server) erring out: still a return winner (the capture's out call)
        assert_eq!(kind(&p(3, 1, shot(0, 1, false), shot(1, 1, false))), 2);
        // three shots won by a plain ground stroke: nothing
        assert_eq!(kind(&p(3, 0, shot(0, 1, false), shot(1, 1, false))), 0);
    }

    #[test]
    fn smashes_and_counters() {
        // a winning smash late in a rally (the capture: 5 to 13 shots)
        assert_eq!(kind(&p(9, 0, shot(0, 4, false), shot(1, 1, false))), 3);
        // a winning counter, and a counter smash: the counter wins
        assert_eq!(kind(&p(5, 0, shot(0, 1, true), shot(1, 1, false))), 4);
        assert_eq!(kind(&p(5, 0, shot(0, 4, true), shot(1, 1, false))), 4);
        // the capture's kind 4: four shots, the latest a plain volley that went out, the shot before a counter
        assert_eq!(kind(&p(4, 1, shot(0, 2, false), shot(1, 1, true))), 4);
        // the same with no counter before it: nothing; a smash before it: kind 3
        assert_eq!(kind(&p(4, 1, shot(0, 2, false), shot(1, 1, false))), 0);
        assert_eq!(kind(&p(4, 1, shot(0, 2, false), shot(1, 4, false))), 3);
    }

    #[test]
    fn body_hits_and_net_cords() {
        let struck = |body| Decided { body_hit: Some(body), ..p(5, 1, shot(0, 4, false), shot(1, 1, false)) };
        // a smash into the opponent: a winner, credited (the struck player is on the other team)
        assert_eq!(kind(&struck(1)), 3);
        assert_eq!(kind(&struck(3)), 3);
        // the smasher's own team struck: nothing
        assert_eq!(kind(&struck(2)), 0);
        // an ace into the server's own partner earns nothing
        let ace = Decided { body_hit: Some(2), ..p(1, 1, shot(0, 0, false), NONE) };
        assert_eq!(kind(&ace), 0);
        // a net cord landing in is never named
        let cord = Decided { call: Call::NetIn, ..p(1, 0, shot(0, 0, false), NONE) };
        assert_eq!(kind(&cord), 0);
    }
}
