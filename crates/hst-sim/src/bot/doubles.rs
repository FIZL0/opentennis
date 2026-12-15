//! Doubles: who a human-like computer player is in the point, and where that puts it until the serve is returned.
//!
//! Each point of doubles starts from a formation: the server behind its baseline, the server's partner at the net
//! on the other half, the receiver behind its baseline cross-court from the server, and the receiver's partner up
//! by the service line on the other half. Only the receiver sets up for the serve and plays it; the two partners
//! hold their places until the return is hit. A bot teammate of a person follows the same rules.

use crate::ball::V3;

/// Who a player is this point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Server,
    ServerPartner,
    Receiver,
    ReceiverPartner,
}

/// What a doubles player knows of the point besides its `View` and `Around`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Doubles {
    pub role: Role,
    /// The server and the bot's partner on the court (game x, y, z).
    pub server: V3,
    pub partner: V3,
}

/// Each role's spot at the serve's contact, in `Role` order, as the stock computer players stand (median over a
/// headless doubles match, journal `2026-12-09-f112-bot-playstyles`): seen with the serving team at −z and the server
/// on the +x half; metres.
const FORMATION: [[f32; 2]; 4] = [[2.73, -12.25], [-2.74, -3.2], [-3.0, 12.25], [2.74, 5.2]];

impl Role {
    /// Player `me`'s role with `server` serving to `receiver` (players `i` and `i ^ 2` are partners).
    pub fn of(me: usize, server: usize, receiver: usize) -> Role {
        match me {
            _ if me == server => Role::Server,
            _ if me == receiver => Role::Receiver,
            _ if me == server ^ 2 => Role::ServerPartner,
            _ => Role::ReceiverPartner,
        }
    }

    /// Whether it is one of the partners, who leave the serve and its return to the other two.
    pub fn partner(self) -> bool {
        matches!(self, Role::ServerPartner | Role::ReceiverPartner)
    }

    /// Its formation spot (game x, z) with the server at `server` (game x, z).
    pub fn formation(self, server: [f32; 2]) -> [f32; 2] {
        let fz = if server[1] < 0.0 { 1.0 } else { -1.0 };
        let fx = if server[0] * fz >= 0.0 { fz } else { -fz };
        let at = FORMATION[self as usize];
        [at[0] * fx, at[1] * fz]
    }
}

/// Follows a point's serve until it is returned: until then a partner holds its formation spot and leaves the ball
/// to the one it is meant for.
#[derive(Clone, Copy, Debug, Default)]
pub struct ServeWatch {
    /// The serve is up or on its way and not returned yet, and the way along the court (the sign of z) it travels.
    live: bool,
    way: f32,
}

impl ServeWatch {
    /// The ball going back the other way faster than this (m/tick), from the receiving half, is the return; a serve
    /// that drops back off the net is not.
    const BACK: f32 = 0.1;

    /// Before the serve's contact, or between points: the next serve goes from the server at `server_z` (its z).
    pub fn ready(&mut self, server_z: f32) {
        *self = ServeWatch { live: true, way: if server_z < 0.0 { 1.0 } else { -1.0 } };
    }

    /// A rally tick with the ball at `ball` moving `ball_vel`: whether the serve is still unreturned.
    pub fn watch(&mut self, ball: V3, ball_vel: V3) -> bool {
        self.live &= ball[2] * self.way <= 0.0 || ball_vel[2] * self.way > -Self::BACK;
        self.live
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_follow_server_and_receiver() {
        assert_eq!([0, 1, 2, 3].map(|i| Role::of(i, 0, 1)), [Role::Server, Role::Receiver, Role::ServerPartner, Role::ReceiverPartner]);
        assert_eq!([0, 1, 2, 3].map(|i| Role::of(i, 3, 2)), [Role::ReceiverPartner, Role::ServerPartner, Role::Receiver, Role::Server]);
    }

    #[test]
    fn formation_mirrors_with_the_server() {
        // serving from −z on the +x half: as measured
        assert_eq!(Role::ServerPartner.formation([2.7, -12.0]), [-2.74, -3.2]);
        assert_eq!(Role::ReceiverPartner.formation([2.7, -12.0]), [2.74, 5.2]);
        // from +z: the receiver cross-court, the partner on the server's other half
        assert_eq!(Role::Receiver.formation([2.7, 12.0]), [-3.0, -12.25]);
        assert_eq!(Role::ServerPartner.formation([2.7, 12.0]), [-2.74, 3.2]);
    }

    #[test]
    fn the_serve_is_live_until_it_comes_back() {
        let mut w = ServeWatch::default();
        w.ready(-12.0);
        assert!(w.watch([0.0, -2.0, -12.0], [0.0, -0.1, 0.0]) && w.watch([0.0, -1.0, -6.0], [0.1, 0.0, 0.4]));
        // off the net cord, back on the server's half: still the serve
        assert!(w.watch([0.0, -0.5, -0.3], [0.0, 0.0, -0.05]));
        assert!(w.watch([0.0, -0.5, 9.0], [0.0, 0.0, 0.3]));
        assert!(!w.watch([0.0, -0.5, 9.0], [0.0, 0.0, -0.3]));
        assert!(!w.watch([0.0, -0.5, 9.0], [0.0, 0.0, 0.3]), "once returned, it stays returned");
    }
}
