//! The ball's spin as drawn: the ball model (`ball1.mdl`) turns as it flies, as the original's.
//!
//! The match already keeps the drawn ball's rotation: `Flight::model` (`hst_sim::ball::spin_model`), set to the
//! shot's spin frame when the ball is struck and turned every ball step by the ball's spin about that frame's side
//! axis, so topspin, slice, flat, lob and smash each turn their own way and rate, and a bounce's spin change shows.
//! This only reads it: the drawn ball takes that rotation, blended between ticks like its position (`draw`). Nothing
//! here writes match state.

use bevy::prelude::*;

use super::{BallView, Game};

pub fn plugin(app: &mut App) {
    app.init_resource::<LastTurn>().add_systems(FixedPreUpdate, remember).add_systems(Update, turn.after(super::draw));
}

/// The ball rotation before the latest match tick (as `Game::prev_ball` is its position), blended from by `turn`.
#[derive(Resource, Default)]
struct LastTurn(Option<[[f32; 4]; 4]>);

/// Before each tick, keep the ball's rotation as it stands.
fn remember(g: Option<Res<Game>>, mut last: ResMut<LastTurn>) {
    last.0 = g.map(|g| g.flight.model);
}

/// A ball model matrix's rotation (its first three rows, game space, row vectors) as a turn. The rows are always
/// right-handed (the shot's spin frame is built side = up × ahead, and every spin step rebuilds it that way); rows
/// that are not a rotation draw unturned.
fn rotation(model: &[[f32; 4]; 4]) -> Quat {
    let [x, y, z] = [0, 1, 2].map(|r| Vec3::new(model[r][0], model[r][1], model[r][2]));
    let m = Mat3::from_cols(x, y, z);
    if !m.is_finite() || m.determinant() < 0.5 {
        return Quat::IDENTITY;
    }
    Quat::from_mat3(&m).normalize()
}

/// Turn the drawn ball by the match's ball rotation, blended from the last tick's to this one's.
fn turn(g: Option<Res<Game>>, last: Res<LastTurn>, time: Res<Time<Fixed>>, mut balls: Query<(&BallView, &mut Transform)>) {
    let Some(g) = g else { return };
    let cur = g.flight.model;
    let q = rotation(&last.0.unwrap_or(cur)).slerp(rotation(&cur), time.overstep_fraction());
    for (v, mut t) in &mut balls {
        // the ball, not its shadow (ball_shadow places that)
        if !v.0 {
            t.rotation = q;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hst_sim::ball::spin_model;

    const IDENTITY: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

    /// A model turned by `spin_model` draws turned the same way: each model row is where the ball's local axis goes.
    #[test]
    fn drawn_ball_follows_the_match_rotation() {
        // a spin frame whose forward row is the world z: the ball turns about its side (x) axis
        let mut m = IDENTITY;
        for _ in 0..7 {
            m = spin_model(&m, &IDENTITY, 0.2, 1.0, [1.0, 2.0, 3.0]);
        }
        let q = rotation(&m);
        for (r, (local, row)) in Vec3::AXES.into_iter().zip(m).enumerate() {
            let want = Vec3::new(row[0], row[1], row[2]);
            assert!((q * local - want).length() < 1e-4, "axis {r}: {} vs {want}", q * local);
        }
        // it did turn, about x only
        assert!((q * Vec3::Y - Vec3::Y).length() > 0.5);
        assert!((q * Vec3::X - Vec3::X).length() < 1e-4);
        // no spin: unturned
        assert_eq!(rotation(&spin_model(&IDENTITY, &IDENTITY, 0.0, 1.0, [0.0; 3])), Quat::IDENTITY);
    }
}
