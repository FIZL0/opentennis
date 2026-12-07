use super::super::Settings;

/// B969: on a desktop, Auto's size changes continuously with the view's height: no step anywhere (the old one at
/// 1440 px), never growing as the window grows, 100% on a 1080p screen, 80% on a very tall one.
#[test]
fn menu_size_auto_is_continuous() {
    let auto = Settings::default();
    let k = |h: f32| auto.menu_scale_on(h, false);
    assert_eq!((k(480.0), k(1080.0), k(2160.0)), (1.0, 1.0, 0.8));
    let mut last = k(400.0);
    let mut h = 400.0;
    while h < 3000.0 {
        h += 1.0;
        let now = k(h);
        assert!(now <= last && last - now < 0.001, "jump of {} at {h} px", last - now);
        last = now;
    }
    // the old step's two sides meet
    assert!((k(1440.0) - k(1441.0)).abs() < 0.001);
}

/// B969: resizing the window puts Auto's size for the new window in force (`widescreen::MENU_SCALE`) that frame;
/// with no resize the system leaves it alone.
#[test]
fn menu_size_follows_a_resize() {
    use super::super::Menu;
    use crate::play::widescreen::{MENU_SCALE, menu_scale};
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, WindowResized};
    use std::sync::atomic::Ordering::Relaxed;

    let mut app = App::new();
    app.add_message::<WindowResized>().init_resource::<Menu>().add_systems(Update, super::refit_on_resize);
    // a tall desktop window: Auto between 80% and 100%
    let win = app.world_mut().spawn((Window { resolution: (2400, 1500).into(), ..default() }, PrimaryWindow)).id();
    let sentinel = 0.5f32;
    MENU_SCALE.store(sentinel.to_bits(), Relaxed);
    app.update();
    assert_eq!(menu_scale(), sentinel, "no resize, no re-apply");
    app.world_mut().write_message(WindowResized { window: win, width: 2400.0, height: 1500.0 });
    app.update();
    let k = menu_scale();
    assert!(k > 0.8 && k < 1.0, "{k}");
    // shrink it: back to 100%
    app.world_mut().get_mut::<Window>(win).unwrap().resolution = (1280, 720).into();
    app.world_mut().write_message(WindowResized { window: win, width: 1280.0, height: 720.0 });
    app.update();
    assert_eq!(menu_scale(), 1.0);
}
