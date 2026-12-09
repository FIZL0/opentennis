//! B1040 (MonkeyX's PortMaster patch, reworked): ARM Linux handhelds with no display server whose screen is driven
//! through KMS/DRM (ArkOS/dArkOS, AmberELEC, ROCKNIX without Sway; RK3326, RK3566, ...). Their GPU drivers (Mali's GBM
//! blob, Mesa) can't draw to a `/dev/fb0` window as `fbdev.rs` does: EGL draws into a GBM surface instead, and after
//! each swap (wgpu-hal's `AFTER_SWAP` hook) the new front buffer goes on the screen with a DRM page flip (vsync), waited
//! for at the next swap so the next frame draws meanwhile. libdrm and libgbm are loaded at run time, so systems
//! without them (muOS's fbdev) start as before.
//!
//! The probe ([`open`]) is what `fbdev::wanted` asks when there is no `/dev/fb0`: it takes a card only with a connected
//! screen it can be the master of, so an ARM desktop with a DRM card and no screen, or with a compositor holding it
//! (an SSH or TTY shell), still goes to winit; a machine with `/dev/fb0` (muOS, Knulli) never probes and keeps the
//! framebuffer path.

use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use bevy::prelude::*;
use wgpu::rwh;

const DRM_MODE_CONNECTED: c_int = 1;
const DRM_MODE_TYPE_PREFERRED: u32 = 1 << 3;
const DRM_MODE_PAGE_FLIP_EVENT: u32 = 0x01;
const GBM_BO_USE_SCANOUT: u32 = 1 << 0;
const GBM_BO_USE_RENDERING: u32 = 1 << 2;
/// DRM fourcc 'XR24'
const GBM_FORMAT_XRGB8888: u32 = 0x3432_5258;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct ModeInfo {
    clock: u32,
    hdisplay: u16,
    hsync_start: u16,
    hsync_end: u16,
    htotal: u16,
    hskew: u16,
    vdisplay: u16,
    vsync_start: u16,
    vsync_end: u16,
    vtotal: u16,
    vscan: u16,
    vrefresh: u32,
    flags: u32,
    kind: u32,
    name: [c_char; 32],
}

#[repr(C)]
struct Resources {
    count_fbs: c_int,
    fbs: *mut u32,
    count_crtcs: c_int,
    crtcs: *mut u32,
    count_connectors: c_int,
    connectors: *mut u32,
    count_encoders: c_int,
    encoders: *mut u32,
    min_width: u32,
    max_width: u32,
    min_height: u32,
    max_height: u32,
}

#[repr(C)]
struct Connector {
    connector_id: u32,
    encoder_id: u32,
    connector_type: u32,
    connector_type_id: u32,
    connection: c_int,
    mm_width: u32,
    mm_height: u32,
    subpixel: c_int,
    count_modes: c_int,
    modes: *mut ModeInfo,
    count_props: c_int,
    props: *mut u32,
    prop_values: *mut u64,
    count_encoders: c_int,
    encoders: *mut u32,
}

#[repr(C)]
struct Encoder {
    encoder_id: u32,
    encoder_type: u32,
    crtc_id: u32,
    possible_crtcs: u32,
    possible_clones: u32,
}

type FlipHandler = extern "C" fn(c_int, c_uint, c_uint, c_uint, *mut c_void);

/// drmEventContext, version 2
#[repr(C)]
struct EventContext {
    version: c_int,
    vblank_handler: Option<FlipHandler>,
    page_flip_handler: Option<FlipHandler>,
}

/// The libdrm and libgbm calls used here.
struct Api {
    get_resources: unsafe extern "C" fn(c_int) -> *mut Resources,
    free_resources: unsafe extern "C" fn(*mut Resources),
    get_connector: unsafe extern "C" fn(c_int, u32) -> *mut Connector,
    free_connector: unsafe extern "C" fn(*mut Connector),
    get_encoder: unsafe extern "C" fn(c_int, u32) -> *mut Encoder,
    free_encoder: unsafe extern "C" fn(*mut Encoder),
    add_fb2: unsafe extern "C" fn(c_int, u32, u32, u32, *const u32, *const u32, *const u32, *mut u32, u32) -> c_int,
    set_crtc: unsafe extern "C" fn(c_int, u32, u32, u32, u32, *mut u32, c_int, *mut ModeInfo) -> c_int,
    page_flip: unsafe extern "C" fn(c_int, u32, u32, u32, *mut c_void) -> c_int,
    handle_event: unsafe extern "C" fn(c_int, *mut EventContext) -> c_int,
    gbm_create_device: unsafe extern "C" fn(c_int) -> *mut c_void,
    gbm_surface_create: unsafe extern "C" fn(*mut c_void, u32, u32, u32, u32) -> *mut c_void,
    gbm_lock_front_buffer: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    gbm_release_buffer: unsafe extern "C" fn(*mut c_void, *mut c_void),
    /// returns `union gbm_bo_handle` (8 bytes, in a register); the low 32 bits are the GEM handle
    gbm_bo_get_handle: unsafe extern "C" fn(*mut c_void) -> u64,
    gbm_bo_get_stride: unsafe extern "C" fn(*mut c_void) -> u32,
    gbm_bo_get_format: unsafe extern "C" fn(*mut c_void) -> u32,
    gbm_bo_get_width: unsafe extern "C" fn(*mut c_void) -> u32,
    gbm_bo_get_height: unsafe extern "C" fn(*mut c_void) -> u32,
    /// optional: without it a flip is waited for right away, as on a two-buffer surface
    gbm_has_free_buffers: Option<unsafe extern "C" fn(*mut c_void) -> c_int>,
    /// succeeds if this fd is (or could become) the display's master; fails while another program holds the display
    set_master: unsafe extern "C" fn(c_int) -> c_int,
}

/// dlopen the first of `names` that loads.
fn dlopen(names: &[&CStr]) -> Option<*mut c_void> {
    // SAFETY: NUL-terminated names; the libraries stay loaded for the process
    names.iter().map(|n| unsafe { libc::dlopen(n.as_ptr(), libc::RTLD_NOW | libc::RTLD_GLOBAL) }).find(|l| !l.is_null())
}

/// `name` in `lib` as a function pointer `F`, if it has it.
///
/// # Safety
/// `F` is the symbol's C signature.
unsafe fn optional<F>(lib: *mut c_void, name: &CStr) -> Option<F> {
    unsafe {
        let p = libc::dlsym(lib, name.as_ptr());
        (!p.is_null()).then(|| std::mem::transmute_copy::<*mut c_void, F>(&p))
    }
}

impl Api {
    fn load() -> Option<Api> {
        let drm = dlopen(&[c"libdrm.so.2", c"libdrm.so"])?;
        let gbm = dlopen(&[c"libgbm.so.1", c"libgbm.so"])?;
        macro_rules! sym {
            ($lib:expr, $name:literal) => {{
                // SAFETY: the symbol has the C signature of the field it goes in (libdrm's/libgbm's headers)
                let p = unsafe { libc::dlsym($lib, concat!($name, "\0").as_ptr().cast()) };
                if p.is_null() {
                    warn!("kms: no {} in libdrm/libgbm", $name);
                    return None;
                }
                unsafe { std::mem::transmute_copy::<*mut c_void, _>(&p) }
            }};
        }
        Some(Api {
            get_resources: sym!(drm, "drmModeGetResources"),
            free_resources: sym!(drm, "drmModeFreeResources"),
            get_connector: sym!(drm, "drmModeGetConnector"),
            free_connector: sym!(drm, "drmModeFreeConnector"),
            get_encoder: sym!(drm, "drmModeGetEncoder"),
            free_encoder: sym!(drm, "drmModeFreeEncoder"),
            add_fb2: sym!(drm, "drmModeAddFB2"),
            set_crtc: sym!(drm, "drmModeSetCrtc"),
            page_flip: sym!(drm, "drmModePageFlip"),
            handle_event: sym!(drm, "drmHandleEvent"),
            gbm_create_device: sym!(gbm, "gbm_create_device"),
            gbm_surface_create: sym!(gbm, "gbm_surface_create"),
            gbm_lock_front_buffer: sym!(gbm, "gbm_surface_lock_front_buffer"),
            gbm_release_buffer: sym!(gbm, "gbm_surface_release_buffer"),
            gbm_bo_get_handle: sym!(gbm, "gbm_bo_get_handle"),
            gbm_bo_get_stride: sym!(gbm, "gbm_bo_get_stride"),
            gbm_bo_get_format: sym!(gbm, "gbm_bo_get_format"),
            gbm_bo_get_width: sym!(gbm, "gbm_bo_get_width"),
            gbm_bo_get_height: sym!(gbm, "gbm_bo_get_height"),
            // SAFETY: gbm_surface_has_free_buffers(struct gbm_surface *) -> int, or absent
            gbm_has_free_buffers: unsafe { optional(gbm, c"gbm_surface_has_free_buffers") },
            set_master: sym!(drm, "drmSetMaster"),
        })
    }
}

/// What is on the screen and the framebuffers made for GBM's buffers.
struct Scan {
    /// The GBM surface (made by [`make_surface`] once EGL's format is known).
    surface: *mut c_void,
    /// The buffer on the screen, released once the next one is.
    current: *mut c_void,
    /// The buffer a queued page flip puts on the screen, and that flip's number (see [`FLIPPED`]).
    pending: *mut c_void,
    pending_n: usize,
    /// The CRTC has been set up (the first frame).
    shown: bool,
    /// DRM framebuffer ids by GBM buffer.
    fbs: HashMap<usize, u32>,
    warned: bool,
    /// The buffer on the screen when a flip didn't land: it may still be shown, so it goes back to GBM only once the
    /// next mode set has replaced it.
    stale: *mut c_void,
}

/// The display: a DRM card with a connected screen, its mode and CRTC, and the GBM device on it.
pub struct Kms {
    api: Api,
    fd: c_int,
    device: *mut c_void,
    connector: u32,
    crtc: u32,
    mode: ModeInfo,
    scan: Mutex<Scan>,
}

// SAFETY: the pointers are libgbm's objects, only used under `scan`'s lock or read-only
unsafe impl Send for Kms {}
unsafe impl Sync for Kms {}

impl Kms {
    /// The screen's size.
    pub fn size(&self) -> (u32, u32) {
        (self.mode.hdisplay as u32, self.mode.vdisplay as u32)
    }
}

/// Why the probe found no KMS screen to draw on (the framebuffer path, or winit, then runs as before).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// No `/dev/dri/card*`.
    NoCard,
    /// No libdrm or libgbm (or one lacks a call this needs).
    NoLibraries,
    /// A card that can't be opened (permissions).
    CantOpen,
    /// A render-only device: the GPU's, not a display's.
    RenderOnly,
    /// A display card with no screen connected (a desktop's card with the monitor elsewhere or off).
    NoScreen,
    /// A connected screen but no CRTC its encoders can drive.
    NoCrtc,
    /// Another program (a desktop's compositor) holds the display.
    NotMaster,
    /// libgbm can't make a device on the card.
    NoGbm,
}

/// One connector as the probe sees it.
struct Output {
    id: u32,
    connected: bool,
    modes: Vec<ModeInfo>,
    /// The CRTC its current encoder drives (0: none).
    crtc: u32,
    /// For each of its encoders, the CRTCs (bit i: the card's i-th) it can drive.
    possible: Vec<u32>,
}

/// The screen to draw on: the first connected connector with a mode, its preferred mode (else its first) and the CRTC
/// it is on, else the first of the card's `crtcs` one of its encoders can drive.
fn pick(outputs: &[Output], crtcs: &[u32]) -> Result<(u32, u32, ModeInfo), Refusal> {
    let mut refusal = Refusal::NoScreen;
    for o in outputs.iter().filter(|o| o.connected && !o.modes.is_empty()) {
        let mode = *o.modes.iter().find(|m| m.kind & DRM_MODE_TYPE_PREFERRED != 0).unwrap_or(&o.modes[0]);
        let free = || o.possible.iter().find_map(|&p| crtcs.iter().enumerate().find(|(i, _)| *i < 32 && p & (1 << i) != 0).map(|(_, &c)| c));
        match Some(o.crtc).filter(|&c| c != 0).or_else(free) {
            Some(crtc) => return Ok((o.id, crtc, mode)),
            None => refusal = Refusal::NoCrtc,
        }
    }
    Err(refusal)
}

/// Whether the framebuffer/KMS plugin stands in for winit: `HST_FBDEV` (`0` winit, `1` the plugin) decides
/// if set; otherwise only with no display server (`display`: a Wayland or X variable is set) and a framebuffer
/// (`fb`) or a KMS screen (`kms`, asked last: it opens the card).
pub fn wanted(env: Option<&str>, display: bool, fb: bool, kms: impl FnOnce() -> bool) -> bool {
    match env {
        Some("1") => true,
        Some("0") => false,
        _ => !display && (fb || kms()),
    }
}

/// The KMS screen, looked for once (`fbdev::wanted` and `fbdev::plugin` both ask, only where there's no `/dev/fb0`).
pub fn open() -> Option<&'static Kms> {
    static KMS: OnceLock<Result<Kms, Refusal>> = OnceLock::new();
    KMS.get_or_init(probe).as_ref().ok()
}

/// Finds a DRM card with a connected screen this process can drive and opens the GBM device on it.
pub fn probe() -> Result<Kms, Refusal> {
    let cards: Vec<String> = (0..4).map(|n| format!("/dev/dri/card{n}")).filter(|p| std::path::Path::new(p).exists()).collect();
    if cards.is_empty() {
        return Err(Refusal::NoCard);
    }
    let Some(api) = Api::load() else { return Err(Refusal::NoLibraries) };
    let mut refusal = Refusal::NoCard;
    for path in cards {
        match open_card(&api, &path) {
            Ok((fd, connector, crtc, mode)) => {
                // SAFETY: libdrm's NUL-terminated mode name
                let name = unsafe { CStr::from_ptr(mode.name.as_ptr()) }.to_string_lossy().into_owned();
                info!("no display server: drawing through KMS on {path} (connector {connector}, CRTC {crtc}, mode {name} @ {} Hz)", mode.vrefresh);
                // SAFETY: an open DRM fd that is the display's master
                let device = unsafe { (api.gbm_create_device)(fd) };
                if device.is_null() {
                    warn!("kms: gbm_create_device failed on {path}");
                    // SAFETY: ours
                    unsafe { libc::close(fd) };
                    refusal = Refusal::NoGbm;
                    continue;
                }
                hook();
                let scan = Mutex::new(Scan { surface: std::ptr::null_mut(), current: std::ptr::null_mut(), pending: std::ptr::null_mut(), pending_n: 0, shown: false, fbs: HashMap::new(), warned: false, stale: std::ptr::null_mut() });
                return Ok(Kms { api, fd, device, connector, crtc, mode, scan });
            }
            Err(r) => {
                info!("kms: not drawing through {path}: {r:?}");
                refusal = r;
            }
        }
    }
    Err(refusal)
}

/// Opens `path` and finds its screen; the fd stays open (and the display's master) only on success.
fn open_card(api: &Api, path: &str) -> Result<(c_int, u32, u32, ModeInfo), Refusal> {
    let cpath = std::ffi::CString::new(path).map_err(|_| Refusal::CantOpen)?;
    // SAFETY: a NUL-terminated path
    let fd = unsafe { libc::open(cpath.as_ptr(), libc::O_RDWR | libc::O_CLOEXEC) };
    if fd < 0 {
        warn!("kms: can't open {path}: {}", std::io::Error::last_os_error());
        return Err(Refusal::CantOpen);
    }
    // SAFETY: an open DRM fd
    let found = unsafe { outputs(api, fd) }.and_then(|(outs, crtcs)| pick(&outs, &crtcs)).and_then(|s| {
        // the first opener of a card nobody holds is its master (setting it again succeeds); while another program
        // (a desktop's compositor) holds the display it fails
        // SAFETY: an open DRM fd
        let master = unsafe { (api.set_master)(fd) } == 0;
        if master { Ok(s) } else { Err(Refusal::NotMaster) }
    });
    match found {
        Ok((connector, crtc, mode)) => Ok((fd, connector, crtc, mode)),
        Err(r) => {
            // SAFETY: ours
            unsafe { libc::close(fd) };
            Err(r)
        }
    }
}

/// The card's connectors and CRTCs.
///
/// # Safety
/// `fd` is an open DRM device.
unsafe fn outputs(api: &Api, fd: c_int) -> Result<(Vec<Output>, Vec<u32>), Refusal> {
    unsafe {
        let res = (api.get_resources)(fd);
        if res.is_null() {
            return Err(Refusal::RenderOnly);
        }
        let r = &*res;
        let ids = |p: *mut u32, n: c_int| if p.is_null() || n <= 0 { &[][..] } else { std::slice::from_raw_parts(p, n as usize) };
        let crtcs = ids(r.crtcs, r.count_crtcs).to_vec();
        let encoder = |id: u32| {
            let e = (api.get_encoder)(fd, id);
            if e.is_null() {
                return None;
            }
            let got = ((*e).crtc_id, (*e).possible_crtcs);
            (api.free_encoder)(e);
            Some(got)
        };
        let mut outs = Vec::new();
        for &id in ids(r.connectors, r.count_connectors) {
            let c = (api.get_connector)(fd, id);
            if c.is_null() {
                continue;
            }
            let conn = &*c;
            let modes = if conn.modes.is_null() || conn.count_modes <= 0 { Vec::new() } else { std::slice::from_raw_parts(conn.modes, conn.count_modes as usize).to_vec() };
            outs.push(Output {
                id: conn.connector_id,
                connected: conn.connection == DRM_MODE_CONNECTED,
                modes,
                crtc: if conn.encoder_id != 0 { encoder(conn.encoder_id).map_or(0, |e| e.0) } else { 0 },
                possible: ids(conn.encoders, conn.count_encoders).iter().filter_map(|&e| encoder(e).map(|e| e.1)).collect(),
            });
            (api.free_connector)(c);
        }
        (api.free_resources)(res);
        Ok((outs, crtcs))
    }
}

/// Hands wgpu's GL backend the GBM surface maker and the page flip (the GL backend is built on ARM Linux only).
fn hook() {
    #[cfg(target_arch = "aarch64")]
    {
        let _ = wgpu::hal::gles::GBM_SURFACE.set(make_surface);
        let _ = wgpu::hal::gles::AFTER_SWAP.set(flip);
    }
}

/// The primary window's handles: the GBM device (EGL's display); the window's pointer is replaced by the surface
/// [`make_surface`] makes once wgpu knows EGL's format.
pub struct KmsWindow(usize);

impl KmsWindow {
    pub fn new(kms: &Kms) -> Self {
        KmsWindow(kms.device as usize)
    }
}

impl rwh::HasWindowHandle for KmsWindow {
    fn window_handle(&self) -> Result<rwh::WindowHandle<'_>, rwh::HandleError> {
        let device = NonNull::new(self.0 as *mut c_void).ok_or(rwh::HandleError::Unavailable)?;
        // SAFETY: the GBM device lives for the process
        Ok(unsafe { rwh::WindowHandle::borrow_raw(rwh::RawWindowHandle::Gbm(rwh::GbmWindowHandle::new(device))) })
    }
}

impl rwh::HasDisplayHandle for KmsWindow {
    fn display_handle(&self) -> Result<rwh::DisplayHandle<'_>, rwh::HandleError> {
        let device = NonNull::new(self.0 as *mut c_void).ok_or(rwh::HandleError::Unavailable)?;
        // SAFETY: the GBM device lives for the process
        Ok(unsafe { rwh::DisplayHandle::borrow_raw(rwh::RawDisplayHandle::Gbm(rwh::GbmDisplayHandle::new(device))) })
    }
}

/// wgpu-hal's `GBM_SURFACE`: the screen-sized GBM surface in EGL's format (`format`, a DRM fourcc; 0: XRGB8888).
fn make_surface(format: u32) -> *mut c_void {
    let Some(k) = open() else { return std::ptr::null_mut() };
    let mut scan = k.scan.lock().unwrap();
    if !scan.surface.is_null() {
        return scan.surface;
    }
    let (w, h) = k.size();
    let flags = GBM_BO_USE_SCANOUT | GBM_BO_USE_RENDERING;
    for format in [format, GBM_FORMAT_XRGB8888] {
        if format == 0 {
            continue;
        }
        // SAFETY: the GBM device is open
        let surface = unsafe { (k.api.gbm_surface_create)(k.device, w, h, format, flags) };
        if !surface.is_null() {
            info!("kms: GBM surface {w}x{h}, format {}", fourcc(format));
            scan.surface = surface;
            return surface;
        }
        warn!("kms: gbm_surface_create {w}x{h} {} failed", fourcc(format));
    }
    std::ptr::null_mut()
}

fn fourcc(f: u32) -> String {
    f.to_le_bytes().iter().map(|&b| if b.is_ascii_graphic() { b as char } else { '?' }).collect()
}

/// The last page flip that landed: each flip's number travels as its event's user data (a number, not a pointer, so
/// a flip given up on can land later without writing anywhere).
static FLIPPED: AtomicUsize = AtomicUsize::new(0);
static FLIPS: AtomicUsize = AtomicUsize::new(0);

extern "C" fn flipped(_fd: c_int, _seq: c_uint, _sec: c_uint, _usec: c_uint, n: *mut c_void) {
    FLIPPED.store(n as usize, Ordering::Release);
}

/// Waits (up to ~100 ms) for the queued page flip to land, then gives the buffer it took off the screen back to GBM; a
/// flip that doesn't land has the next frame set the CRTC instead.
///
/// # Safety
/// `scan` is `k`'s, locked.
unsafe fn land(k: &Kms, scan: &mut Scan) {
    if scan.pending.is_null() {
        return;
    }
    let n = scan.pending_n;
    let mut ctx = EventContext { version: 2, vblank_handler: None, page_flip_handler: Some(flipped) };
    let mut pfd = libc::pollfd { fd: k.fd, events: libc::POLLIN, revents: 0 };
    for _ in 0..10 {
        if FLIPPED.load(Ordering::Acquire) == n {
            break;
        }
        // SAFETY: an open DRM fd
        if unsafe { libc::poll(&mut pfd, 1, 10) } > 0 {
            unsafe { (k.api.handle_event)(k.fd, &mut ctx) };
        }
    }
    if FLIPPED.load(Ordering::Acquire) != n {
        // the next frame sets the mode instead (no flip is queued until then, so `stale` is free)
        scan.shown = false;
        scan.stale = scan.current;
    } else if !scan.current.is_null() {
        // SAFETY: a buffer of this surface, locked by `flip`
        unsafe { (k.api.gbm_release_buffer)(scan.surface, scan.current) };
    }
    scan.current = std::mem::replace(&mut scan.pending, std::ptr::null_mut());
}

/// wgpu-hal's `AFTER_SWAP`: puts the GBM surface's new front buffer on the screen (the first one with a mode set, then
/// page flips) and gives the one it replaces back to GBM. Only one flip is queued at a time: the previous frame's is
/// waited for here, after this frame was drawn, so drawing isn't held to the vblank (a frame a little over 16.7 ms
/// shows at ~50 fps, not 30). On a surface with no third buffer to draw the next frame in, the flip is waited for at once.
fn flip() {
    let Some(k) = open() else { return };
    let mut guard = k.scan.lock().unwrap();
    let scan = &mut *guard;
    if scan.surface.is_null() {
        return;
    }
    let api = &k.api;
    // SAFETY: the surface is GBM's, just swapped; the buffer stays locked until it is off the screen (`land`)
    unsafe {
        let bo = (api.gbm_lock_front_buffer)(scan.surface);
        if bo.is_null() {
            if !scan.warned {
                warn!("kms: no front buffer after the swap");
                scan.warned = true;
            }
            return;
        }
        let fb = match scan.fbs.get(&(bo as usize)) {
            Some(&fb) => fb,
            None => {
                let handles = [(api.gbm_bo_get_handle)(bo) as u32, 0, 0, 0];
                let pitches = [(api.gbm_bo_get_stride)(bo), 0, 0, 0];
                let offsets = [0u32; 4];
                let (w, h, format) = ((api.gbm_bo_get_width)(bo), (api.gbm_bo_get_height)(bo), (api.gbm_bo_get_format)(bo));
                let mut fb = 0;
                if (api.add_fb2)(k.fd, w, h, format, handles.as_ptr(), pitches.as_ptr(), offsets.as_ptr(), &mut fb, 0) != 0 {
                    warn!("kms: drmModeAddFB2 {w}x{h} {} failed: {}", fourcc(format), std::io::Error::last_os_error());
                    (api.gbm_release_buffer)(scan.surface, bo);
                    return;
                }
                scan.fbs.insert(bo as usize, fb);
                fb
            }
        };
        land(k, scan);
        let n = FLIPS.fetch_add(1, Ordering::Relaxed) + 1;
        if scan.shown && (api.page_flip)(k.fd, k.crtc, fb, DRM_MODE_PAGE_FLIP_EVENT, n as *mut c_void) == 0 {
            (scan.pending, scan.pending_n) = (bo, n);
            if !api.gbm_has_free_buffers.is_some_and(|free| free(scan.surface) != 0) {
                land(k, scan);
            }
            return;
        }
        let (mut connector, mut mode) = (k.connector, k.mode);
        let r = (api.set_crtc)(k.fd, k.crtc, fb, 0, 0, &mut connector, 1, &mut mode);
        if r != 0 {
            warn!("kms: drmModeSetCrtc failed: {} (another program holds the display?)", std::io::Error::last_os_error());
        }
        scan.shown = r == 0;
        if r == 0 && !scan.stale.is_null() {
            (api.gbm_release_buffer)(scan.surface, std::mem::replace(&mut scan.stale, std::ptr::null_mut()));
        }
        if !scan.current.is_null() {
            (api.gbm_release_buffer)(scan.surface, scan.current);
        }
        scan.current = bo;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn mode(w: u16, h: u16, kind: u32) -> ModeInfo {
        ModeInfo { clock: 0, hdisplay: w, hsync_start: 0, hsync_end: 0, htotal: 0, hskew: 0, vdisplay: h, vsync_start: 0, vsync_end: 0, vtotal: 0, vscan: 0, vrefresh: 60, flags: 0, kind, name: [0; 32] }
    }

    fn output(id: u32, connected: bool, modes: Vec<ModeInfo>, crtc: u32, possible: Vec<u32>) -> Output {
        Output { id, connected, modes, crtc, possible }
    }

    #[test]
    fn kms_probe_refuses_a_card_with_no_screen() {
        assert_eq!(pick(&[], &[40]).unwrap_err(), Refusal::NoScreen);
        // a desktop's card: its outputs unplugged, or plugged with no modes read
        let unplugged = [output(1, false, vec![mode(1920, 1080, 0)], 0, vec![1]), output(2, true, vec![], 0, vec![1])];
        assert_eq!(pick(&unplugged, &[40]).unwrap_err(), Refusal::NoScreen);
    }

    #[test]
    fn kms_probe_refuses_a_screen_with_no_crtc() {
        let o = [output(1, true, vec![mode(640, 480, 0)], 0, vec![0b100])];
        assert_eq!(pick(&o, &[40, 41]).unwrap_err(), Refusal::NoCrtc);
    }

    #[test]
    fn kms_probe_takes_the_preferred_mode_and_a_crtc() {
        let modes = vec![mode(320, 240, 0), mode(640, 480, DRM_MODE_TYPE_PREFERRED)];
        // the CRTC the screen is on
        let (c, crtc, m) = pick(&[output(7, true, modes.clone(), 41, vec![1])], &[40, 41]).unwrap();
        assert_eq!((c, crtc, m.hdisplay, m.vdisplay), (7, 41, 640, 480));
        // none: the first its encoders can drive; no preferred mode: the first
        let skip = [output(1, false, vec![mode(1, 1, 0)], 40, vec![1]), output(8, true, vec![mode(320, 240, 0)], 0, vec![0b10])];
        let (c, crtc, m) = pick(&skip, &[40, 41]).unwrap();
        assert_eq!((c, crtc, m.hdisplay), (8, 41, 320));
    }

    #[test]
    fn fbdev_asks_kms_only_without_a_display_or_framebuffer() {
        let asked = Cell::new(false);
        let probe = |found: bool| {
            let asked = &asked;
            move || {
                asked.set(true);
                found
            }
        };
        // a desktop: a display server, or a DRM card with no screen it can drive: winit as before
        assert!(!wanted(None, true, true, probe(true)));
        assert!(!asked.replace(false));
        assert!(!wanted(None, false, false, probe(false)));
        assert!(asked.replace(false));
        // muOS's framebuffer: chosen without opening a card
        assert!(wanted(None, false, true, probe(false)));
        assert!(!asked.replace(false));
        // ArkOS/AmberELEC: no framebuffer, a KMS screen
        assert!(wanted(None, false, false, probe(true)));
        assert!(asked.replace(false));
        // HST_FBDEV decides
        assert!(!wanted(Some("0"), false, true, probe(true)));
        assert!(wanted(Some("1"), true, false, probe(false)));
        assert!(!asked.get());
    }

    /// The real probe on this machine (`--ignored --nocapture`): under a compositor it must refuse (`NotMaster`), on a
    /// card with no screen `NoScreen`, with no card `NoCard`.
    #[test]
    #[ignore]
    fn kms_probe_on_this_machine() {
        if let Some(api) = Api::load() {
            for n in 0..4 {
                let path = format!("/dev/dri/card{n}");
                if std::path::Path::new(&path).exists() {
                    let r = open_card(&api, &path).map(|(fd, c, crtc, m)| {
                        // SAFETY: ours
                        unsafe { libc::close(fd) };
                        (c, crtc, m.hdisplay, m.vdisplay)
                    });
                    println!("kms {path}: {r:?}");
                }
            }
        }
        println!("kms probe: {:?}", probe().map(|k| k.size()));
    }
}
