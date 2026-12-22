//! `hst` alone imports the disc on first start and runs from that pack after (see disc.rs); `hst <iso> …` runs
//! straight from an ISO (or a pack).
//! Viewer / sandbox: `hst <iso> <archive.XB>... [--ball] [--court N] [--radius r] [--shot out.png] [--windowed]`
//! Loads every model in the given disc archives and shows them with an orbit camera
//! (drag: orbit, wheel: zoom). `--shot` saves one frame (after `--shot-at` seconds) and exits, for unattended checks;
//! `--radius r` orbits the origin at distance r instead of framing everything (skyboxes are huge).
//! `--stage NN` loads disc court NN (01..11) with every prop placed from its layout data.
//! `--ball` adds the game ball driven by the ported physics (Space: new shot); `--court` picks the
//! physics surface table (0..11). `--play` is a playable match against a simple AI (see play.rs).
//! `--sound <archive> <bank.hd> <program> <key>` plays one sound of a bank (see audio.rs); a BGM archive
//! (`--sound SND/BGM/BGMM_05.XB data/sound/BGM/Menu/bgmm_05.hd`) plays its music. `--music` turns on the court's
//! BGM in a `--play` match (off by default).
//! `--inspect all|N[:C],…|MODDIR[:C],…` shows characters (costume C) and mods posed as the original's inspect screen, side
//! by side (default: the disc roster; see inspect.rs).
//! Textures come from the installed texture packs (M5a, mods_textures.rs), then `mods/texture-replacements/`
//! (key-named files over a PCSX2 pack's), then the disc (beside the ISO; see textures.rs); `hst <iso> --dump-textures`
//! writes every disc texture to `mods/textures-src/` to edit or upscale into a pack or `mods/texture-replacements/`.

// the lower layers: hst-base (P60: assets and drawing, sound, mods, the lobby transport, platform glue, `Args`) under
// hst-play (P61: the match, `mode`, `preload`), re-exported so `crate::audio`, `crate::play::…` resolve here
pub use hst_play::*;

// B1037: asset fields written only when they change
mod asset_write;
mod challenge_career;
// B1002: a lost graphics device recovers with lighter graphics
mod gpu_recover;
// B1039: GL ES programs kept on disk between launches
#[cfg(not(target_arch = "wasm32"))]
mod gl_programs;
mod loading;
mod mash;
mod sandbox;
mod update;

/// The match's modules (`hst_play::play`) with the front-end's beside them, as one `crate::play`.
#[allow(hidden_glob_reexports)]
mod play {
    pub use hst_play::play::*;
    pub mod main_menu;
    pub mod menu;
    /// F8: Tournament mode's cup (the draw, the bracket, its save text).
    pub mod tournament;
    /// F12: Challenge mode's progress and ladder rules.
    pub mod challenge;
}

use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use hst_data::{iso::Iso, layout, mdl, mtl, xb::Archive};

/// The command line: the app's `Args` and the flags that only pick how it starts.
struct Cli {
    args: Args,
    gfx: graphics::Graphics,
    upscale: bool,
    viewer_mod: Option<String>,
    mod_slot: usize,
    slot_mods: Vec<(usize, String)>,
    roster: Option<inspect::Roster>,
    /// `--swap-hands 1,0`: the select's hand toggle by match slot (`play::hand_swap`).
    swap_hands: play::hand_swap::SwapHands,
    /// `--names a,,b`: the players' names by match slot (B371, `play::name_tags`).
    names: play::name_tags::Names,
    /// K23: `--handicap F---B+,0,…`: each match slot's handicap grades and assist, or the old 0/1/2 weights (`play::handicap`).
    handicaps: play::handicap::Handicaps,
    /// B40g2: `--offbeat irregular,slow,turbo,ghost`: the match's offbeat rules (`play::offbeat`).
    offbeat: play::offbeat::Offbeat,
    /// M8f3: `--umpire-mod DIR`, or `--umpire-mod-id ID` (online: the room's, if installed under `mods/`).
    umpire_mod: Option<mods_umpire::Umpire>,
    /// M8f6: `--court-mod DIR`, drawn and heard over its layout court.
    court_mod: Option<mods_court::Court>,
}

fn parse(mut a: impl Iterator<Item = String>) -> Cli {
    let iso = a.next().expect("usage: hst <iso> <archive.XB>... [--shot out.png]");
    let (mut archives, mut shot, mut radius, mut ball, mut court, mut stage, mut play, mut singles, mut chars) = (Vec::new(), None, None, false, 0, None, false, false, Vec::new());
    let (mut viewer_char, mut viewer_motion) = (None, 0);
    // drawing runs uncapped by default; the simulation stays a fixed 60 Hz tick either way
    let mut gfx = graphics::Graphics::default();
    let mut music = false;
    let mut no_marks = false;
    // M176: the match's ticks a second (Settings → Match Speed, online the host's)
    let mut match_hz = 60;
    let mut replays = replay_choice::Choice::default();
    let mut shot_at = 0.5;
    let mut sound = None;
    let mut swap_hands = play::hand_swap::SwapHands::default();
    let mut names = play::name_tags::Names::default();
    let mut handicaps = play::handicap::Handicaps::default();
    let mut offbeat = play::offbeat::Offbeat::default();
    let mut outfits = Vec::new();
    let mut viewer_mod = None;
    let mut mod_slot = 0;
    let mut slot_mods = Vec::new();
    let (mut umpire, mut sets, mut games, mut pads, mut upscale) = (4, 1, 4, None, true);
    let mut roster = None;
    let (mut umpire_given, mut umpire_mod, mut umpire_mod_id) = (false, None, None);
    let (mut court_mod, mut court_mod_id) = (None::<String>, None::<String>);
    while let Some(x) = a.next() {
        match x.as_str() {
            "--shot" => shot = a.next(),
            "--shot-at" => shot_at = a.next().and_then(|r| r.parse().ok()).unwrap_or(shot_at),
            "--radius" => radius = a.next().and_then(|r| r.parse().ok()),
            "--ball" => ball = true,
            "--court" => court = a.next().and_then(|r| r.parse().ok()).unwrap_or(0),
            "--stage" => stage = a.next().and_then(|r| r.parse().ok()),
            "--play" => play = true,
            "--singles" => singles = true,
            "--character" => viewer_char = a.next().and_then(|r| r.parse().ok()),
            "--mod" => (viewer_mod, viewer_char) = (a.next(), viewer_char.or(Some(0))),
            "--mod-slot" => mod_slot = a.next().and_then(|r| r.parse().ok()).unwrap_or(0),
            "--slot-mod" => {
                let (n, dir) = (a.next().and_then(|r| r.parse::<usize>().ok()), a.next());
                if let (Some(n), Some(dir)) = (n, dir) {
                    slot_mods.push((n, dir));
                }
            }
            "--motion" => viewer_motion = a.next().and_then(|r| r.parse().ok()).unwrap_or(0),
            "--inspect" => {
                let list = a.next().filter(|l| l != "all").unwrap_or_else(|| (0..14).map(|n| n.to_string()).collect::<Vec<_>>().join(","));
                let (mut disc, mut mods) = (Vec::new(), Vec::new());
                for e in list.split(',') {
                    let (n, c) = e.split_once(':').unwrap_or((e, "0"));
                    match (n.parse(), c.parse()) {
                        (Ok(n), Ok(c)) => disc.push((n, c)),
                        _ => mods.push(e.to_string()),
                    }
                }
                roster = Some(inspect::Roster(disc, mods));
            }
            "--vsync" => gfx.vsync = true,
            "--no-vsync" => gfx.vsync = false,
            "--original" => gfx.original = true,
            "--show-fps" => gfx.show_fps = 1,
            "--show-fps-detailed" => gfx.show_fps = 2,
            "--fps" | "--scale" | "--shadows" | "--msaa" | "--fewer-shadows" | "--mesh" | "--shading" | "--court-life" => _ = gfx.set(&x[2..], &a.next().unwrap_or_default()),
            "--cull" => {
                let v = a.next().unwrap_or_default();
                gfx.set("cull", &v);
                cull::force(&v);
            }
            // borderless fullscreen is the default (B96); `--fullscreen` stays for older launch scripts
            "--windowed" => gfx.windowed = true,
            "--fullscreen" => gfx.windowed = false,
            "--music" => music = true,
            "--umpire" => (umpire, umpire_given) = (a.next().and_then(|r| r.parse().ok()).filter(|&u| u < 5).unwrap_or(umpire), true),
            "--umpire-mod" => umpire_mod = a.next(),
            "--umpire-mod-id" => umpire_mod_id = a.next(),
            "--court-mod" => court_mod = a.next(),
            "--court-mod-id" => court_mod_id = a.next(),
            "--sets" => sets = a.next().and_then(|r| r.parse().ok()).unwrap_or(sets),
            "--games" => games = a.next().and_then(|r| r.parse().ok()).unwrap_or(games),
            "--pads" => {
                let v: Vec<_> = a.next().unwrap_or_default().split(',').map(play::controls::Seat::parse).collect();
                pads = Some(std::array::from_fn(|i| v.get(i).copied().flatten()));
            }
            "--4x3" => play::main_menu::ASPECT.store(1, std::sync::atomic::Ordering::Relaxed),
            // B117: Auto, 4:3, 16:9, 16:10, 21:9
            "--aspect" => {
                let a = a.next().unwrap_or_default();
                play::main_menu::ASPECT.store(play::widescreen::ASPECTS.iter().position(|n| *n == a).unwrap_or(0) as u8, std::sync::atomic::Ordering::Relaxed);
            }
            "--no-upscale" => upscale = false,
            "--no-shot-markers" => no_marks = true,
            // F19: a Challenge match's rules, read by `play::challenge_setup::Flags::from_args`
            "--fixed-camera" => {}
            "--setup-words" => _ = a.next(),
            // F40: CPU overrides, read by `play::challenge_setup::Flags::from_args`
            "--cpu-overrides" => _ = a.next(),
            // F32a: who serves first, read by `play::first_server::FirstServer::from_args`
            "--first-server" => _ = a.next(),
            // F71f: human-like computer players, read by `play::bot_pad`
            "--human-cpu" => _ = a.next(),
            "--match-hz" => match_hz = a.next().and_then(|r| r.parse().ok()).unwrap_or(match_hz),
            // F107: Instant Replays and Replays per Point
            f @ ("--replays" | "--replays-per-point") => _ = replay_choice::read_flag(&mut replays, f, a.next().as_deref()),
            // M98: no HUD in the match (promo screenshots)
            "--no-hud" => play::no_hud::OFF.store(true, std::sync::atomic::Ordering::Relaxed),
            // B505: F10 toggles the HUD only with this
            "--hud-key" => play::no_hud::KEY.store(true, std::sync::atomic::Ordering::Relaxed),
            // F104: mod test mode, the free camera and the test menu in the match
            "--mod-test" => play::mod_test::ON.store(true, std::sync::atomic::Ordering::Relaxed),
            // B374: no check for a newer release this run
            "--no-update-check" => update::NO_CHECK_FLAG.store(true, std::sync::atomic::Ordering::Relaxed),
            "--sound" => {
                let mut n = || a.next().unwrap_or_default();
                let (xb, hd, program, key) = (n(), n(), n(), n());
                sound = Some((xb, hd, program.parse().unwrap_or(0), key.parse().unwrap_or(0)));
            }
            "--dump-textures" => {
                let Ok(mut iso_) = Iso::open(&iso) else {
                    eprintln!("hst: can't open {iso}");
                    std::process::exit(2);
                };
                let o = hst_data::texhash::Overrides::scan(&store::dir(&iso));
                let n = o.dump(&mut iso_);
                println!("wrote {n} disc textures to {} (edit or upscale them into a texture pack or mods/texture-replacements)", o.root.join("mods/textures-src").display());
                std::process::exit(0);
            }
            "--swap-hands" => swap_hands = play::hand_swap::SwapHands::parse(&a.next().unwrap_or_default()),
            "--handicap" => handicaps = play::handicap::Handicaps::parse(&a.next().unwrap_or_default()),
            "--offbeat" => offbeat = play::offbeat::Offbeat::parse(&a.next().unwrap_or_default()),
            "--names" => names = play::name_tags::Names::parse(&a.next().unwrap_or_default()),
            "--chars" => chars = a.next().map(|s| s.split(',').filter_map(|c| c.trim().parse().ok()).collect()).unwrap_or_default(),
            "--outfits" => outfits = a.next().map(|s| s.split(',').filter_map(|c| c.trim().parse().ok()).collect()).unwrap_or_default(),
            _ => archives.push(x),
        }
    }
    // the original's picture: 4:3 with the disc's own textures
    if gfx.original {
        play::main_menu::ASPECT.store(1, std::sync::atomic::Ordering::Relaxed);
        upscale = false;
    }
    // unattended runner slots (HST_BG=1) debug against the disc's own textures, never the upscaled pack
    if std::env::var_os("HST_BG").is_some() {
        upscale = false;
    }
    // per parse, so a match after an `--original` one gets the remastered menu sheets back
    play::menu_art::OFF.store(gfx.original, std::sync::atomic::Ordering::Relaxed);
    // M8f3: an umpire mod is heard over its donor; `--umpire` (the menu's and the online room's: the donor) keeps
    // the timing whatever the mod's manifest says
    let umpire_mod = match (umpire_mod, umpire_mod_id) {
        (Some(dir), _) => mods_umpire::read(dir.as_ref()).map_err(|e| warn!("{e}")).ok(),
        (None, Some(id)) => {
            let found = mods_umpire::find(&play::main_menu::Settings::path(&iso).with_file_name("mods"), &id);
            if found.is_none() {
                info!("umpire mod {id} not installed: umpire {umpire} calls the match");
            }
            found
        }
        (None, None) => None,
    };
    // M8f4: its model on the chair, whichever way it was picked
    *mods::umpire::CHOSEN.lock().unwrap() = umpire_mod.as_ref().map(|u| u.dir.clone());
    if let Some(u) = umpire_mod.as_ref().filter(|_| !umpire_given) {
        umpire = u.donor;
    }
    // M8f6: a court mod plays on its layout court (`--stage`/`--court` default to it)
    mods_court::OPEN.store(court_mod.is_some() || court_mod_id.is_some(), std::sync::atomic::Ordering::Relaxed);
    let court_mod = match (court_mod, court_mod_id) {
        (Some(dir), _) => mods_court::read(dir.as_ref()).map_err(|e| warn!("{e}")).ok(),
        // M8f8: an online room's, by id; not installed (or another layout) → the disc court the room plays on
        (None, Some(id)) => {
            let found = mods_court::find(&play::main_menu::Settings::path(&iso).with_file_name("mods"), &id).filter(|c| stage.is_none_or(|s| s == c.layout as u32 + 1));
            if found.is_none() {
                info!("court mod {id} not installed: the disc court is played");
            }
            found
        }
        (None, None) => None,
    };
    if let Some(c) = &court_mod {
        stage = stage.or(Some(c.layout as u32 + 1));
        if court == 0 {
            court = c.layout as usize + 1;
        }
    }
    // B640: a match on `--court N` without `--stage` draws court N too (else it plays over a bare grey screen)
    if play && court > 0 {
        stage = stage.or(Some(court as u32));
    }
    // each match's flags set it afresh (the menu's next match parses its own)
    play::NO_MARKS.store(no_marks, std::sync::atomic::Ordering::Relaxed);
    match_speed::set_current(match_hz);
    replay_choice::set_current(replays);
    let args = Args { iso, archives, shot, shot_at, radius, ball, court, stage, play, singles, chars, outfits, viewer: viewer_char.map(|c| (c, viewer_motion)), sound, music, umpire, sets, games, pads };
    Cli { args, gfx, upscale, viewer_mod, mod_slot, slot_mods, roster, swap_hands, names, handicaps, offbeat, umpire_mod, court_mod }
}

// the browser build starts from `web::run` once the page has the disc pack
#[cfg(target_arch = "wasm32")]
fn main() {}

/// M22: the online build id (`handshake::build`), version and commit, the same for every platform built from one commit.
const BUILD_ID: &str = concat!(env!("CARGO_PKG_VERSION"), " ", env!("HST_COMMIT"));

/// Page (`web.rs`): start the game from the pack read in (`web::pack_begin`), with the URL's flags.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn run() -> Result<(), wasm_bindgen::JsValue> {
    handshake::set_build(BUILD_ID);
    // M170: a 50 Hz disc's shot tables read at 60 Hz
    hst_sim::shot::regen::install();
    use web::{FILLING, PACK, paste};
    let (bytes, at) = FILLING.with(|f| f.borrow_mut().take()).ok_or("run before pack_begin")?;
    if at != bytes.len() {
        return Err(format!("pack read {at} of {} bytes", bytes.len()).into());
    }
    // SAFETY: the parts filled every byte (checked just above)
    hst_data::iso::mount(PACK, unsafe { bytes.assume_init() });
    let mut argv = vec![PACK.to_string()];
    // B453: the site's "Frame log" box (index.html), or `?fps` below
    if web_sys::window().unwrap().local_storage().ok().flatten().and_then(|s| s.get_item("hst-fps").ok().flatten()).as_deref() == Some("1") {
        crate::FPS_LOG.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if let Ok(q) = web_sys::window().unwrap().location().search() {
        for kv in q.trim_start_matches('?').split('&').filter(|s| !s.is_empty()) {
            let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
            // the page's own (`index.html`)
            if k == "webgl2" {
                continue;
            }
            // B469: `?log` turns `HST_FPS`'s logs on; only `info!` lines reach the console (the heap growth), not eprintln
            // B453: `?fps` the same (frame rate, stalls, pipelines), with the page's own frame log (index.html)
            if k == "log" || k == "fps" {
                crate::FPS_LOG.store(true, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            // B643: `?autoplay` every seat a bot, as `HST_AUTOPLAY` natively (a long online match with nobody at the
            // page, to watch its memory; both ends need it or they go out of sync)
            if k == "autoplay" {
                crate::play::AUTOPLAY.store(true, std::sync::atomic::Ordering::Relaxed);
                continue;
            }
            if k == "code" {
                paste(js_sys::decode_uri_component(v).map(String::from).unwrap_or_default());
                continue;
            }
            argv.push(format!("--{k}"));
            argv.extend(js_sys::decode_uri_component(&v.replace('+', " ")).map(String::from).unwrap_or_default().split_whitespace().map(String::from));
        }
    }
    start(argv);
    Ok(())
}

/// B492: a shipped build (`ship`) ignores the developers' `HST_*` variables (fixtures, stress runs, net traces, dumps, net
/// lag/desync, key scripts…): dropped before anything reads them, so a stray one on a player's machine changes nothing.
/// Kept: the ones for a player's own machine: the frame log, the menu input trace (`HST_TRACE`) and
/// `docs/DEVELOPING.md`'s texture reload, and M155's `HST_FBDEV` (framebuffer or winit on ARM Linux, `fbdev.rs`).
#[cfg(not(target_arch = "wasm32"))]
fn dev_env() {
    const KEEP: [&str; 4] = ["HST_FPS", "HST_TRACE", "HST_TEXTURE_RELOAD", "HST_FBDEV"];
    if !cfg!(feature = "ship") {
        return;
    }
    for (k, _) in std::env::vars_os() {
        if k.to_str().is_some_and(|k| k.starts_with("HST_") && !KEEP.contains(&k)) {
            // SAFETY: first thing in main, before any other thread exists
            unsafe { std::env::remove_var(&k) };
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(target_os = "android", allow(dead_code))] // the bin's entry; the Android .so (the `hst` example) starts at `android_main`
fn main() {
    // B787: before dev_env, which drops a ship build's HST_ variables (HST_WAYLAND among them)
    #[cfg(target_os = "linux")]
    seats::x11_for_steam_input();
    dev_env();
    // M140: a newer release the updater put in the user data folder runs instead (the game's own folder was read-only)
    update::relaunch();
    handshake::set_build(BUILD_ID);
    // M170: a 50 Hz disc's shot tables read at 60 Hz
    hst_sim::shot::regen::install();
    #[cfg(target_os = "ios")]
    {
        ios::log_to_documents(&disc::data_dir());
        // B951: a bug report carries the log's last lines
        bug_record::report::log_dir(&disc::data_dir());
        // as on Android: files kept by bare name (saves/, the store's) go in Documents, not `/` (read-only)
        let _ = std::env::set_current_dir(disc::data_dir());
    }
    // B693: debug.txt's switches for the mod heads on iOS, the Metal one before the renderer starts
    mod_debug::start();
    // `hst net …`: the lobby flow in a terminal (`net::cli`)
    // `hst net … --play [disc] [flags]`: the online match once everyone's in
    let mut argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().map(String::as_str) == Some("net") {
        let play = argv.iter().position(|x| x == "--play");
        let rest = play.map(|i| argv.split_off(i)[1..].to_vec());
        let Some(started) = net::cli(argv.split_off(1), rest.is_some()) else { return };
        *play::netplay::PENDING.lock().unwrap() = Some(started);
        argv = rest.unwrap_or_default();
    }
    // B374: where the game's file is, before an update swaps it; a Windows update's leftover opentennis.exe.old goes
    update::cleanup();
    disc::resolve(&mut argv);
    // T35: `HST_REPLAY`: a bug recording played again, in a scratch data folder with the recording's files
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    bug_record::replay_setup(&mut argv);
    // M143: settings, mods and the rest in the per-user folder, the ones beside the disc brought over once
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    store::init(&argv[0]);
    // hst-log.txt beside settings.txt when nobody reads the output, as on the phones (`logfile.rs`)
    #[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
    logfile::unwatched_to(&log_dir(&argv[0]));
    #[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
    steam_log_to(&log_dir(&argv[0]));
    #[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
    bug_record::report::log_dir(&log_dir(&argv[0]));
    start(argv);
}

// Android (NativeActivity, `tools/apk.sh`): the disc is the pack imported into the app's external files dir
// (/sdcard/Android/data/<package>/files), where settings.txt etc. go too, else the first .iso there (adb push);
// with neither, the start page that imports one (`android.rs`, M99)
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: bevy::android::android_activity::AndroidApp) {
    dev_env();
    handshake::set_build(BUILD_ID);
    let dir = app.external_data_path().expect("no external files dir");
    // B603: the Hugging Face token stays in the app-private files dir, not the shared external one
    if let Some(private) = app.internal_data_path() {
        modstore::keep_token_in(&private);
    }
    android::log_to_files(&dir);
    bug_record::report::log_dir(&dir);
    let _ = bevy::android::ANDROID_APP.set(app);
    android::init_tls();
    // mods/ and the other paths the desktop build keeps beside the binary land in the same dir
    let _ = std::env::set_current_dir(&dir);
    // B793: debug.txt's switches (gpu_preprocess, uniform_skins) before the renderer starts
    mod_debug::start();
    // M166: with several there (other releases beside it), the US disc
    let iso = hst_data::discs::main_first(std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("iso"))).collect());
    let Some(disc) = Some(dir.join("disc.pack")).filter(|p| p.exists()).or(iso) else { android::no_disc(dir) };
    start(vec![disc.to_string_lossy().into_owned()]);
}

/// The app for `argv` = disc, flags (see the module doc).
/// T164a: a test window's size in logical pixels: `HST_SIZE`'s "W H" when it gives two numbers, else 640x360.
fn test_window_size(size: Option<&str>) -> (u32, u32) {
    let v: Vec<u32> = size.unwrap_or("").split_whitespace().filter_map(|x| x.parse().ok()).collect();
    match v[..] {
        [w, h, ..] if w > 0 && h > 0 => (w, h),
        _ => (640, 360),
    }
}

fn start(argv: Vec<String>) {
    // T35: the bug recording from launch (the session's seed and clock, the frames' keys and pads)
    #[cfg(not(target_arch = "wasm32"))]
    bug_record::begin(bug_record::Start { build: BUILD_ID, utc_offset: jiff::ZonedDateTime::now().offset().seconds(), args: &argv, data: store::dir(argv.first().map_or("", String::as_str)) });
    let start_flags = play::save_game::StartFlags(match_flags(&argv));
    let challenge = play::challenge_setup::Flags::from_args(&argv);
    let first_server = play::first_server::FirstServer::from_args(&argv);
    let Cli { args, mut gfx, upscale, viewer_mod, mod_slot, slot_mods, roster, swap_hands, names, handicaps, offbeat, umpire_mod, court_mod } = parse(argv.into_iter());
    // M142: the disc a lobby's host checks a guest's against (an imported pack's hash; an ISO's ID was checked)
    handshake::set_disc(&args.iso);
    // M166: the other releases' discs beside it: their voices read in, their gameplay data registered
    releases::start(&args.iso, store::path(&args.iso, "voices"));
    // B1044: the European disc's 60 Hz shot tables kept between runs
    #[cfg(not(target_arch = "wasm32"))]
    hst_sim::shot::regen::cache_in(store::path(&args.iso, "cache/traj60"));
    // nothing asked for: the main menu, which starts matches in this app (`mode.rs`) with the flags above
    // a bad archive name would otherwise panic inside `load` and take the renderer down with it
    if !args.archives.is_empty() && let Ok(mut iso) = Iso::open(&args.iso) {
        for path in &args.archives {
            if let Err(e) = iso.read(path) {
                eprintln!("hst: archive {path:?}: {e} (usage: hst <iso> [<archive.XB>...] [--flags])");
                std::process::exit(2);
            }
        }
    }
    let menu = args.archives.is_empty() && args.stage.is_none() && !args.play && !args.ball && args.viewer.is_none() && args.sound.is_none() && roster.is_none();
    // `--windowed` on the command line holds for the whole run, over the menu's setting
    let windowed = gfx.windowed;
    // B603: the Hugging Face token beside settings.txt (Android has already put it in the app's private dir)
    if let Some(dir) = store::settings(&args.iso).parent() {
        modstore::keep_token_in(dir);
    }
    // the menu opens the window as settings.txt's graphics say, so it doesn't start fullscreen and then shrink
    // B959: `hst net … --play` holds to its command line's graphics, as offline `--play` does, not settings.txt's
    let net_play = play::netplay::PENDING.lock().unwrap().is_some();
    if menu && !net_play && let Ok(t) = store::read_to_string(play::main_menu::Settings::path(&args.iso)) {
        for (k, v) in t.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
            gfx.set(k, v);
        }
    }
    gfx.cull = cull::forced().unwrap_or(gfx.cull);
    cull::set(gfx.cull);
    // B222: settings.txt's `original = on` too: the disc's own textures, no texture pack (its 4× walls would tile 4× big)
    play::menu_art::OFF.store(gfx.original, std::sync::atomic::Ordering::Relaxed);
    // M5a: the texture packs' order and the ones off (settings.txt), for the menu's own textures too
    if let Ok(t) = store::read_to_string(play::main_menu::Settings::path(&args.iso)) {
        t.lines().filter_map(|l| l.split('#').next()?.split_once('=')).for_each(|(k, v)| _ = mods_textures::setting(k, v));
    }
    textures::disc(&args.iso);
    if upscale && !gfx.original {
        textures::init(&args.iso);
    }
    let mut app = App::new();
    let present_mode = gfx.present_mode();
    // a `--shot` window, or any run under the unattended runners (HST_BG=1), has its own title so the desktop can keep
    // test windows out of the way (tools/shot.sh); those runs are also silent
    let bg = args.shot.is_some() || std::env::var_os("HST_BG").is_some();
    let title = if bg { "Hot Shots Tennis (shot)" } else { "OpenTennis" };
    // borderless fullscreen on the current monitor unless `--windowed`/settings say otherwise; test windows stay windows
    // (a browser only allows fullscreen from a click, so the web build stays in its page)
    graphics::KEEP_WINDOWED.store(windowed || bg || cfg!(target_arch = "wasm32"), std::sync::atomic::Ordering::Relaxed);
    graphics::NO_AUTO.store(bg, std::sync::atomic::Ordering::Relaxed);
    let mode = gfx.window_mode();
    // `HST_WINDOW="3840 2160"`: the window's size in physical pixels (unattended shots at a set resolution); a third
    // number is the scale factor (B620: `"1280 800 2.25"`, a Steam Deck whose X server reports its panel's ~216 dpi)
    let mut resolution = bevy::window::WindowResolution::default();
    if let Some(v) = std::env::var("HST_WINDOW").ok().map(|v| v.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).collect::<Vec<_>>())
        && v.len() >= 2
    {
        resolution = bevy::window::WindowResolution::new(v[0] as u32, v[1] as u32).with_scale_factor_override(v.get(2).copied().unwrap_or(1.0));
    }
    // T164a: test windows open small (640x360) so they stay out of the way; `HST_SIZE="1280 720"` asks for another size in
    // logical pixels (tools/shot.sh passes its window size, so shots keep theirs), `HST_WINDOW` wins over both
    else if bg {
        let (w, h) = test_window_size(std::env::var("HST_SIZE").ok().as_deref());
        resolution = bevy::window::WindowResolution::new(w, h);
    }
    // B547: the page's size from the start, not Bevy's 1280x720 until the canvas reports its own (on a DPR-3 phone the
    // render targets were made at 3840x2160 for it)
    #[cfg(target_arch = "wasm32")]
    if let Some(p) = web::page_size() {
        resolution = bevy::window::WindowResolution::new(p.x.round().max(1.0) as u32, p.y.round().max(1.0) as u32);
    }
    // HST_WEBGL2=1: the web WebGL2 build's limits on the desktop (no storage buffers, CPU batching, uniform skins), with
    // the browser's usual 8k/2k (3D) textures, to reproduce WebGL2-only renderer bugs natively (B385)
    // M155b: so does the Mali blob on a framebuffer (muOS, `graphics::webgl2`): GL ES 3.2, but no storage buffers in
    // vertex shaders and 128-invocation compute groups, under what Bevy's storage/compute paths need
    let mut render = bevy::render::settings::WgpuSettings::default();
    if graphics::webgl2() {
        render.priority = bevy::render::settings::WgpuSettingsPriority::WebGL2;
        render.limits = bevy::render::settings::WgpuLimits { max_texture_dimension_2d: 8192, max_texture_dimension_3d: 2048, ..bevy::render::settings::WgpuLimits::downlevel_webgl2_defaults() };
    }
    // B707: Settings → Graphics → Rendering's Software (test windows keep the graphics chip unless `HST_SOFTWARE=1`)
    let saved = if bg { String::new() } else { store::read_to_string(play::main_menu::Settings::path(&args.iso)).unwrap_or_default() };
    let settings_file = store::settings(&args.iso);
    render_mode::apply(&mut render, &saved, settings_file.parent().filter(|_| !bg));
    // B1002: the same settings make the device again after a loss
    app.insert_resource(gpu_recover::RenderSettings(render.clone()));
    // B1039: the GL ES renderer (Mali handhelds, GL-only Androids) reloads its linked programs from the data folder
    #[cfg(not(target_arch = "wasm32"))]
    gl_programs::use_data_folder(&store::path(&args.iso, "cache"), BUILD_ID);
    let plugins = DefaultPlugins.set(bevy::render::RenderPlugin {
        render_creation: render.into(),
        // P47: `HST_SYNC_PIPELINES=1` compiles pipelines on the render thread, as the browser and macOS always do; so does
        // ARM Linux (M154): GL ES compiles one at a time behind wgpu's context lock, and pool threads queued on it timed out
        synchronous_pipeline_compilation: std::env::var_os("HST_SYNC_PIPELINES").is_some() || cfg!(all(target_os = "linux", target_arch = "aarch64")),
        ..default()
    }).set(sched::task_pool()).set(WindowPlugin { primary_window: Some(widescreen::phone_window(Window { title: title.into(), name: Some("opentennis".into()), present_mode, mode, resolution, ..default() })), ..default() });
    // iOS: the log goes to Documents/hst-log.txt too (`ios.rs`); winit logs every redraw at info there, a line a frame,
    // and warns of each event it hands over while redrawing (P49: 14.5k of a 4-minute log's 15.8k lines)
    #[cfg(target_os = "ios")]
    // B1089: no iroh net report/socket/relay debug (B951, B515 had it): it logs the player's public IP and endpoint ids
    let plugins = plugins.set(bevy::log::LogPlugin { custom_layer: ios::log_layer, filter: format!("{},winit=warn,winit::platform_impl::ios::app_state=error", bevy::log::DEFAULT_FILTER), ..default() });
    // Android: into hst-log.txt too (`android.rs`)
    #[cfg(target_os = "android")]
    let plugins = plugins.set(bevy::log::LogPlugin { fmt_layer: android::log_layer, ..default() });
    #[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
    let plugins = plugins.set(bevy::log::LogPlugin { fmt_layer: logfile::layer, ..default() });
    // P62: a `--shot`/`HST_MENU` run reads no pad (not even gilrs') and no real key, only `HST_KEYS`
    let quiet = args.shot.is_some() || std::env::var_os("HST_MENU").is_some();
    #[cfg(target_arch = "wasm32")]
    let plugins = if quiet { plugins.disable::<bevy::gilrs::GilrsPlugin>() } else { plugins };
    // B788/B791: the desktops read pads through SDL (`sdl_pad`, added below); gilrs isn't built for them
    // M155: no display server (muOS, Knulli): the framebuffer's EGL instead of a winit window
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    let fbdev = fbdev::wanted();
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    let plugins = if fbdev { plugins.disable::<bevy::winit::WinitPlugin>() } else { plugins };
    // T164a: test runs open no audio output (no stream in the desktop's mixer) unless `HST_AUDIO=1`
    let plugins = if audio::silent_test_run(args.shot.is_some()) { plugins.set(bevy::audio::AudioPlugin { no_output: true, ..default() }) } else { plugins };
    app.add_plugins(plugins);
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    if fbdev {
        app.add_plugins(fbdev::plugin);
    }
    // every Text (the description bar, the FPS counter) is set in the menus' own font, not Bevy's Fira Mono
    let _ = app.world_mut().resource_mut::<Assets<Font>>().insert(AssetId::default(), Font::from_bytes(play::menu_art::BOLD.to_vec()));
    if quiet {
        seats::ignore_input(&mut app);
    }
    // B788: the desktops' controllers through SDL; a `--shot`/`HST_MENU` run starts no pad input at all
    #[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
    if !quiet && !bug_record::replaying() {
        app.add_plugins(hst_base::sdl_pad::plugin);
    }
    // B787: the window moved to X11 for Steam, in the log
    app.add_plugins(seats::steam_window);
    app.add_systems(Last, update::recheck);
    // Bevy 0.19 despawns a monitor's windows with it (`HasWindows` is linked_spawn): a monitor switching modes drops
    // out for a moment and took the window, and the game, with it. Nothing reads the link, so no monitor keeps one
    // (taking it off a monitor unlinks its windows; taking `OnMonitor` off the window instead left it in the list).
    app.add_observer(|on: On<Add<bevy::window::HasWindows>>, mut commands: Commands| {
        commands.entity(on.entity).remove::<bevy::window::HasWindows>();
    });
    #[cfg(target_os = "ios")]
    app.add_systems(Last, ios::heartbeat);
    #[cfg(target_os = "ios")]
    app.add_systems(First, ios::orientation);
    #[cfg(target_os = "ios")]
    needs_tap::plugin(&mut app);
    #[cfg(target_os = "android")]
    app.add_systems(Last, android::heartbeat);
    // M108: paused in the background: silent, stopped, an online match left after a grace
    #[cfg(target_os = "android")]
    {
        android::watch_lifecycle();
        app.add_systems(First, play::background::background);
    }
    #[cfg(not(target_arch = "wasm32"))]
    app.add_systems(Update, window_icon);
    #[cfg(target_arch = "wasm32")]
    app.add_systems(Last, (web::shown, web::frame_rate, web::memory_log));
    app.add_plugins((audio::plugin, gs::plugin, shadow::plugin, court_anim::plugin, effects::plugin, textures::plugin, hud_gamma::plugin, weather::plugin, mips::plugin));
    app.add_plugins(asset_use::plugin);
    app.add_plugins(gpu_recover::plugin);
    app.add_plugins(shade::plugin);
    app.add_plugins(cull::plugin);
    // the match's effect material: render side, so here in the base app (`mode.rs`), not in `play::plugin` (B148)
    app.add_plugins(MaterialPlugin::<effects::Fx>::default());
    // the umpire's calls' (P33)
    app.add_plugins(MaterialPlugin::<effects::OnTop>::default());
    // the cut-away dissolve's composite (`play/cutaway_dissolve.rs`)
    app.add_plugins(dissolve::plugin);
    app.add_systems(PostUpdate, effects::morph_on_cpu);
    app.add_plugins(cpu_morph::plugin);
    app.add_plugins(mod_debug::plugin);
    graphics::MESH.store(gfx.mesh, std::sync::atomic::Ordering::Relaxed);
    graphics::SHADING.store(gfx.shading && !gfx.original, std::sync::atomic::Ordering::Relaxed);
    let _ = graphics::SAVE.set(play::main_menu::save_graphics);
    let cli_match = cli_match_flags(&gfx, upscale, args.music);
    app.add_plugins(graphics::plugin::<play::Game>).insert_resource(gfx);
    app.add_plugins((noise::plugin, mash::plugin, spring::plugin, vertex_patch::plugin));
    app.add_plugins(device::plugin);
    // B870: the disc characters' back hair kept outside the body
    app.add_plugins(hst_base::hair_chain::plugin);
    // M91a1: the iPhone's on-screen pad, kept through mode switches
    app.add_plugins(play::touch_pad::plugin);
    // B748: no splash to tap first
    if !menu {
        app.insert_resource(play::touch_pad::Tapped(true));
    }
    // B629: the loading screen's court picture over the whole window
    app.add_plugins(loading::plugin);
    // M101: Android's controllers, which gilrs can't read
    #[cfg(target_os = "android")]
    app.add_plugins(android_pad::plugin);
    app.add_systems(Update, (character::texture_faces.after(character::animate), character::uv_offsets));
    if std::env::var_os("HST_UI_CENSUS").is_some() {
        app.add_plugins(ui_census::plugin);
    }
    if std::env::var_os("HST_SCENE_CENSUS").is_some() {
        app.add_plugins(scene_census::plugin);
    }
    if crate::fps_log() {
        app.add_systems(Last, (log_fps, log_assets)).add_plugins(stall::plugin);
        #[cfg(target_arch = "wasm32")]
        app.add_systems(Last, web::heap_growth);
    }
    if std::env::var_os("HST_KEYS").is_some() {
        app.add_systems(PreUpdate, scripted_keys.after(bevy::input::InputSystems).before(bug_record::Keys));
    }
    bug_record_systems(&mut app);
    if menu {
        // `hst net … --play`: this machine's players on the keyboard, then pads 0, 1
        let first = match play::netplay::PENDING.lock().unwrap().take() {
            Some((net, room, me)) => {
                use play::controls::Seat;
                let devices: Vec<_> = (0..4).map(|j| Some(if j == 0 { Seat::Keys } else { Seat::Pad(j - 1) })).collect();
                let flags = play::netplay::flags(&room, &me, &devices, &cli_match);
                let back = mode::Mode::new(|app| {
                    // no lobby screen to go back to from here (B279's hand-over): the connection ends
                    play::netplay::LOBBY.lock().unwrap().take();
                    menu_mode(app)
                });
                let mode = play::netplay::mode(match_mode(&args.iso, &flags, back), net, room.clone(), me);
                cli_mods(mode, &args.iso, &flags, &room)
            }
            #[cfg(target_os = "ios")]
            None if disc::WAITING.load(std::sync::atomic::Ordering::Relaxed) => mode::Mode::new(no_disc_mode),
            None => mode::Mode::new(menu_mode),
        };
        // B890: `HST_REPLAY=FILE --match N`: that match straight away
        let first = bug_record::replay_match().map_or(first, |flags| match_mode(&args.iso, &flags, mode::Mode::new(menu_mode)));
        app.add_plugins((mode::plugin, inspect::render)).insert_resource(mode::Next(Some(first)));
    } else if args.play {
        // a mode too, so its quit (the pause menu's Return to the Menu, the result screen) lands in the main menu
        let menu_args = Args { play: false, ..args.clone() };
        let back = mode::Mode::new(move |app| {
            app.insert_resource(menu_args);
            menu_mode(app);
        });
        let a = args.clone();
        let (iso, early) = (args.iso.clone(), lineup(&args, &slot_mods, viewer_mod.is_some().then_some(mod_slot)));
        let early_mods = mod_lineup(&args, &slot_mods, viewer_mod.as_ref().map(|d| (mod_slot, d)));
        let first = mode::Mode::new(move |app| {
            app.insert_resource(start_flags);
            app.insert_resource(challenge.clone());
            app.insert_resource(first_server);
            app.insert_resource(a).insert_resource(swap_hands).insert_resource(names).insert_resource(handicaps).insert_resource(offbeat).add_systems(Startup, load);
            add_match(app, viewer_mod, mod_slot, slot_mods, umpire_mod);
            court_mod::add(app, court_mod);
        })
        .early(move |world| {
            preload::characters(world, &iso, &early);
            preload::mods(world, &iso, &early_mods);
        });
        app.add_plugins((mode::plugin, inspect::render)).insert_resource(mode::Next(Some(first.back(back))));
    } else if let Some(r) = roster {
        app.add_plugins(inspect::viewer).insert_resource(r);
    } else if args.viewer.is_some() {
        app.add_plugins(character::viewer).insert_resource(character::ViewerMod(viewer_mod));
    } else if args.ball {
        app.add_plugins(sandbox::plugin);
    }
    if !menu && !args.play {
        app.add_systems(Startup, load);
    }
    if args.shot.is_some() && std::env::var_os("HST_CLIP").is_some() {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(1.0 / 60.0)));
    }
    // P140: compute threads / single-threaded schedules (`HST_COMPUTE`, `HST_EXECUTOR`)
    sched::apply(&mut app);
    app.insert_resource(args).insert_resource(ClearColor(Color::srgb(0.25, 0.3, 0.35))).add_systems(Update, (orbit, auto_shot, clouds))
        .add_systems(PostUpdate, (fixed_eye, follow, backdrops, hide_inside.in_set(hst_base::shadow::EyePasses)).chain().before(bevy::transform::TransformSystems::Propagate).before(hst_base::twin_view::sync)).run();
}

/// P50: the players' disc characters and costumes (`play::setup`'s line-up), but a mod's slots.
fn lineup(args: &Args, slot_mods: &[(usize, String)], viewer_slot: Option<usize>) -> Vec<(usize, usize)> {
    let modded: Vec<usize> = slot_mods.iter().map(|m| m.0).chain(viewer_slot).collect();
    (0..if args.singles { 2 } else { 4 })
        .filter(|i| !modded.contains(i))
        .map(|i| (args.chars.get(i).copied().unwrap_or([6, 1, 2, 3][i]), args.outfits.get(i).copied().unwrap_or(0)))
        .collect()
}

/// B550: the mods playing (`add_match`'s), each with its slot's costume number, for [`preload::mods`]; one that
/// doesn't read is left to the match's start (which says why).
fn mod_lineup(args: &Args, slot_mods: &[(usize, String)], viewer: Option<(usize, &String)>) -> Vec<(mods::Mod, usize)> {
    slot_mods
        .iter()
        .map(|(n, d)| (*n, d))
        .chain(viewer)
        .filter_map(|(n, d)| Some((mods::read(d.as_ref()).ok()?, args.outfits.get(n).copied().unwrap_or(0))))
        .collect()
}

/// B550: the online match's mods (`mm`, by match slot) with the costume numbers `flags` give their slots, for
/// [`preload::mods`].
pub fn online_mod_lineup(iso: &str, flags: &[String], mm: &mods::MatchMod) -> Vec<(mods::Mod, usize)> {
    let outfits = parse(std::iter::once(iso.to_string()).chain(flags.iter().cloned())).args.outfits;
    mm.0.iter().enumerate().filter_map(|(n, m)| Some((m.clone()?, outfits.get(n).copied().unwrap_or(0)))).collect()
}

/// The match: `play::plugin`; `--play --mod DIR [--mod-slot N]` or `--slot-mod N DIR` (any number): the mod plays
/// player N (default 1st), its costume by `--outfits`; `umpire_mod` is heard in the chair (M8f3).
fn add_match(app: &mut App, viewer_mod: Option<String>, mod_slot: usize, mut slot_mods: Vec<(usize, String)>, umpire_mod: Option<mods_umpire::Umpire>) {
    app.add_plugins(play::plugin).add_plugins(play::menu::plugin);
    if let Some(u) = umpire_mod {
        app.insert_resource(mods_umpire::MatchUmpire(u));
    }
    slot_mods.extend(viewer_mod.map(|d| (mod_slot, d)));
    if !slot_mods.is_empty() {
        let mut mm = mods::MatchMod::default();
        for (n, dir) in slot_mods {
            mm.set(n, mods::read(dir.as_ref()).unwrap_or_else(|e| panic!("{e}")));
        }
        app.insert_resource(mm);
    }
}

/// B688: `hst net … --play`'s match with the room's mods (a guest's pick, the host's own) in their match slots
/// (`netplay::flags`' order): the wire's gameplay, the looks from the mods folder or one received before, else the
/// donor stands in, as the menu's online start does.
fn cli_mods(mode: mode::Mode, iso: &str, flags: &[String], room: &net::Room) -> mode::Mode {
    let order: &[usize] = if room.doubles { &[0, 2, 1, 3] } else { &[0, 1] };
    let (roster, cache) = (mods::list(modfs::root()), mods_online::cache(iso));
    let mut mm = mods::MatchMod::default();
    for (k, &s) in order.iter().enumerate() {
        if let Some(seat) = room.seats.get(s).and_then(Option::as_ref)
            && let Some(w) = seat.pick.r#mod.as_deref()
        {
            mm.set(k, mods_online::for_match(w, mods_online::find(w, seat.pick.costume, &roster, &cache).as_deref()));
        }
    }
    if mm.0.is_empty() {
        return mode;
    }
    let (iso, early) = (iso.to_string(), online_mod_lineup(iso, flags, &mm));
    mode.and(move |app| {
        app.insert_resource(mm);
    })
    .early(move |w| preload::mods(w, &iso, &early))
}

/// The main menu as a mode (`mode.rs`).
pub fn menu_mode(app: &mut App) {
    // iOS: the disc's in (`no_disc_mode`), so the on-screen pad shows from here
    #[cfg(target_os = "ios")]
    disc::WAITING.store(false, std::sync::atomic::Ordering::Relaxed);
    app.add_systems(Startup, load).add_plugins(play::main_menu::plugin);
}

/// iOS, no disc at launch: the page saying where it goes, the folder looked at each second; once an ISO is there and
/// has stopped growing (the Files app may still be copying it in), the menu runs from it, no restart.
#[cfg(target_os = "ios")]
fn no_disc_mode(app: &mut App) {
    let look = |time: Res<Time>, mut last: Local<(f32, u64)>, mut args: ResMut<Args>, mut next: ResMut<mode::Next>| {
        last.0 += time.delta_secs();
        if last.0 < 1.0 {
            return;
        }
        last.0 = 0.0;
        let Some(iso) = disc::first_iso() else { return };
        let size = std::fs::metadata(&iso).map_or(0, |m| m.len());
        if size == 0 || std::mem::replace(&mut last.1, size) != size {
            return;
        }
        eprintln!("disc image found: {}", iso.display());
        args.iso = iso.to_string_lossy().into_owned();
        handshake::set_disc(&args.iso);
        textures::disc(&args.iso);
        releases::start(&args.iso, store::path(&args.iso, "voices"));
        // B740: a quick fade, not the slow zoom, so the pick-up shows
        next.0 = Some(mode::Mode::new(menu_mode).quick());
    };
    app.add_systems(Startup, ios::no_disc).add_systems(Update, look);
}

/// M198: a `--play` command line's match flags as the menu would give them (Save and Quit keeps them): everything
/// after the disc but the screenshot's own (`--shot`, `--shot-at`), which belong to this run.
fn match_flags(argv: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut a = argv.iter().skip(1);
    while let Some(f) = a.next() {
        match f.as_str() {
            "--shot" | "--shot-at" => _ = a.next(),
            _ => out.push(f.clone()),
        }
    }
    out
}

/// B959: what the menu's settings would add to a match's flags (`Settings::flags`), from the command line instead:
/// `hst net … --play`'s match is a menu match (`match_mode`), whose graphics come from its flags alone.
fn cli_match_flags(gfx: &graphics::Graphics, upscale: bool, music: bool) -> Vec<String> {
    let on = [(!upscale, "--no-upscale"), (music, "--music")].into_iter().filter(|(on, _)| *on).map(|(_, f)| f.to_string());
    on.chain(gfx.flags()).collect()
}

/// The menu's match in this app: `flags` read as on the command line (the settings' `--no-upscale` and
/// graphics flags take effect here); its quit comes back to `back`.
pub fn match_mode(iso: &str, flags: &[String], back: mode::Mode) -> mode::Mode {
    bug_record::match_started(flags);
    let Cli { mut args, gfx, upscale, viewer_mod, mod_slot, slot_mods, swap_hands, names, handicaps, offbeat, umpire_mod, court_mod, .. } = parse(std::iter::once(iso.to_string()).chain(flags.iter().cloned()));
    textures::set(iso, upscale);
    let cover = loading::cover(args.iso.clone(), args.court, court_mod.as_ref().and_then(|c| c.loading_picture()));
    let (iso, early) = (args.iso.clone(), lineup(&args, &slot_mods, viewer_mod.is_some().then_some(mod_slot)));
    let early_mods = mod_lineup(&args, &slot_mods, viewer_mod.as_ref().map(|d| (mod_slot, d)));
    graphics::MESH.store(gfx.mesh, std::sync::atomic::Ordering::Relaxed);
    graphics::SHADING.store(gfx.shading && !gfx.original, std::sync::atomic::Ordering::Relaxed);
    // M198: kept for Save and Quit, which starts the match again from them
    let start = play::save_game::StartFlags(flags.to_vec());
    let challenge = play::challenge_setup::Flags::from_args(flags);
    let first_server = play::first_server::FirstServer::from_args(flags);
    mode::Mode::new(move |app| {
        app.insert_resource(gfx);
        app.insert_resource(start.clone());
        app.insert_resource(challenge.clone());
        app.insert_resource(first_server);
        // the app's own `--shot` goes on through the match
        let old = app.world().resource::<Args>();
        (args.shot, args.shot_at) = (old.shot.clone(), old.shot_at);
        app.insert_resource(args).insert_resource(swap_hands).insert_resource(names).insert_resource(handicaps).insert_resource(offbeat).add_systems(Startup, load);
        add_match(app, viewer_mod, mod_slot, slot_mods, umpire_mod);
        court_mod::add(app, court_mod);
    })
    .back(back)
    .cover(cover)
    .early(move |world| {
        preload::characters(world, &iso, &early);
        preload::mods(world, &iso, &early_mods);
    })
}

fn load(
    mut commands: Commands,
    args: Res<Args>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut gs_materials: ResMut<Assets<gs::GsMaterial>>,
    seed: Option<Res<handshake::MatchSeed>>,
    court_mod: Option<Res<mods_court::MatchCourt>>,
) {
    let mut iso = Iso::open(&args.iso).expect("open iso");
    let root = commands
        .spawn((GameSpace, Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::PI)), Visibility::default()))
        .id();
    // M8f6: under a court mod the layout court is set up as ever (its sim, weather and generators) but not drawn
    let root = court_mod.map_or(root, |_| commands.spawn((court_mod::DiscCourt, Transform::default(), Visibility::Hidden, ChildOf(root))).id());
    let mut bounds = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    // HST_ONLY / HST_SKIP: substring filters on model paths, for bisecting what draws what
    let only = std::env::var("HST_ONLY").ok();
    let not = std::env::var("HST_SKIP").ok();
    let skip = move |n: &str| {
        n.contains("debug")
            || n.contains("holeend")
            || only.as_deref().is_some_and(|o| !n.contains(o))
            || not.as_deref().is_some_and(|o| n.contains(o))
    };
    if let Some(n) = args.stage {
        load_court(&mut commands, &mut iso, &args, n, root, &skip, seed.map(|s| s.0), &mut images, &mut meshes, &mut gs_materials);
        // the background figures are `play::npcs`'s
        bounds = (Vec3::splat(-20.0), Vec3::splat(20.0));
    }
    for path in &args.archives {
        let data = iso.read(path).expect("archive on disc");
        for (_, parts) in gs_models(&data, |n| !skip(n), &mut images) {
            for (mesh, _) in &parts {
                if let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                    for v in p {
                        let p = Vec3::new(v[0], -v[1], -v[2]);
                        bounds = (bounds.0.min(p), bounds.1.max(p));
                    }
                }
            }
            let parts = add_parts(parts, &mut meshes, &mut gs_materials);
            spawn_parts(&mut commands, root, &parts, Transform::default());
        }
    }
    if args.ball && !args.play {
        let data = iso.read("CMN/GAME.XB").expect("ball archive on disc");
        let parts: Vec<_> = models(&data, |n| n.ends_with("ball1.mdl"), &mut images)
            .into_iter()
            .flat_map(|(_, p)| p)
            .map(|(mesh, material)| (Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.add(material))))
            .collect();
        let ball = commands.spawn((sandbox::BallView, Transform::default(), Visibility::default())).id();
        for part in parts {
            commands.entity(ball).with_child(part);
        }
        commands.entity(root).add_child(ball);
    }
    let (focus, radius) = if bounds.0.x <= bounds.1.x {
        ((bounds.0 + bounds.1) / 2.0, (bounds.1 - bounds.0).length().max(1.0))
    } else {
        (Vec3::ZERO, 10.0)
    };
    info!("bounds {bounds:?}");
    // HST_VIEW_Y: with `--radius`, look at this height (a head, for hair clips); HST_VIEW_YAW/HST_VIEW_PITCH the angles
    let lift = std::env::var("HST_VIEW_Y").ok().and_then(|y| y.parse().ok()).unwrap_or(0.0);
    let (focus, radius) = args.radius.map_or((focus, radius), |r| (Vec3::Y * lift, r));
    commands.spawn((
        Camera3d::default(),
        // the PS2 writes its colours as they are
        bevy::core_pipeline::tonemapping::Tonemapping::Linear, // P143: 0.19's None (0.20's None also drops dither and the clamp)
        Projection::Perspective(PerspectiveProjection { far: 20_000.0, ..default() }),
        Transform::default(),
        // play mode: broadcast view from behind the near (your) baseline
        if args.play { Orbit { focus: Vec3::new(0.0, 0.0, 2.0), radius: 24.0, yaw: std::f32::consts::PI, pitch: -0.38 } } else { Orbit { focus, radius, yaw: std::env::var("HST_VIEW_YAW").ok().and_then(|y| y.parse().ok()).unwrap_or(0.6), pitch: std::env::var("HST_VIEW_PITCH").ok().and_then(|y| y.parse().ok()).unwrap_or(-0.4) } },
    ));
}

/// The parts spawned under `root` as one entity at `t`.
fn spawn_parts(commands: &mut Commands, root: Entity, parts: &[(Handle<Mesh>, Handle<gs::GsMaterial>)], t: Transform) -> Entity {
    let e = commands.spawn((t, Visibility::default())).id();
    for (m, mat) in parts {
        commands.entity(e).with_child((Mesh3d(m.clone()), MeshMaterial3d(mat.clone())));
    }
    commands.entity(root).add_child(e);
    e
}

/// Court `n` (`--stage`) under `root`: its models, weather and generators, plants, shade map and clouds.
#[allow(clippy::too_many_arguments)]
fn load_court(
    commands: &mut Commands,
    iso: &mut Iso,
    args: &Args,
    n: u32,
    root: Entity,
    skip: &impl Fn(&str) -> bool,
    seed: Option<hst_sim::rng::Seed>,
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    gs_materials: &mut Assets<gs::GsMaterial>,
) {
    let dir = format!("COURT/{n:02}");
    // the game's season is 1 in singles (hole archive SSN1/HOL01.XB, which differs by the net), 0 in doubles
    let season = args.singles as usize;
    // the shade map's collision world (court 7 has no shade map), read before the models are built: its read peaks
    // on top of what's live (B647)
    let mut shade_world = (n != 7).then(|| hst_sim::court::world(iso, n));
    // P135: structures that play their own motion (court 5's carts' wheels, court 6's horses), by plant record
    let mut posed: std::collections::HashMap<usize, _> = hst_sim::court::drawn(iso, n, season).into_iter().collect();
    let CourtLibrary { library, mut anims, sky_colour, hole_box, raw_models, model_shapes, mut morphs } =
        court_library(iso, n, args.singles, skip, &posed.keys().copied().collect::<Vec<_>>(), images, meshes, gs_materials);
    // the season's fog on every court material (FGE batches use it)
    let envir = iso.read(&format!("{dir}/CMN.XB")).ok().and_then(|d| {
        let arc = Archive::parse(&d).ok()?;
        arc.read(arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&format!("envir_c{n:02}.dat")))?).ok()
    });
    // the fogs, light, clear colour and ground shadow follow the weather (`weather::apply`)
    let sun = shadow::Sun::read(iso, n as usize);
    let (cnf, bin) = (iso.read("SYSTEM.CNF").expect("SYSTEM.CNF"), iso.read("ZZBIN/GAME.BIN").expect("GAME.BIN"));
    let exe = hst_data::exe::Game::new(&cnf, &bin).expect("supported disc");
    let today = match_weather(commands, iso, args, &exe, n, seed);
    let mut look = weather::CourtLook {
        envir: envir.clone().unwrap_or_default(),
        sky: None,
        looks: exe.weather_looks(),
        players: exe.player_light(n),
        bg: Default::default(),
        skies: Default::default(),
        holes: Default::default(),
        decals: Default::default(),
        acc: Vec::new(),
        clo: Vec::new(),
        last: None,
        mix: None,
    };
    let (list, plants) = court_layout(iso, n as usize).expect("court layout");
    // the court load shifts the hole model's vertex colours in HSL by the court's and the hole's envir
    let hole_envir = iso.read(&format!("{dir}/GRD01.XB")).ok().and_then(|d| {
        let arc = Archive::parse(&d).ok()?;
        arc.read(arc.entries.iter().find(|e| e.name.to_ascii_lowercase().ends_with(&format!("envir_c{n:02}_h01.dat")))?).ok()
    });
    let hole_hsl = envir.as_deref().zip(hole_envir.as_deref()).and_then(|(c, h)| gs::hole_hsl(c, h));
    // the ground stands at the origin, sky/clo/acc/bg follow the camera (`backdrops`); props are placed from the
    // plant records
    // the entry list names every hole variant; this layout is hole 01
    let this_hole = |e: &&layout::Entry| e.dir != "hole" || e.stem.contains("_h01");
    // the hole's ground model is the one shadow receiver
    // the game loads every in-season sky but draws only the first; its colour also clears the screen
    let mut sky = None;
    let (mut shade_frame, mut shade_casters) = (None, Vec::new());
    // B893: the hole model the players cast their own shadows on, for a court with no shade map (court 7)
    let (mut ground_hole, mut players_ground) = (None, false);
    for e in list.iter().filter(|e| matches!(e.dir.as_str(), "hole" | "bg")).filter(this_hole).filter(|e| layout::in_season(&e.stem, season)) {
        if e.stem.contains("_sky") {
            if sky.is_some() {
                continue;
            }
            sky = sky_colour.get(&e.stem).copied();
        }
        // the sun-shade map frames the hole model (court 7 has none)
        if e.dir == "hole" && hole_box.contains_key(&e.stem) {
            ground_hole = Some(e.stem.clone());
        }
        if let Some(&(lo, hi)) = hole_box.get(&e.stem).filter(|_| e.dir == "hole" && n != 7) {
            shade_frame = Some((hst_sim::shade::Frame::new(lo, hi, 1.0, [0.0; 3]), e.stem.clone()));
        }
        if let Some(parts) = library.get(&e.stem) {
            if let Some(hsl) = hole_hsl.filter(|_| e.dir == "hole") {
                shift_colours(parts, meshes, hsl);
            }
            let id = spawn_parts(commands, root, parts, Transform::default());
            if let Some(i) = (e.dir == "bg").then(|| ["_sky", "_clo", "_acc", "_bg"].iter().position(|k| e.stem.contains(k))).flatten() {
                let (yaw, lift) = gs::backdrop(envir.as_deref().unwrap_or_default(), hole_envir.as_deref(), i);
                commands.entity(id).insert(Backdrop { yaw, lift });
                // B75: they stand at the eye (+ lift), so by mesh centre their blended draws could sort after the
                // effects and billboards, which write no Z, and cover them; the game draws them first, at the far
                // end of Z (GS dump, court 10). A constant keeps their order among themselves (by lift).
                for (_, m) in parts {
                    if let Some(mut m) = gs_materials.get_mut(m) {
                        m.order = BACKDROP;
                    }
                }
            }
            let set = if e.dir == "hole" { &mut look.holes } else if e.stem.contains("_sky") { &mut look.skies } else { &mut look.bg };
            set.extend(parts.iter().map(|(_, m)| m.id()));
            if e.stem.contains("_acc") {
                look.acc.push(id);
            } else if e.stem.contains("_clo") {
                look.clo.push(id);
            }
            // the hole model's own .UVA/.MTA play from the start (water, waterfalls)
            if let Some((anim, tags)) = anims.remove(&e.stem).filter(|(a, _)| e.dir == "hole" && !a.is_empty()) {
                let parts = parts.iter().zip(tags).map(|((_, m), t)| (m.clone(), t)).collect();
                let morph = morphs.remove(&e.stem).filter(|m| !m.meshes.is_empty());
                let id = commands.spawn(court_anim::Playing { anim, parts }).id();
                if let Some(m) = morph {
                    commands.entity(id).insert(m);
                }
            }
        }
    }
    look.sky = sky;
    if let Some(sun) = sun {
        commands.insert_resource(sun);
    }
    let mut placed = std::collections::HashSet::new();
    for (k, p) in plants.iter().enumerate() {
        let Some(e) = layout::resolve(&list, p, season) else { continue };
        if !matches!(e.dir.as_str(), "tree" | "prop" | "structure" | "billboard") {
            continue; // creatures/gallery are animated NPCs, dmy are markers
        }
        let Some(parts) = library.get(&e.stem) else { continue };
        placed.insert(e.stem.clone());
        let stem = &e.stem;
        let s = if p.scale > 0.0 { p.scale } else { 1.0 };
        // the world matrix the game draws it with: yaw, plus the code's tilt and extra turn (`world::place`)
        let (m, post) = hst_sim::world::place(p.category, p.pos, p.yaw, p.code);
        let t = if post {
            Transform::from_translation(Vec3::from(p.pos)).with_rotation(Quat::from_rotation_y(p.yaw))
        } else {
            Transform::from_matrix(Mat4::from_cols_array_2d(&m))
        }
        .with_scale(Vec3::splat(s));
        let shape = model_shapes.get(&e.stem).cloned().unwrap_or_default();
        let near = matches!(e.dir.as_str(), "tree" | "prop");
        let whole = matches!(e.dir.as_str(), "structure" | "billboard");
        let cast = p.code[3] != b'0' && (17..=19).contains(&p.category);
        let own = posed.remove(&k).zip(raw_models.get(stem)).zip(anims.get(stem)).and_then(|((motion, (model, _)), (anim, tags))| {
            spawn_posed(commands, root, t, motion, model, |mi, pi| anim.uv_track(mi, pi), tags, parts, meshes)
        });
        let (e, parts) = match &own {
            Some((e, own)) => (*e, own),
            None => (spawn_parts(commands, root, parts, t), parts),
        };
        // B185: the Grand Palais end houses: the match camera behind your baseline sits inside one
        if stem.starts_with("w-house") {
            let b = parts.iter().filter_map(|(m, _)| bevy::camera::primitives::MeshAabb::get_aabb(meshes.get(m)?)).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), a| (lo.min(a.min().into()), hi.max(a.max().into())));
            commands.entity(e).insert(HideInside { lo: b.0, hi: b.1, at: t.compute_affine().inverse() });
        }
        // B303: trees and props that come right up in front of the lens are hidden (`net_hide::in_front`)
        if near && !play::net_hide::picked(p.category, p.pos) {
            let (lo, hi) = placed_box(parts, meshes, &t);
            if lo.cmple(hi).all() {
                commands.entity(e).insert(play::net_hide::NearBox { lo, hi });
            }
        }
        // B887: structures and billboards too (Alpine Heights' umpire chair at the net post), in cut-aways only
        if whole && !play::net_hide::picked(p.category, p.pos) {
            let (lo, hi) = placed_box(parts, meshes, &t);
            if lo.cmple(hi).all() {
                commands.entity(e).insert((play::net_hide::NearBox { lo, hi }, play::net_hide::CutawayOnly));
            }
        }
        if play::net_hide::picked(p.category, p.pos) {
            commands.entity(e).insert(play::net_hide::HideNearCamera);
        } else if play::net_hide::tested(p.category, p.code) {
            commands.entity(e).insert(play::net_hide::HideAroundEye { pos: p.pos, prop: None });
        }
        if cast {
            commands.entity(e).insert(shadow::Caster);
            // B351: one whose shadow can't reach the court drops it at Shadows Low
            let (lo, hi) = placed_box(parts, meshes, &t);
            if !sun.as_ref().is_some_and(|sun| lo.cmple(hi).all() && shadow::reaches_court(lo, hi, sun.dir)) {
                commands.entity(e).insert(shadow::Minor);
            }
            if let Some(sun) = &sun {
                shade_casters.push(hst_sim::shade::Caster::new(&shape, p, &sun.axes));
            }
        }
        // ponytail: the net's shadow is too thin for the sun's shadow map, so its triangles are flattened along
        // the sun onto the ground (game y 0) and drawn black at the shadow's strength through the texture's
        // alpha (`weather::apply`); not the game's shadow-texture pass (P17v7, dropped)
        if let Some(sun) = sun.filter(|_| stem.starts_with("znet")) {
            let decal = net_decal(parts, t, &sun, meshes, gs_materials, &mut look);
            spawn_parts(commands, root, &decal, Transform::default());
        }
    }
    // a placed structure's own .UVA plays from the start too (court 4's waterfall, waterbox), one clock per model
    // over its shared materials
    for stem in placed {
        if let (Some((anim, tags)), Some(parts)) = (anims.remove(&stem).filter(|(a, _)| !a.is_empty()), library.get(&stem)) {
            let parts = parts.iter().zip(tags).map(|((_, m), t)| (m.clone(), t)).collect();
            let id = commands.spawn(court_anim::Playing { anim, parts }).id();
            // B678a: and its `.MOR` (palm leaves, grass, trees), every copy in step on the shared meshes
            if let Some(m) = morphs.remove(&stem).filter(|m| !m.meshes.is_empty()) {
                commands.entity(id).insert(m);
            }
        }
    }
    look.sky = sky;
    if envir.is_some() {
        commands.insert_resource(look);
    }
    if let (Some((frame, hole)), Some(_)) = (shade_frame, sun)
        && let Some((model, Some(mats))) = raw_models.get(&hole)
        && let Some(world) = shade_world.take()
    {
        // B605: a court whose collision can't be read gets no shade map (the match says why, `court_load`)
        // G2: Shadows Original draws the props' shadows the game's way
        shadow::projected::spawn(commands, root, &shade_casters, model, mats);
        players_ground = true;
        match world {
            Ok(world) => commands.insert_resource(shade::build(frame, &shade_casters, model, mats, world)),
            Err(e) => error!("court {n} shade map: {e}"),
        }
    }
    // B893: a court with no shade map (court 7) still has its players cast their own sharp shadows on its hole, along
    // its sun
    if let (false, Some(hole), Some(_)) = (players_ground, ground_hole, sun)
        && let Some((model, Some(mats))) = raw_models.get(&hole)
    {
        shadow::players::spawn_ground(commands, root, model, mats);
    }
    // clouds: singles only (the game makes them in doubles too but neither moves nor draws them)
    if args.singles {
        let models: Vec<_> = list.iter().filter(|e| e.dir == "cloud" && layout::in_season(&e.stem, season)).filter_map(|e| library.get(&e.stem)).collect();
        if !models.is_empty() {
            let models = models.into_iter().cloned().collect();
            // laid out from the setup's draws (`clouds`)
            commands.insert_resource(Clouds { list: Vec::new(), degrees: today.degrees, speed: today.speed, ticks: 0.0, models, root, rain: exe.rain_clouds().1 });
        }
    }
}

/// `parts`' meshes and materials added, one handle pair per material.
fn add_parts(parts: Vec<(Mesh, Vec<gs::GsMaterial>)>, meshes: &mut Assets<Mesh>, materials: &mut Assets<gs::GsMaterial>) -> Vec<(Handle<Mesh>, Handle<gs::GsMaterial>)> {
    let mut out = Vec::new();
    for (m, mats) in parts {
        let m = meshes.add(m);
        out.extend(mats.into_iter().map(|mat| (m.clone(), materials.add(mat))));
    }
    out
}

/// A court's models off its archives, built once: the drawn parts and their animations, and what the sky, the
/// shade map and the shadows read off the raw models.
struct CourtLibrary {
    library: std::collections::HashMap<String, Vec<(Handle<Mesh>, Handle<gs::GsMaterial>)>>,
    anims: std::collections::HashMap<String, (hst_sim::court_anim::CourtAnim, Vec<(usize, usize)>)>,
    sky_colour: std::collections::HashMap<String, [f32; 3]>,
    hole_box: std::collections::HashMap<String, ([f32; 3], [f32; 3])>,
    /// the posed structures' and the hole's models; its materials and textures only for the hole (the shade map's)
    raw_models: std::collections::HashMap<String, (mdl::Model, Option<mtl::Mtl>)>,
    model_shapes: std::collections::HashMap<String, hst_sim::shade::Shape>,
    /// B678: the meshes each model's `.MOR` moves (court 2's surf washing up the beach)
    morphs: std::collections::HashMap<String, court_anim::Morph>,
}

/// Court `n`'s library: every model its layout spawns (`skip` aside), from its common, ground and hole archives;
/// `posed`: the plant records whose structures play their own motion.
#[allow(clippy::too_many_arguments)]
fn court_library(
    iso: &mut Iso,
    n: u32,
    singles: bool,
    skip: &impl Fn(&str) -> bool,
    posed: &[usize],
    images: &mut Assets<Image>,
    meshes: &mut Assets<Mesh>,
    gs_materials: &mut Assets<gs::GsMaterial>,
) -> CourtLibrary {
    let dir = format!("COURT/{n:02}");
    let season = singles as usize;
    let mut library = std::collections::HashMap::new();
    let mut anims = std::collections::HashMap::new();
    let mut morphs = std::collections::HashMap::new();
    let mut sky_colour = std::collections::HashMap::new();
    let (mut hole_box, mut raw_models) = (std::collections::HashMap::new(), std::collections::HashMap::new());
    let mut model_shapes = std::collections::HashMap::new();
    let archives: Vec<_> = ["CMN.XB", "GRD01.XB", if singles { "SSN1/HOL01.XB" } else { "HOL01.XB" }]
        .map(|name| iso.read(&format!("{dir}/{name}")).expect("court archive on disc"))
        .into();
    for data in &archives {
        for_models(data, |n| n.contains("_sky"), |stem, model, mats| {
            sky_colour.insert(stem, sky_top(&model, &mats));
        });
    }
    // Z2: only the models the court below spawns are built (the archives hold every hole, season and sky variant)
    let layout = court_layout(iso, n as usize);
    let wanted = layout.as_ref().map(|(list, plants)| court_models(list, plants, season, singles, &sky_colour));
    let holes: std::collections::HashSet<&str> = layout.iter().flat_map(|(list, _)| list.iter().filter(|e| e.dir == "hole").map(|e| e.stem.as_str())).collect();
    let posed: std::collections::HashSet<&str> = layout.iter().flat_map(|(list, plants)| posed.iter().filter_map(|&k| layout::resolve(list, plants.get(k)?, season)).map(|e| e.stem.as_str())).collect();
    let keep = |n: &str| !skip(n) && wanted.as_ref().is_none_or(|w| w.contains(n.rsplit(['\\', '/']).next().unwrap_or(n).trim_end_matches(".mdl")));
    // B647: each model is built and added as it's read, and only the hole's textures outlive it (the browser's
    // court load peaked at every kept model's textures and meshes held at once); each archive goes once read
    for data in archives {
        gs_models_anim(&data, keep, images, |stem, parts, anim, model, mats| {
            // the sun-shade map: the hole model's box frames it, the casters' triangles shade it
            hole_box.insert(stem.clone(), shade::packet_box(&model));
            model_shapes.insert(stem.clone(), hst_sim::shade::Shape::new(&model, &mats));
            let tags: Vec<_> = parts.iter().flat_map(|(_, g, t)| std::iter::repeat_n(*t, g.len())).collect();
            let parts = add_parts(parts.into_iter().map(|(m, g, _)| (m, g)).collect(), meshes, gs_materials);
            if !anim.morph_weights().is_empty() {
                let mut done = std::collections::HashSet::new();
                let moved = parts.iter().zip(&tags).filter(|((h, _), _)| done.insert(h.id())).filter_map(|((h, _), &(mi, pi))| {
                    let packets = &model.materials[mi];
                    let key = |p: usize| batch_key(&packets[p], anim.uv_track(mi, p));
                    let offsets = morph_offsets((0..packets.len()).filter(|&p| key(p) == key(pi)).map(|p| &packets[p]), &model);
                    court_anim::MorphMesh::new(meshes.get(h)?, h.id(), &offsets)
                });
                morphs.insert(stem.clone(), court_anim::Morph { meshes: moved.collect() });
            }
            anims.insert(stem.clone(), (anim, tags));
            library.insert(stem.clone(), parts);
            let hole = holes.contains(stem.as_str());
            if hole || posed.contains(stem.as_str()) {
                raw_models.insert(stem, (model, hole.then_some(mats)));
            }
        });
    }
    CourtLibrary { library, anims, sky_colour, hole_box, raw_models, model_shapes, morphs }
}

/// The match's weather schedule and generators, from court `n`'s odds and the match seed (`seed`: online, the host's);
/// the weather of its first game.
fn match_weather(commands: &mut Commands, iso: &mut Iso, args: &Args, exe: &hst_data::exe::Game, n: u32, seed: Option<hst_sim::rng::Seed>) -> hst_sim::weather::Game {
    let o = exe.weather_odds(n);
    let odds = hst_sim::weather::Odds { cloudy: o[0], cloudy_len: [o[1], o[2]], rain: o[3], rain_len: [o[4], o[5]], no_border: o[7] != 0, heavy: o[8] != 0 };
    let ((directions, speed), (chance, kind)) = (exe.wind(n), exe.gusts(n));
    let wind = hst_sim::weather::Wind { chance, kind, directions, speed };
    // a match: `--games`, `--sets` (`play` keeps `Weather::game` on the games played)
    let players = if !args.play { 1 } else if args.singles { 2 } else { 4 };
    // the game seeds its MT19937 with a `rand()` output when it sets the match up; `HST_WEATHER_SEED` gives it
    // directly (slot 5's was 0x28c7c4a1)
    // the menus' `rand()` calls before the match are the confirmation screen's flame (`rng::MenuFlame`), drawing
    // every frame it's up from P1's pick (`main_menu::flame`); a match started without the menus takes a
    // clock-picked count of draws instead
    // online, the host's seed (`handshake::MatchSeed`, or `hst net`'s room seed) is taken as is
    // B890: a replay of one match takes its recorded seed
    let seed = seed.or_else(bug_record::replay_seed).unwrap_or_else(|| {
        std::env::var("HST_WEATHER_SEED").ok().and_then(|s| u32::from_str_radix(s.trim_start_matches("0x"), 16).ok()).or_else(play::netplay::seed).map_or_else(
            || {
                play::main_menu::flame::rand().map_or_else(
                    || hst_sim::rng::Seed::after((bug_record::dice() % 65536) as u32),
                    |mut rand| hst_sim::rng::Seed { shared: rand.next(), rand },
                )
            },
            hst_sim::rng::Seed::shared,
        )
    });
    bug_record::note_seed(&seed);
    let r = seed.rand;
    let mut mt = hst_sim::weather::Mt::new(seed.shared);
    let schedule = hst_sim::weather::schedule(&odds, &wind, args.games, args.sets, players, || mt.next());
    // the match goes on drawing from the same generators (with a given seed, `rand()` is taken as at boot)
    let mut rngs = hst_sim::rng::Rngs::new(r, mt);
    // the setup's own `rand()` calls: the lens flare, the sound manager, the clouds and the effects seed. The
    // clouds are made only with in-season cloud models: at the setup in singles, then at its first weather (B782)
    let fixed = std::env::var("HST_WEATHER").ok().and_then(|w| w.parse().ok());
    let first = fixed.unwrap_or(schedule[0].weather);
    let sky = match_sky(iso, n, args.singles, schedule.map(|g| g.weather), fixed, exe.rain_clouds().0);
    let (effects, mut draws) = rngs.setup_rand(setup_clouds(sky.as_ref(), args.singles, SETUP_MADE));
    play::set_effects_seed(effects);
    commands.insert_resource(play::MatchRng(rngs));
    // the clouds on screen are the last set made
    *SKY.lock().unwrap() = sky.map(|sky| {
        let shown = draws.split_off(draws.len() - 5 * sky.made_count(first));
        Sky { draws: Some((first, shown)), ..sky }
    });
    let w = weather::Weather { schedule, game: 0, fixed };
    let today = w.today();
    commands.insert_resource(w);
    today
}

/// The net's shadow decal: its triangles flattened along the sun onto the ground, drawn black through the texture's
/// alpha (its materials go in `look.decals`).
fn net_decal(
    parts: &[(Handle<Mesh>, Handle<gs::GsMaterial>)],
    t: Transform,
    sun: &shadow::Sun,
    meshes: &mut Assets<Mesh>,
    gs_materials: &mut Assets<gs::GsMaterial>,
    look: &mut weather::CourtLook,
) -> Vec<(Handle<Mesh>, Handle<gs::GsMaterial>)> {
    let mut done = std::collections::HashSet::new();
    parts.iter().filter(|(m, _)| done.insert(m.id())).filter_map(|(m, g)| {
        let mut mesh = meshes.get(m)?.clone();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else { return None };
        for v in pos {
            // what lies under the floor (the indoor court's mirrored net, game y > 0) casts nothing: it folds onto
            // the foot of the net instead of a second hatch on the other side
            let w = t.transform_point(Vec3::from(*v));
            let w = w.with_y(w.y.min(0.0));
            *v = (w - sun.dir * (w.y / sun.dir.y) - Vec3::Y * 0.01).to_array();
        }
        let mut g = gs_materials.get(g)?.clone();
        g.key = gs::GsKey { modulate: true, test: gs::Test::Never, blend: Some(hst_data::mtl::Blend::Normal), fog: false, cull: false, ..g.key };
        (g.uniform.color, g.uniform.highlight, g.uniform.shadow) = (Vec4::ZERO, 0.0, 0.0);
        // the game's net shadow is a 128² shadow texture over the whole net (~10 cm texels): soft, no strands. The
        // net mesh's levels 4 up blur its cords into that shade; at full detail a high sun (the indoor court's)
        // packs them into a hatched strip along the net's foot
        if g.uniform.screen_lod != 0.0 {
            g.uniform.screen_lod = 4.0;
        }
        let g = gs_materials.add(g);
        look.decals.insert(g.id());
        Some((meshes.add(mesh), g))
    }).collect()
}

/// The placed box of `parts` under `t`: their meshes' boxes' corners, moved.
fn placed_box(parts: &[(Handle<Mesh>, Handle<gs::GsMaterial>)], meshes: &Assets<Mesh>, t: &Transform) -> (Vec3, Vec3) {
    let corners = parts.iter().filter_map(|(m, _)| bevy::camera::primitives::MeshAabb::get_aabb(meshes.get(m)?)).flat_map(|a| (0..8).map(move |i| Vec3::from(a.center) + Vec3::from(a.half_extents) * Vec3::new([-1.0, 1.0][i & 1], [-1.0, 1.0][i >> 1 & 1], [-1.0, 1.0][i >> 2])));
    corners.map(|c| t.transform_point(c)).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), c| (lo.min(c), hi.max(c)))
}

/// A sky's colour where the game reads it: the top-most vertex (smallest game y, the last of equals)
/// colour × its material colour / 128, in 0..255.
fn sky_top(model: &mdl::Model, mats: &mtl::Mtl) -> [f32; 3] {
    let mut top = (f32::MAX, [0.0; 3]);
    for (mi, pk) in model.materials.iter().enumerate() {
        let m = mats.materials.get(mi).map_or([1.0; 4], |m| m.color);
        for v in pk.iter().flat_map(|p| &p.vertices) {
            if v.pos[1] <= top.0 {
                top = (v.pos[1], std::array::from_fn(|i| v.color[i] as f32 * m[i]));
            }
        }
    }
    top.1
}

/// Like [`models`], drawn as the GS draws them ([`gs`]): one mesh per material and batch PRIM, its texture raw and
/// wrapped per the MDL's material header.
fn gs_models(data: &[u8], keep: impl Fn(&str) -> bool, images: &mut Assets<Image>) -> Vec<(String, Vec<(Mesh, Vec<gs::GsMaterial>)>)> {
    let mut out = Vec::new();
    gs_models_anim(data, keep, images, |stem, parts, _, _, _| out.push((stem, parts.into_iter().map(|(m, g, _)| (m, g)).collect())));
    out
}

/// The model stems the court load spawns from `library` (the same picks as its loops): this hole's in-season ground and
/// backdrops up to the first sky with a colour, the props the plant records resolve to, and in singles the in-season
/// clouds.
fn court_models(
    list: &[layout::Entry],
    plants: &[layout::Placement],
    season: usize,
    singles: bool,
    sky_colour: &std::collections::HashMap<String, [f32; 3]>,
) -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    let mut sky = false;
    for e in list.iter().filter(|e| matches!(e.dir.as_str(), "hole" | "bg") && (e.dir != "hole" || e.stem.contains("_h01")) && layout::in_season(&e.stem, season)) {
        if e.stem.contains("_sky") {
            if sky {
                continue;
            }
            sky = sky_colour.contains_key(&e.stem);
        }
        out.insert(e.stem.clone());
    }
    for p in plants {
        if let Some(e) = layout::resolve(list, p, season).filter(|e| matches!(e.dir.as_str(), "tree" | "prop" | "structure" | "billboard")) {
            out.insert(e.stem.clone());
        }
    }
    if singles {
        out.extend(list.iter().filter(|e| e.dir == "cloud" && layout::in_season(&e.stem, season)).map(|e| e.stem.clone()));
    }
    out
}

/// [`gs_models`] with each model's `.UVA`/`.MTA` ([`court_anim`]): meshes are further split per UV track, and each
/// part carries the (material, packet) its animation is read from. Each model goes to `f` as it's built, with its
/// parsed model and materials.
fn gs_models_anim(
    data: &[u8],
    keep: impl Fn(&str) -> bool,
    images: &mut Assets<Image>,
    mut f: impl FnMut(String, Vec<(Mesh, Vec<gs::GsMaterial>, (usize, usize))>, hst_sim::court_anim::CourtAnim, mdl::Model, mtl::Mtl),
) {
    let arc = Archive::parse(data).expect("xb archive");
    let tracks = |stem: &str, ext: &str, width| {
        let suffix = format!("{stem}.{ext}");
        let e = arc.entries.iter().find(|e| e.name.rsplit(['\\', '/']).next().is_some_and(|n| n.eq_ignore_ascii_case(&suffix)))?;
        hst_data::mor::parse(&arc.read(e).ok()?, width).ok()
    };
    for_models(data, keep, |stem, model, mats| {
        let _pre = textures::prefetch(&mats);
        let anim = hst_sim::court_anim::CourtAnim::new(&model, tracks(&stem, "uva", 4).as_ref(), tracks(&stem, "mta", 1).as_ref(), &mats.materials)
            .with_morphs(&model, tracks(&stem, "mor", 1).as_ref());
        // P32: a hole material whose alpha the `.MTA` animates, or whose texture a live reload can change, keeps its
        // blended draws whole
        let fixed_alpha = tracks(&stem, "mta", 1).is_none() && std::env::var_os("HST_TEXTURE_RELOAD").is_none();
        // B762: nor does a model whose `.MTA` can raise a material's alpha drop its batches' alpha-0 triangles
        let no_mta = tracks(&stem, "mta", 1).is_none();
        let mut parts = Vec::new();
        for (mi, packets) in model.materials.iter().enumerate() {
            let Some(mat) = mats.materials.get(mi) else { continue };
            let wrap = model.wrap.get(mi).copied().unwrap_or([0, 0]);
            // B161: see-through texels blended rather than cut (the hole, TEST 20..29) and no GS levels: our own
            let padded = mat.texture.and_then(|t| pow2(&mats.textures[t]));
            let tex = |t: usize| padded.as_ref().unwrap_or(&mats.textures[t]);
            let own_mips = (stem.contains("_h01_") || (20..=29).contains(&i16::from_le_bytes([mat.header[0x1e], mat.header[0x1f]])))
                .then(|| mat.texture.and_then(|t| cutout_mips(tex(t))))
                .flatten();
            let texture = mat.texture.map(|i| {
                let mut img = image(tex(i));
                img.texture_descriptor.format = TextureFormat::Rgba8Unorm;
                // the mip levels TEX1 MXL lets the GS use; gs.wesl picks one from the view depth
                let t = tex(i);
                if !t.mips.is_empty() && !t.rgba.is_empty() {
                    img.texture_descriptor.mip_level_count = 1 + t.mips.len() as u32;
                    img.data.as_mut().unwrap().extend(t.mips.iter().flatten());
                } else if let Some(levels) = &own_mips {
                    img.texture_descriptor.mip_level_count = 1 + levels.len() as u32;
                    img.data.as_mut().unwrap().extend(levels.iter().flatten());
                }
                // GS CLAMP: 0 repeat; 1 clamp; 2 region clamp over the whole texture (as the game sets it) = clamp
                let mode = |w: u8| if w == 0 { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge };
                img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: mode(wrap[0]),
                    address_mode_v: mode(wrap[1]),
                    ..ImageSamplerDescriptor::linear()
                });
                textures::add_mtl(images, img, &mats.textures[i])
            });
            let key = |pi: usize| batch_key(&packets[pi], anim.uv_track(mi, pi));
            let mut keys: Vec<_> = (0..packets.len()).map(|pi| (key(pi), pi)).collect();
            keys.sort();
            keys.dedup_by_key(|k| k.0);
            for (k, first) in keys {
                let Some(mesh) = mesh((0..packets.len()).filter(|&pi| key(pi) == k).map(|pi| &packets[pi]), &model) else { continue };
                // the court's hole model (`hole/<court>_h01_s….mdl`) is the one drawn faded
                let mut draws = gs::GsMaterial::for_court_batch(mat, k.0, texture.clone(), stem.contains("_h01_"));
                // ponytail: 1 km per material outweighs any view-depth gap on a court
                if stem.contains("_h01_") { draws.iter_mut().for_each(|g| g.order = -1.0e6 + mi as f32 * 1.0e3); }
                draws.iter_mut().for_each(|g| (g.uniform.lod_k, g.uniform.unlit) = (model.lod_k.get(mi).copied().unwrap_or(0.0), (k.3 != 0) as u8 as f32));
                if own_mips.is_some() {
                    draws.iter_mut().for_each(|g| g.uniform.screen_lod = 1.0);
                }
                // B762: a batch whose every draw leaves alpha 0 as it was keeps only the triangles with Af above 0 (court
                // 1's fence: 12 of 119 drawn twice, blended, for nothing); not a scrolling one (`.UVA`), nor the net,
                // whose mesh the net's shadow decal reuses with its own alpha
                let mesh = if !stem.contains("_h01_") && !stem.starts_with("znet") && no_mta && k.1.is_none() && draws.iter().all(gs::GsMaterial::blank_at_zero) {
                    let Some(m) = drop_blank_triangles(mesh, mat.color[3]) else { continue };
                    m
                } else {
                    mesh
                };
                // P32: each of the hole's two draws keeps only the triangles with a pixel it can draw (the indoor
                // court's floor is faded, its walls solid); a scrolling texture (`.UVA`) keeps them all
                let mut split = Vec::new();
                if stem.contains("_h01_") && fixed_alpha && k.1.is_none() {
                    let see = texture.as_ref().and_then(|t| images.get(t)).and_then(gs::SeeThrough::new);
                    if let (Some(Indices::U32(idx)), true) = (mesh.indices(), texture.is_none() || see.is_some()) {
                        let alpha: Vec<f32> = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                            Some(bevy::mesh::VertexAttributeValues::Float32x4(c)) => c.iter().map(|c| c[3]).collect(),
                            _ => Vec::new(),
                        };
                        let uv: &[[f32; 2]] = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                            Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) => uv,
                            _ => &[],
                        };
                        let can = |test| gs::hole_triangles(test, idx, &alpha, uv, mat.color[3], see.as_ref());
                        let (ge, lt) = (can(gs::Test::Ge80), can(gs::Test::Lt80));
                        // where every pixel passes A ≥ 0x80 the test is left out (an opaque draw without discard:
                        // tile GPUs' hidden-surface removal works on it)
                        let mut whole = Vec::new();
                        for g in std::mem::take(&mut draws) {
                            let pieces: Vec<(gs::GsMaterial, Vec<bool>)> = match g.key.test {
                                gs::Test::Lt80 => vec![(g, lt.clone())],
                                gs::Test::Ge80 => {
                                    let always = gs::GsMaterial { key: gs::GsKey { test: gs::Test::Always, ..g.key }, ..g.clone() };
                                    vec![(always, lt.iter().map(|&l| !l).collect()), (g, ge.iter().zip(&lt).map(|(&g, &l)| g && l).collect())]
                                }
                                _ => vec![(g, vec![true; idx.len() / 3])],
                            };
                            for (g, keep) in pieces {
                                if keep.iter().all(|&k| k) {
                                    whole.push(g);
                                } else if keep.iter().any(|&k| k) {
                                    let kept: Vec<u32> = idx.chunks(3).zip(&keep).filter(|(_, k)| **k).flat_map(|(t, _)| t.iter().copied()).collect();
                                    let mut part = mesh.clone();
                                    part.insert_indices(Indices::U32(kept));
                                    split.push((part, vec![g], (mi, first)));
                                }
                            }
                        }
                        draws = whole;
                    }
                }
                if !draws.is_empty() {
                    parts.push((mesh, draws, (mi, first)));
                }
                parts.extend(split);
            }
        }
        f(stem, parts, anim, model, mats);
    });
}

/// B762: `mesh` without its triangles whose three vertices have Af 0 ([`gs::drawn_triangles`], material alpha
/// `colour_a`); `None` when none is left.
fn drop_blank_triangles(mut mesh: Mesh, colour_a: f32) -> Option<Mesh> {
    let Some(Indices::U32(idx)) = mesh.indices() else { return Some(mesh) };
    let alpha: Vec<f32> = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
        Some(bevy::mesh::VertexAttributeValues::Float32x4(c)) => c.iter().map(|c| c[3]).collect(),
        _ => Vec::new(),
    };
    let keep = gs::drawn_triangles(idx, &alpha, colour_a);
    if keep.iter().all(|&k| k) {
        return Some(mesh);
    }
    let kept: Vec<u32> = idx.chunks(3).zip(&keep).filter(|(_, k)| **k).flat_map(|(t, _)| t.iter().copied()).collect();
    if kept.is_empty() {
        return None;
    }
    mesh.insert_indices(Indices::U32(kept));
    Some(mesh)
}

/// [`gs::hsl_shift`] on these parts' vertex colours (PS2 units, 0x80 = 1.0), each mesh once.
fn shift_colours(parts: &[(Handle<Mesh>, Handle<gs::GsMaterial>)], meshes: &mut Assets<Mesh>, hsl: [i32; 3]) {
    let mut done = std::collections::HashSet::new();
    for (m, _) in parts.iter().filter(|(m, _)| done.insert(m.id())) {
        let Some(bevy::mesh::VertexAttributeValues::Float32x4(col)) = meshes.get_mut(m).and_then(|m| m.into_inner().attribute_mut(Mesh::ATTRIBUTE_COLOR)) else { continue };
        for c in col {
            let rgb = gs::hsl_shift(std::array::from_fn(|i| (c[i] * 128.0) as u8), hsl);
            c[..3].copy_from_slice(&rgb.map(|x| x as f32 / 128.0));
        }
    }
}

/// B161: a see-through texture the GS samples at its top level only (no MXL levels), such as Academy Grounds'
/// chain-link fence (1-texel wires): its own mip chain, colour weighted by alpha, so wires thinner than a pixel fade
/// out evenly instead of popping in and out as the camera moves (gs.wesl `screen_lod`). `None` for opaque textures
/// and ones that have levels.
/// ponytail: only for draws that blend their see-through texels (an averaged alpha just reads as fainter); a pure
/// cut-out (TEST 10..19, the trees' leaves) would thin out, so those keep the GS's single level
fn cutout_mips(t: &mtl::Texture) -> Option<Vec<Vec<u8>>> {
    if !t.mips.is_empty() || t.rgba.is_empty() || t.rgba.chunks(4).all(|c| c[3] == 255) {
        return None;
    }
    let (mut w, mut h, mut prev) = (t.width as usize, t.height as usize, t.rgba.clone());
    let mut out = Vec::new();
    while w > 1 || h > 1 {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                let mut acc = [0u32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = &prev[(((2 * y + dy).min(h - 1)) * w + (2 * x + dx).min(w - 1)) * 4..][..4];
                    (0..3).for_each(|i| acc[i] += p[i] as u32 * p[3] as u32);
                    acc[3] += p[3] as u32;
                }
                let o = &mut next[(y * nw + x) * 4..][..4];
                (0..3).for_each(|i| o[i] = (acc[i] + acc[3] / 2).checked_div(acc[3]).unwrap_or(0) as u8);
                o[3] = ((acc[3] + 2) / 4) as u8;
            }
        }
        out.push(next.clone());
        (w, h, prev) = (nw, nh, next);
    }
    Some(out)
}

/// The texture padded to the power-of-two size the GS samples it over (TEX0 TW/TH) by repeating its last column and
/// row, or `None` if it already is one. B287: court 8's midground hedge is 256×320 with UVs over 512 rows; stretched
/// over 320 its cut-out tree tops fell off the top of the strip, leaving a flat-topped wall against the sky (court 3's
/// backdrop, 192 of 256 rows, too).
/// ponytail: the GS reads whatever VRAM holds past the stored rows; the UVs seen stay inside them, so edge texels do
fn pow2(t: &mtl::Texture) -> Option<mtl::Texture> {
    let (w, h) = (t.width.max(1).next_power_of_two(), t.height.max(1).next_power_of_two());
    if (w, h) == (t.width, t.height) || t.rgba.is_empty() {
        return None;
    }
    let pad = |px: &[u8], (sw, sh): (u32, u32), (dw, dh): (u32, u32)| {
        let mut out = Vec::with_capacity((4 * dw * dh) as usize);
        for y in 0..dh {
            for x in 0..dw {
                out.extend_from_slice(&px[4 * (y.min(sh - 1) * sw + x.min(sw - 1)) as usize..][..4]);
            }
        }
        out
    };
    let level = |l: usize| ((t.width >> l).max(1), (t.height >> l).max(1));
    let to = |l: usize| ((w >> l).max(1), (h >> l).max(1));
    Some(mtl::Texture {
        width: w,
        height: h,
        rgba: pad(&t.rgba, level(0), to(0)),
        mips: t.mips.iter().enumerate().map(|(l, m)| pad(m, level(l + 1), to(l + 1))).collect(),
        psm: t.psm,
        levels: Vec::new(),
        clut: Vec::new(),
    })
}

/// The sky's clouds and the wind they drift on (`--stage` in singles).
#[derive(Resource)]
struct Clouds {
    list: Vec<hst_sim::clouds::Cloud>,
    degrees: f32,
    speed: f32,
    /// 60 Hz ticks owed.
    ticks: f32,
    /// The court's cloud models and where they hang.
    models: Vec<Vec<(Handle<Mesh>, Handle<gs::GsMaterial>)>>,
    root: Entity,
    /// The heavy-rain layout (`exe::Game::rain_clouds`).
    rain: [f32; 3],
}

#[derive(Component)]
/// Index into `Clouds::list` and each part's own material colour.
struct CloudView(usize, Vec<Vec4>);

/// Drifts the clouds at 60 Hz on the game's wind; each stands at its place relative to the camera, fades out near
/// the edge and darkens in rain. Laid out from the setup's and each weather change's draws (`point_clouds`): heavy
/// rain makes them low and many.
fn clouds(
    mut commands: Commands,
    time: Res<Time>,
    mut sky: Option<ResMut<Clouds>>,
    weather: Option<Res<weather::Weather>>,
    camera: Query<&GlobalTransform, With<Orbit>>,
    mut views: Query<(Entity, &CloudView, &mut Transform, &Children)>,
    parts: Query<&MeshMaterial3d<gs::GsMaterial>>,
    mut materials: ResMut<Assets<gs::GsMaterial>>,
    graphics: Option<Res<graphics::Graphics>>,
    mut shown: Query<&mut Visibility, With<CloudView>>,
) {
    let (Some(sky), Ok(camera)) = (sky.as_mut(), camera.single()) else { return };
    let sparse = graphics.as_ref().is_some_and(|g| !g.scenery);
    let today = weather.map(|w| w.today()).unwrap_or_default();
    (sky.degrees, sky.speed) = (today.degrees, today.speed);
    let made = SKY.lock().unwrap().as_mut().and_then(|s| s.draws.take());
    if let Some((w, draws)) = made {
        for (e, ..) in &views {
            commands.entity(e).despawn();
        }
        let (_, y0, y1, _) = hst_sim::weather::cloud_layout(w, (0, sky.rain));
        sky.list = hst_sim::clouds::spawn(&draws, sky.models.len(), [y0 * 40.0, y1 * 40.0]);
        for (i, k) in sky.list.iter().enumerate() {
            let rot = Quat::from_rotation_x(std::f32::consts::PI) * Quat::from_rotation_y(k.yaw);
            let bases = sky.models[k.model].iter().map(|(_, m)| materials.get(m).map_or(Vec4::ONE, |m| m.uniform.color)).collect();
            let e = commands.spawn((CloudView(i, bases), Transform::from_rotation(rot).with_scale(Vec3::splat(40.0)), Visibility::default())).id();
            for (m, mat) in &sky.models[k.model] {
                // its own material: the fade scales its alpha; clouds draw without fog
                let mut mat = materials.get(mat).expect("cloud material").clone();
                mat.key.modulate = true;
                mat.uniform.fog = gs::NO_FOG;
                // the game builds each cloud with object flags 3: alpha and VU1's unlit path
                mat.uniform.unlit = 1.0;
                // B75: with the backdrops, before everything else
                mat.order = BACKDROP;
                // and sets its TEST to GEQUAL 0x60, FB_ONLY on fail (mode 25's split at 0x70 moved down)
                mat.key.test = match mat.key.test {
                    gs::Test::Ge70 => gs::Test::Ge60,
                    gs::Test::Lt70 => gs::Test::Lt60,
                    t => t,
                };
                commands.entity(e).with_child((Mesh3d(m.clone()), MeshMaterial3d(materials.add(mat))));
            }
            commands.entity(sky.root).add_child(e);
        }
        return;
    }
    sky.ticks += time.delta_secs() * 60.0;
    while sky.ticks >= 1.0 {
        sky.ticks -= 1.0;
        let (d, s) = (sky.degrees, sky.speed);
        hst_sim::clouds::tick(&mut sky.list, d, s);
    }
    // game space is Bevy's turned a half-turn about X
    let eye = camera.translation() * Vec3::new(1.0, -1.0, -1.0);
    let tint = hst_sim::weather::cloud_tint(today.weather);
    for (e, v, mut t, children) in &mut views {
        // B1038: Court Life off draws every third cloud (all of them still drift, so turning it on mid-match fits)
        let keep = cloud_kept(v.0, sparse);
        if let Ok(mut vis) = shown.get_mut(e) {
            vis.set_if_neq(if keep { Visibility::Inherited } else { Visibility::Hidden });
        }
        if !keep {
            continue;
        }
        let k = &sky.list[v.0];
        t.translation = Vec3::from(k.pos) + eye;
        let fade = hst_sim::clouds::fade(k);
        for (c, base) in children.iter().zip(&v.1) {
            // VU1 (flag bit 0): A = vc.a·mat.a·fade, highlight 0; the weather tint scales the light colour, the same
            // product (court 10 GS dump, research/journal/2026-10-07-p17-court-rendering/scripts/p17s7_cloud_gs.py)
            // B1037: only a changed colour is written (a written material re-makes its uniforms and bind group)
            if let Ok(m) = parts.get(c) {
                let color = (base.truncate() * tint).extend(base.w * fade);
                asset_write::write_if_changed(&mut materials, &m.0, color, |m| m.uniform.color, |m, c| m.uniform.color = c);
            }
        }
    }
}

/// Whether cloud `i` of the sky's list is drawn: all of them, or with Court Life off (`sparse`) every third, a third
/// of the draws spread over the whole list.
fn cloud_kept(i: usize, sparse: bool) -> bool {
    !sparse || i.is_multiple_of(3)
}

/// A model not drawn while the eye is inside its box (model space `lo..hi`, `at` = game space → model space).
/// From inside a Grand Palais end house (B185) its walls are all back faces, but the clock on its end façade pokes
/// through the wall, so its casing's back half drew a ∧ in mid-court; the original shows only the court there (its
/// GS output has no prim nearer than the floor at that spot).
/// ponytail: by eye, not the original's rule (not found: its VU1 clip pass accepts those triangles); only the houses.
/// B683: hidden from the cameras only (`shadow::EyeHidden`), its shadow stays.
#[derive(Component)]
#[require(hst_base::shadow::EyeHidden)]
struct HideInside {
    lo: Vec3,
    hi: Vec3,
    at: bevy::math::Affine3A,
}

fn hide_inside(camera: Query<&Transform, With<Orbit>>, mut models: Query<(&HideInside, &mut hst_base::shadow::EyeHidden)>) {
    let Ok(camera) = camera.single() else { return };
    let eye = camera.translation * Vec3::new(1.0, -1.0, -1.0);
    for (h, mut v) in &mut models {
        let e = h.at.transform_point3(eye);
        hst_base::shadow::EyeHidden::set(&mut v, hst_base::shadow::EyeHidden::INSIDE, e.cmpge(h.lo).all() && e.cmple(h.hi).all());
    }
}

/// Runs after every Update camera move, so the backdrop never lags the camera by a frame. With a second view on
/// (split screen) each backdrop mesh gets a twin standing at that view's eye instead.
#[allow(clippy::type_complexity)]
fn backdrops(
    camera: Query<&Transform, (With<Orbit>, Without<Backdrop>)>,
    mut models: Query<(Entity, &Backdrop, &mut Transform)>,
    children: Query<&Children>,
    parts: Query<(&Transform, &ChildOf, Has<hst_base::twin_view::Billboard>), (With<Mesh3d>, Without<Backdrop>, Without<Orbit>, Without<hst_base::twin_view::TwinOf>)>,
    globals: Query<&GlobalTransform>,
    mut second: hst_base::twin_view::Second,
    mut commands: Commands,
) {
    let Ok(camera) = camera.single() else { return };
    // game space is Bevy's turned a half-turn about X
    let eye = camera.translation * Vec3::new(1.0, -1.0, -1.0);
    let shift = second.eye().map(|e| e.translation - camera.translation);
    for (e, b, mut t) in &mut models {
        *t = Transform::from_translation(eye + Vec3::Y * b.lift).with_rotation(Quat::from_rotation_y(b.yaw));
        let Some(shift) = shift else { continue };
        // the twin is the mesh moved by the eyes' difference (world space), said in its parent's space
        for c in children.iter_descendants(e) {
            let Ok((local, parent, turned)) = parts.get(c) else { continue };
            if !turned {
                commands.entity(c).insert(hst_base::twin_view::Billboard::TURNED);
            }
            let to_parent = globals.get(parent.parent()).map_or(Mat3::IDENTITY, |g| Mat3::from(g.affine().matrix3).inverse());
            second.pose(c, Transform { translation: local.translation + to_parent * shift, ..*local });
        }
    }
}

/// `HST_EYE=ex,ey,ez,fx,fy,fz,dx,dy,dz,t`: hold the camera at a view read from the original's RAM (game space: eye,
/// forward, down rows, t = tan of the horizontal half field of view), shown like the match camera (`play` keeps
/// 4:3's height), for `--shot` checks against `tools/screenshot.sh` from the same camera.
fn fixed_eye(mut camera: Query<(&mut Transform, &mut Projection), With<Orbit>>, window: Query<&Window>) {
    let Some(v) = std::env::var("HST_EYE").ok().map(|e| e.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 10) else { return };
    let Ok((mut t, mut proj)) = camera.single_mut() else { return };
    // game space → Bevy: (x, -y, -z)
    let b = |i: usize| Vec3::new(v[i], -v[i + 1], -v[i + 2]);
    *t = Transform::from_translation(b(0)).looking_to(b(3), -b(6));
    let aspect = window.single().map_or(16.0 / 9.0, crate::play::widescreen::scene_aspect);
    if let Projection::Perspective(p) = &mut *proj {
        p.fov = 2.0 * (v[9] * 0.75f32.max(1.0 / aspect)).atan();
    }
}

/// `HST_FOLLOW=radius,yaw,height`: the camera trails the first spring-haired (mod) rig from `radius` m at `yaw`
/// (world, radians) looking at `height` m over its root, for hair clips (M132).
fn follow(mut camera: Query<&mut Transform, With<Orbit>>, rigs: Query<(&character::Rig, &GlobalTransform)>) {
    let Some(v) = std::env::var("HST_FOLLOW").ok().map(|e| e.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 3) else { return };
    let Some((_, at)) = rigs.iter().find(|(r, _)| r.data.noise.as_ref().is_some_and(|c| !c.springs.is_empty())) else { return };
    let Ok(mut t) = camera.single_mut() else { return };
    let focus = at.translation() + Vec3::Y * v[2];
    *t = Transform::from_translation(focus + Vec3::new(v[1].sin(), 0.25, v[1].cos()) * v[0]).looking_at(focus, Vec3::Y);
}

/// B892: the folder hst-log.txt goes in: the player's data folder, or a replay's scratch one (its `HST_DATA`, which
/// [`disc::data_dir`] doesn't follow), so a replay doesn't rotate the player's own log away. Call after `store::init`.
#[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
fn log_dir(iso: &str) -> std::path::PathBuf {
    if bug_record::replaying() { store::dir(iso) } else { disc::data_dir() }
}

/// B758: under Steam (`SteamDeck=1`, or stderr a pipe or socket, which Steam hands to journald) stderr, where the log
/// lines go, goes on where it went and into `dir/hst-log.txt` too (the launch before's kept as
/// `hst-log-previous.txt`; stdout stays as it is), with the frame-rate log on, so a Deck has the fps, stall and slow-frame lines as a file. Call before the app's threads start,
/// after `logfile::unwatched_to` (which has already sent an unwatched launch's output to the file).
#[cfg(all(unix, not(any(target_os = "ios", target_os = "android"))))]
fn steam_log_to(dir: &std::path::Path) {
    use std::io::{IsTerminal, Read, Write};
    use std::os::fd::{AsFd, AsRawFd};
    use std::os::unix::fs::FileTypeExt;
    unsafe extern "C" {
        fn dup2(old: i32, new: i32) -> i32;
    }
    let err = std::io::stderr();
    if err.is_terminal() {
        return;
    }
    let Ok(orig) = err.as_fd().try_clone_to_owned() else { return };
    let mut orig = std::fs::File::from(orig);
    let kind = orig.metadata().map(|m| m.file_type()).ok();
    let piped = kind.is_some_and(|k| k.is_fifo() || k.is_socket());
    let deck = std::env::var("SteamDeck").is_ok_and(|v| v == "1");
    // a file on stderr (`2>log`, or the unwatched launch's hst-log.txt) is a log already
    if kind.is_some_and(|k| k.is_file()) || !(piped || deck) {
        return;
    }
    let _ = std::fs::create_dir_all(dir);
    // B850b: this launch's own log, shown as hst-log.txt unless it's a `--shot` run
    let Some(mut file) = hst_base::logfile::launch_log(dir) else { return };
    let Ok((mut rx, tx)) = std::io::pipe() else { return };
    // SAFETY: dup2 of a pipe this function opened onto stderr, before any other thread of ours writes
    if unsafe { dup2(tx.as_raw_fd(), 2) } < 0 {
        return;
    }
    drop(tx);
    // every line to both: the pipe (journald) as before, and the file; a closed pipe doesn't stop the file
    std::thread::spawn(move || {
        let mut buf = [0u8; 8192];
        while let Ok(n @ 1..) = rx.read(&mut buf) {
            let _ = orig.write_all(&buf[..n]);
            let _ = file.write_all(&buf[..n]);
        }
    });
    hst_base::FPS_LOG.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// `HST_FPS=1`: every 5 s, the frame rate and the slowest frame to stderr, and each frame over 33 ms as it happens
/// (for profiling, P23, Z1).
fn log_fps(time: Res<Time<Real>>, mut acc: Local<(u32, f32, f32, f32)>, mut dts: Local<Vec<f32>>) {
    let dt = time.delta_secs();
    if time.elapsed_secs() > 0.0 {
        dts.push(dt);
    }
    // a stutter: any frame over two 60 Hz frames, with when it happened
    if dt > 1.0 / 30.0 {
        stall::diag!("slow frame {:.1} ms at {:.2} s", dt * 1e3, time.elapsed_secs());
    }
    *acc = (acc.0 + 1, acc.1 + dt, acc.2.max(dt), acc.3);
    if acc.1 >= 5.0 {
        stall::diag!("fps {:.1} (slowest frame {:.1} ms) at {:.0} s", acc.0 as f32 / acc.1, acc.2 * 1e3, time.elapsed_secs());
        stall::diag!("{}", frame_spread(&mut dts));
        dts.clear();
        // the process's CPU time (all threads) per frame: steadier than fps on a busy machine
        #[cfg(not(target_os = "ios"))]
        let cpu = std::fs::read_to_string("/proc/self/stat").ok().and_then(|s| {
            let f: Vec<u64> = s.rsplit_once(')')?.1.split_whitespace().skip(11).take(2).filter_map(|v| v.parse().ok()).collect();
            Some(f.iter().sum::<u64>() as f32 * 10.0)
        });
        #[cfg(target_os = "ios")]
        let cpu = Some(ios::cpu_ms());
        #[cfg(target_os = "ios")]
        stall::diag!("thermal {}", ios::thermal());
        if let Some(cpu) = cpu {
            stall::diag!("cpu {:.2} ms/frame", (cpu - acc.3) / acc.0 as f32);
            acc.3 = cpu;
        }
        *acc = (0, 0.0, 0.0, acc.3);
    }
}

/// P44: the spread of a run of frame times (s): percentiles, the 1 % / 0.1 % lows (the fps of the slowest 1 % / 0.1 %
/// of frames, averaged) and the mean change from one frame to the next (pacing: an even 4 ms/4 ms/4 ms run is 0, a
/// 2/6/2/6 one 4 at the same mean fps).
fn frame_spread(dts: &mut [f32]) -> String {
    if dts.len() < 2 {
        return "frames: too few".into();
    }
    let n = dts.len();
    let jitter = dts.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>() / (n - 1) as f32;
    let mean = dts.iter().sum::<f32>() / n as f32;
    let sd = (dts.iter().map(|d| (d - mean) * (d - mean)).sum::<f32>() / n as f32).sqrt();
    dts.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f32| dts[((n as f32 * p) as usize).min(n - 1)] * 1e3;
    let low = |p: f32| {
        let k = ((n as f32 * p).ceil() as usize).max(1);
        k as f32 / dts[n - k..].iter().sum::<f32>()
    };
    format!(
        "frames ms: mean {:.2} sd {:.2} p50 {:.2} p90 {:.2} p99 {:.2} p99.9 {:.2} max {:.2} jitter {:.2} | 1% low {:.0} fps, 0.1% low {:.0} fps ({n} frames)",
        mean * 1e3,
        sd * 1e3,
        pct(0.5),
        pct(0.9),
        pct(0.99),
        pct(0.999),
        dts[n - 1] * 1e3,
        jitter * 1e3,
        low(0.01),
        low(0.001)
    )
}

/// `HST_FPS=1` too (B276): every 5 s, how many images (and their bytes), meshes, materials and entities there are,
/// to see a leak grow over a match.
fn log_assets(w: &World, mut next: Local<f32>) {
    let now = w.resource::<Time<Real>>().elapsed_secs();
    if now < *next {
        return;
    }
    *next = now + 5.0;
    let images = w.get_resource::<Assets<Image>>();
    let bytes: usize = images.iter().flat_map(|a| a.iter()).map(|(_, i)| i.data.as_ref().map_or(0, Vec::len)).sum();
    let n = |k: Option<usize>| k.unwrap_or(0);
    stall::diag!(
        "assets at {now:.0} s: {} images ({} kB on CPU), {} meshes, {} std materials, {} fx materials, {} entities",
        n(images.map(|a| a.len())),
        bytes / 1024,
        n(w.get_resource::<Assets<Mesh>>().map(|a| a.len())),
        n(w.get_resource::<Assets<StandardMaterial>>().map(|a| a.len())),
        n(w.get_resource::<Assets<effects::Fx>>().map(|a| a.len())),
        w.entities().len(),
    );
    // the GPU's own allocations (Vulkan/DX12)
    if let Some(r) = w.get_resource::<bevy::render::renderer::RenderDevice>().and_then(|d| d.wgpu_device().generate_allocator_report()) {
        stall::diag!("gpu at {now:.0} s: {} kB in {} allocations, {} kB reserved", r.total_allocated_bytes / 1024, r.allocations.len(), r.total_reserved_bytes / 1024);
    }
}

/// `HST_KEYS="2:Enter 9:Escape 10:ArrowDown 11:Enter 15:shot=a.png"`: at each real-time second a key is pressed for one
/// frame (Enter, Space, Escape, Arrow*, Digit1–4, KeyK, KeyL, KeyO, KeyW/A/S/D, KeyC, F10) or the window saved, for unattended runs across modes (`--shot` takes one and quits).
/// `KEY*S` holds it S seconds (`5:KeyD*3` walks 1P right). `size=W,H` resizes the window (logical px) mid-run.
/// `HST_KEYS=@FILE`: the steps are read from FILE every frame, so a test driver can append to it while the app runs; there
/// a step's number is the seconds after the step before it (`0:Enter` presses Enter as soon as it's written).
fn scripted_keys(mut commands: Commands, mut window: Query<&mut Window, With<bevy::window::PrimaryWindow>>, time: Res<Time<Real>>, mut keys: ResMut<ButtonInput<KeyCode>>, mut done: Local<usize>, mut pressed_at: Local<f32>, mut hold: Local<f32>, mut last_step: Local<f32>) {
    let script = std::env::var("HST_KEYS").unwrap_or_default();
    let fed = script.strip_prefix('@').map(|f| std::fs::read_to_string(f).unwrap_or_default());
    let script = fed.clone().unwrap_or(script);
    let steps: Vec<_> = script.split_whitespace().filter_map(|s| s.split_once(':')).collect();
    for k in [KeyCode::Enter, KeyCode::Space, KeyCode::Escape, KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight, KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::KeyK, KeyCode::KeyL, KeyCode::KeyO, KeyCode::KeyN, KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD, KeyCode::Tab, KeyCode::KeyM, KeyCode::KeyQ, KeyCode::KeyE, KeyCode::F10, KeyCode::F6, KeyCode::F7] {
        // held through at least one 60 Hz menu tick (a fast display's frame may fall between two)
        if keys.pressed(k) && !keys.just_pressed(k) && time.elapsed_secs() - *pressed_at >= hold.max(1.0 / 30.0) {
            keys.release(k);
        }
    }
    let Some(&(at, what)) = steps.get(*done) else { return };
    let at = at.parse::<f32>().unwrap_or(f32::MAX) + if fed.is_some() { *last_step } else { 0.0 };
    if time.elapsed_secs() < at {
        return;
    }
    *done += 1;
    *last_step = time.elapsed_secs();
    info!("HST_KEYS: {what}");
    let (what, secs) = what.split_once('*').map_or((what, 0.0), |(w, s)| (w, s.parse().unwrap_or(0.0)));
    let key = match what {
        "Enter" => KeyCode::Enter,
        "Space" => KeyCode::Space,
        "Escape" => KeyCode::Escape,
        "ArrowUp" => KeyCode::ArrowUp,
        "ArrowDown" => KeyCode::ArrowDown,
        "ArrowLeft" => KeyCode::ArrowLeft,
        "ArrowRight" => KeyCode::ArrowRight,
        // the default emote keys (B252)
        "Digit1" => KeyCode::Digit1,
        "Digit2" => KeyCode::Digit2,
        "Digit3" => KeyCode::Digit3,
        "Digit4" => KeyCode::Digit4,
        // ○, a slice (a curve serve)
        "KeyK" => KeyCode::KeyK,
        // △, a lob; in a replay Change Camera (B992)
        "KeyL" => KeyCode::KeyL,
        // B558: the select's and lobby's Settings key
        "KeyO" => KeyCode::KeyO,
        // Start on the select and in a lobby
        "KeyN" => KeyCode::KeyN,
        "KeyW" => KeyCode::KeyW,
        "KeyA" => KeyCode::KeyA,
        "KeyS" => KeyCode::KeyS,
        "KeyD" => KeyCode::KeyD,
        // the select's Singles / Doubles
        "Tab" => KeyCode::Tab,
        // B1141: the local select's Mode menu
        "KeyM" => KeyCode::KeyM,
        // Settings' page tabs
        "KeyQ" => KeyCode::KeyQ,
        "KeyE" => KeyCode::KeyE,
        // the camera switch (Select, B651)
        "KeyC" => KeyCode::KeyC,
        // F104: mod test mode's free camera and test menu
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        // the HUD on/off (M98); a scripted F10 turns the key on (B505)
        "F10" => {
            play::no_hud::KEY.store(true, std::sync::atomic::Ordering::Relaxed);
            KeyCode::F10
        }
        _ => {
            if let Some(path) = what.strip_prefix("shot=") {
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(std::path::PathBuf::from(path)));
            } else if let Some((w, h)) = what.strip_prefix("size=").and_then(|s| s.split_once(','))
                && let (Ok(w), Ok(h), Ok(mut win)) = (w.parse::<f32>(), h.parse::<f32>(), window.single_mut())
            {
                win.resolution.set(w, h);
            }
            return;
        }
    };
    keys.press(key);
    *pressed_at = time.elapsed_secs();
    *hold = secs;
}

/// T35: the bug recording's part of the app: its keys taken before the loading screen's hush drops a frame's presses, the
/// loading screen's state at each frame's end, and a replay's end quits.
fn bug_record_systems(app: &mut App) {
    app.add_plugins(bug_record::plugin);
    app.configure_sets(PreUpdate, bug_record::Keys.before(mode::hush));
    app.add_systems(Last, (|w: &mut World| bug_record::set_covered(mode::covered(w))).in_set(bug_record::Covered));
    if bug_record::replaying() {
        app.add_systems(Last, |mut commands: Commands, mut exit: MessageWriter<AppExit>, mut told: Local<bool>| {
            if bug_record::replay_done() && !std::mem::replace(&mut *told, true) {
                info!("HST_REPLAY: done");
                commands.insert_resource(mode::Quit);
                exit.write(AppExit::Success);
            }
        });
    }
}

fn auto_shot(mut commands: Commands, args: Res<Args>, time: Res<Time>, mut taken: Local<bool>, mut clip: Local<usize>, mut exit: MessageWriter<AppExit>) {
    let Some(path) = &args.shot else { return };
    // HST_CLIP=N: N frames from `--shot-at` on, OUT_0000.png… (the clock steps 1/60 s a frame)
    if let Some(n) = std::env::var("HST_CLIP").ok().and_then(|n| n.parse::<usize>().ok()) {
        let frame = |i: usize| path.replace(".png", &format!("_{i:04}.png"));
        if *clip < n && time.elapsed_secs() >= args.shot_at {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(frame(*clip)));
            *clip += 1;
        }
        if *clip == n && std::path::Path::new(&frame(n - 1)).exists() {
            commands.insert_resource(mode::Quit);
            exit.write(AppExit::Success);
        }
        return;
    }
    if !*taken && time.elapsed_secs() >= args.shot_at {
        *taken = true;
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
    }
    // the save is asynchronous: wait for the file
    if *taken && std::path::Path::new(path).exists() {
        commands.insert_resource(mode::Quit);
        exit.write(AppExit::Success);
    }
}

/// The window's icon (taskbar, title bar; Wayland takes it from `hst.desktop` by the window's name instead), set once
/// the window exists. `icon/hst-128.rgba` is crates/hst/icon/icon.png at 128×128.
#[cfg(not(target_arch = "wasm32"))]
fn window_icon(mut done: Local<bool>, _main_thread: bevy::ecs::system::NonSendMarker) {
    if *done {
        return;
    }
    bevy::winit::WINIT_WINDOWS.with_borrow(|w| {
        for win in w.windows.values() {
            let icon = winit::window::Icon::from_rgba(include_bytes!("../icon/hst-128.rgba").to_vec(), 128, 128).ok();
            win.set_window_icon(icon);
            *done = true;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P44: an even run has no jitter and its lows at its fps; a 2/6 ms alternation has the same mean but 4 ms jitter,
    /// and one 20 ms hitch in 1000 frames is the 0.1 % low.
    #[test]
    fn frame_spread_lows_and_jitter() {
        let even = frame_spread(&mut [0.004; 1000]);
        assert!(even.contains("mean 4.00 sd 0.00") && even.contains("jitter 0.00") && even.contains("1% low 250 fps, 0.1% low 250 fps"), "{even}");
        let alt: Vec<f32> = (0..1000).map(|i| if i % 2 == 0 { 0.002 } else { 0.006 }).collect();
        let alt = frame_spread(&mut alt.clone());
        assert!(alt.contains("mean 4.00") && alt.contains("jitter 4.00") && alt.contains("1% low 167 fps"), "{alt}");
        let mut hitch = vec![0.004; 1000];
        hitch[500] = 0.020;
        let hitch = frame_spread(&mut hitch);
        assert!(hitch.contains("max 20.00") && hitch.contains("0.1% low 50 fps"), "{hitch}");
    }

    /// M8f3: `--umpire-mod DIR` plays the mod over its donor (the donor in the chair unless `--umpire` says
    /// otherwise, as the menu's and the online room's always do); `--umpire-mod-id` of a mod not installed: none.
    /// M198: a command line's match flags leave the disc and the screenshot out.
    #[test]
    fn net_play_keeps_the_command_lines_graphics() {
        // B959: `hst net … --play --fps 120 --no-vsync` played uncapped with vsync: its match parsed default graphics
        let cli = parse(["x.iso", "--fps", "120", "--no-vsync", "--scale", "67", "--music"].map(String::from).into_iter());
        let extra = cli_match_flags(&cli.gfx, cli.upscale, cli.args.music);
        let m = parse(std::iter::once("x.iso".to_string()).chain(extra));
        assert_eq!((m.gfx.fps, m.gfx.vsync, m.gfx.scale, m.args.music), (120, false, 67, true));
        assert_eq!(m.gfx.flags(), cli.gfx.flags());
    }

    /// F104: `--mod-test` turns mod test mode on (its binds: `play::mod_test`'s own test).
    #[test]
    fn mod_test_flag() {
        let c = parse(["x.iso", "--mod", "starter", "--play", "--court", "4", "--mod-test"].iter().map(|s| s.to_string()));
        assert!(play::mod_test::ON.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(c.viewer_mod.as_deref(), Some("starter"));
        play::mod_test::ON.store(false, std::sync::atomic::Ordering::Relaxed);
    }

    #[test]
    fn match_flags_drop_the_shot() {
        let v = |f: &[&str]| f.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(match_flags(&v(&["x.iso", "--play", "--shot", "a.png", "--court", "3", "--shot-at", "9"])), v(&["--play", "--court", "3"]));
    }

    #[test]
    fn umpire_mod_flags() {
        let dir = std::env::temp_dir().join(format!("hst-umpire-flag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"kind":"umpire","id":"u","name":"U","donor":1}"#).unwrap();
        let cli = |f: &[&str]| parse(["x.iso", "--play"].iter().chain(f).map(|s| s.to_string()));
        let d = dir.display().to_string();
        let c = cli(&["--umpire-mod", &d]);
        assert_eq!((c.args.umpire, c.umpire_mod.map(|u| u.id)), (1, Some("u".into())));
        let c = cli(&["--umpire", "3", "--umpire-mod", &d]);
        assert_eq!((c.args.umpire, c.umpire_mod.is_some()), (3, true));
        let c = cli(&["--umpire", "2", "--umpire-mod-id", "not-installed-anywhere"]);
        assert_eq!((c.args.umpire, c.umpire_mod.is_none()), (2, true));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// M8f6: `--court-mod DIR` plays on the mod's layout court unless `--stage`/`--court` say otherwise; a broken
    /// one is dropped (the disc court plays).
    #[test]
    fn court_mod_flags() {
        let dir = std::env::temp_dir().join(format!("hst-court-flag-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"kind":"court","id":"c","name":"C","layout":4}"#).unwrap();
        std::fs::write(dir.join("court.glb"), b"x").unwrap();
        let cli = |f: &[&str]| parse(["x.iso", "--play"].iter().chain(f).map(|s| s.to_string()));
        let d = dir.display().to_string();
        let c = cli(&["--court-mod", &d]);
        assert_eq!((c.args.stage, c.args.court, c.court_mod.map(|c| c.id)), (Some(5), 5, Some("c".into())));
        let c = cli(&["--stage", "2", "--court", "2", "--court-mod", &d]);
        assert_eq!((c.args.stage, c.args.court, c.court_mod.is_some()), (Some(2), 2, true));
        std::fs::remove_file(dir.join("court.glb")).unwrap();
        let c = cli(&["--court-mod", &d]);
        assert_eq!((c.args.stage, c.court_mod.is_none()), (None, true));
        std::fs::remove_dir_all(&dir).ok();
    }

    /// B640: `--play --court N` alone draws court N; `--stage` still picks another.
    #[test]
    fn court_flag_draws_its_court() {
        let cli = |f: &[&str]| parse(["x.iso"].iter().chain(f).map(|s| s.to_string()));
        assert_eq!(cli(&["--play", "--court", "3"]).args.stage, Some(3));
        assert_eq!(cli(&["--play", "--court", "3", "--stage", "2"]).args.stage, Some(2));
        assert_eq!(cli(&["--play"]).args.stage, None);
    }

    /// M8f8: an online room's `--court-mod-id` is looked up under `mods/` beside the disc: installed, it's drawn over
    /// the room's layout court; not installed (or on another layout here), the disc court plays as the room says.
    #[test]
    fn court_mod_id_flags() {
        let root = std::env::temp_dir().join(format!("hst-court-id-{}", std::process::id()));
        let dir = root.join("mods/pack/c");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"kind":"court","id":"c","name":"C","layout":4}"#).unwrap();
        std::fs::write(dir.join("court.glb"), b"x").unwrap();
        let iso = root.join("x.iso").display().to_string();
        let cli = |f: &[&str]| parse([iso.as_str(), "--play"].iter().chain(f).map(|s| s.to_string()));
        let c = cli(&["--stage", "5", "--court", "5", "--court-mod-id", "c"]);
        assert_eq!((c.args.stage, c.args.court, c.court_mod.map(|c| c.id)), (Some(5), 5, Some("c".into())));
        let c = cli(&["--stage", "5", "--court", "5", "--court-mod-id", "not-installed-anywhere"]);
        assert_eq!((c.args.stage, c.args.court, c.court_mod.is_none()), (Some(5), 5, true));
        let c = cli(&["--stage", "2", "--court", "2", "--court-mod-id", "c"]);
        assert_eq!((c.args.stage, c.court_mod.is_none()), (Some(2), true), "another layout here: the room's court");
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn pow2_pads_with_edge_texels() {
        let t = |w: u32, h: u32| mtl::Texture { width: w, height: h, rgba: (0..w * h * 4).map(|i| (i / 4) as u8).collect(), mips: Vec::new(), psm: 0, levels: Vec::new(), clut: Vec::new() };
        assert!(pow2(&t(4, 4)).is_none());
        // 3×3 → 4×4: texel (x, y) = 3y + x, the last column and row repeated
        let p = pow2(&t(3, 3)).unwrap();
        let px: Vec<u8> = p.rgba.chunks(4).map(|c| c[0]).collect();
        assert_eq!((p.width, p.height), (4, 4));
        assert_eq!(px, [0, 1, 2, 2, 3, 4, 5, 5, 6, 7, 8, 8, 6, 7, 8, 8]);
    }

    /// B757: with the split view on, the backdrops turn only their own meshes, never the second view's copies (a
    /// copy turned into a billboard was respawned every frame and the old one never went).
    #[test]
    fn twin_copies_dont_pile_up() {
        use hst_base::twin_view::{Billboard, SecondEye, TwinOf, Twins};
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>().init_resource::<Twins>();
        app.insert_resource(SecondEye(Some((Entity::PLACEHOLDER, Transform::from_xyz(0.0, 5.0, -20.0), PerspectiveProjection::default()))));
        app.add_systems(Update, (backdrops, hst_base::twin_view::sync).chain());
        app.world_mut().spawn((Orbit { focus: Vec3::ZERO, radius: 20.0, yaw: 0.0, pitch: 0.0 }, Transform::from_xyz(0.0, 5.0, 20.0)));
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Mesh::from(Rectangle::new(1.0, 1.0)));
        let sky = app.world_mut().spawn((Backdrop { yaw: 0.0, lift: 0.0 }, Transform::default())).id();
        let node = app.world_mut().spawn((Transform::default(), ChildOf(sky))).id();
        for _ in 0..3 {
            app.world_mut().spawn((Mesh3d(mesh.clone()), Transform::default(), Visibility::default(), ChildOf(node)));
        }
        let mut first: Option<Vec<Entity>> = None;
        for frame in 0..30 {
            app.update();
            let mut copies: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<TwinOf>>().iter(app.world()).collect();
            copies.sort();
            assert_eq!(copies.len(), 3, "frame {frame}");
            let turned = app.world_mut().query_filtered::<(), (With<TwinOf>, With<Billboard>)>().iter(app.world()).count();
            assert_eq!(turned, 0, "frame {frame}");
            // the same copies all along, not new ones each frame
            assert_eq!(first.get_or_insert_with(|| copies.clone()), &copies, "frame {frame}");
        }
    }

    /// B1038: Court Life off draws a third of the clouds, spread over the whole list; on, all of them.
    #[test]
    fn court_life_off_draws_a_third_of_the_clouds() {
        assert_eq!((0..48).filter(|&i| cloud_kept(i, true)).count(), 16);
        assert_eq!((0..48).filter(|&i| cloud_kept(i, false)).count(), 48);
        assert!(cloud_kept(0, true) && cloud_kept(45, true) && !cloud_kept(47, true));
    }

    /// T164a: test windows are 640x360 unless `HST_SIZE` gives "W H"
    #[test]
    fn test_window_size_default_and_override() {
        assert_eq!(test_window_size(None), (640, 360));
        assert_eq!(test_window_size(Some("1280 720")), (1280, 720));
        assert_eq!(test_window_size(Some("bad")), (640, 360));
        assert_eq!(test_window_size(Some("0 720")), (640, 360));
    }
}
