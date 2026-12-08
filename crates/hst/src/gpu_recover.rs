//! B1002: losing the graphics device (a driver reset, or the GPU out of memory) recovers instead of quitting: the
//! device and the window's surface are made again and the graphics drop to a lighter preset for the session.
//! `HST_LOSE_DEVICE=5` (or `5,20`, seconds since start) destroys the device on purpose, to test it on any machine.

use std::time::Duration;

use bevy::app::AppExit;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::error_handler::{ErrorType, RenderError, RenderErrorHandler, RenderErrorPolicy};
use bevy::render::renderer::RenderDevice;
use bevy::render::settings::{RenderCreation, WgpuSettings};
use bevy::render::view::{ExtractedWindow, SurfaceData};
use hst_base::graphics::{Graphics, SCALES, msaa_name};

pub fn plugin(app: &mut App) {
    // in the base app, so they outlast the mode switch a recovery makes (`back_to_menu`)
    app.insert_resource(RenderErrorHandler(on_render_error))
        .init_resource::<Recoveries>()
        .init_resource::<Cap>()
        .add_systems(First, hold_cap)
        .add_systems(Last, hold_cap);
    if let Some(at) = std::env::var("HST_LOSE_DEVICE").ok().map(|v| lose_at(&v)).filter(|v| !v.is_empty()) {
        app.insert_resource(LoseDeviceAt(at)).add_systems(Update, lose_device);
    }
}

/// `HST_LOSE_DEVICE`'s seconds, in order.
fn lose_at(v: &str) -> Vec<f32> {
    let mut at: Vec<f32> = v.split(',').filter_map(|s| s.trim().parse().ok()).filter(|s: &f32| s.is_finite()).collect();
    at.sort_by(f32::total_cmp);
    at
}

#[derive(Resource)]
struct LoseDeviceAt(Vec<f32>);

/// The test hook: destroys the device at each listed time. wgpu reports a destroyed device as lost on the next poll
/// (a real loss, such as running out of memory, reports it at once), so the hook polls every frame.
fn lose_device(time: Res<Time<Real>>, mut at: ResMut<LoseDeviceAt>, device: Option<Res<RenderDevice>>) {
    let Some(device) = device else { return };
    if at.0.first().is_some_and(|&next| time.elapsed_secs() >= next) {
        at.0.remove(0);
        warn!("HST_LOSE_DEVICE: destroying the graphics device at {:.1} s", time.elapsed_secs());
        device.wgpu_device().destroy();
    }
    let _ = device.wgpu_device().poll(bevy::render::render_resource::PollType::Poll);
}

/// The renderer's settings at start, to make the device again with (`main.rs`).
#[derive(Resource, Clone)]
pub struct RenderSettings(pub WgpuSettings);

/// When the device was last made again, and how often in a row.
#[derive(Resource, Default)]
struct Recoveries {
    times: Vec<Instant>,
}

/// The lightest graphics a recovery dropped to, for the rest of the session: the menu and a match put the saved
/// settings back as they start (and Settings applies them live), so they're held under it each frame.
#[derive(Resource, Default)]
struct Cap(Option<Graphics>);

fn hold_cap(cap: Res<Cap>, g: Option<ResMut<Graphics>>) {
    let (Some(c), Some(mut g)) = (cap.0, g) else { return };
    let held = capped(*g, c);
    if held != *g {
        *g = held;
    }
}

/// `g` with no more scale or MSAA than the cap `c`, and the PS2-resolution mode off.
fn capped(g: Graphics, c: Graphics) -> Graphics {
    Graphics { scale: g.scale.min(c.scale), msaa: g.msaa.min(c.msaa), original: false, ..g }
}

/// More recoveries than this within `BURST` quit instead: the device keeps dying, and a screen that flashes black
/// over and over is worse than an exit.
const MAX_IN_BURST: usize = 3;
const BURST: Duration = Duration::from_secs(60);

/// Bevy's render error handler: a lost device or the GPU out of memory makes the device and surface again with
/// lighter graphics; any other render error (a bug of ours) quits, as Bevy's default does.
fn on_render_error(error: &RenderError, main: &mut World, render: &mut World) -> RenderErrorPolicy {
    let recoverable = matches!(error.ty, ErrorType::DeviceLost | ErrorType::OutOfMemory);
    let settings = main.get_resource::<RenderSettings>().map(|s| s.0.clone());
    let now = Instant::now();
    let burst = {
        let mut r = main.get_resource_or_insert_with(Recoveries::default);
        r.times.retain(|&t| now.duration_since(t) < BURST);
        r.times.len()
    };
    let Some(settings) = settings.filter(|_| recoverable && burst < MAX_IN_BURST) else {
        if recoverable {
            error!("graphics device lost {} times within {} s: quitting", burst + 1, BURST.as_secs());
        } else {
            error!("Quitting the application due to {:?} RenderError", error.ty);
        }
        main.write_message(AppExit::error());
        return RenderErrorPolicy::StopRendering;
    };
    main.resource_mut::<Recoveries>().times.push(now);
    let what = match error.ty {
        ErrorType::DeviceLost => "graphics device lost",
        _ => "graphics out of memory",
    };
    let cap = main.get_resource::<Cap>().and_then(|c| c.0);
    if let Some(was) = main.get_resource::<Graphics>().copied() {
        let g = lighter(cap.map_or(was, |c| capped(was, c)));
        main.insert_resource(g);
        main.insert_resource(Cap(Some(g)));
        error!(
            "{what}: making the device again with lighter graphics: {}% → {}% scale, MSAA {} → {} (this session only)",
            was.scale,
            g.scale,
            msaa_name(was.msaa),
            msaa_name(g.msaa)
        );
    } else {
        error!("{what}: making the device again");
    }
    drop_surfaces(render);
    back_to_menu(main);
    RenderErrorPolicy::Recover(RenderCreation::Automatic(Box::new(settings)))
}

/// The game's textures and meshes keep no copy on the CPU once uploaded (`RenderAssetUsages::RENDER_WORLD`), so a
/// new device can't be handed them again: the running mode (the menu, a match) is left for a fresh main menu, which
/// loads its court and pictures from the disc anew.
fn back_to_menu(main: &mut World) {
    if !main.contains_resource::<crate::mode::Next>() {
        warn!("no mode to leave after the device loss: textures uploaded before it stay blank");
        return;
    }
    crate::play::glyph_sheet::forget();
    let args = main.get_resource::<crate::Args>().map(|a| crate::Args { play: false, ..a.clone() });
    main.insert_resource(crate::mode::Next(Some(crate::mode::Mode::new(move |app| {
        if let Some(args) = args {
            app.insert_resource(args);
        }
        crate::menu_mode(app);
    }))));
}

/// The window surfaces belong to the lost device's instance: drop them (and the frame's swapchain texture holding
/// their semaphores) so the new device makes its own, instead of configuring a dead one.
fn drop_surfaces(render: &mut World) {
    let windows: Vec<Entity> = render.query_filtered::<Entity, With<ExtractedWindow>>().iter(render).collect();
    for e in windows {
        let mut entity = render.entity_mut(e);
        if let Some(mut w) = entity.get_mut::<ExtractedWindow>() {
            w.swap_chain_texture_view = None;
            w.swap_chain_texture = None;
        }
        entity.remove::<SurfaceData>();
    }
}

/// One step lighter for a device that just gave out: MSAA off and the render scale a step down (67 %, then 50 %,
/// then each smaller step to the lowest); the PS2-resolution mode off (at most 67 %). Shadows and the rest stay.
pub fn lighter(g: Graphics) -> Graphics {
    let from = if g.original { 100 } else { g.scale };
    let scale = match from {
        s if s > 67 => 67,
        s if s > 50 => 50,
        s => SCALES.into_iter().rev().find(|&x| x < s).unwrap_or(SCALES[0]),
    };
    Graphics { msaa: 1, scale, original: false, ..g }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lighter_drops_msaa_and_steps_the_scale_down() {
        let g = lighter(Graphics::HIGH);
        assert_eq!((g.msaa, g.scale, g.shadows), (1, 67, Graphics::HIGH.shadows));
        assert_eq!(lighter(g).scale, 50);
        assert_eq!(lighter(lighter(g)).scale, 33);
        assert_eq!(lighter(Graphics { scale: 25, ..g }).scale, 25);
        let ps2 = lighter(Graphics { original: true, scale: 100, ..Graphics::HIGH });
        assert_eq!((ps2.original, ps2.scale), (false, 67));
        assert_eq!(lighter(Graphics::PHONE).scale, 50);
    }

    #[test]
    fn the_cap_holds_saved_settings_down() {
        let cap = lighter(Graphics::HIGH);
        let g = capped(Graphics { original: true, ..Graphics::HIGH }, cap);
        assert_eq!((g.scale, g.msaa, g.original), (cap.scale, 1, false));
        let small = Graphics { scale: 33, ..cap };
        assert_eq!(capped(small, cap), small);
    }

    #[test]
    fn lose_at_reads_sorted_seconds() {
        assert_eq!(lose_at("20, 5,x"), vec![5.0, 20.0]);
        assert!(lose_at("").is_empty());
    }
}
