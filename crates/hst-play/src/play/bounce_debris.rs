//! The ball's bounce effects around `start_effects`: each frame before it, the point set-up (rain, the smash burst
//! stops showing) and the body hit; after it and the footstep effects (the game runs feet, hit sparks, then this),
//! the bounce debris, which draws the smash burst's clods from the sound manager's generator.

use bevy::prelude::*;

use super::{Game, Phase};
use crate::effects::BallBounce;
use crate::weather::Weather;

pub(super) fn set_up(fx: Option<ResMut<BallBounce>>, g: Res<Game>, w: Option<Res<Weather>>) {
    let Some(mut fx) = fx else { return };
    let wet = w.is_some_and(|w| hst_sim::weather::rain(w.today().weather));
    fx.set_up(g.phase == Phase::Serve, wet, g.body_hit.is_some());
}

pub(super) fn throw(fx: Option<ResMut<BallBounce>>, mut g: ResMut<Game>, replay: Replay) {
    let Some(mut fx) = fx else { return };
    let f = &g.flight;
    let smash = g.smashed && g.build.kmh(f.ball.vel) >= 85.0;
    let ball = f.ball.pos;
    // B984: an instant replay's first bounce throws the court's own clods or blades; B990: every replay shot but the
    // wide tracking ones shrinks a smash's clods
    let Replay { camera, weather, mut feet } = replay;
    let far = !camera.is_some_and(|c| c.full_size_smash());
    let wind = weather.map_or([0.0; 4], |w| hst_sim::weather::wind(w.today().degrees, w.today().speed));
    let crand = feet.as_mut().map_or_else(Default::default, |f| *f.crand());
    fx.replay(g.instant.replaying, far, wind, crand);
    let mt = &mut g.rng.sound;
    fx.debris(ball, smash, &mut || mt.next());
    if let Some(f) = feet.as_mut() {
        *f.crand() = fx.crand();
    }
}

/// B984: what the bounce debris reads of an instant replay: its camera, the weather's wind and the dive debris' C
/// library `rand()`.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Replay<'w> {
    camera: Option<Res<'w, super::replay_camera::ReplayCamera>>,
    weather: Option<Res<'w, Weather>>,
    feet: Option<ResMut<'w, super::foot_fx::FootFx>>,
}
