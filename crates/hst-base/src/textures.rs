//! Replaced textures: the texture packs switched on (M5a, `mods_textures.rs`; the first in their order wins), then
//! `mods/texture-replacements/` beside the ISO (key-named files over a PCSX2 pack's), over the disc. The Texture
//! Replacements setting switches all of it, at once ([`switch`]): every image made here is remembered while it lives
//! (its key, and while it shows a replacement the disc's image), so turning the setting on or off, or changing the
//! packs, swaps the textures already on screen. The folders are read once; with `HST_TEXTURE_RELOAD=1`
//! `texture-replacements/` files are re-read when they change while running.

use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;
use bevy::tasks::{IoTaskPool, Task, futures::check_ready};
use crate::character::Store;
use hst_data::texhash::{self, Overrides, TEXA};
use hst_data::{mtl, tim2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct State {
    o: Overrides,
    /// The packs' textures, the first pack's of a key (M5a), and the packs' folders, top first.
    packs: HashMap<String, PathBuf>,
    pack_dirs: Vec<PathBuf>,
    /// replaced images: replacement size / disc size, for the UI's pixel rects
    scale: HashMap<AssetId<Image>, Vec2>,
}

// ponytail: global, so the loaders that only hold `Assets<Image>` can use it without new system params
// (locked before `MADE` wherever both are)
static STATE: Mutex<Option<State>> = Mutex::new(None);

/// An image made through [`add`], while it lives: its key and PCSX2 names, and while it shows a replacement, the disc's
/// image to go back to (only those: the rest need nothing until a replacement comes).
struct Made {
    key: String,
    names: Vec<String>,
    disc: Option<Image>,
}

type MadeMap = HashMap<AssetId<Image>, Made>;

/// Every [`Made`] image, whatever the setting (it can be turned on later).
static MADE: Mutex<Option<MadeMap>> = Mutex::new(None);

/// The disc image the setting is for ([`init`], [`set`], [`disc`]): what [`switch`] reads the folders of.
static ISO: Mutex<Option<String>> = Mutex::new(None);

/// [`switch`]'s setting, until `follow` applies it.
static WANT: Mutex<Option<bool>> = Mutex::new(None);

/// Images swapped since `touch_materials` last looked: the materials drawing them are re-bound (a replacement of
/// another size is a new GPU texture, which a material's bind group doesn't see on its own).
static SWAPPED: Mutex<Vec<AssetId<Image>>> = Mutex::new(Vec::new());

/// The menus' own rebuilt sheets (`play/menu_art.rs`): their size / the disc's, whatever the replacement setting.
static OURS: Mutex<Option<HashMap<AssetId<Image>, Vec2>>> = Mutex::new(None);

/// `id` is a sheet drawn `scale`× the disc's size: the UI's pixel rects on it are scaled to match.
pub fn ours(id: AssetId<Image>, scale: Vec2) {
    OURS.lock().unwrap().get_or_insert_default().insert(id, scale);
}

fn root(iso: &str) -> PathBuf {
    crate::store::dir(iso)
}

pub fn init(iso: &str) {
    disc(iso);
    let root = &root(iso);
    // B227: the browser has no texture-replacements folder (its files are the mods' in OPFS), only packs
    let o = if cfg!(target_arch = "wasm32") { Overrides { root: root.into(), ..default() } } else { Overrides { root: root.into(), ..Overrides::scan(replacements_root(root)) } };
    let (packs, pack_dirs) = packs(root);
    eprintln!(
        "textures: {} from {} texture packs, {} PCSX2-named, {} key-named in mods/texture-replacements",
        packs.len(),
        pack_dirs.len(),
        o.pack.len(),
        o.mods.len()
    );
    *STATE.lock().unwrap() = Some(State {
        o,
        packs,
        pack_dirs,
        scale: HashMap::new(),
    });
}

/// The disc image [`switch`] reads the replacement folders for, when the setting starts off.
pub fn disc(iso: &str) {
    *ISO.lock().unwrap() = Some(iso.into());
}

/// B668: where `mods/texture-replacements` is read from: `root`, else the per-user folder the game's files were in
/// before they went beside the game, while that still has one and `root` doesn't.
fn replacements_root(root: &Path) -> &Path {
    let tr = "mods/texture-replacements";
    crate::store::old_dir().filter(|o| !root.join(tr).is_dir() && o.join(tr).is_dir()).unwrap_or(root)
}

/// The texture packs on under `root/mods` (`mods_textures::active`): each key's file from the first pack that has it,
/// and their folders, top first.
fn packs(root: &Path) -> (HashMap<String, PathBuf>, Vec<PathBuf>) {
    packs_in(root, &crate::mods_textures::order())
}

fn packs_in(root: &Path, order: &crate::mods_textures::Order) -> (HashMap<String, PathBuf>, Vec<PathBuf>) {
    let mods = root.join("mods");
    let active = crate::mods_textures::arrange(&mods, crate::mods_textures::list(&mods), order);
    let mut by_key = HashMap::new();
    for p in &active {
        for (k, f) in &p.textures {
            by_key.entry(k.clone()).or_insert_with(|| f.clone());
        }
    }
    (by_key, active.into_iter().map(|p| p.dir).collect())
}

/// Replacements on or off (the menu's "texture replacements" setting, per match); on keeps what an earlier `init`
/// read but re-reads the texture packs, whose order or set may have changed since (it applies to what's added from
/// then on: the next match's textures; [`switch`] swaps the ones already made too).
pub fn set(iso: &str, on: bool) {
    disc(iso);
    if !on {
        *STATE.lock().unwrap() = None;
    } else if STATE.lock().unwrap().is_none() {
        init(iso);
    } else {
        let (packs, dirs) = packs(&root(iso));
        if let Some(s) = STATE.lock().unwrap().as_mut() {
            (s.packs, s.pack_dirs) = (packs, dirs);
        }
    }
}

/// M5d: the texture packs read again (one was installed or its order changed) and every texture already made whose
/// pack file changed, or comes from the pack in `fresh` (an update's files keep their names), swapped for it at once:
/// the menu's sheets show a new pack without a restart; one a pack no longer covers goes back to
/// `texture-replacements/`'s or the disc's. How many images it swapped; none while the setting is off.
pub fn repack(images: &mut Assets<Image>, fresh: Option<&Path>) -> usize {
    // (decoded under the lock: it's a menu's handful of sheets, once per install)
    let mut s = STATE.lock().unwrap();
    let Some(s) = s.as_mut() else { return 0 };
    let ids = s.repack(MADE.lock().unwrap().get_or_insert_default(), images, fresh, &crate::mods_textures::order());
    let n = ids.len();
    SWAPPED.lock().unwrap().extend(ids);
    n
}

impl State {
    fn repack(&mut self, made: &mut MadeMap, images: &mut Assets<Image>, fresh: Option<&Path>, order: &crate::mods_textures::Order) -> Vec<AssetId<Image>> {
        let (packs, dirs) = packs_in(&self.o.root, order);
        let new_from = |f: &PathBuf| fresh.is_some_and(|d| f.starts_with(d));
        let keys: HashSet<String> = made.values().map(|m| &m.key).filter(|k| packs.get(*k) != self.packs.get(*k) || packs.get(*k).is_some_and(new_from)).cloned().collect();
        (self.packs, self.pack_dirs) = (packs, dirs);
        show(Some(self), made, images, |k| keys.contains(k))
    }
}

/// The Texture Replacements setting changed: on or off from the next frame, and every texture already made swapped to
/// its replacement or back to the disc's pixels then (`follow`, which has the images).
pub fn switch(on: bool) {
    *WANT.lock().unwrap() = Some(on);
}

/// [`switch`] applied: the setting as asked, and the textures made so far shown as it says.
fn follow(mut images: ResMut<Assets<Image>>) {
    let Some(on) = WANT.lock().unwrap().take() else { return };
    let Some(iso) = ISO.lock().unwrap().clone() else { return };
    if on == replacing() {
        return;
    }
    set(&iso, on);
    let mut s = STATE.lock().unwrap();
    let ids = show(s.as_mut(), MADE.lock().unwrap().get_or_insert_default(), &mut images, |_| true);
    info!("textures: replacements {}, {} textures swapped", if on { "on" } else { "off" }, ids.len());
    SWAPPED.lock().unwrap().extend(ids);
}

/// The made images whose key `redo` picks shown as `s` has them now: the replacement (the disc's image kept the first
/// time), else the disc's image back (nothing to do for one that never had a replacement). The images changed.
fn show(mut s: Option<&mut State>, made: &mut MadeMap, images: &mut Assets<Image>, redo: impl Fn(&str) -> bool) -> Vec<AssetId<Image>> {
    let mut keys: HashMap<&str, &[String]> = HashMap::new();
    for m in made.values().filter(|m| redo(&m.key)) {
        keys.entry(&m.key).or_insert(&m.names);
    }
    let (keys, want): (Vec<String>, Vec<Option<Files>>) = keys.into_iter().map(|(k, n)| (k.to_string(), s.as_ref().map(|s| s.files(k, n)))).unzip();
    let got: HashMap<String, Option<Pixels>> = keys.into_iter().zip(parallel(&want, |f| f.as_ref().and_then(Files::load))).collect();
    let mut changed = vec![];
    for (&id, m) in made.iter_mut() {
        let Some(px) = got.get(&m.key) else { continue };
        if px.is_none() && m.disc.is_none() {
            continue;
        }
        let Some(mut img) = images.get_mut(id) else { continue };
        match (px, m.disc.take()) {
            (Some(px), disc) => {
                let disc = disc.unwrap_or_else(|| Image::clone(&img));
                apply(&mut img, px.clone());
                if let Some(s) = s.as_deref_mut() {
                    s.scale.insert(id, img.size_f32() / disc.size_f32());
                }
                m.disc = Some(disc);
            }
            (None, Some(disc)) => {
                *img = disc;
                if let Some(s) = s.as_deref_mut() {
                    s.scale.remove(&id);
                }
            }
            (None, None) => unreachable!("skipped above"),
        }
        changed.push(id);
    }
    changed
}

/// The images gone from `Assets` forgotten (their disc copies freed).
fn forget(mut events: MessageReader<AssetEvent<Image>>) {
    let gone: Vec<AssetId<Image>> = events.read().filter_map(|e| if let AssetEvent::Removed { id } = e { Some(*id) } else { None }).collect();
    if gone.is_empty() {
        return;
    }
    let mut s = STATE.lock().unwrap();
    let mut made = MADE.lock().unwrap();
    for id in gone {
        if let Some(m) = made.as_mut() {
            m.remove(&id);
        }
        if let Some(s) = s.as_mut() {
            s.scale.remove(&id);
        }
    }
}

/// Bevy re-binds a material only when the material changes: each one drawing a swapped image is marked changed.
fn touch_materials(
    mut gs: Option<ResMut<Assets<crate::gs::GsMaterial>>>,
    mut std: Option<ResMut<Assets<StandardMaterial>>>,
    mut fx: Option<ResMut<Assets<crate::effects::Fx>>>,
    mut on_top: Option<ResMut<Assets<crate::effects::OnTop>>>,
) {
    let ids: HashSet<AssetId<Image>> = std::mem::take(&mut *SWAPPED.lock().unwrap()).into_iter().collect();
    if ids.is_empty() {
        return;
    }
    if let Some(gs) = gs.as_mut() {
        let hit: Vec<_> = gs.iter().filter(|(_, m)| m.texture.as_ref().is_some_and(|h| ids.contains(&h.id()))).map(|(id, _)| id).collect();
        hit.into_iter().for_each(|id| _ = gs.get_mut(id));
    }
    if let Some(m) = std.as_mut() {
        touch_std(m, &ids);
    }
    if let Some(m) = fx.as_mut() {
        touch_std(m, &ids);
    }
    if let Some(m) = on_top.as_mut() {
        touch_std(m, &ids);
    }
}

fn touch_std<M: crate::effects::EffectMaterial>(materials: &mut Assets<M>, ids: &HashSet<AssetId<Image>>) {
    let hit: Vec<_> = materials.iter().filter(|(_, m)| m.std_ref().base_color_texture.as_ref().is_some_and(|h| ids.contains(&h.id()))).map(|(id, _)| id).collect();
    hit.into_iter().for_each(|id| _ = materials.get_mut(id));
}

/// Whether the "texture replacements" setting is on outside the browser (mods read their `textures/upscaled/` then;
/// the browser never has those, B227).
pub fn on() -> bool {
    !cfg!(target_arch = "wasm32") && STATE.lock().unwrap().is_some()
}

/// The texture packs in use (on, top first); empty while the setting is off.
pub fn packs_in_use() -> Vec<PathBuf> {
    STATE.lock().unwrap().as_ref().map(|s| s.pack_dirs.clone()).unwrap_or_default()
}

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, ui_rects).add_systems(Last, (follow, forget, touch_materials).chain());
    // B83: a full re-walk every second stutters on slow storage (microSD), so live reload is for texture authors only
    if std::env::var_os("HST_TEXTURE_RELOAD").is_some() {
        app.add_systems(Update, reload);
    }
}

/// Add `img`, made from the texture with this key and these PCSX2 names, replaced if a texture pack, the mod folder
/// or a PCSX2 pack has it.
pub fn add(
    images: &mut impl Store<Image>,
    mut img: Image,
    key: String,
    names: Vec<String>,
) -> Handle<Image> {
    // the PNG decode runs unlocked: other threads' textures and the UI's `ui_rects` don't wait on it
    let Some(files) = STATE.lock().unwrap().as_ref().map(|s| s.files(&key, &names)) else {
        let h = images.add(img);
        crate::asset_use::made(h.id(), &key);
        MADE.lock().unwrap().get_or_insert_default().insert(h.id(), Made { key, names, disc: None });
        return h;
    };
    let size0 = img.size_f32();
    let r = READY.lock().unwrap().as_ref().and_then(|r| r.get(&key).cloned()).or_else(|| files.load());
    // the disc's image kept while it shows a replacement, to go back to when the setting goes off
    let disc = r.map(|r| {
        debug!("textures: replaced {key} ({size0} -> {}x{})", r.0, r.1);
        let disc = img.clone();
        apply(&mut img, r);
        disc
    });
    let size = img.size_f32();
    let h = images.add(img);
    crate::asset_use::made(h.id(), &key);
    if let (Some(_), Some(f)) = (&disc, &files.pack) {
        hst_data::uselog::note("tex-pack", || crate::modfs::key(f));
    }
    let mut s = STATE.lock().unwrap();
    if let Some(s) = s.as_mut()
        && disc.is_some()
    {
        s.scale.insert(h.id(), size / size0);
    }
    MADE.lock().unwrap().get_or_insert_default().insert(h.id(), Made { key, names, disc });
    h
}

/// B1093: the texture key image `id` was made from ([`add`]), while it lives.
pub fn key(id: AssetId<Image>) -> Option<String> {
    MADE.lock().unwrap().as_ref()?.get(&id).map(|m| m.key.clone())
}

/// B670: whether the "texture replacements" setting is on (in the browser too, unlike [`on`]).
pub fn replacing() -> bool {
    STATE.lock().unwrap().is_some()
}

/// B670: whether a texture pack or `texture-replacements/` has a file for this key or these PCSX2 names (none while
/// the setting is off): the menus' own rebuilt sheets give way to it (`menu_art`).
pub fn has(key: &str, names: &[String]) -> bool {
    STATE.lock().unwrap().as_ref().is_some_and(|s| s.packs.contains_key(key) || s.o.files(key, names).exists())
}

/// B670: [`add`] for a BMP (no GS upload, so no PCSX2 names; keyed by [`hst_data::bmp::key`]).
pub fn add_bmp(images: &mut impl Store<Image>, img: Image, data: &[u8]) -> Handle<Image> {
    add(images, img, hst_data::bmp::key(data), vec![])
}

pub fn add_mtl(images: &mut impl Store<Image>, img: Image, t: &mtl::Texture) -> Handle<Image> {
    if t.levels.is_empty() {
        return images.add(img);
    }
    let g = t.gs();
    add(images, img, g.key(), g.pcsx2_names(t.width, TEXA))
}

pub fn add_tim2(images: &mut impl Store<Image>, img: Image, p: &tim2::Picture) -> Handle<Image> {
    add(images, img, p.gs().key(), texhash::tim2_names(p))
}

type Pixels = (u32, u32, Vec<u8>);

/// Where a texture's replacement is read from: a texture pack's file (on disk, or a browser mod file in memory), else
/// `texture-replacements/`'s.
struct Files {
    pack: Option<PathBuf>,
    rest: texhash::Files,
}

impl Files {
    fn load(&self) -> Option<Pixels> {
        // a pack file that won't read or decode falls through, as a broken `texture-replacements/` file does
        let packed = self.pack.as_deref().and_then(|p| crate::modfs::read(p).map_err(|e| warn!("textures: {}: {e}", p.display())).ok());
        packed.and_then(|b| texhash::decode_png(std::io::Cursor::new(b))).or_else(|| self.rest.load()).map(fit_pixels)
    }
}

/// B538: the longest side a replacement or mod texture keeps on a phone. iOS closes an app past its memory limit, and
/// with the HD pack a match's textures were 506 MB (127 MB of disc ones; 278 MB at 512, which looks the same on a
/// phone's screen), before any mod's 4K-class upscaled set. `HST_TEXTURE_MAX=N` sets it anywhere (0: none).
pub fn max_side() -> Option<u32> {
    static MAX: std::sync::OnceLock<Option<u32>> = std::sync::OnceLock::new();
    *MAX.get_or_init(|| match std::env::var("HST_TEXTURE_MAX").ok().and_then(|v| v.parse().ok()) {
        Some(n) => (n > 0).then_some(n),
        None => cfg!(any(target_os = "ios", target_os = "android")).then_some(512),
    })
}

/// B644: a phone or tablet, or a browser with little memory (Chromium's `deviceMemory` ≤ 4 GB), where our own big
/// sheets (the menus' letters, B1041 the menus' art too) are drawn at half their scale: a 4096-px sheet with its levels
/// is ~50 MB of GPU memory. B1041: also any other machine with under 2 GB installed ([`small_ram`]: a 1 GB Linux
/// handheld), not an 8 GB ARM desktop. `HST_LOW_MEMORY=1`/`0` sets it anywhere.
pub fn low_memory() -> bool {
    if let Ok(v) = std::env::var("HST_LOW_MEMORY") {
        return v == "1";
    }
    #[cfg(target_arch = "wasm32")]
    {
        let ram = crate::graphics::Device::here(false).ram_mb;
        crate::web::touched() || (1..=4096).contains(&ram)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        static SMALL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        cfg!(any(target_os = "ios", target_os = "android")) || *SMALL.get_or_init(|| small_ram(installed_ram_mb()))
    }
}

/// B1041: a machine with under 2 GB of memory (`MemTotal`, MB) counts as [`low_memory`]; 0 is "unknown", which doesn't.
/// The kernel keeps some for itself, so a 2 GB board reports ~1.9 GB and a 1 GB one ~0.95: the line sits between.
pub fn small_ram(ram_mb: u64) -> bool {
    (1..1536).contains(&ram_mb)
}

/// The memory installed, in MB, from `/proc/meminfo`'s `MemTotal` (Linux, Android); 0 where unknown.
#[cfg(not(target_arch = "wasm32"))]
fn installed_ram_mb() -> u64 {
    std::fs::read_to_string("/proc/meminfo").ok().map_or(0, |s| mem_total_mb(&s))
}

/// `MemTotal` in MB from a `/proc/meminfo` text; 0 when it has none.
pub fn mem_total_mb(meminfo: &str) -> u64 {
    meminfo.lines().find_map(|l| l.strip_prefix("MemTotal:")?.split_whitespace().next()?.parse::<u64>().ok()).map_or(0, |kb| kb / 1024)
}

/// RGBA8 pixels halved (2×2 box) until their longest side is within [`max_side`].
pub fn fit_pixels(px: Pixels) -> Pixels {
    match max_side() {
        Some(max) => halve_to(px, max),
        None => px,
    }
}

fn halve_to((mut w, mut h, mut rgba): Pixels, max: u32) -> Pixels {
    while w.max(h) > max && rgba.len() == (w * h * 4) as usize {
        let (w2, h2) = ((w / 2).max(1), (h / 2).max(1));
        let mut out = vec![0u8; (w2 * h2 * 4) as usize];
        for y in 0..h2 {
            let (y0, y1) = ((y * 2).min(h - 1), (y * 2 + 1).min(h - 1));
            for x in 0..w2 {
                let (x0, x1) = ((x * 2).min(w - 1), (x * 2 + 1).min(w - 1));
                for c in 0..4 {
                    let at = |x: u32, y: u32| rgba[((y * w + x) * 4 + c) as usize] as u32;
                    out[((y * w2 + x) * 4 + c) as usize] = ((at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1) + 2) / 4) as u8;
                }
            }
        }
        (w, h, rgba) = (w2, h2, out);
    }
    (w, h, rgba)
}

/// [`fit_pixels`] for a decoded mod image (one level of 4-byte texels; anything else is left as it is).
pub fn fit(img: &mut Image) {
    let d = &img.texture_descriptor;
    if max_side().is_none_or(|m| d.size.width.max(d.size.height) <= m) || d.mip_level_count != 1 || d.size.depth_or_array_layers != 1 || d.format.block_copy_size(None) != Some(4) {
        return;
    }
    let Some(data) = img.data.take() else { return };
    let (w, h, rgba) = fit_pixels((d.size.width, d.size.height, data));
    img.texture_descriptor.size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    img.data = Some(rgba);
}

impl State {
    fn files(&self, key: &str, names: &[String]) -> Files {
        Files { pack: self.packs.get(key).cloned(), rest: self.o.files(key, names) }
    }
}

/// Replacements [`prefetch`]ed, by key.
static READY: Mutex<Option<HashMap<String, Pixels>>> = Mutex::new(None);

/// Keeps a [`prefetch`]'s decoded replacements until dropped.
pub struct Prefetch(Vec<String>);

impl Drop for Prefetch {
    fn drop(&mut self) {
        if let Some(r) = READY.lock().unwrap().as_mut() {
            self.0.iter().for_each(|k| _ = r.remove(k));
        }
    }
}

/// Decode the replacements of `mats`' textures on all cores now (Z1: one at a time they were most of a match's load,
/// and most are added twice, lit and raw), for the [`add`]s while the guard lives; same pixels as decoding in `add`.
pub fn prefetch(mats: &mtl::Mtl) -> Prefetch {
    let want: Vec<(String, Files)> = {
        let s = STATE.lock().unwrap();
        let Some(s) = s.as_ref() else { return Prefetch(vec![]) };
        let mut keys = std::collections::HashSet::new();
        mats.textures
            .iter()
            .filter(|t| !t.levels.is_empty())
            .map(|t| (t.gs(), t.width))
            .filter(|(g, _)| keys.insert(g.key()))
            .map(|(g, w)| (g.key(), s.files(&g.key(), &g.pcsx2_names(w, TEXA))))
            .collect()
    };
    fetch(want)
}

/// [`prefetch`] for TIM2 sheets added through [`add_tim2`] (the menu's ~50 sheets, Z1).
pub fn prefetch_tim2<'a>(sheets: impl IntoIterator<Item = &'a [u8]>) -> Prefetch {
    // P57: no replacements (the usual case in the browser): nothing to look up, so nothing to decode for it
    if STATE.lock().unwrap().as_ref().is_none_or(|s| s.packs.is_empty() && s.o.pack.is_empty() && s.o.mods.is_empty()) {
        return Prefetch(vec![]);
    }
    let pics: Vec<tim2::Picture> = sheets.into_iter().filter_map(|d| tim2::decode_alpha8(d).ok()?.into_iter().next()).collect();
    let want = {
        let s = STATE.lock().unwrap();
        let Some(s) = s.as_ref() else { return Prefetch(vec![]) };
        let mut keys = std::collections::HashSet::new();
        pics.iter()
            .filter(|p| keys.insert(p.gs().key()))
            .map(|p| (p.gs().key(), s.files(&p.gs().key(), &texhash::tim2_names(p))))
            .collect()
    };
    fetch(want)
}

fn fetch(want: Vec<(String, Files)>) -> Prefetch {
    let got: Vec<Option<Pixels>> = parallel(&want, |(_, f)| f.load());
    let mut r = READY.lock().unwrap();
    let r = r.get_or_insert_default();
    let keys = want.into_iter().zip(got).filter_map(|((k, _), p)| Some(k).zip(p)).map(|(k, p)| {
        r.insert(k.clone(), p);
        k
    });
    Prefetch(keys.collect())
}

/// `f` of each item, on scoped threads (one per core), in order.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let n = std::thread::available_parallelism().map_or(4, |n| n.get()).min(items.len()).max(1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, R)> = std::thread::scope(|sc| {
        let workers: Vec<_> = (0..n)
            .map(|_| {
                sc.spawn(|| {
                    let mut mine = vec![];
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(t) = items.get(i) else { break mine };
                        mine.push((i, f(t)));
                    }
                })
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn parallel<T, R>(items: &[T], f: impl Fn(&T) -> R) -> Vec<R> {
    items.iter().map(f).collect()
}

/// Swap the pixels for a replacement of any size: one level (the pack has no mips), format and sampler kept.
fn apply(img: &mut Image, (w, h, rgba): (u32, u32, Vec<u8>)) {
    img.texture_descriptor.size = Extent3d {
        width: w,
        height: h,
        depth_or_array_layers: 1,
    };
    img.texture_descriptor.mip_level_count = 1;
    img.data = Some(rgba);
}

type Scan = HashMap<String, (std::path::PathBuf, std::time::SystemTime)>;

/// `HST_TEXTURE_RELOAD` only: once a second, re-read mod files that are new or changed since the last look. The folder walk runs on the IO pool
/// (it's a big folder: tens of ms on the main thread).
fn reload(time: Res<Time>, mut next: Local<f32>, mut scan: Local<Option<Task<Scan>>>, mut images: ResMut<Assets<Image>>) {
    let Some(mods) = scan.as_mut().and_then(check_ready) else {
        if scan.is_none() && time.elapsed_secs() >= *next {
            *next = time.elapsed_secs() + 1.0;
            let root = STATE.lock().unwrap().as_ref().map(|s| s.o.root.clone());
            *scan = root.map(|r| IoTaskPool::get().spawn(async move { Overrides::scan_mods(&r) }));
        }
        return;
    };
    *scan = None;
    let mut s = STATE.lock().unwrap();
    let Some(s) = s.as_mut() else { return };
    // new, changed or deleted (a deleted one goes back to the PCSX2 pack's or the disc's)
    let changed: HashSet<String> = mods
        .iter()
        .filter(|(k, v)| s.o.mods.get(*k) != Some(v))
        .map(|(k, _)| k)
        .chain(s.o.mods.keys().filter(|k| !mods.contains_key(*k)))
        .filter(|k| !s.packs.contains_key(*k))
        .cloned()
        .collect();
    s.o.mods = mods;
    if changed.is_empty() {
        return;
    }
    let ids = show(Some(s), MADE.lock().unwrap().get_or_insert_default(), &mut images, |k| changed.contains(k));
    info!("textures: reloaded {} files, {} textures", changed.len(), ids.len());
    SWAPPED.lock().unwrap().extend(ids);
}

/// A UI rect as its system set it (disc pixels) and as scaled to the replacement.
#[derive(Component)]
struct Scaled {
    disc: Rect,
    out: Rect,
}

/// The HUD picks sheet pieces in disc pixels: scale `ImageNode::rect` to the replacement's size.
fn ui_rects(mut commands: Commands, mut q: Query<(Entity, &mut ImageNode, Option<&mut Scaled>)>) {
    let s = STATE.lock().unwrap();
    let ours = OURS.lock().unwrap();
    // off with nothing of ours: only the rects scaled while it was on go back to the disc's
    let off = s.is_none() && ours.is_none();
    for (e, mut img, scaled) in &mut q {
        if off && scaled.is_none() {
            continue;
        }
        let Some(rect) = img.rect else { continue };
        // a rect we wrote is still the scaled disc rect (scale may have changed since: hot reload)
        let disc = match &scaled {
            Some(sc) if sc.out == rect => sc.disc,
            _ => rect,
        };
        let id = img.image.id();
        let k = ours.as_ref().and_then(|o| o.get(&id)).or_else(|| s.as_ref().and_then(|s| s.scale.get(&id))).copied().unwrap_or(Vec2::ONE);
        let out = Rect {
            min: disc.min * k,
            max: disc.max * k,
        };
        if out != rect {
            img.bypass_change_detection().rect = Some(out);
        }
        match scaled {
            Some(mut sc) => *sc = Scaled { disc, out },
            None => {
                commands.entity(e).insert(Scaled { disc, out });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B1041: a 1 GB handheld is short of memory, a 2 GB board or an 8 GB ARM desktop isn't, an unread size isn't.
    #[test]
    fn low_memory_follows_installed_ram() {
        let mb = |kb: u64| mem_total_mb(&format!("MemTotal:       {kb} kB\nMemFree:          1000 kB\n"));
        assert_eq!(mb(1_000_000), 976);
        assert!(small_ram(mb(1_000_000)), "1 GB handheld");
        assert!(!small_ram(mb(1_950_000)), "2 GB board");
        assert!(!small_ram(mb(8_000_000)), "8 GB ARM desktop");
        assert_eq!(mem_total_mb("MemFree: 5 kB\n"), 0);
        assert!(!small_ram(0), "unknown size");
    }
    use crate::mods_textures::Order;
    use texhash::write_png;

    /// M5a: per texture the first pack in the order wins, then `texture-replacements/`, then the disc (`None`); a
    /// pack switched off is skipped; the browser's in-memory pack files read as the disc's do.
    /// B538: halved until the longest side fits, each texel the rounded mean of its 2×2 block; an odd edge repeats.
    #[test]
    fn halves_to_the_cap() {
        let px: Vec<u8> = (0..4 * 2).flat_map(|i| [i as u8 * 10, 0, 255, 100]).collect();
        let (w, h, out) = halve_to((4, 2, px.clone()), 2);
        assert_eq!((w, h), (2, 1));
        assert_eq!(&out[..4], &[(10 + 40 + 50 + 2) / 4, 0, 255, 100]);
        assert_eq!(halve_to((4, 2, px.clone()), 4), (4, 2, px.clone()), "within the cap: untouched");
        let (w, h, _) = halve_to((5, 3, vec![7; 5 * 3 * 4]), 1);
        assert_eq!((w, h), (1, 1));
        let (w, h, out) = halve_to((3, 1, vec![9; 12]), 2);
        assert_eq!((w, h, out), (1, 1, vec![9; 4]));
    }

    #[test]
    fn packs_over_replacements_over_disc() {
        let root = std::env::temp_dir().join(format!("hst-texlayers-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let png = |p: PathBuf, v: u8| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            write_png(&p, 2, 1, &[v; 8]).unwrap();
        };
        for (n, keys) in [("hi", &["0000000000000001"][..]), ("lo", &["0000000000000001", "0000000000000002"][..])] {
            std::fs::create_dir_all(root.join("mods").join(n)).unwrap();
            std::fs::write(root.join("mods").join(n).join("mod.json"), format!(r#"{{"standard": 1, "kind": "textures", "id": "{n}", "name": "{n}"}}"#)).unwrap();
            for k in keys {
                png(root.join(format!("mods/{n}/textures/COURT/t.0-{k}.png")), if n == "hi" { 10 } else { 20 });
            }
        }
        for k in ["0000000000000001", "0000000000000002", "0000000000000003"] {
            png(root.join(format!("mods/texture-replacements/A/t.0-{k}.png")), 30);
        }
        let state = |o: &Order| {
            let (packs, pack_dirs) = packs_in(&root, o);
            State { o: Overrides::scan(&root), packs, pack_dirs, scale: HashMap::new() }
        };
        let px = |s: &State, k: &str| s.files(k, &[]).load().map(|p| p.2[0]);
        let s = state(&Order { order: vec!["hi".into(), "lo".into()], off: vec![] });
        assert_eq!(s.pack_dirs, [root.join("mods/hi"), root.join("mods/lo")]);
        assert_eq!([1, 2, 3, 4].map(|k| px(&s, &format!("{k:016x}"))), [Some(10), Some(20), Some(30), None]);
        let s = state(&Order { order: vec!["lo".into(), "hi".into()], off: vec![] });
        assert_eq!(px(&s, "0000000000000001"), Some(20), "the higher pack wins");
        let s = state(&Order { order: vec![], off: vec!["lo".into()] });
        assert_eq!([1, 2].map(|k| px(&s, &format!("{k:016x}"))), [Some(10), Some(30)]);
        // M5d: a pack put on top swaps the textures already made at once; an update's (`fresh`) files too
        let mut s = state(&Order { order: vec![], off: vec!["hi".into()] });
        let mut images = Assets::<Image>::default();
        let blank = || Image::new_fill(Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, &[0; 4], bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::all());
        let (a, b, c) = (images.add(blank()).id(), images.add(blank()).id(), images.add(blank()).id());
        let mut made = MadeMap::new();
        for (id, k) in [(a, 1), (b, 2), (c, 4)] {
            made.insert(id, Made { key: format!("{k:016x}"), names: vec![], disc: None });
        }
        let top = Order { order: vec!["hi".into(), "lo".into()], off: vec![] };
        assert_eq!(s.repack(&mut made, &mut images, None, &top), [a], "only the texture whose pack changed");
        let img = images.get(a).unwrap();
        assert_eq!((img.width(), img.data.as_ref().unwrap()[0], s.scale[&a]), (2, 10, Vec2::new(2.0, 1.0)));
        assert_eq!(images.get(b).unwrap().width(), 1);
        assert_eq!(s.repack(&mut made, &mut images, None, &top), Vec::<AssetId<Image>>::new(), "nothing new");
        assert_eq!(s.repack(&mut made, &mut images, Some(&root.join("mods/lo")), &top), [b], "an updated pack's own");
        assert_eq!(images.get(b).unwrap().data.as_ref().unwrap()[0], 20);
        let px_of = |images: &Assets<Image>, id| images.get(id).map(|i| (i.width(), i.data.as_ref().unwrap()[0])).unwrap();
        // the setting off: the replaced ones show the disc's pixels again, the one never replaced is left alone
        let mut ids = show(None, &mut made, &mut images, |_| true);
        ids.sort();
        let mut want = vec![a, b];
        want.sort();
        assert_eq!(ids, want);
        assert_eq!([a, b, c].map(|id| px_of(&images, id)), [(1, 0), (1, 0), (1, 0)]);
        assert!(made.values().all(|m| m.disc.is_none()), "no disc copy kept while nothing is replaced");
        // and on again: back to the packs'
        s.scale.clear();
        assert_eq!(show(Some(&mut s), &mut made, &mut images, |_| true).len(), 2);
        assert_eq!([a, b, c].map(|id| px_of(&images, id)), [(2, 10), (2, 20), (1, 0)]);
        // both packs off: the texture-replacements/ file under each
        assert_eq!(s.repack(&mut made, &mut images, None, &Order { order: vec![], off: vec!["hi".into(), "lo".into()] }).len(), 2);
        assert_eq!([a, b].map(|id| px_of(&images, id)), [(2, 30), (2, 30)]);
        // a browser pack: its files only in memory
        let mem = Path::new("t_texlayers/mods/web");
        crate::modfs::add(&mem.join("mod.json"), br#"{"standard": 1, "kind": "textures", "id": "web", "name": "Web"}"#.to_vec().into());
        write_png(&root.join("web.png"), 1, 1, &[40; 4]).unwrap();
        crate::modfs::add(&mem.join("textures/x.0-0000000000000004.png"), std::fs::read(root.join("web.png")).unwrap().into());
        let (packs, _) = packs_in(Path::new("t_texlayers"), &Order::default());
        let s = State { o: Overrides::default(), packs, pack_dirs: vec![], scale: HashMap::new() };
        assert_eq!(s.files("0000000000000004", &[]).load(), Some((1, 1, vec![40; 4])));
        crate::modfs::remove(Path::new("t_texlayers"));
        std::fs::remove_dir_all(&root).ok();
    }
}
