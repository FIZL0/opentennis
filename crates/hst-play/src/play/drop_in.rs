//! F75 (ours): drop-in players in local matches. Over the pause menu's controller assignment (`main_menu/pause.rs`) a
//! free controller takes a computer player's seat, or a person hands theirs back to the computer; the change waits
//! here ([`DropIn`]) and takes effect at the next point's set-up, so the point in play is untouched: the tick after
//! the set-up is the first one the new seats play (the same moment an online seat goes to a bot, `recover`). On the
//! match-end screen a free controller's Start joins the next match the same way, a seated one's (not 1P's) hands its
//! seat back (`match_stats::next`). The seats the match ends with go back to the front-end ([`take_next`]), so a
//! Rematch, New Match or a Gauntlet's next rung is played by them.
//!
//! With nobody joining nothing here touches the match: [`DropIn`] stays empty and the seats stay as the match started.

use super::controls::{PadSlots, Seat};
use super::{Game, Pads};
use bevy::prelude::*;
use std::sync::Mutex;

/// Who plays seats 1P..4P: the people's seats, each seat's gamepad (`PadSlots`) and what drives it as `--pads` names
/// it (the keyboard, or a pad by its place in the sorted pad list; none: the computer's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seating {
    pub humans: [bool; 4],
    pub pads: [Option<Entity>; 4],
    pub seats: [Option<Seat>; 4],
}

impl Seating {
    /// The match's seats now: who is human (`Pads::seats`) and the controllers holding the seats.
    pub fn of(pads: &Pads, slots: &PadSlots) -> Self {
        let humans = pads.seats.unwrap_or_else(|| std::array::from_fn(|s| s == 0 || pads.connected > s));
        let keys = slots.keys();
        let seats = slots.1.unwrap_or_else(|| std::array::from_fn(|s| if keys == Some(s) { Some(Seat::Keys) } else { None }));
        Seating { humans, pads: slots.0, seats }
    }

    /// Seat `s` to the computer: no person, no controller.
    pub fn to_computer(&mut self, s: usize) {
        (self.humans[s], self.pads[s], self.seats[s]) = (false, None, None);
    }

    /// Gamepad `e` (place `n` in the sorted pad list) takes seat `s`, leaving any other it held.
    pub fn to_pad(&mut self, s: usize, e: Entity, n: usize) {
        for k in 0..4 {
            if self.pads[k] == Some(e) {
                (self.pads[k], self.seats[k]) = (None, None);
            }
        }
        (self.humans[s], self.pads[s], self.seats[s]) = (true, Some(e), Some(Seat::Pad(n)));
    }
}

/// A seat change waiting for the next point's set-up.
#[derive(Resource, Default)]
pub struct DropIn {
    pending: Option<Seating>,
}

impl DropIn {
    /// The seats from the next point on (the match-end front-end follows them too).
    pub fn ask(&mut self, s: Seating) {
        self.pending = Some(s);
        *NEXT.lock().unwrap() = Some(s);
    }

    pub fn pending(&self) -> Option<Seating> {
        self.pending
    }
}

/// The seats the next match is played by, when a drop-in changed them during this one (or on its end screen).
static NEXT: Mutex<Option<Seating>> = Mutex::new(None);

/// The seats a drop-in left for the next match, taken once (the front-end's seats follow them).
pub fn take_next() -> Option<Seating> {
    NEXT.lock().unwrap().take()
}

/// The seats for the next match, without taking them.
pub fn peek_next() -> Option<Seating> {
    *NEXT.lock().unwrap()
}

/// The end screen's change, for the next match only (the match itself is over).
pub fn set_next(s: Seating) {
    *NEXT.lock().unwrap() = Some(s);
}

pub fn plugin(app: &mut App) {
    app.init_resource::<DropIn>()
        .add_systems(Startup, forget)
        .add_systems(FixedUpdate, apply.after(super::play_sounds).before(super::instant_replay::run));
}

/// A match starts on its own seats: nothing from an earlier one carries over.
fn forget() {
    NEXT.lock().unwrap().take();
}

/// End of a tick that set up a new point (outside an instant replay): a waiting change takes its seats.
pub(super) fn apply(w: &mut World) {
    let Some(g) = w.get_resource::<Game>() else { return };
    let i = &g.instant;
    if !i.set_up || i.replaying || i.pending {
        return;
    }
    let Some(s) = w.get_resource_mut::<DropIn>().and_then(|mut d| d.pending.take()) else { return };
    info!("drop-in: from this point people play seats {:?}", s.humans);
    if let Some(mut slots) = w.get_resource_mut::<PadSlots>() {
        (slots.0, slots.1) = (s.pads, Some(s.seats));
    }
    let Some(mut pads) = w.get_resource_mut::<Pads>() else { return };
    pads.seats = Some(s.humans);
    let pads = pads.clone();
    let mut g = w.resource_mut::<Game>();
    let n = g.players.len();
    g.humans = (0..n).map(|k| pads.slot_of(k, n).is_some()).collect();
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::{DropIn, Seating};
    use crate::{Args, GameSpace};

    const ISO: &str = hst_data::fixture::ISO_PATH;

    /// A singles bot match (chars 6, 1, court 0) as `smash_marker`'s tests set one up, with the drop-in's step.
    fn bot_match() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()));
        app.init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>().init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>();
        app.init_asset::<crate::gs::GsMaterial>();
        app.insert_resource(Args { iso: ISO.into(), archives: vec![], shot: None, shot_at: 0.5, radius: None, ball: false, court: 0, stage: None, play: true, singles: true, chars: vec![6, 1], outfits: vec![], viewer: None, sound: None, music: false, umpire: 4, sets: 1, games: 6, pads: None });
        app.insert_resource(Pads { seats: Some([false; 4]), autoplay: false, ..default() });
        app.init_resource::<tick_input::TickPads>();
        app.init_resource::<instant_replay::Recorder>();
        app.init_resource::<controls::PadSlots>();
        app.init_resource::<DropIn>().init_resource::<SetUps>();
        app.world_mut().spawn((GameSpace, Transform::default(), Visibility::default()));
        app.add_plugins((cutaway::plugin, bodyhit::plugin, surprise::plugin, reaction_voices::plugin, match_stats::plugin, panel::plugin, popups::plugin, npcs::plugin, weather::plugin, heard::plugin));
        app.add_systems(PostStartup, setup);
        app.add_systems(FixedUpdate, (remember, effects::tick, tick_input::systems(), control, simulate, start_effects, age_balloons, motions, character::tick, played_out, held_ball, count, super::apply, instant_replay::run).chain());
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        app.world_mut().run_schedule(PostStartup);
        app
    }

    /// Point set-ups so far.
    #[derive(Resource, Default)]
    struct SetUps(u32);

    fn count(g: Res<Game>, mut n: ResMut<SetUps>) {
        n.0 += g.instant.set_up as u32;
    }

    /// Ticks until a point is set up (the tick after it plays the next point), at most `max`; the ticks it took.
    fn to_next_point(app: &mut App, stick: Vec2, max: usize) -> Option<usize> {
        let points = |app: &App| app.world().resource::<SetUps>().0;
        let start = points(app);
        for t in 0..max {
            app.world_mut().resource_mut::<Pads>().slots[1].stick = stick;
            app.world_mut().run_schedule(FixedUpdate);
            if points(app) != start {
                return Some(t);
            }
        }
        None
    }

    /// F75: computer seat 2P (player 1) taken by a controller mid-point: the point plays on with the computer, the
    /// next point's set-up makes it a person's (`bots[1]` false: `humans[1]`), read from the joined pad; handed back,
    /// the computer plays it again from the point after.
    #[test]
    fn computer_seat_to_a_person_and_back_at_point_start() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = bot_match();
        let stick = Vec2::new(0.75, 0.0);
        // mid-point: a pad joins 2P
        for _ in 0..200 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let pad = app.world_mut().spawn_empty().id();
        let mut s = Seating::of(app.world().resource::<Pads>(), app.world().resource::<controls::PadSlots>());
        assert_eq!(s.humans, [false; 4]);
        s.to_pad(1, pad, 0);
        app.world_mut().resource_mut::<DropIn>().ask(s);
        // the point in play stays the computer's
        for _ in 0..30 {
            app.world_mut().resource_mut::<Pads>().slots[1].stick = stick;
            app.world_mut().run_schedule(FixedUpdate);
            let g = app.world().resource::<Game>();
            assert!(!g.humans[1]);
            assert!(app.world().resource::<DropIn>().pending().is_some());
        }
        to_next_point(&mut app, stick, 60 * 60 * 3).expect("the point ends");
        assert!(app.world().resource::<DropIn>().pending().is_none());
        assert_eq!(app.world().resource::<Pads>().seats, Some([false, true, false, false]));
        assert_eq!(app.world().resource::<controls::PadSlots>().0[1], Some(pad));
        assert_eq!(app.world().resource::<Pads>().slot_of(1, 2), Some(1));
        // the new point's first tick reads seat 2P's pad: its stick is player 1's aim
        app.world_mut().resource_mut::<Pads>().slots[1].stick = stick;
        app.world_mut().run_schedule(FixedUpdate);
        let g = app.world().resource::<Game>();
        assert_eq!(g.humans, [false, true]);
        assert!((g.players[1].aim - stick).length() < 0.02, "aim {:?}", g.players[1].aim);
        // handed back: the computer from the next point on
        let mut s = Seating::of(app.world().resource::<Pads>(), app.world().resource::<controls::PadSlots>());
        s.to_computer(1);
        app.world_mut().resource_mut::<DropIn>().ask(s);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<Game>().humans, [false, true]);
        to_next_point(&mut app, Vec2::ZERO, 60 * 60 * 3).expect("the point ends");
        assert_eq!(app.world().resource::<Pads>().seats, Some([false; 4]));
        assert_eq!(app.world().resource::<controls::PadSlots>().0[1], None);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<Game>().humans, [false, false]);
        // and the match plays on with two computers
        to_next_point(&mut app, Vec2::ZERO, 60 * 60 * 3).expect("the bots play the next point");
        assert_eq!(super::take_next().map(|s| s.humans), Some([false; 4]));
    }

    /// B949: a seat changing hands mid-point (the pause menu's Controllers apply it on resume): a person takes the
    /// computer's 2P mid-rally and plays on from the next tick; handed back mid-rally, the computer picks the point up
    /// where it stands and the match goes on scoring points.
    #[test]
    fn a_seat_changes_hands_mid_point() {
        if !hst_data::fixture::has_iso() {
            return;
        }
        let mut app = bot_match();
        for _ in 0..200 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let pad = app.world_mut().spawn_empty().id();
        app.world_mut().resource_mut::<Pads>().seats = Some([false, true, false, false]);
        app.world_mut().resource_mut::<controls::PadSlots>().0[1] = Some(pad);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<Game>().humans, [false, true]);
        for _ in 0..40 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        app.world_mut().resource_mut::<Pads>().seats = Some([false; 4]);
        app.world_mut().resource_mut::<controls::PadSlots>().0[1] = None;
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<Game>().humans, [false, false]);
        for _ in 0..3 {
            to_next_point(&mut app, Vec2::ZERO, 60 * 60 * 3).expect("the computers play the points on");
        }
    }
}
