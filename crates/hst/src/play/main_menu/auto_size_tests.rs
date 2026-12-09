use super::super::Settings;

/// B969 (restored by B978): on a desktop, Auto's size changes continuously with the view's height in physical px: no
/// step anywhere (the old one at 1440 px), never growing as the window grows, 100% on a 1080p screen, 80% on a 4K one.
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

/// `widescreen::MENU_SCALE` is one for the whole process: these tests take turns with it.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Runs the menus' layout system `fit_grid` on a primary window `res` physical px with OS scale `dpi`, starting
/// from a stale `widescreen::MENU_SCALE`, and returns the Menu Size it put in force (leaving `MENU_SCALE` as it was).
fn fitted(res: (u32, u32), dpi: Option<f32>) -> f32 {
    use super::super::Menu;
    use crate::play::widescreen::{MENU_SCALE, menu_scale};
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, WindowResized, WindowResolution};
    use std::sync::atomic::Ordering::Relaxed;

    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let mut app = App::new();
    app.add_message::<WindowResized>().init_resource::<Menu>().add_systems(Update, super::super::fit_grid);
    let mut resolution: WindowResolution = res.into();
    if let Some(dpi) = dpi {
        resolution = resolution.with_scale_factor_override(dpi);
    }
    let (w, h) = (resolution.width(), resolution.height());
    let win = app.world_mut().spawn((Window { resolution, ..default() }, PrimaryWindow)).id();
    let was = MENU_SCALE.swap(0.5f32.to_bits(), Relaxed);
    app.world_mut().write_message(WindowResized { window: win, width: w, height: h });
    app.update();
    let k = menu_scale();
    // other tests (the pointer's) read it too: hand it back as it was
    MENU_SCALE.store(was, Relaxed);
    k
}

/// B969: resizing the window puts Auto's size for the new window in force on the next frame: a tall window between
/// 80% and 100%, a small one back at 100%.
#[test]
fn menu_size_follows_a_resize() {
    let k = fitted((2400, 1500), None);
    assert!(k > 0.8 && k < 1.0, "{k}");
    assert_eq!(fitted((1280, 720), None), 1.0);
}

/// B978: a 4K screen at 1.6x OS scaling (2400×1350 logical) gets the same 80% as an unscaled 4K screen: Auto reads
/// the screen's physical px on a desktop.
#[test]
fn menu_size_auto_reads_physical_px() {
    assert_eq!(fitted((3840, 2160), None), 0.8);
    assert_eq!(fitted((3840, 2160), Some(1.6)), 0.8);
}
