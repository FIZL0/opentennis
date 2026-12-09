//! `HST_FPS=1` (P31): what a stalled frame spent its time on, one line per stall into the log. The game side: its
//! update, the gap to the next frame (extract, window events, present back-pressure), disc bytes read and entities
//! spawned. The render side, per render frame: asset upload (`PrepareAssets`), specialisation, the swapchain
//! acquire, queue and prepare, the pipeline queue, graph + encode + submit; with the textures and meshes uploaded
//! and the pipelines finished that frame. Pipeline compiles run on the async pool off the render thread (not on
//! macOS or the web), so a compile shows as `ready +N`, not as render time, unless it holds a lock the frame needs
//! or a system waits on one (P146: the upscaling blit for a new view, now compiled alone, ahead of the queue).

use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{CachedPipelineState, PipelineCache};
use bevy::render::{Render, RenderApp, RenderSystems as R};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

/// `eprintln!` for the `HST_FPS` log: on the web (no stderr there) the browser's console (B453: `?fps` in the URL).
#[macro_export]
macro_rules! diag {
    ($($t:tt)*) => {{
        #[cfg(target_arch = "wasm32")]
        bevy::log::info!($($t)*);
        #[cfg(not(target_arch = "wasm32"))]
        eprintln!($($t)*);
    }};
}
pub use crate::diag;

/// B1041: the game's own memory and what the whole system has left, in MB: (RssAnon, RssFile, MemAvailable) from
/// /proc (Linux, Android). GPU buffers on a shared-memory GPU (Mali) aren't in the process's RSS; MemAvailable counts
/// them, with everything else running.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub fn memory() -> (u64, u64, u64) {
    let kb = |file: &str, key: &str| std::fs::read_to_string(file).ok().map_or(0, |s| proc_kb(&s, key));
    (kb("/proc/self/status", "RssAnon:") / 1024, kb("/proc/self/status", "RssFile:") / 1024, kb("/proc/meminfo", "MemAvailable:") / 1024)
}

/// A `/proc` text's `key` line's number (kB there); 0 when it has none.
pub fn proc_kb(text: &str, key: &str) -> u64 {
    text.lines().find_map(|l| l.strip_prefix(key)?.split_whitespace().next()?.parse().ok()).unwrap_or(0)
}

/// A frame or a stage of one this long counts as a stall (ms).
const STALL: f32 = 50.0;

pub fn plugin(app: &mut App) {
    app.add_systems(First, game_start).add_systems(Last, game_end);
    use bevy::app::{RunFixedMainLoop, RunFixedMainLoopSystems as F};
    app.add_systems(RunFixedMainLoop, (ticks_start.in_set(F::BeforeFixedMainLoop), ticks_end.in_set(F::AfterFixedMainLoop)));
    let Some(r) = app.get_sub_app_mut(RenderApp) else { return };
    use bevy::render::view::prepare_windows;
    use bevy::render::renderer::{RenderGraph, RenderGraphSystems as G};
    // the marks touch no ECS data, so Bevy 0.20's weak set ordering would let them drift: each is pinned (P143)
    r.init_resource::<Uploaded>().add_systems(RenderGraph, mark::<5>.in_set(G::Begin).before(G::Render)).add_systems(
        Render,
        (
            mark::<0>.in_set(R::ExtractCommands).before(R::PrepareAssets),
            mark::<1>.in_set(R::PrepareMeshes).after(R::PrepareAssets),
            mark::<2>.in_set(R::PrepareViews).before(prepare_windows),
            mark::<3>.in_set(R::PrepareViews).after(prepare_windows),
            mark::<4>.in_set(R::Prepare).after(R::PrepareBindGroups),
            // P146: queue+prepare split, to name the stage a phone's frame blocks in while pipelines compile
            mark::<6>.after(R::Queue).before(R::PhaseSort),
            mark::<7>.after(R::PhaseSort).before(R::Prepare),
            mark::<8>.in_set(R::Prepare).after(R::PrepareResourcesFlush).before(R::PrepareBindGroups),
            render_end.in_set(R::Cleanup).after(R::Render),
            held.in_set(R::Cleanup).after(R::Render),
        ),
    );
}

/// A texture's bytes on the GPU, all mip levels and layers.
fn gpu_bytes(d: &wgpu_types::TextureDescriptor<Option<&'static str>, &'static [wgpu_types::TextureFormat]>) -> u64 {
    let (bw, bh) = d.format.block_dimensions();
    let block = d.format.block_copy_size(None).unwrap_or(4) as u64;
    (0..d.mip_level_count)
        .map(|l| (d.size.width >> l).max(1).div_ceil(bw) as u64 * (d.size.height >> l).max(1).div_ceil(bh) as u64 * block)
        .sum::<u64>()
        * d.size.depth_or_array_layers as u64
        * d.sample_count as u64
}

/// B958: when this frame's match ticks (Bevy's fixed loop) started.
static TICKS_AT: Mutex<Option<Instant>> = Mutex::new(None);

fn ticks_start() {
    *TICKS_AT.lock().unwrap() = Some(Instant::now());
}

/// B958: every 5 s, the CPU time the match ticks took a frame (on average and at most): offline the ticks, online
/// also rollback's state saves and re-runs, so an online match's log compares with an offline one's on one device.
fn ticks_end(mut acc: Local<(f32, f32, u32, f32)>) {
    let Some(t0) = TICKS_AT.lock().unwrap().take() else { return };
    let ms = t0.elapsed().as_secs_f32() * 1000.0;
    let (sum, worst, frames, next) = &mut *acc;
    (*sum, *worst, *frames) = (*sum + ms, worst.max(ms), *frames + 1);
    let now = since_start();
    if now >= *next {
        if *next > 0.0 {
            diag!("match ticks {:.2} ms/frame (most {:.1} ms) at {now:.0} s", *sum / *frames as f32, *worst);
        }
        *acc = (0.0, 0.0, 0, now + 5.0);
    }
}

/// B538: every 5 s, the textures the render world holds (all levels) and the biggest of them, to find a phone's
/// memory peak in its log.
fn held(images: Res<RenderAssets<bevy::render::texture::GpuImage>>, mut next: Local<f32>) {
    let now = since_start();
    if now < *next {
        return;
    }
    *next = now + 5.0;
    let mut all: Vec<_> = images.iter().map(|(_, i)| (gpu_bytes(&i.texture_descriptor), &i.texture_descriptor)).collect();
    all.sort_by_key(|(b, _)| std::cmp::Reverse(*b));
    let total: u64 = all.iter().map(|(b, _)| b).sum();
    let top: Vec<String> = all.iter().take(6).map(|(b, d)| format!("{}x{}x{} {:?} {} mips {:.1} MB", d.size.width, d.size.height, d.size.depth_or_array_layers, d.format, d.mip_level_count, *b as f32 / 1e6)).collect();
    diag!("textures held at {now:.0} s: {} ({:.1} MB); biggest {}", all.len(), total as f32 / 1e6, top.join(", "));
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let (anon, file, avail) = memory();
        diag!("memory at {now:.0} s: game {anon} MB own + {file} MB mapped files, system {avail} MB available");
    }
}

/// The render frame's stage marks (`plugin`'s order).
static MARKS: Mutex<[Option<Instant>; 9]> = Mutex::new([None; 9]);

fn mark<const I: usize>() {
    MARKS.lock().unwrap()[I] = Some(Instant::now());
}

/// What the render world held last frame: textures, their bytes, meshes, finished pipelines.
#[derive(Resource, Default)]
struct Uploaded {
    images: usize,
    bytes: u64,
    meshes: usize,
    ready: usize,
}

fn render_end(images: Res<RenderAssets<bevy::render::texture::GpuImage>>, meshes: Res<RenderAssets<bevy::render::mesh::RenderMesh>>, cache: Res<PipelineCache>, mut last: ResMut<Uploaded>) {
    let end = Instant::now();
    let m = std::mem::take(&mut *MARKS.lock().unwrap());
    let bytes = images
        .iter()
        .map(|(_, i)| {
            let d = &i.texture_descriptor;
            let texels = d.size.width as u64 * d.size.height as u64 * d.size.depth_or_array_layers as u64;
            texels * d.format.block_copy_size(None).unwrap_or(4) as u64 / (d.format.block_dimensions().0 * d.format.block_dimensions().1) as u64
        })
        .sum();
    let (mut ready, mut creating) = (0, 0);
    for p in cache.pipelines() {
        match p.state {
            CachedPipelineState::Ok(_) => ready += 1,
            CachedPipelineState::Creating(_) | CachedPipelineState::Queued => creating += 1,
            CachedPipelineState::Err(_) => {}
        }
    }
    let now = Uploaded { images: images.iter().count(), bytes, meshes: meshes.iter().count(), ready };
    if now.ready > last.ready {
        *LAST_READY.lock().unwrap() = (Some(end), now.ready - last.ready);
    }
    let [Some(t0), Some(t1), Some(t2), Some(t3), Some(t4), Some(t5), q, s, b] = m else {
        *last = now;
        return;
    };
    let ms = |a: Instant, b: Instant| b.saturating_duration_since(a).as_secs_f32() * 1000.0;
    // when each pipeline lands: one that lands after the loading screen is down was compiled mid-match
    let watched = watched(1);
    if now.ready > last.ready && ms(t0, end) <= STALL && !watched {
        diag!("pipelines ready +{} ({} in all, compiling {creating}) at {:.2} s", now.ready - last.ready, now.ready, since_start());
    }
    if ms(t0, end) > STALL || watched {
        let split = match (q, s, b) {
            (Some(q), Some(s), Some(b)) => format!(" (views+queue {:.1} sort {:.1} resources {:.1} bind groups {:.1})", ms(t3, q), ms(q, s), ms(s, b), ms(b, t4)),
            _ => String::new(),
        };
        diag!(
            "render{} {:.1} ms: assets {:.1} (images +{} {:.1} MB, meshes +{}) specialize {:.1} acquire {:.1} queue+prepare {:.1}{split} pipeline queue {:.1} (ready +{}, compiling {creating}) graph+submit {:.1} at {:.2} s",
            if watched { "" } else { " stall" },
            ms(t0, end),
            ms(t0, t1),
            now.images.saturating_sub(last.images),
            now.bytes.saturating_sub(last.bytes) as f32 / 1e6,
            now.meshes.saturating_sub(last.meshes),
            ms(t1, t2),
            ms(t2, t3),
            ms(t3, t4),
            ms(t4, t5),
            now.ready.saturating_sub(last.ready),
            ms(t5, end),
            since_start(),
        );
    }
    *last = now;
}

/// The process's first frame (the log's clock, close to `Time<Real>`'s).
fn start() -> Instant {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// Frames left to log in full whatever their length, game side and render side (`watch`).
static WATCH: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// The next frames get logged in full: the loading screen just came down (`mode::loaded`).
pub fn watch() {
    for w in &WATCH {
        w.store(10, Ordering::Relaxed);
    }
}

/// Whether this frame is one of `watch`'s (side 0 game, 1 render).
fn watched(side: usize) -> bool {
    WATCH[side].try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1)).is_ok()
}

/// Seconds since the first frame, as the stall lines give them.
pub fn since_start() -> f32 {
    start().elapsed().as_secs_f32()
}

/// When pipelines last went ready, and how many (P58: a long gap just after them, on the web, is the browser's GPU
/// process compiling their first draws: the frame waits there, not in our code).
static LAST_READY: Mutex<(Option<Instant>, usize)> = Mutex::new((None, 0));

/// The game side's last frame: its start, its update's end, disc bytes read and entities by then.
static GAME: Mutex<(Option<Instant>, Option<Instant>, u64, u32)> = Mutex::new((None, None, 0, 0));

fn game_start(world: &mut World) {
    let now = Instant::now();
    start();
    let read = hst_data::iso::READ.load(std::sync::atomic::Ordering::Relaxed);
    let entities = world.entities().count_spawned();
    let mut g = GAME.lock().unwrap();
    if let (Some(start), Some(end)) = (g.0, g.1) {
        let ms = |a: Instant, b: Instant| b.saturating_duration_since(a).as_secs_f32() * 1000.0;
        let (game, gap) = (ms(start, end), ms(end, now));
        let watched = watched(0);
        // P58: a frame from the page's timer (hidden or unseen window) waited on purpose
        #[cfg(target_arch = "wasm32")]
        let gap = if crate::web::timer_frame() { 0.0 } else { gap };
        if game > STALL || gap > STALL || watched {
            // a gap of a second or more: how long ago pipelines last went ready
            let ready = match *LAST_READY.lock().unwrap() {
                (Some(at), n) if gap >= 1000.0 => format!("; {n} pipelines went ready {:.1} s before it", ms(at, end) / 1000.0),
                _ => String::new(),
            };
            diag!("game{}: update {game:.1} ms, then {gap:.1} ms to the next frame (extract, events, present){ready}; disc +{:.1} MB, entities {entities} ({:+}) at {:.2} s", if watched { "" } else { " stall" }, (read - g.2) as f32 / 1e6, entities as i64 - g.3 as i64, since_start());
        }
    }
    *g = (Some(now), None, read, entities);
}

fn game_end() {
    GAME.lock().unwrap().1 = Some(Instant::now());
}
