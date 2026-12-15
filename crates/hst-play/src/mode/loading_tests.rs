//! The loading screen's time cap.
use super::*;

/// A loading screen whose new mode is drawn, with a pipeline that never finishes compiling, in a world of its own.
fn stuck() -> World {
    let mut world = World::new();
    let compiling = Compiling::default();
    compiling.0.store(1, Ordering::Relaxed);
    world.insert_resource(compiling);
    world.spawn(Loading { built: true, ..default() });
    world
}

fn up(world: &mut World) -> bool {
    world.query::<&Loading>().iter(world).next().is_some()
}

/// B1046: a pipeline still compiling holds the screen past its first frames.
#[test]
fn a_compiling_pipeline_holds_the_loading_screen() {
    let mut world = stuck();
    for _ in 0..20 {
        loaded(&mut world);
    }
    assert!(up(&mut world));
}

/// B1046: on a 7 fps device the 600-frame cap was 90 s; the screen goes down after 10 s of real time however few
/// frames that was (the first frame's time moved back 10 s instead of sleeping).
#[test]
fn the_loading_screen_comes_down_after_ten_seconds() {
    let mut world = stuck();
    loaded(&mut world);
    for mut l in world.query::<&mut Loading>().iter_mut(&mut world) {
        let since = l.since.unwrap();
        l.since = since.checked_sub(std::time::Duration::from_millis(10_100));
    }
    loaded(&mut world);
    assert!(!up(&mut world), "still up after 10 s and 2 frames");
}
