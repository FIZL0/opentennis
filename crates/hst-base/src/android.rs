//! Android start-up (M99): the app's external files dir (/sdcard/Android/data/<package>/files) holds the disc pack,
//! settings.txt and mods/. With no disc there yet, a start page (`start_page.rs`) says which disc the game needs and opens the system's
//! file picker (`HstActivity.pick`, the Storage Access Framework: Downloads, SD cards, cloud drives); the picked ISO is
//! imported into `disc.pack` as on the desktop (`disc.rs`, M13) and the app restarts into the main menu
//! (`HstActivity.restart`: the native window can only be made once per process).
//!
//! M102: also what the Android app (`tools/apk.sh`, NativeActivity) asks the Java side for, through JNI: the window's safe
//! area (system bars and the camera cutout, which an edge-to-edge window draws under) and the on-screen pad's haptic
//! tick (`play/touch_pad.rs`).
//!
//! The same dir holds `hst-log.txt`, this launch's log (stderr, panics, fatal signals and the engine's log), so a phone's
//! freeze or crash can be read without adb logcat; the launch before's is kept as `hst-log-previous.txt` (reopening the
//! app after a crash would otherwise overwrite the crash's log). Everything still goes to logcat too.

use bevy::log::{BoxedFmtLayer, tracing_subscriber};
use bevy::prelude::*;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};

/// This launch's `hst-log.txt`.
static LOG: OnceLock<std::fs::File> = OnceLock::new();

/// stdout and stderr into `dir/hst-log.txt` as well as logcat (android-activity's forwarder, which they went to
/// before), fresh each launch (older ones in `logs/`). Call first thing in `android_main`.
pub fn log_to_files(dir: &std::path::Path) {
    // B958: each launch's own file in `logs/` too, as on the desktops (`logfile.rs`: hst-log.txt is it, hard-linked)
    let Some(file) = crate::logfile::launch_log(dir) else { return };
    let file = LOG.get_or_init(|| file);
    // a pipe over fds 1 and 2; a thread copies what comes through into the file and on to the old fd 2 (logcat)
    let mut fds = [0; 2];
    // SAFETY: plain pipe/dup/dup2 of fds this process owns, before any thread of ours writes to them
    unsafe {
        if libc::pipe(fds.as_mut_ptr()) != 0 {
            return;
        }
        let logcat = libc::dup(2);
        libc::dup2(fds[1], 1);
        libc::dup2(fds[1], 2);
        libc::close(fds[1]);
        let mut pipe = std::fs::File::from_raw_fd(fds[0]);
        let mut logcat = (logcat >= 0).then(|| std::fs::File::from_raw_fd(logcat));
        let _ = std::thread::Builder::new().name("hst-log".into()).spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let _ = (&*file).write_all(&buf[..n]);
                if let Some(l) = &mut logcat {
                    let _ = l.write_all(&buf[..n]);
                }
            }
        });
    }
    // the frame-rate log (`main.rs` log_fps, log_assets; `graphics.rs` log_draws) every 5 s: the phone's only profiler
    crate::FPS_LOG.store(true, std::sync::atomic::Ordering::Relaxed);
    eprintln!("OpenTennis {} (build {})", env!("CARGO_PKG_VERSION"), option_env!("HST_BUILD").unwrap_or("?"));
    // a close with no log line and no crash report says nothing: these say which kind of end it was
    // SAFETY: once, at start-up before the app's threads, so nothing reads OLD while it's written; sigaction is plain
    // data (all-zero is valid); on_signal lives for the process and makes only async-signal-safe calls
    unsafe {
        libc::atexit(on_exit);
        for sig in [libc::SIGABRT, libc::SIGSEGV, libc::SIGBUS, libc::SIGILL, libc::SIGTRAP, libc::SIGFPE] {
            let mut new: libc::sigaction = std::mem::zeroed();
            new.sa_sigaction = on_signal as *const () as libc::sighandler_t;
            new.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
            libc::sigaction(sig, &new, &raw mut OLD[sig as usize]);
        }
    }
}

extern "C" fn on_exit() {
    eprintln!("exit() called");
}

/// The handlers before ours (debuggerd's, which writes the tombstone), by signal number.
// SAFETY: sigaction is plain data; all-zero is SIG_DFL with no flags
static mut OLD: [libc::sigaction; 32] = unsafe { std::mem::zeroed() };

extern "C" fn on_signal(sig: libc::c_int, info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
    // only async-signal-safe calls here: write straight to the file (the pipe's thread may never run again), then
    // hand the signal on to the handler before ours
    let msg: &[u8] = match sig {
        libc::SIGABRT => b"fatal signal: SIGABRT (abort)\n",
        libc::SIGSEGV => b"fatal signal: SIGSEGV (bad memory access)\n",
        libc::SIGBUS => b"fatal signal: SIGBUS (bad memory access)\n",
        libc::SIGILL => b"fatal signal: SIGILL\n",
        libc::SIGTRAP => b"fatal signal: SIGTRAP\n",
        _ => b"fatal signal: SIGFPE\n",
    };
    // SAFETY: write is async-signal-safe; OLD was filled before this handler went in and is never written again; the
    // old handler is called with the signature its SA_SIGINFO flag says it has
    unsafe {
        if let Some(f) = LOG.get() {
            libc::write(f.as_raw_fd(), msg.as_ptr().cast(), msg.len());
        }
        // a copy (no reference to the `static mut`): `sigaction` filled this slot before our handler went in
        let old = OLD[sig as usize];
        if old.sa_flags & libc::SA_SIGINFO != 0 && old.sa_sigaction > libc::SIG_IGN {
            let h: extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void) = std::mem::transmute(old.sa_sigaction);
            h(sig, info, ctx);
        } else if old.sa_sigaction > libc::SIG_IGN {
            let h: extern "C" fn(libc::c_int) = std::mem::transmute(old.sa_sigaction);
            h(sig);
        }
        // nobody's (or a returning) handler: die of it
        libc::signal(sig, libc::SIG_DFL);
        libc::raise(sig);
    }
}

/// `LogPlugin::fmt_layer`: the engine's log as plain text into `hst-log.txt`, in place of bevy's coloured one on
/// stderr (logcat gets the engine's log on its own).
pub fn log_layer(_: &mut App) -> Option<BoxedFmtLayer> {
    let file = LOG.get()?;
    Some(Box::new(tracing_subscriber::fmt::Layer::default().with_ansi(false).with_writer(move || file)))
}

/// The first frame, a heartbeat every 5 s, quits asked for and lifecycle changes (pause, resume), in the log.
pub fn heartbeat(time: Res<Time<Real>>, mut frames: Local<u64>, mut last: Local<f32>, mut exits: MessageReader<AppExit>, mut life: MessageReader<bevy::window::AppLifecycle>) {
    *frames += 1;
    let t = time.elapsed_secs();
    if *frames == 1 || t - *last >= 5.0 {
        *last = t;
        eprintln!("frame {} at {t:.1}s", *frames);
    }
    for e in exits.read() {
        eprintln!("AppExit {e:?} at frame {}", *frames);
    }
    for l in life.read() {
        eprintln!("lifecycle {l:?} at {t:.1}s");
    }
}

/// M108: how long an online match keeps its connection with the app in the background, so a quick look elsewhere
/// doesn't drop the peers (they see a stall: they go on waiting for a silent peer up to `recover::SILENT`).
const GRACE: std::time::Duration = std::time::Duration::from_secs(1);
/// The activity is paused (home, recents, screen off, the file picker on top), and how many pauses there have been.
pub static PAUSED: AtomicBool = AtomicBool::new(false);
pub static PAUSES: AtomicU32 = AtomicU32::new(0);
/// The online match's leave while one is on (`play::background::leaver`, kept by `background`), and whether a
/// pause has used it.
pub static LEAVE: Mutex<Option<Box<dyn Fn() + Send>>> = Mutex::new(None);
pub static LEFT: AtomicBool = AtomicBool::new(false);

/// M108: the activity's lifecycle (the patched winit's `lifecycle` hook, on the event loop's thread). Paused, the
/// audio goes silent and stands still (the game's frames stop by themselves: winit draws nothing until it's resumed);
/// an online match leaves after [`GRACE`] unless it's back by then. Finished (swiped away in recents, closed): the
/// process ends rather than idling on with no activity.
fn lifecycle(phase: winit::platform::android::lifecycle::Phase) {
    use winit::platform::android::lifecycle::Phase;
    eprintln!("activity {phase:?}");
    match phase {
        Phase::Pause | Phase::Stop => {
            if PAUSED.swap(true, Ordering::Relaxed) {
                return;
            }
            crate::audio::set_muted(true);
            let n = PAUSES.fetch_add(1, Ordering::Relaxed) + 1;
            if LEAVE.lock().unwrap().is_some() {
                std::thread::spawn(move || {
                    std::thread::sleep(GRACE);
                    if PAUSED.load(Ordering::Relaxed) && PAUSES.load(Ordering::Relaxed) == n
                        && let Some(leave) = LEAVE.lock().unwrap().take()
                    {
                        eprintln!("online match left: in the background for {GRACE:?}");
                        leave();
                        LEFT.store(true, Ordering::Relaxed);
                    }
                });
            }
        }
        Phase::Resume => {
            if PAUSED.swap(false, Ordering::Relaxed) {
                crate::audio::set_muted(false);
            }
        }
        // not a destroy to make it again (a configuration change the manifest doesn't take on itself)
        Phase::Destroy if ask("isFinishing") == Some(true) => std::process::exit(0),
        Phase::Start | Phase::Destroy => {}
    }
}

/// Hooks [`lifecycle`] up; call before the app runs.
pub fn watch_lifecycle() {
    winit::platform::android::lifecycle::set_hook(lifecycle);
}

/// P53: `Build.MODEL` (the Auto graphics preset's log).
pub fn model() -> Option<String> {
    let app = bevy::android::ANDROID_APP.get()?;
    // SAFETY: as `invoke`
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
    let mut env = vm.attach_current_thread_permanently().ok()?;
    let v = env.get_static_field("android/os/Build", "MODEL", "Ljava/lang/String;").ok()?.l().ok()?;
    let s: String = env.get_string(&jni::objects::JString::from(v)).ok()?.into();
    Some(s)
}

/// B501: opens `url` in the phone's browser (an `ACTION_VIEW` intent from the activity; there's no `xdg-open`).
pub fn open_url(url: &str) {
    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    // SAFETY: as `invoke`
    let Ok(vm) = (unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }) else { return };
    let Ok(mut env) = vm.attach_current_thread_permanently() else { return };
    // SAFETY: as `invoke`
    let activity = unsafe { jni::objects::JObject::from_raw(app.activity_as_ptr().cast()) };
    let r = (|| -> jni::errors::Result<()> {
        let s = env.new_string(url)?;
        let uri = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&s)])?.l()?;
        let action = env.new_string("android.intent.action.VIEW")?;
        let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;Landroid/net/Uri;)V", &[JValue::Object(&action), JValue::Object(&uri)])?;
        env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(())
    })();
    if let Err(e) = r {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
        warn!("opening {url}: {e}");
    }
}

/// A method of the running `HstActivity` (no arguments, returns `int` or `void`: 0), on the calling thread (attached to
/// the VM for good). `None` if the call failed.
fn call(name: &str, sig: &str) -> Option<i32> {
    invoke(name, sig, |v| Some(v.i().unwrap_or(0)))
}

/// A `boolean` method of the running activity, as [`call`].
fn ask(name: &str) -> Option<bool> {
    invoke(name, "()Z", |v| v.z().ok())
}

fn invoke<T>(name: &str, sig: &str, value: impl FnOnce(jni::objects::JValueOwned) -> Option<T>) -> Option<T> {
    let app = bevy::android::ANDROID_APP.get()?;
    // SAFETY: the VM and the activity outlive the process's native code; `JObject` doesn't free what it wraps
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()?;
    let mut env = vm.attach_current_thread_permanently().ok()?;
    // SAFETY: as above
    let activity = unsafe { jni::objects::JObject::from_raw(app.activity_as_ptr().cast()) };
    let r = env.call_method(&activity, name, sig, &[]);
    if r.is_err() {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    value(r.ok()?)
}

const INTRO: &str = "This remaster plays from your own copy of the original game. Choose its disc image (.iso) on \
                     this device: Downloads, an SD card or a cloud drive. The game copies the part it needs, then you \
                     can delete the ISO.";

const HELP: &str = "The picker shows this device's files and any cloud drive apps you have. Copy the ISO onto the phone \
                    first if it isn't listed, then choose it again.";

pub(crate) const DONE: &str = "Done. Starting the game… (if it doesn't, close and reopen the app)";

/// No disc in `dir` yet: the start page (`start_page.rs`), until the import restarts the app (see the module doc).
pub fn no_disc(dir: PathBuf) -> ! {
    info!("no disc in {}", dir.display());
    crate::start_page::run(DefaultPlugins.set(bevy::log::LogPlugin { fmt_layer: log_layer, ..default() }), dir.join("disc.pack"), INTRO, HELP)
}

/// Opens the system's file picker (`HstActivity.pick`); false if it didn't open.
pub(crate) fn pick() -> bool {
    call("pick", "()V").is_some()
}

/// The picker's answer: `None` while it's up, then the picked file, or `Some(None)` if it was closed without one.
pub(crate) fn taken() -> Option<Option<std::fs::File>> {
    match call("taken", "()I") {
        Some(-2) | None => None,
        Some(fd) if fd < 0 => Some(None),
        // SAFETY: `detachFd` handed this descriptor over to us
        Some(fd) => Some(Some(unsafe { std::fs::File::from_raw_fd(fd) })),
    }
}

pub(crate) fn restart() {
    call("restart", "()V");
}

/// P137: battery saver into `graphics::LOW_POWER` (the frame limit at most 60 while it's on), read every 3 s
/// (`PowerManager.isPowerSaveMode`: a JNI call of a few microseconds, on whichever pool thread runs this).
pub fn watch_power_save(time: Res<Time<Real>>, mut next: Local<f32>) {
    if time.elapsed_secs() < *next {
        return;
    }
    *next = time.elapsed_secs() + 3.0;
    let Some(on) = power_save() else { return };
    let was = crate::graphics::LOW_POWER.swap(on, std::sync::atomic::Ordering::Relaxed);
    if was != on {
        info!("battery saver {}", if on { "on: frame limit at most 60" } else { "off" });
    }
}

fn power_save() -> Option<bool> {
    with_env(|env, activity| {
        let name = env.new_string("power")?;
        let pm = env.call_method(activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])?.l()?;
        if pm.is_null() {
            return Ok(false);
        }
        env.call_method(&pm, "isPowerSaveMode", "()Z", &[])?.z()
    })
}

// M102: safe area and haptics


/// The activity's VM, attached to the calling thread for good (the pad's systems run on a few pool threads).
fn with_env<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    static VM: OnceLock<Option<JavaVM>> = OnceLock::new();
    let app = bevy::android::ANDROID_APP.get()?;
    // SAFETY: the activity's VM pointer, valid for the process
    let vm = VM.get_or_init(|| unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.ok()).as_ref()?;
    let mut env = vm.attach_current_thread_permanently().ok()?;
    // SAFETY: the NativeActivity's global reference, alive as long as the activity
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    // a frame for the local references: a permanently attached thread never returns to Java to free them
    let out = env.with_local_frame(16, |env| f(env, &activity));
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    out.map_err(|e| warn!("android: JNI call failed: {e}")).ok()
}

fn decor<'a>(env: &mut JNIEnv<'a>, activity: &JObject) -> jni::errors::Result<JObject<'a>> {
    let window = env.call_method(activity, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
    env.call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?.l()
}

/// The window's insets, left, top, right, bottom, in physical px: the visible system bars and the display cutout
/// (0 where the window doesn't reach under them; B623: the activity hides the bars, so mostly the cutout).
pub fn safe_area() -> Option<[f32; 4]> {
    with_env(|env, activity| {
        let decor = decor(env, activity)?;
        let insets = env.call_method(&decor, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])?.l()?;
        if insets.is_null() {
            return Ok([0.0; 4]);
        }
        let sdk = env.get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?.i()?;
        let side = |env: &mut JNIEnv, o: &JObject, name: &str| env.get_field(o, name, "I").and_then(|v| v.i());
        if sdk >= 30 {
            let bars = env.call_static_method("android/view/WindowInsets$Type", "systemBars", "()I", &[])?.i()?;
            let cutout = env.call_static_method("android/view/WindowInsets$Type", "displayCutout", "()I", &[])?.i()?;
            let i = env.call_method(&insets, "getInsets", "(I)Landroid/graphics/Insets;", &[JValue::Int(bars | cutout)])?.l()?;
            Ok([side(env, &i, "left")?, side(env, &i, "top")?, side(env, &i, "right")?, side(env, &i, "bottom")?].map(|v| v as f32))
        } else {
            // before 30: the system windows' insets, which take in the cutout once the window lays out into it
            let mut v = [0.0; 4];
            for (v, m) in v.iter_mut().zip(["getSystemWindowInsetLeft", "getSystemWindowInsetTop", "getSystemWindowInsetRight", "getSystemWindowInsetBottom"]) {
                *v = env.call_method(&insets, m, "()I", &[])?.i()? as f32;
            }
            Ok(v)
        }
    })
}

/// M102: the light haptic tick of an on-screen pad press, as a key's (the phone's own touch-feedback setting holds too).
pub fn haptic() {
    with_env(|env, activity| {
        let decor = decor(env, activity)?;
        // HapticFeedbackConstants.VIRTUAL_KEY
        env.call_method(&decor, "performHapticFeedback", "(I)Z", &[JValue::Int(1)]).map(drop)
    });
}

/// B765: the faintest tick, a notch of the on-screen stick into a new direction.
pub fn notch() {
    with_env(|env, activity| {
        let decor = decor(env, activity)?;
        // HapticFeedbackConstants.CLOCK_TICK
        env.call_method(&decor, "performHapticFeedback", "(I)Z", &[JValue::Int(4)]).map(drop)
    });
}

/// M140: whether Google Play installed this app (`HstActivity.fromStore`): Play's rules let only Play update it.
pub fn from_store() -> bool {
    ask("fromStore").unwrap_or(false)
}

/// M140: hands the checked update .apk at `apk` to the system's installer (`HstActivity.install`, a `PackageInstaller`
/// session; the player confirms, and allows installs from this app the first time). [`install_status`] says how it went.
pub fn install_apk(apk: &std::path::Path) -> Result<(), String> {
    let path = apk.to_string_lossy().into_owned();
    with_env(|env, activity| {
        let s = env.new_string(&path)?;
        env.call_method(activity, "install", "(Ljava/lang/String;)V", &[JValue::Object(&s)]).map(drop)
    })
    .ok_or_else(|| "the system's installer didn't take it".into())
}

/// M140: the installer's answer once there is one: `PackageInstaller`'s status (0 installed, 3 the player said no,
/// others a failure). The app usually ends before 0 arrives: the system replaces it.
pub fn install_status() -> Option<i32> {
    call("installed", "()I").filter(|&s| s != INSTALLING)
}

/// B874: opens the system's share sheet with `file`, one of the game's files (Settings → Save Bug Report's zip), as
/// `mime` (`HstActivity.share`: the picked app reads it through the app's `Files` provider, for that share only). False
/// when it can't be shared (not in the game's folder, or the call failed); nothing opens then.
pub fn share(file: &std::path::Path, mime: &str) -> bool {
    let path = file.to_string_lossy().into_owned();
    with_env(|env, activity| {
        let p = env.new_string(&path)?;
        let m = env.new_string(mime)?;
        env.call_method(activity, "share", "(Ljava/lang/String;Ljava/lang/String;)Z", &[JValue::Object(&p), JValue::Object(&m)])?.z()
    })
    .unwrap_or(false)
}

/// F146: the share sheet with several of the game's files at once (Settings → Share Log: `hst-log.txt` and
/// `hst-log-previous.txt`) as `mime`; one file goes as [`share`]. False when they can't be shared; nothing opens then.
pub fn share_all(files: &[PathBuf], mime: &str) -> bool {
    if let [one] = files {
        return share(one, mime);
    }
    with_env(|env, activity| {
        let paths = env.new_object_array(files.len() as i32, "java/lang/String", JObject::null())?;
        for (i, f) in files.iter().enumerate() {
            let s = env.new_string(f.to_string_lossy())?;
            env.set_object_array_element(&paths, i as i32, s)?;
        }
        let m = env.new_string(mime)?;
        env.call_method(activity, "shareAll", "([Ljava/lang/String;Ljava/lang/String;)Z", &[JValue::Object(&paths), JValue::Object(&m)])?.z()
    })
    .unwrap_or(false)
}

/// `HstActivity.installed`'s word for no answer yet.
const INSTALLING: i32 = -99;

/// B418: whether `rustls-platform-verifier` is set up (`init_tls`), so [`tls`] can check certificates the phone's way.
static PLATFORM_TLS: AtomicBool = AtomicBool::new(false);

/// B418: hands the activity to `rustls-platform-verifier` (its JNI init: the VM, the activity as the context, and the
/// activity's class loader, which finds the verifier's Java classes `tools/apk.sh` bundles). Before any HTTPS; call
/// in `android_main` once `ANDROID_APP` is set.
pub fn init_tls() {
    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    // SAFETY: the activity's VM pointer, valid for the process
    let vm = unsafe { jni22::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let r = vm.attach_current_thread(|env| -> jni22::errors::Result<()> {
        // SAFETY: the NativeActivity's global reference, alive as long as the activity (the init takes its own)
        let activity = unsafe { jni22::objects::JObject::from_raw(env, app.activity_as_ptr().cast()) };
        rustls_platform_verifier::android::init_with_env(env, activity)
    });
    match r {
        Ok(()) => PLATFORM_TLS.store(true, Ordering::Relaxed),
        Err(e) => eprintln!("android: platform certificate check unavailable ({e}), using the bundled roots"),
    }
}

/// B454/B418: the TLS settings of the app's HTTPS (mod store, short codes, update check). Certificates are checked by
/// the phone (`rustls-platform-verifier`: Android's trust store, user-installed CAs and revocation included) once
/// [`init_tls`] has set it up; reqwest's own default would reach for the same verifier but panics in the request's
/// task if it isn't. Should the init fail, Mozilla's root list (`webpki-roots`, the one iroh's relays use) instead.
pub fn tls() -> rustls::ClientConfig {
    static TLS: OnceLock<rustls::ClientConfig> = OnceLock::new();
    TLS.get_or_init(|| {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let builder = rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .expect("ring's protocol versions");
        let platform = PLATFORM_TLS.load(Ordering::Relaxed).then(|| rustls_platform_verifier::Verifier::new(provider)).and_then(|v| {
            v.map_err(|e| eprintln!("android: platform certificate check: {e}, using the bundled roots")).ok()
        });
        let mut c = match platform {
            Some(v) => builder.dangerous().with_custom_certificate_verifier(Arc::new(v)).with_no_client_auth(),
            None => builder
                .with_root_certificates(rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() })
                .with_no_client_auth(),
        };
        c.alpn_protocols = vec![b"http/1.1".to_vec()];
        c
    })
    .clone()
}

/// M192: a match keeps the screen on (`HstActivity.keepAwake`: the window's FLAG_KEEP_SCREEN_ON, which only holds
/// while the window is in front); off again in the menus.
pub fn keep_awake(on: bool) {
    with_env(|env, activity| env.call_method(activity, "keepAwake", "(Z)V", &[JValue::Bool(on.into())]).map(drop));
}

/// F122: the activity's ClipboardManager (null-checked).
fn clipboard_manager<'a>(env: &mut JNIEnv<'a>, activity: &JObject) -> jni::errors::Result<Option<JObject<'a>>> {
    let name = env.new_string("clipboard")?;
    let cm = env.call_method(activity, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[JValue::Object(&name)])?.l()?;
    Ok((!cm.is_null()).then_some(cm))
}

/// F122: `text` onto the system clipboard as plain text, for the Account pop-up's Copy.
pub fn clip_set(text: &str) -> bool {
    with_env(|env, activity| {
        let Some(cm) = clipboard_manager(env, activity)? else { return Ok(false) };
        let (label, t) = (env.new_string("code")?, env.new_string(text)?);
        let sig = "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;";
        let clip = env.call_static_method("android/content/ClipData", "newPlainText", sig, &[JValue::Object(&label), JValue::Object(&t)])?.l()?;
        env.call_method(&cm, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[JValue::Object(&clip)])?;
        Ok(true)
    })
    .unwrap_or(false)
}

/// F122: the system clipboard's first item as text, if any, for Import code.
pub fn clip_get() -> Option<String> {
    with_env(|env, activity| {
        let Some(cm) = clipboard_manager(env, activity)? else { return Ok(None) };
        let clip = env.call_method(&cm, "getPrimaryClip", "()Landroid/content/ClipData;", &[])?.l()?;
        if clip.is_null() || env.call_method(&clip, "getItemCount", "()I", &[])?.i()? < 1 {
            return Ok(None);
        }
        let item = env.call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[JValue::Int(0)])?.l()?;
        let cs = env.call_method(&item, "coerceToText", "(Landroid/content/Context;)Ljava/lang/CharSequence;", &[JValue::Object(activity)])?.l()?;
        if cs.is_null() {
            return Ok(None);
        }
        let s = env.call_method(&cs, "toString", "()Ljava/lang/String;", &[])?.l()?;
        Ok(Some(env.get_string(&jni::objects::JString::from(s))?.into()))
    })
    .flatten()
}
