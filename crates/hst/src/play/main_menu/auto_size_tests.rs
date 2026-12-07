use super::super::Settings;

/// B976a: on a desktop, Auto's size is 100% at any height, a 4K fullscreen included.
#[test]
fn menu_size_auto_is_full_on_desktop() {
    let auto = Settings::default();
    let k = |h: f32| auto.menu_scale_on(h, false);
    assert_eq!((k(480.0), k(1080.0), k(1440.0), k(2160.0)), (1.0, 1.0, 1.0, 1.0));
}

/// B969: resizing the window puts Auto's size for the new window in force (`widescreen::MENU_SCALE`, through the
/// menus' own layout system `fit_grid`) on the next frame.
#[test]
fn menu_size_follows_a_resize() {
    use super::super::Menu;
    use crate::play::widescreen::{MENU_SCALE, menu_scale};
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, WindowResized};
    use std::sync::atomic::Ordering::Relaxed;

    let mut app = App::new();
    app.add_message::<WindowResized>().init_resource::<Menu>().add_systems(Update, super::super::fit_grid);
    let win = app.world_mut().spawn((Window { resolution: (3840, 2160).into(), ..default() }, PrimaryWindow)).id();
    MENU_SCALE.store(0.5f32.to_bits(), Relaxed);
    app.world_mut().write_message(WindowResized { window: win, width: 3840.0, height: 2160.0 });
    app.update();
    assert_eq!(menu_scale(), 1.0);
}
