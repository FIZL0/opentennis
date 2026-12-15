//! The select cards' 3D previews (B40b1): each card a player is picking on shows its hovered character in its costume
//! as the original's inspect screen draws it (`inspect.rs`), in place of the portrait, under the card's text. That
//! player's right stick flicked up / down (keyboard: R, F; B422: L2 / R2 jump the roster's sections now) play the
//! inspect screen's win and loss; △ is the stats, not a preview action.
//!
//! B86: a card shows a PNG of the preview (character × costume) while its player scrolls, and the live model only once
//! the hover has held [`SETTLE`] seconds (B99: or at once when there is no PNG yet; the PNG is read on the frame its
//! key is hovered, and stays over the live model, kept hidden under it, for [`COVER`] frames and [`SETTLE_TICKS`] fixed
//! ticks, B140: the live node shows a frame before the PNG goes, as its first shown frame draws nothing) (the live one is what R2/L2 act on). The PNGs are drawn here, once, by an
//! off-screen preview (the baker: [`BAKE`] pixels, the cards' crop and lighting) and read back into a local cache
//! beside settings.txt (`cache/previews/<disc boot file>-r<RENDER>/`): disc characters' images are made from the
//! user's disc, so they are never shipped, and are all baked in the background from the first launch on (the hovered
//! uncached one first); a later launch only reads them. A mod's costumes bake in the background after the disc's (a
//! hovered one first; a mod's own `previews/<costume>.png` isn't read: it was drawn by an older game, and a store
//! mod's costume 0 is its store picture when that is this [`RENDER`]'s drawing). `HST_BAKE=all` quits once every
//! mod's costumes are baked. Bump [`RENDER`] when the preview's drawing changes.
//! B120: in the browser the cache is OPFS `previews/` (`web.rs`; the page reads it all before the game starts), and
//! a held hover keeps the card (the live model loads only for a press); a live rig stays hidden until it's posed
//! (`inspect.rs`), never showing its rest T-pose.
//!
//! Characters load on a worker thread (each one decodes its texture replacements and motions, ~130 ms; a disc
//! character only the preview's motions, B102: ~8 ms, ~10 ms in the browser, where a load runs inside a frame), the newest ask
//! first; at most [`KEEP_MODELS`] stay loaded and [`KEEP_PNGS`] PNGs (M1m's budget; fewer where memory is short, [`kept`]), least recently used dropped, so
//! scrolling a big mods folder can't run the GPU out of memory.
//!
//! The cards stack by quad order: every slot's `ZIndex` is its index in the layout, the preview's its `Tex::Preview`'s.
//!
//! `HST_SELECT=c,c,c,c` (with `HST_MENU=chars`) seats all four players on the keyboard hovering those characters (`mN`:
//! the custom roster's entry N, the select on the custom page), to `--shot` every card at once. `HST_PREVIEW=png`
//! never draws a live model, `live` never a PNG (to compare the two). `HST_STRESS=<seconds>` scrolls every card at
//! random each frame, then quits (`tools/select_stress.sh`).

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::TextureUsages;
use bevy::window::PrimaryWindow;
use bevy::tasks::{IoTaskPool, Task};
use hst_data::iso::Iso;

use super::{Art, Dev, GRID, Menu, Screen, Slot, Tex, Who, layout};
use crate::mods::Mod;
use crate::audio::{Sound, SoundBank};
use hst_sim::sound;
use crate::character::{self, CharacterData, Motion, Staged};
use bevy::mesh::skinning::SkinnedMeshInverseBindposes;
use crate::inspect::{self, Act, Preview, PreviewMaterial};
use crate::Args;
use crate::play::controls::Bindings;

use crate::modstore::RENDER;
/// B219: Ashley's face square, grown about its centre to sit like the rest of the cast's.
const ASHLEY_ZOOM: f32 = 1.25;
/// A baked preview's size: the card's 128×160 at 3× (sharp on a window up to 1344 lines); a multiple of 64 bytes a
/// row, so the read-back has no row padding.
const BAKE: UVec2 = UVec2::new(384, 480);
/// B160: a face icon's close-up (the preview's [`inspect::face_square`] drawn again on its own): the select grid's
/// 60-px face is ~290 px on a 2160-line window.
// ponytail: one fixed size; bake at the window's icon pixels if 8K windows show it soft
const FACE: UVec2 = UVec2::new(320, 320);
/// B187: this device's bake and face close-up sizes: [`BAKE`] and [`FACE`] natively; in the browser the card's 128×160
/// at the page's lines (its shorter side in CSS px: the canvas's pixels) over 448, rounded up to 1×–3× (a phone's 390-line
/// page bakes 1×: 9× fewer pixels to draw, read back, convert and encode), the face to match (a multiple of 32 px, so its
/// read-back rows have no padding either). Its own cache folder ([`cache_name`]), so a desktop's cards stay as they were.
fn sizes() -> (UVec2, UVec2) {
    static SIZES: std::sync::LazyLock<(UVec2, UVec2)> = std::sync::LazyLock::new(|| {
        #[cfg(target_arch = "wasm32")]
        let lines = crate::web::page_size().map_or(1080.0, |p| p.min_element());
        #[cfg(not(target_arch = "wasm32"))]
        let lines = 1344.0_f32;
        let s = ((lines / 448.0).ceil() as u32).clamp(1, 3);
        if s == 3 { (BAKE, FACE) } else { (BAKE / 3 * s, UVec2::splat((FACE.x * s / 3).div_ceil(32) * 32)) }
    });
    *SIZES
}
/// `FixedUpdate` ticks (60 Hz) a baked preview draws before its read-back.
const SETTLE_TICKS: u32 = 6;
/// The baker's render layer (the cards use 1–4).
const BAKE_LAYER: usize = 6;
/// Loaded characters kept (four live cards, the baker's, one spare) and PNGs kept.
/// ([`kept`]: a low-memory device keeps 3, so off-screen cards reload; cards in use are never dropped.)
const KEEP_MODELS: usize = 6;
const KEEP_PNGS: usize = 48;

/// B1041: [`KEEP_MODELS`] and [`KEEP_PNGS`], or 3 and 12 on a low-memory device (`textures::low_memory`: ~35 MB less
/// on a 1 GB handheld; a card coming back into view loads again).
fn kept() -> (usize, usize) {
    if crate::textures::low_memory() { (3, 12) } else { (KEEP_MODELS, KEEP_PNGS) }
}
/// Seconds a card's hover holds before its live model replaces the PNG.
const SETTLE: f32 = 0.3;
/// B402: a menu unit's width over its height on screen (the 640×448 screen shown 4:3: 448 / 480).
pub(super) const UNIT_W: f32 = 14.0 / 15.0;
/// B402: a preview's width over its height in menu units, for a picture that is the bake's 4:5 on screen (the PNG
/// and the live drawing then show the same proportions).
pub(super) const CARD_W: f32 = 0.8 / UNIT_W;
/// M148: a `Tex::Preview` quad's source asking for the model framed to fill its box (any shape), [`FIT_MARGIN`] clear
/// round it ([`inspect::frame_drawn`] on what its picture drew); any other shows the 4:5 picture whole.
pub(super) const FIT: [f32; 4] = [0.0, 0.0, -1.0, -1.0];
/// M148: a framed card's margin round the model, a share of its height.
const FIT_MARGIN: f32 = 0.03;

/// M148: each card's framing this frame (`sync`): the part of its picture shown (shares of it) and its box's shape
/// (width over height on screen); None for a card showing its picture whole.
#[derive(Resource, Default)]
struct Fits([Option<(Rect, f32)>; 4]);

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(inspect::plugin)
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .init_resource::<Gone>().init_resource::<Fits>().init_resource::<Pending>().init_resource::<Hidden>().init_resource::<Voices>().init_resource::<ModCard>()
        .add_systems(Startup, start_loader)
        .add_systems(PostStartup, (hover_all, start_baker))
        .add_systems(FixedUpdate, character::tick)
        // B140: before `inspect::place` (its clear and crop), so a camera spawned this frame renders cleared, not black
        .add_systems(Update, ((receive, sync, fit_live, follow, bake, buttons, picked).chain().after(super::draw).before(inspect::place), character::animate, icons, worn_icons))
        .add_systems(Last, despawn);
    if let Some(secs) = std::env::var("HST_STRESS").ok().and_then(|s| s.parse::<f32>().ok()) {
        app.add_systems(Update, stress(secs).before(super::step));
    }
    if let Ok(dir) = std::env::var("HST_SHOTS") {
        let from = if std::env::var("HST_STRESS").is_ok() { 60 } else { 1 };
        app.add_systems(Last, shots(dir, from));
    }
}

type Key = (Who, usize);

/// What a card shows: its key, the live model's camera (else a PNG) and its UI node; a live one's PNG it replaced, kept
/// on top for its last frames (B99).
struct Shown {
    key: Key,
    cam: Option<Entity>,
    node: Entity,
    cover: Option<(Entity, u32, f32)>,
    /// B192: its rectangle's size (a new size, the select's card to the confirm screen's stage, draws it again)
    wh: [f32; 2],
}

/// Frames a PNG stays over the live model that replaced it, while that model's first frames draw (its textures and
/// pipelines can land a few frames late: a blank or part-drawn card otherwise), and at least [`SETTLE_TICKS`] (B140: its
/// face settles on the fixed clock, which a fast menu frame outruns: the mouth popped at the swap).
// ponytail: a fixed count; a check of the live target's first full draw if a slow GPU still shows a gap
const COVER: u32 = 10;
/// A framed card's live model with nothing measured yet (no picture of it, its bake under way) stays hidden up to this
/// long (s), so it never shows small and then jumps to its framing; after it, it shows framed on every measured
/// character's bounds together.
const UNFRAMED_WAIT: f32 = 2.0;

/// A worker's load: the character, its hand and its assets, to move into the world's (`Err("")`: the ask was dropped
/// as stale).
type Loaded = (Key, Result<(CharacterData, f32, Staged<Mesh>, Staged<StandardMaterial>, Staged<Image>, Staged<SkinnedMeshInverseBindposes>), String>);

/// The worker threads: characters, and PNG files.
#[derive(Resource)]
pub(super) struct Loader {
    ask: Sender<(Key, Option<Mod>)>,
    done: Mutex<Receiver<Loaded>>,
    /// Mod costume files found broken up front ([`check_mods`]), marked on the select as the menu's mods come by.
    found: Mutex<Receiver<PathBuf>>,
    bad: Vec<PathBuf>,
    asked: HashSet<Key>,
    /// Loaded characters (`None`: failed), least recently used first.
    models: HashMap<Key, Option<(Arc<CharacterData>, f32)>>,
    model_order: VecDeque<Key>,
    /// PNGs by key (`None`: the file didn't decode).
    pngs: HashMap<Key, Option<Handle<Image>>>,
    png_order: VecDeque<Key>,
    /// M148: what each PNG (or bake) drew, as shares of the picture ([`inspect::drawn_share`]): a [`FIT`] card frames it.
    drawn: HashMap<Key, Rect>,
    /// The cache folder, and per mod its folder name and newest file time (its PNGs' stamp).
    dir: PathBuf,
    stamps: HashMap<usize, String>,
    /// B229: mods the Mods page asked a picture of that aren't in the select's roster (installed since the game
    /// started): `Who::Mod(menu.mods.len() + n)`.
    extra: Vec<Mod>,
}

impl Loader {
    /// Load `key` (`m`: the mod, for a custom one).
    fn want(&mut self, key: Key, m: Option<&Mod>) {
        // B336: a browser mod's files are read in first (asked again each frame until they are)
        if m.is_some_and(|m| !crate::modfs::ready(&m.dir)) {
            return;
        }
        if self.asked.insert(key) {
            let _ = self.ask.send((key, m.cloned()));
        }
    }

    /// `key`'s loaded character, marked as just used.
    fn model(&mut self, key: Key) -> Option<&Option<(Arc<CharacterData>, f32)>> {
        if let Some(i) = self.model_order.iter().position(|k| *k == key) {
            self.model_order.remove(i);
            self.model_order.push_back(key);
        }
        self.models.get(&key)
    }

    /// The PNG of `key`, read now if it isn't kept (B99: a ~3 ms decode on the hovering frame, so a card never waits
    /// blank for a worker; None: not baked yet); marked as just used.
    fn png(&mut self, key: Key, menu: &Menu, images: &mut Assets<Image>) -> Option<Handle<Image>> {
        if let Some(i) = self.png_order.iter().position(|k| *k == key) {
            self.png_order.remove(i);
            self.png_order.push_back(key);
            return self.pngs.get(&key).cloned().flatten();
        }
        let path = self.path(key, menu)?;
        let image = read(&path).and_then(|b| {
            Image::from_buffer(&b, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD)
                .map_err(|e| warn!("{}: {e}", path.display()))
                .ok()
        });
        if let Some(drawn) = image.as_ref().and_then(|i| image::RgbaImage::from_raw(i.width(), i.height(), i.data.clone()?)).and_then(|i| inspect::drawn_share(&i)) {
            self.drawn.insert(key, drawn);
        }
        let handle = image.map(|i| images.add(i));
        self.pngs.insert(key, handle.clone());
        self.png_order.push_back(key);
        while self.png_order.len() > kept().1 {
            let old = self.png_order.pop_front().unwrap();
            self.pngs.remove(&old);
        }
        handle
    }

    /// Where `key`'s PNG is, or None for a mod index gone.
    fn path(&mut self, (w, k): Key, menu: &Menu) -> Option<PathBuf> {
        match w {
            Who::Disc(c) => Some(self.dir.join(format!("d{c:02}-{k}.png"))),
            Who::Mod(i) => {
                let m = menu.mods.get(i).or_else(|| self.extra.get(i.checked_sub(menu.mods.len())?))?;
                // B259: a mod installed since the start (the Mods page's) can be updated again: never kept; B484: nor a
                // lobby's borrowed one (after the roster), whose index changes with the lobby's line-up
                let stamp = if i < menu.own_mods() { self.stamps.entry(i).or_insert_with(|| stamp(m)).clone() } else { stamp(m) };
                Some(mod_png(&self.dir, k, &stamp))
            }
        }
    }

    /// The index `Who::Mod` gives installed mod `m`: its place in the roster, else in [`Loader::extra`] (added at the end
    /// the first time; B259: with `update`, an updated one's newest files replace its old entry).
    fn extra_index(&mut self, menu: &Menu, m: &Mod, update: bool) -> usize {
        if let Some(i) = menu.mods.iter().position(|o| o.dir == m.dir) {
            return i;
        }
        match self.extra.iter().position(|o| o.dir == m.dir) {
            Some(n) => {
                if update {
                    self.extra[n] = m.clone();
                }
                menu.mods.len() + n
            }
            None => {
                self.extra.push(m.clone());
                menu.mods.len() + self.extra.len() - 1
            }
        }
    }

    /// Mod index `i` (the roster's, else [`Loader::extra`]'s).
    fn mod_at<'a>(&'a self, menu: &'a Menu, i: usize) -> Option<&'a Mod> {
        menu.mods.get(i).or_else(|| self.extra.get(i.checked_sub(menu.mods.len())?))
    }

    /// Drop the least recently used characters over the budget, except `keep`'s.
    fn trim(&mut self, keep: &[Key]) {
        let mut i = 0;
        let most = kept().0;
        while self.models.len() > most && i < self.model_order.len() {
            let k = self.model_order[i];
            if keep.contains(&k) {
                i += 1;
                continue;
            }
            self.model_order.remove(i);
            self.models.remove(&k);
            self.asked.remove(&k);
        }
    }
}

/// Where mod `m`'s costume `k` preview is in cache folder `dir` (`stamp`: [`stamp`]'s).
fn mod_png(dir: &Path, k: usize, stamp: &str) -> PathBuf {
    dir.join(format!("m-{stamp}-{k}.png"))
}

/// The cache folder's name: the disc's boot file and [`RENDER`].
fn cache_name(iso: &str) -> String {
    // the disc's boot name as first read: Rules laying another release over it (its SYSTEM.CNF too) mid-run would
    // send the match's face icons to that release's (empty) folder
    static BOOT: std::sync::Mutex<Option<(String, String)>> = std::sync::Mutex::new(None);
    let mut first = BOOT.lock().unwrap();
    let boot = match first.as_ref().filter(|(i, _)| i == iso) {
        Some((_, b)) => b.clone(),
        None => {
            let b = Iso::open(iso).ok().as_mut().and_then(boot_file).unwrap_or_else(|| "disc".into());
            *first = Some((iso.to_string(), b.clone()));
            b
        }
    };
    drop(first);
    let size = sizes().0;
    if size == BAKE { format!("{boot}-r{RENDER}") } else { format!("{boot}-r{RENDER}-{}", size.y) }
}

/// The cache folder (natively beside settings.txt; in the browser the OPFS names' prefix, B120).
#[cfg(target_arch = "wasm32")]
fn cache_dir(_iso: &str, name: &str) -> PathBuf {
    PathBuf::from(name)
}
#[cfg(not(target_arch = "wasm32"))]
fn cache_dir(iso: &str, name: &str) -> PathBuf {
    super::Settings::path(iso).with_file_name("cache").join("previews").join(name)
}

/// B133: player face icon (INPANE's layout, [`inspect::face_icon`]) for the match panel, from the select preview of
/// mod `m`'s costume `k`, else (B160) disc character `c`'s; None until that's baked (the panel's face is clear till then).
pub(crate) fn face(iso: &str, m: Option<&Mod>, c: usize, k: usize) -> Option<Image> {
    let dir = cache_dir(iso, &cache_name(iso));
    let path = match m {
        Some(m) => mod_png(&dir, k, &stamp(m)),
        None => dir.join(format!("d{c:02}-{k}.png")),
    };
    face_from(&path, 40)
}

/// The players' picks all have their face close-up (the match HUD's, [`face`]) drawn, or one that can't be drawn
/// (gone, failed): a launch waits on it so a quick start shows the baked faces, not clear ones (the baker draws the picks
/// first once the menu is on `Playing`).
pub(super) fn picks_drawn(menu: &Menu, loader: &mut Loader, baker: &Baker) -> bool {
    // a mod rebuilt on disk since its stamp was kept: the match stamps it afresh and would look for a face never drawn
    // (clear all match), so the picks' stamps are taken again and the baker draws the new files under them
    // ponytail: re-hashes the picks' folders every waiting frame (a few files each, ≤ picks_wait)
    for p in 0..menu.players() {
        if let (Who::Mod(i), _) = menu.pick(p)
            && let Some(m) = menu.mods.get(i).filter(|_| i < menu.own_mods())
        {
            loader.stamps.insert(i, stamp(m));
        }
    }
    (0..menu.players()).map(|p| menu.pick(p)).all(|key| {
        baker.failed.contains(&key)
            || loader.path(key, menu).is_none_or(|p| cached(&face_path(&p)))
    })
}

/// Online: every pick in the lobby has its face close-up drawn, or can't be: this machine's Ready waits on it, so a mod
/// downloaded just before the start, or a character Random drew (its card shows ?, so the roster never drew it), has
/// its face in the match HUD.
pub(super) fn lent_drawn(menu: &Menu, loader: &mut Loader, baker: &Baker) -> bool {
    (0..menu.players())
        .map(|p| menu.pick(p))
        .all(|key| baker.failed.contains(&key) || loader.path(key, menu).is_none_or(|p| cached(&face_path(&p))))
}

/// B649: how long a launch waits on [`picks_drawn`] (s): a mod pick's drawing loads its model first, or its store
/// picture comes over the network, so it gets longer than a disc pick's (~0.5 s bake); the match's panel shows a mod's
/// face as soon as it's there, never its donor's.
pub(super) fn picks_wait(menu: &Menu) -> f32 {
    if (0..menu.players()).any(|p| matches!(menu.pick(p).0, Who::Mod(_))) { 8.0 } else { 3.0 }
}

/// B589: the players' picks once the select is left (the confirm, a launch waiting on [`picks_drawn`]), which the baker
/// draws there: a Random draw is made as the player readies and the select moves on at once.
fn picks_past_select(menu: &Menu) -> Vec<Key> {
    match menu.screen {
        Screen::Confirm | Screen::Playing => (0..menu.players()).map(|p| menu.pick(p)).collect(),
        _ => Vec::new(),
    }
}

/// B229: the Mods page's hovered mod without a picture (`want`), whose costume 0 the baker draws on that page as the
/// select would (the same cache: `card` reads it); `baked` counts finished drawings, so the page reads again.
#[derive(Resource, Default)]
pub(super) struct ModCard {
    pub want: Option<Mod>,
    pub baked: u32,
}

/// M17: mod `m`'s select picture (costume 0) as PNG bytes, once the select has baked it.
pub(super) fn card(iso: &str, m: &Mod) -> Option<Vec<u8>> {
    read(&mod_png(&cache_dir(iso, &cache_name(iso)), 0, &stamp(m)))
}

/// B133: the select's face icons (each character's costume 0, as the disc grid shows each character's first face;
/// B160: the disc grid's too; the main screen's pictures' too), read from the face close-ups as they're baked;
/// [`ICON_READS`] new ones a frame so a page turn doesn't stall.
fn icons(menu: Res<Menu>, mut loader: ResMut<Loader>, mut icons: ResMut<super::Icons>, mut images: ResMut<Assets<Image>>, mut failed: Local<HashSet<Who>>, (card, mut baked, mut baker, mut redrawn): (Res<ModCard>, Local<u32>, Option<ResMut<Baker>>, Local<HashSet<Who>>)) {
    // B571: one that didn't read (caught mid-write, or a drawing since replaced it) is tried again after each drawing
    if card.baked != *baked {
        *baked = card.baked;
        failed.clear();
    }
    let page: Vec<Who> = match menu.screen {
        // B368: every column's tiles on view
        Screen::Chars => menu.on_view(),
        // M121: the lobby shows the select's columns
        Screen::Lobby if menu.online() => menu.on_view(),
        // the main screen's pictures' faces (`home::faces`), as the baker draws them
        Screen::Main => super::home::faces(&menu),
        Screen::Mods => super::mods_screen::faces(&menu),
        // F8: the tournament's next match and champion
        Screen::Tournament => super::tour::faces(&menu),
        Screen::Gauntlet => super::gauntlet::faces(&menu),
        Screen::Challenge => super::challenge_screen::faces(&menu),
        // M203: the lobbies' cards' faces
        Screen::Lobbies | Screen::Code => super::online::lobby_faces(&menu),
        // F58: the Daily challenge's computer players
        _ if menu.daily_page_up() => menu.daily_big_picks().into_iter().map(|p| p.0).chain(menu.daily_board_faces()).collect(),
        _ => return,
    };
    let mut reads = 0;
    for w in page {
        if reads == ICON_READS || icons.0.contains_key(&w) || failed.contains(&w) {
            continue;
        }
        let Some(path) = loader.path((w, 0), &menu) else { continue };
        // a baked preview's close-up lands a few frames after it
        if !cached(&face_path(&path)) {
            continue;
        }
        reads += 1;
        match face_from(&path, 64) {
            Some(img) => {
                icons.0.insert(w, images.add(img));
            }
            None => {
                failed.insert(w);
                // B571: a cut or empty file of ours: gone, and drawn again (once a run)
                if let Some(b) = baker.as_mut().filter(|_| redrawn.insert(w)) {
                    warn!("{}: its face doesn't read; drawn again", path.display());
                    forget(&path);
                    loader.pngs.remove(&(w, 0));
                    loader.png_order.retain(|k| *k != (w, 0));
                    b.failed.remove(&(w, 0));
                    b.queue.push((w, 0));
                }
            }
        }
    }
}

/// B1070: the faces the screen up shows in a costume other than the first (the Continue screen's saves' players' picks),
/// baked as the main screen's faces are and read into [`Icons`]' worn faces by [`worn_icons`].
pub(super) fn worn_keys(menu: &Menu) -> Vec<Key> {
    let mut v: Vec<Key> = match menu.screen {
        Screen::Main => menu.save_picks().into_iter().filter(|k| k.1 > 0).collect(),
        _ => Vec::new(),
    };
    let mut seen = HashSet::new();
    v.retain(|k| seen.insert(*k));
    v
}

/// B1070: [`worn_keys`]' faces read from their close-ups as they're baked, [`ICON_READS`] new ones a frame (`icons`
/// reads the plain ones).
fn worn_icons(menu: Res<Menu>, mut loader: ResMut<Loader>, mut icons: ResMut<super::Icons>, mut images: ResMut<Assets<Image>>, mut failed: Local<HashSet<Key>>, card: Res<ModCard>, mut baked: Local<u32>) {
    if card.baked != *baked {
        *baked = card.baked;
        failed.clear();
    }
    let mut reads = 0;
    for k in worn_keys(&menu) {
        if reads == ICON_READS || icons.1.contains_key(&k) || failed.contains(&k) {
            continue;
        }
        let Some(path) = loader.path(k, &menu) else { continue };
        if !cached(&face_path(&path)) {
            continue;
        }
        reads += 1;
        match face_from(&path, 64) {
            Some(img) => {
                icons.1.insert(k, images.add(img));
            }
            None => {
                failed.insert(k);
            }
        }
    }
}

/// Icons read a frame (each a few ms: a PNG decode and a scale).
const ICON_READS: usize = 2;

/// A mod's PNG name stem: its folder's name and a hash of its files (B259: every file's path, size and time, and
/// `mod.json` / `store.json` whole: a store update's zip sha256 is in the latter), so an updated mod is baked again.
// ponytail: sizes and times, not contents; a browser zip import (no times, no store.json) that changes a file to one
// of the same size keeps its old card unless its mod.json changes too. Hash the in-memory bytes if that turns up.
fn stamp(m: &Mod) -> String {
    dir_stamp(&m.dir)
}

pub(super) fn dir_stamp(dir: &Path) -> String {
    use std::hash::{Hash, Hasher};
    fn walk(d: &Path, h: &mut impl Hasher) {
        for p in crate::modfs::read_dir(d) {
            match crate::modfs::size(&p) {
                Some((len, t)) => (p.file_name(), len, t).hash(h),
                None => walk(&p, h),
            }
        }
    }
    // ponytail: SipHash with fixed keys; a Rust update that changes it only bakes the cards once more
    let mut h = std::hash::DefaultHasher::new();
    walk(dir, &mut h);
    for f in ["mod.json", "store.json"] {
        crate::modfs::read(&dir.join(f)).ok().hash(&mut h);
    }
    // B569: store mods' face close-ups cut again, sized on the head
    CUT.hash(&mut h);
    // the folder's name, as its PNGs' names start (`m-<name>-<hash>-<k>.png`)
    let name: String = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default().chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '-' }).collect();
    format!("{name}-{:016x}", h.finish())
}

/// B259: cache file `name` is a mod's drawing (`m-…`, its face close-up too) that none of `stamps` made: an updated or
/// removed mod's old one.
fn stale(name: &str, stamps: &[String]) -> bool {
    name.starts_with("m-") && !stamps.iter().any(|s| name.strip_prefix("m-").and_then(|n| n.strip_prefix(s.as_str())).is_some_and(|r| r.starts_with('-')))
}

/// The disc's boot file (`SCUS_976.10`), from SYSTEM.CNF.
fn boot_file(iso: &mut Iso) -> Option<String> {
    let cnf = iso.read("SYSTEM.CNF").ok()?;
    let line = String::from_utf8_lossy(&cnf).lines().find(|l| l.starts_with("BOOT2"))?.to_string();
    let name = line.rsplit(['\\', ':']).next()?.split(';').next()?.trim().to_string();
    Some(name.replace(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '_', "_"))
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static WORK: std::cell::RefCell<Option<Box<dyn FnMut() -> bool>>> = const { std::cell::RefCell::new(None) };
}

fn start_loader(mut commands: Commands, args: Res<Args>, meshes: Res<Assets<Mesh>>, materials: Res<Assets<StandardMaterial>>, images: Res<Assets<Image>>, binds: Res<Assets<SkinnedMeshInverseBindposes>>) {
    let (ask, asks) = std::sync::mpsc::channel::<(Key, Option<Mod>)>();
    let (send, done) = std::sync::mpsc::channel();
    let providers = (meshes.get_handle_provider(), materials.get_handle_provider(), images.get_handle_provider(), binds.get_handle_provider());
    let path = args.iso.clone();
    // newest ask first: the card just hovered loads before older hovers; a backlog past a few is stale
    let mut queue = Vec::new();
    // one load; false once the menu is gone. `block`: wait for an ask (the worker thread), else return when there's none
    let mut work = move |iso: &mut Iso, block: bool| -> bool {
        queue.extend(asks.try_iter());
        if queue.is_empty() {
            if !block {
                return true;
            }
            match asks.recv() {
                Ok(a) => queue.push(a),
                Err(_) => return false,
            }
        }
        let stale = queue.len().saturating_sub(8);
        for (key, _) in queue.drain(..stale) {
            if send.send((key, Err(String::new()))).is_err() {
                return false;
            }
        }
        let ((who, costume), md) = queue.pop().unwrap();
        let mut load = |costume: usize| {
            let (mut m, mut t, mut i, mut b) = (Staged::new(providers.0.clone()), Staged::new(providers.1.clone()), Staged::new(providers.2.clone()), Staged::new(providers.3.clone()));
            let r = match (who, &md) {
                (Who::Mod(_), Some(md)) => crate::mods::load_with(iso, md, costume, &mut m, &mut t, &mut i, &mut b, Some(&inspect::MOTIONS)).map(|d| (d, md.hand)),
                (Who::Disc(c), _) => character::load_disc_with(iso, c, costume, &mut m, &mut t, &mut i, &mut b, Some(&inspect::MOTIONS)).map(|d| (d, inspect::disc_hand(iso, c))),
                (Who::Mod(_), None) => Err("no mod".into()),
            };
            ((who, costume), r.map(|(d, hand)| (d, hand, m, t, i, b)).map_err(|e| if e.is_empty() { "failed".into() } else { e }))
        };
        let mut out = vec![load(costume)];
        // a mod's costume that fails: its others are tried now and all sent at once, so the select learns which are
        // broken in one go instead of the card stepping through them one load at a time
        if out[0].1.is_err()
            && let Some(md) = md.as_ref().filter(|_| matches!(who, Who::Mod(_)))
        {
            out.extend((0..md.costumes.len()).filter(|&c| c != costume).map(&mut load));
        }
        out.into_iter().all(|r| send.send(r).is_ok())
    };
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(move || {
        let Ok(mut iso) = Iso::open(&path) else { return };
        while work(&mut iso, true) {}
    });
    // no threads in the browser: `receive` runs a load a frame
    #[cfg(target_arch = "wasm32")]
    if let Ok(mut iso) = Iso::open(&path) {
        WORK.with(|w| *w.borrow_mut() = Some(Box::new(move || work(&mut iso, false))));
    }
    let name = cache_name(&args.iso);
    #[cfg(not(target_arch = "wasm32"))]
    let dir = {
        let root = super::Settings::path(&args.iso).with_file_name("cache").join("previews");
        // older drawings' folders go
        for e in std::fs::read_dir(&root).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy() != name.as_str() && e.path().is_dir() {
                let _ = std::fs::remove_dir_all(e.path());
            }
        }
        let dir = cache_dir(&args.iso, &name);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            warn!("{}: {e}", dir.display());
        }
        dir
    };
    // B120: the browser's cards are OPFS files named `<folder>~<file>` (`web.rs`); older drawings' go
    #[cfg(target_arch = "wasm32")]
    let dir = {
        crate::web::cards_keep(&format!("{name}~"));
        cache_dir(&args.iso, &name)
    };
    commands.insert_resource(Loader {
        found: Mutex::new(check_all(&args.iso)),
        bad: Vec::new(),
        ask,
        done: Mutex::new(done),
        asked: HashSet::new(),
        drawn: HashMap::new(),
        models: HashMap::new(),
        model_order: VecDeque::new(),
        pngs: HashMap::new(),
        png_order: VecDeque::new(),
        dir,
        stamps: HashMap::new(),
        extra: Vec::new(),
    });
}

/// Finished loads into the world: characters' assets, and PNGs.
fn receive(mut loader: ResMut<Loader>, mut menu: Option<ResMut<Menu>>, mut assets: (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<Image>>, ResMut<Assets<SkinnedMeshInverseBindposes>>)) {
    let (meshes, materials, images, binds) = &mut assets;
    let loader = &mut *loader;
    #[cfg(target_arch = "wasm32")]
    WORK.with(|w| w.borrow_mut().as_mut().map(|f| f()));
    loader.bad.extend(loader.found.get_mut().unwrap().try_iter());
    if let Some(menu) = menu.as_deref_mut() {
        for path in &loader.bad {
            let hit = menu.mods.iter().enumerate().find_map(|(i, m)| m.costumes.iter().position(|c| path.strip_prefix(&m.dir).is_ok_and(|r| r == Path::new(c))).map(|k| (i, k)));
            if let Some((i, k)) = hit.filter(|h| !menu.broken.contains(h)) {
                broke(menu, i, k);
            }
        }
    }
    for (key, r) in loader.done.get_mut().unwrap().try_iter() {
        let loaded = match r {
            Ok((d, hand, m, t, i, b)) => {
                m.insert(meshes);
                t.insert(materials);
                i.insert(images);
                b.insert(binds);
                Some((Arc::new(d), hand))
            }
            Err(e) if e.is_empty() => {
                loader.asked.remove(&key);
                continue;
            }
            Err(e) => {
                warn!("select preview of {:?} costume {}: {e}", key.0, key.1);
                if let (Who::Mod(i), Some(menu)) = (key.0, menu.as_deref_mut()) {
                    broke(menu, i, key.1);
                }
                None
            }
        };
        loader.models.insert(key, loaded);
        loader.model_order.retain(|k| *k != key);
        loader.model_order.push_back(key);
    }
}

/// [`check_mods`] of the mods folder beside `iso`'s settings on a thread of its own: the broken costumes it finds.
fn check_all(iso: &str) -> Receiver<PathBuf> {
    let (report, found) = std::sync::mpsc::channel();
    // ponytail: native only; the browser's mods still turn broken on their first hover
    #[cfg(not(target_arch = "wasm32"))]
    {
        let settings = super::Settings::path(iso);
        let (root, cache) = (settings.with_file_name("mods"), settings.with_file_name("cache").join("mod_checks.txt"));
        std::thread::spawn(move || check_mods(&root, &cache, &report));
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (iso, report);
    found
}

/// Every mod costume under `root` checked once ([`crate::mods::costume_ok`]) on a thread of its own, the broken ones
/// sent to `report`. Verdicts are kept in `cache` by file size and time, so a later start reads no unchanged file
/// (a phone's mods aren't parsed again each launch).
#[cfg(not(target_arch = "wasm32"))]
fn check_mods(root: &Path, cache: &Path, report: &Sender<PathBuf>) {
    // `v2`: the check's version (v1 refused motion takes, M130), so an older verdict is made again
    let stamp = |p: &Path| std::fs::metadata(p).ok().map(|m| format!("v2 {} {:?}", m.len(), m.modified().ok()));
    // a line: `ok|bad <tab> stamp <tab> path`
    let old: HashMap<String, (String, bool)> = std::fs::read_to_string(cache).unwrap_or_default().lines().filter_map(|l| {
        let mut f = l.splitn(3, '\t');
        let ok = f.next()? == "ok";
        let st = f.next()?.to_string();
        Some((f.next()?.to_string(), (st, ok)))
    }).collect();
    let mut new = String::new();
    for m in crate::mods::list(root) {
        // the mod's own motions fail all its costumes: their file's stamp is part of each costume's
        let moves = m.motions.as_ref().and_then(|f| stamp(&m.dir.join(f))).unwrap_or_default();
        let mut moves_ok = None;
        for (k, c) in m.costumes.iter().enumerate() {
            let path = m.dir.join(c);
            let Some(st) = stamp(&path).map(|s| format!("{s} {moves}")) else { continue };
            let key = path.display().to_string();
            let ok = match old.get(&key) {
                Some((s, ok)) if *s == st => *ok,
                _ => *moves_ok.get_or_insert_with(|| crate::mods::motions_ok(&m)) && crate::mods::costume_ok(&m, k),
            };
            new += &format!("{}\t{st}\t{key}\n", if ok { "ok" } else { "bad" });
            if !ok && report.send(path).is_err() {
                return;
            }
        }
    }
    if let Err(e) = std::fs::create_dir_all(cache.parent().unwrap()).and_then(|_| std::fs::write(cache, new)) {
        warn!("{}: {e}", cache.display());
    }
}

/// M153: no mod's picture is loading or drawing (a reload may swap the roster: they're keyed by roster index).
pub(super) fn mods_idle(loader: &Loader, baker: &Baker) -> bool {
    let modded = |k: &Key| matches!(k.0, Who::Mod(_));
    !loader.asked.iter().any(|k| modded(k) && !loader.models.contains_key(k)) && !baker.job.as_ref().is_some_and(|j| modded(&j.key)) && !baker.fetching
}

/// M153: the roster was swapped in place (`mods_screen/live.rs`): every mod index the loader, the baker and the icons
/// held is dropped (an index may be another mod now), the stamps read again (B259: updated and removed mods' drawings
/// go), the costumes checked again, and the mods' pictures queued as at the start, the ones not drawn yet first: drawn
/// in the background on any screen till they're in.
pub(super) fn reroster(iso: &str, menu: &Menu, loader: &mut Loader, baker: &mut Baker, icons: &mut super::Icons, card: &mut ModCard) {
    let modded = |k: &Key| matches!(k.0, Who::Mod(_));
    loader.asked.retain(|k| !modded(k));
    loader.models.retain(|k, _| !modded(k));
    loader.model_order.retain(|k| !modded(k));
    loader.pngs.retain(|k, _| !modded(k));
    loader.png_order.retain(|k| !modded(k));
    loader.drawn.retain(|k, _| !modded(k));
    loader.extra.clear();
    loader.stamps = drop_stale(&loader.dir, &menu.mods).into_iter().enumerate().collect();
    loader.bad.clear();
    loader.found = Mutex::new(check_all(iso));
    icons.0.retain(|w, _| !matches!(w, Who::Mod(_)));
    // the icons' unreadable faces are tried again
    card.baked += 1;
    baker.failed.retain(|k| !modded(k));
    baker.tried.retain(|k| !modded(k));
    baker.queue.retain(|k| !modded(k));
    let costumes = if cfg!(target_arch = "wasm32") { 1 } else { super::COSTUMES };
    for (i, m) in menu.mods.iter().enumerate().rev().filter(|_| costumes > 1) {
        baker.queue.extend((1..m.costumes.len()).rev().map(|k| (Who::Mod(i), k)));
    }
    baker.queue.extend((0..menu.mods.len()).rev().map(|i| (Who::Mod(i), 0)));
    let new: Vec<Key> = (0..menu.mods.len()).map(|i| (Who::Mod(i), 0)).filter(|&k| loader.path(k, menu).is_some_and(|p| !(cached(&p) && cached(&face_path(&p))))).collect();
    baker.queue.extend(new.iter().rev());
    (baker.hold, baker.reload) = (false, new);
}

/// The baker's next key off its queue, and off a reload's list (drawn, failed or its drawing under way).
fn pop(baker: &mut Baker) {
    if let Some(key) = baker.queue.pop() {
        baker.reload.retain(|k| *k != key);
    }
}

/// M1n: costume `k` of mod `i` failed to load: the select passes it, and a player still picking on it moves to its
/// next costume that hasn't failed.
fn broke(menu: &mut Menu, i: usize, k: usize) {
    menu.broken.insert((i, k));
    let n = menu.mods.get(i).map_or(0, |m| m.costumes.len());
    let next = (1..n).map(|d| (k + d) % n).find(|c| !menu.broken.contains(&(i, *c)));
    for pl in menu.players.iter_mut().filter(|pl| pl.modded && pl.pick == i && pl.costume == k && !pl.ready) {
        pl.costume = next.unwrap_or(k);
    }
    // every costume broken: nobody picking stays on its tile
    (0..menu.players()).for_each(|p| menu.step_off(p));
}

/// Card-frames whose card showed another key or nothing though its PNG was read ([0]), the hovered one ([1]), or
/// nothing with no PNG baked yet ([2]); logged when `HST_STRESS` quits.
static CHECK: [std::sync::atomic::AtomicU32; 3] = [const { std::sync::atomic::AtomicU32::new(0) }; 3];

/// Which way the cards draw (`HST_PREVIEW`).
fn mode() -> &'static str {
    static MODE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| std::env::var("HST_PREVIEW").unwrap_or_default());
    MODE.as_str()
}

#[allow(clippy::too_many_arguments)]
/// A preview camera and its rig's game space (the rig's parent), to despawn.
fn preview_entities(cam: Entity, cams: &Query<&Preview>, parents: &Query<&ChildOf, Without<Slot>>) -> Vec<Entity> {
    let space = cams.get(cam).ok().and_then(|c| parents.get(c.rig).ok()).map(|s| s.parent());
    space.into_iter().chain([cam]).collect()
}

/// B814: the page's quads as the screen draws them (`render.rs`): with its title tab's label and its who's-playing chip,
/// which a page opened from a home tile and the pages after it show, so each 3D card's node takes the draw order its
/// box has on screen (else it lands under the box's fill and the card shows empty).
fn shown_layout(menu: &Menu, text: &super::Text, bind: &Bindings, slide: &super::slide::Slide) -> Vec<super::Quad> {
    let label = slide.label(super::slide::Page::of(menu));
    let chip = menu.page_chip(label);
    super::title_bar::labelled(label, || super::title_bar::chipped(chip, || layout(menu, text, bind, &[], 0.0).0))
}

/// B814: a zoom's frame with the 3D cards still under half their alpha taken out of it (a card doesn't fade: it shows
/// whole once its panel is mostly there), every other quad kept at its place in the draw order.
fn zoomed_cards(frame: &[super::Quad]) -> Vec<super::Quad> {
    frame
        .iter()
        .map(|q| match q.tex {
            Tex::Preview(_) if q.alpha < CARD_SHOWN_ALPHA => super::Quad { tex: Tex::Solid, ..*q },
            _ => *q,
        })
        .collect()
}

/// B814: the alpha a zoom's 3D card shows from (half a card's drawn alpha, 128).
const CARD_SHOWN_ALPHA: f32 = 64.0;

fn sync(
    mut commands: Commands,
    menu: Res<Menu>,
    art: Option<Res<Art>>,
    bind: Res<Bindings>,
    time: Res<Time>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut slots: Query<(&Slot, &ChildOf, &mut ZIndex), Without<Shot>>,
    mut nodes: Query<(&mut Node, &mut ZIndex, &mut UiTransform), With<Shot>>,
    cams: Query<&Preview>,
    parents: Query<&ChildOf, Without<Slot>>,
    mut images: ResMut<Assets<Image>>,
    mut ui: ResMut<Assets<PreviewMaterial>>,
    mut cards: Local<([Option<Shown>; 4], [Option<(Key, f32)>; 4])>,
    mut loader: ResMut<Loader>,
    mut gone: ResMut<Gone>,
    (baker, mut pending, slide, fixed, mut shows, mut fits, mut pictures, mut hidden): (Res<Baker>, ResMut<Pending>, Res<super::slide::Slide>, Res<Time<Fixed>>, Query<&mut Visibility, With<Shot>>, ResMut<Fits>, Query<&mut ImageNode, With<Shot>>, ResMut<Hidden>),
) {
    let Some(art) = art else { return };
    // the cards follow the select's slide in (`slide.rs`; no fade on a 3D card), and wait while the last screen leaves
    let mut quads = match slide.incoming() {
        // B192: and the confirm screen's players
        // B370: and the lobby's seat cards; the Controllers screen's
        Some(_) if matches!(menu.screen, Screen::Chars | Screen::Confirm | Screen::Lobby | Screen::Assign) => shown_layout(&menu, &art.2, &bind, &slide),
        // F22: the Clubhouse main menu's player card
        Some(_) if super::clubhouse::card_shown(&menu) => shown_layout(&menu, &art.2, &bind, &slide),
        // F25: Challenge's and Gauntlet's match cards
        Some(_) if matches!(menu.screen, Screen::Challenge | Screen::Gauntlet) => shown_layout(&menu, &art.2, &bind, &slide),
        // F58: the Daily challenge page's
        Some(_) if menu.daily_page_up() => shown_layout(&menu, &art.2, &bind, &slide),
        // F47: out of a Clubhouse tile, the home's player card rides the home screen out (already moved)
        // B814: only while the home draws its card (the zoom's frame also holds the coming page's cards)
        None if super::clubhouse::card_shown(&menu) => slide.leaving(),
        _ => Vec::new(),
    };
    let leaving = slide.incoming().is_none() && !quads.is_empty();
    let mut dx = slide.incoming().map_or(0.0, |s| s.0);
    // B814: a page a home tile opens: its cards where the zoom draws them, each shown once its panel is half faded in
    if let Some(frame) = slide.zoom_cards().filter(|_| !quads.is_empty() && !leaving) {
        quads = zoomed_cards(frame);
        dx = 0.0;
    }
    quads.iter_mut().for_each(|q| q.dst[0] += dx);
    let mut root = None;
    for (Slot(i), parent, mut z) in &mut slots {
        root = Some(parent.parent());
        if z.0 != *i as i32 {
            z.0 = *i as i32;
        }
    }
    let Some(root) = root else { return };
    let scale = window.single().map_or(1.0, |w| crate::play::widescreen::unit_px(w) * w.scale_factor()) * crate::play::widescreen::menu_scale();
    let (share, vshare) = crate::play::widescreen::window_menu_shares(&window);
    let now = time.elapsed_secs();
    let (shown, since) = &mut *cards;
    for (p, slot) in shown.iter_mut().enumerate() {
        let want = quads.iter().enumerate().find(|(_, q)| q.tex == Tex::Preview(p));
        // F47: the leaving home's card still shows the player card's character
        let key = want.map(|_| if leaving && p == 0 { (menu.card_who().0, 0) } else { card_key(&menu, p) });
        if since[p].map(|s| s.0) != key {
            since[p] = key.map(|k| (k, now));
            pending.0[p] = None;
        }
        let png = match key {
            Some(k) if mode() != "live" => loader.png(k, &menu, &mut images),
            _ => None,
        };
        // M148: a FIT card frames what its picture drew (the whole picture until that's known), letterboxed in its
        // box only where the framing reaches the picture's edge
        let picture = BAKE.x as f32 / BAKE.y as f32;
        let fit = want.filter(|(_, q)| q.src == FIT).map(|(_, q)| {
            let aspect = q.dst[2] * UNIT_W / q.dst[3];
            // not measured yet: every measured character's bounds together (the whole picture before any)
            let drawn = key.and_then(|k| loader.drawn.get(&k).copied())
                .or_else(|| loader.drawn.values().copied().reduce(|a, b| a.union(b)));
            match drawn {
                Some(drawn) => inspect::frame_drawn(drawn, picture, aspect, FIT_MARGIN),
                None => inspect::frame_drawn(Rect::new(0.0, 0.0, 1.0, 1.0), picture, aspect, 0.0),
            }
        });
        let boxed = |[x, y, w, h]: [f32; 4]| match fit {
            Some((_, f)) => [x + f.min.x * w, y + f.min.y * h, f.width() * w, f.height() * h],
            None => [x, y, w, h],
        };
        // its framing still to come: the live model waits hidden for its bake's measure
        let unframed = fit.is_some()
            && key.is_some_and(|k| !loader.drawn.contains_key(&k))
            && since[p].is_some_and(|(_, t)| now - t < UNFRAMED_WAIT);
        fits.0[p] = fit.map(|(part, f)| (part, want.map_or(1.0, |(_, q)| q.dst[2] * f.width() * UNIT_W / (q.dst[3] * f.height()))));
        // a press, or a key not baked yet (nothing to show until the live model), loads the live model straight away;
        // B120: in the browser (a load runs inside a frame, ~30 ms on a phone) a held hover keeps the card
        let held = since[p].is_some_and(|(_, t)| now - t >= SETTLE) && !cfg!(target_arch = "wasm32");
        let settled = (held || pending.0[p].is_some() || png.is_none()) && mode() != "png";
        let modded = |w: Who| match w {
            Who::Mod(i) => menu.mods.get(i),
            Who::Disc(_) => None,
        };
        if let Some(k) = key
            && settled
        {
            loader.want(k, modded(k.0));
        }
        let live = key.filter(|_| settled).and_then(|k| loader.model(k).cloned().flatten());
        // a new key: its live model, else its PNG, else nothing yet; a PNG gives way to the live model once loaded
        let same = slot.as_ref().is_some_and(|s| Some(s.key) == key && want.is_some_and(|(_, q)| s.wh == [q.dst[2], q.dst[3]]));
        let upgrade = live.is_some() && slot.as_ref().is_some_and(|s| s.cam.is_none());
        let place = |node: &mut Node, [x, y, w, h]: [f32; 4], anchor| {
            let (left, width) = crate::play::widescreen::place(x, w, share, anchor);
            node.left = Val::Percent(left);
            let (top, height) = crate::play::widescreen::vplace_in(y, h, vshare, anchor);
            node.top = Val::Percent(top);
            node.width = Val::Percent(width);
            node.height = Val::Percent(height);
        };
        if !same || upgrade {
            // the PNG a live model replaces stays a few frames, the live node hidden until then (B140: shown under the
            // PNG it darkened the PNG's see-through parts, the racket strings)
            let mut cover = None;
            if let Some(s) = slot.take() {
                gone.0.extend(s.cover.map(|c| c.0));
                if let Some(cam) = s.cam {
                    gone.0.extend(preview_entities(cam, &cams, &parents));
                }
                if same && s.cam.is_none() {
                    cover = Some((s.node, COVER, fixed.elapsed_secs()));
                } else {
                    gone.0.push(s.node);
                }
            }
            if let (Some((w, costume)), Some((i, q))) = (key, want) {
                // placed as it spawns (else it draws one frame at the image's own size, top left)
                let mut node = Node { position_type: PositionType::Absolute, ..default() };
                place(&mut node, boxed(q.dst), q.anchor);
                // B140: flipped as it spawns (else its first frame, and the PNG it covers, draws the other hand)
                let flip = UiTransform { scale: Vec2::new(if card_swap(&menu, p) { -1.0 } else { 1.0 }, 1.0), ..default() };
                let node = (node, ZIndex(i as i32), flip);
                if let Some((data, hand)) = live {
                    // a mod poses with its donor's timing and yaws
                    let c = match w {
                        Who::Disc(c) => c,
                        Who::Mod(i) => menu.mods[i].donor,
                    };
                    // B402: its on-screen pixels (a menu unit is narrower than tall), so it draws the shape it shows
                    let [.., bw, bh] = boxed(q.dst);
                    let image = inspect::target(&mut images, (Vec2::new(bw * UNIT_W, bh) * scale).as_uvec2());
                    let cam = inspect::spawn_into(&mut commands, &data, c, hand, 1 + p, image.clone());
                    commands.entity(cam).insert(Card(p));
                    let shown = if cover.is_some() || unframed { Visibility::Hidden } else { Visibility::Inherited };
                    let node = commands.spawn((Shot, node, shown, MaterialNode(ui.add(PreviewMaterial { image })))).id();
                    commands.entity(root).add_child(node);
                    *slot = Some(Shown { key: (w, costume), cam: Some(cam), node, cover, wh: [q.dst[2], q.dst[3]] });
                } else if let Some(png) = png {
                    let node = commands.spawn((Shot, node, ImageNode { image: png, image_mode: NodeImageMode::Stretch, ..default() })).id();
                    commands.entity(root).add_child(node);
                    *slot = Some(Shown { key: (w, costume), cam: None, node, cover: None, wh: [q.dst[2], q.dst[3]] });
                }
            } else if let Some((c, ..)) = cover {
                gone.0.push(c);
            }
        }
        if let Some(Shown { cover: cover @ Some(_), node, .. }) = slot.as_mut() {
            let (c, n, t) = cover.as_mut().unwrap();
            if *n > 0 {
                *n -= 1;
            } else if fixed.elapsed_secs() - *t >= SETTLE_TICKS as f32 / 60.0
                && let Ok(mut v) = shows.get_mut(*node)
            {
                // the live node shows a frame before its cover goes (its first shown frame draws nothing)
                if *v == Visibility::Hidden {
                    *v = Visibility::Inherited;
                } else {
                    gone.0.push(*c);
                    *cover = None;
                }
            }
        }
        if let Some(Shown { cover: None, cam: Some(_), node, .. }) = slot.as_ref()
            && !unframed
            && let Ok(mut v) = shows.get_mut(*node)
            && *v == Visibility::Hidden
        {
            *v = Visibility::Inherited;
        }
        hidden.0[p] = slot.as_ref().is_some_and(|s| s.cam.is_some() && shows.get(s.node).is_ok_and(|v| *v == Visibility::Hidden));
        for e in slot.iter().flat_map(|s| [Some(s.node), s.cover.map(|c| c.0)]).flatten() {
            let Some((i, q)) = want else { break };
            let Ok((mut node, mut z, mut flip)) = nodes.get_mut(e) else { continue };
            place(&mut node, boxed(q.dst), q.anchor);
            z.0 = i as i32;
            // M148: a picture shows its framed part
            if let Ok(mut pic) = pictures.get_mut(e) {
                let rect = fit.and_then(|(part, _)| Some((part, images.get(&pic.image)?.size().as_vec2()))).map(|(part, size)| Rect::from_corners(part.min * size, part.max * size));
                if pic.rect != rect {
                    pic.rect = rect;
                }
            }
            // the hand toggle: the drawing mirrored (the model faces the camera, so its mirror is the picture's)
            let x = if card_swap(&menu, p) { -1.0 } else { 1.0 };
            if flip.scale.x != x {
                flip.scale.x = x;
            }
        }
    }
    // the stress run's check: is a card on screen showing its hovered key (else blank or another character; a key not
    // baked yet counted apart)
    for (p, s) in shown.iter().enumerate() {
        if quads.iter().any(|q| q.tex == Tex::Preview(p)) {
            let key = card_key(&menu, p);
            let i = if s.as_ref().is_some_and(|s| s.key == key) { 1 } else if loader.pngs.get(&key).is_some_and(Option::is_some) { 0 } else { 2 };
            CHECK[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    let keep: Vec<Key> = shown.iter().flatten().map(|s| s.key).chain(since.iter().flatten().map(|s| s.0)).chain(baker.job.as_ref().map(|j| j.key)).collect();
    loader.trim(&keep);
}

/// B934: what seat `p`'s 3D card draws: the pick its face shows (a computer player's COM cursor's while a human roams
/// its grid, `roster::card_face`).
pub(super) fn card_key(menu: &Menu, p: usize) -> Key {
    super::roster::card_face(menu, p).preview_pick(p)
}

/// B934: seat `p`'s 3D card drawn mirrored (the hand its face shows swapped).
pub(super) fn card_swap(menu: &Menu, p: usize) -> bool {
    super::roster::card_face(menu, p).players[p].swap
}

/// The off-screen preview drawing uncached PNGs one at a time: hovered ones first (newest first), then every disc
/// character's costumes, then every mod's (`HST_BAKE=all` quits when done).
#[derive(Resource, Default)]
pub(super) struct Baker {
    queue: Vec<Key>,
    job: Option<Job>,
    /// Keys whose drawing came back empty this run, not tried again.
    failed: HashSet<Key>,
    /// Frames the first job waits (pipelines compiling), then each.
    jobs: u32,
    /// B187: a first drawing has started (the menu's start draws one under its loading screen, so the previews'
    /// pipelines compile there, not on the select's first frame: a 0.7–1.8 s freeze on a 6×-throttled browser).
    warmed: bool,
    /// B335: store mods whose listing's `preview.png` was asked for (once a run), the one on its way, its answer.
    tried: HashSet<Key>,
    fetching: bool,
    got: Arc<Mutex<Option<(Key, PathBuf, Option<Vec<u8>>)>>>,
    /// M153: a mods reload waits to swap its roster in (no new drawing starts), then the new and changed mods' costume 0
    /// it draws in the background on any screen, each off the list once drawn or failed (`mods_screen/live.rs`).
    pub(super) hold: bool,
    reload: Vec<Key>,
}

struct Job {
    key: Key,
    path: PathBuf,
    cam: Entity,
    image: Handle<Image>,
    frames: u32,
    /// The fixed clock at its spawn: the pose and face settle on `FixedUpdate` ticks, which a fast menu frame
    /// outruns (B140: a read-back 4 frames in caught the face before its mouth).
    start: f32,
    /// The read-back's entity, once asked; the result lands in `done`.
    reading: Option<Entity>,
    done: Arc<Mutex<Option<Vec<u8>>>>,
    /// The PNGs being written (true: written): the preview's, then its face close-up's (B160).
    saving: Vec<Task<bool>>,
    /// Drawing the face close-up (B160): the camera retargeted onto [`FACE`] at the preview's head square.
    face: bool,
    /// Every drawing read back; waiting for `saving`.
    drawn: bool,
    /// B187: only drawn for its pipelines (every card was cached): thrown away, not saved.
    warm: bool,
}

impl Job {
    /// Draw `key` (`data`, its rig's `hand`, posed with disc character `c`'s timing) off screen.
    #[allow(clippy::too_many_arguments)]
    fn start(commands: &mut Commands, images: &mut Assets<Image>, key: Key, path: PathBuf, data: &Arc<CharacterData>, c: usize, hand: f32, start: f32, warm: bool) -> Job {
        let image = inspect::target(images, sizes().0);
        images.get_mut(&image).unwrap().texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let cam = inspect::spawn_into(commands, data, c, hand, BAKE_LAYER, image.clone());
        Job { key, path, cam, image, frames: 0, start, reading: None, done: default(), saving: Vec::new(), face: false, drawn: false, warm }
    }
}

/// B259: each of `mods`' stamps now, and every other mod drawing in `dir` goes (an updated mod's old one, a removed
/// mod's).
fn drop_stale(dir: &Path, mods: &[Mod]) -> Vec<String> {
    let stamps: Vec<String> = mods.iter().map(stamp).collect();
    #[cfg(not(target_arch = "wasm32"))]
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if stale(&e.file_name().to_string_lossy(), &stamps) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let pre = format!("{}~", card_name(dir));
        crate::web::cards_drop(|n| n.strip_prefix(pre.as_str()).is_some_and(|n| stale(n, &stamps)));
    }
    stamps
}

fn start_baker(mut commands: Commands, menu: Res<Menu>, mut loader: ResMut<Loader>) {
    let stamps = drop_stale(&loader.dir, &menu.mods);
    loader.stamps.extend(stamps.into_iter().enumerate());
    // every mod's costumes after the disc's (B99: an unbaked one is blank until its live model loads)
    let mut queue = Vec::new();
    // B187: in the browser (a load and a drawing's read-back inside a frame, a hitch on a phone) only the icons'
    // costume 0 in the background; any other costume is drawn when it's hovered
    let costumes = if cfg!(target_arch = "wasm32") { 1 } else { super::COSTUMES };
    for (i, m) in menu.mods.iter().enumerate().rev().filter(|_| costumes > 1) {
        queue.extend((1..m.costumes.len()).rev().map(|k| (Who::Mod(i), k)));
    }
    // costume 0 of every character first (popped last-in first), then each mod's (B133: the custom page's icons)
    for k in (0..costumes).rev() {
        if k == 0 {
            queue.extend((0..menu.mods.len()).rev().map(|i| (Who::Mod(i), 0)));
        }
        queue.extend(GRID.iter().rev().map(|&(c, ..)| (Who::Disc(c), k)));
    }
    commands.insert_resource(Baker { queue, ..default() });
}

#[allow(clippy::too_many_arguments)]
fn bake(
    mut commands: Commands,
    menu: Res<Menu>,
    mut baker: ResMut<Baker>,
    mut loader: ResMut<Loader>,
    mut images: ResMut<Assets<Image>>,
    mut gone: ResMut<Gone>,
    mut exit: MessageWriter<AppExit>,
    mut hovered: Local<Vec<Key>>,
    fixed: Res<Time<Fixed>>,
    cams: Query<&Preview>,
    parents: Query<&ChildOf, Without<Slot>>,
    compiling: Option<Res<crate::mode::Compiling>>,
    rigs: Query<&crate::character::Rig>,
    globals: Query<&GlobalTransform>,
    mut card: ResMut<ModCard>,
    mut loaded: Local<Option<Key>>,
) {
    // B229: on the Mods page only its hovered mod's costume 0 draws
    let asked = card.want.as_ref().filter(|_| menu.screen == Screen::Mods).map(|m| (Who::Mod(loader.extra_index(&menu, m, true)), 0));
    // B571: mods installed since the start (the store's downloads) drawn on the Mods and main pages as they land, so
    // they join the roster with their faces already baked
    let fresh: Vec<Key> = match menu.screen {
        Screen::Mods | Screen::Main => super::mods_screen::unrostered(&menu).into_iter().map(|m| (Who::Mod(loader.extra_index(&menu, m, false)), 0)).collect(),
        _ => Vec::new(),
    };
    // the main screen's faces (`home::faces`): drawn there, first shown first, so they fill in without a select visit
    // the Mods page's shown cards' too (`mods_screen::faces`)
    let home: Vec<Key> = match menu.screen {
        Screen::Main => super::home::faces(&menu),
        Screen::Mods => super::mods_screen::faces(&menu),
        // F8: the tournament's next match and champion
        Screen::Tournament => super::tour::faces(&menu),
        Screen::Gauntlet => super::gauntlet::faces(&menu),
        Screen::Challenge => super::challenge_screen::faces(&menu),
        Screen::Lobbies | Screen::Code => super::online::lobby_faces(&menu),
        _ if menu.daily_page_up() => menu.daily_big_picks().into_iter().map(|p| p.0).chain(menu.daily_board_faces()).collect(),
        _ => Vec::new(),
    }
    .into_iter()
    .map(|w| (w, 0))
    // B1070: the saves' cards' faces in their costumes
    .chain(worn_keys(&menu))
    .collect();
    // B484: in the lobby and on the confirm, every pick (the other side's mods whose looks came here, a Random draw
    // hidden under its ? card): its costume's drawing (its face close-up is the match HUD's), before the match needs it
    let lent: Vec<Key> = match menu.screen {
        Screen::Lobby | Screen::Confirm if menu.online() => (0..menu.players()).map(|p| menu.pick(p)).collect(),
        _ => Vec::new(),
    };
    // B571: the roster's tiles on view (their face icons), so a mod's face is drawn the first time the roster shows it,
    // not after every character before it in the background queue
    let view: Vec<Key> = match menu.screen {
        Screen::Chars => menu.on_view(),
        Screen::Lobby if menu.online() => menu.on_view(),
        _ => Vec::new(),
    }
    .into_iter()
    .rev()
    .map(|w| (w, 0))
    .collect();
    // B589: past the select (the confirm, a launch waiting in `picks_drawn`), the players' picks: a Random draw is made
    // as the player readies and the select moves on at once, so a drawn mod never had its turn there
    let picks = picks_past_select(&menu);
    if !matches!(menu.screen, Screen::Chars | Screen::Assign) && asked.is_none() && home.is_empty() && lent.is_empty() && fresh.is_empty() && view.is_empty() && picks.is_empty() && baker.reload.is_empty() && baker.job.is_none() && baker.warmed {
        return;
    }
    // a hovered card without a PNG jumps the queue (the tiles on view next, then the new installs)
    let now: Vec<Key> = match menu.screen {
        Screen::Chars | Screen::Assign => view.iter().copied().chain((0..menu.players()).map(|p| card_key(&menu, p))).collect(),
        // a launch waits for the picks' faces (`picks_drawn`)
        Screen::Playing => picks.clone(),
        Screen::Main => fresh.iter().rev().chain(home.iter().rev()).copied().collect(),
        Screen::Mods => fresh.iter().rev().chain(home.iter().rev()).copied().chain(asked).collect(),
        Screen::Lobby | Screen::Confirm => view.iter().chain(&lent).chain(&picks).copied().collect(),
        _ => asked.into_iter().collect(),
    };
    for k in &now {
        if !hovered.contains(k) && !baker.failed.contains(k) {
            baker.queue.push(*k);
        }
    }
    *hovered = now;
    // a launch's picks on top: tiles the select left queued above them would hold the baker (it draws nothing else
    // off the select), so the launch gave up waiting and the match had no face for a mod pick
    if menu.screen == Screen::Playing {
        baker.queue.retain(|k| !picks.contains(k));
        let top: Vec<Key> = picks.iter().rev().filter(|k| !baker.failed.contains(k)).copied().collect();
        baker.queue.extend(top);
    }
    let baker = &mut *baker;
    if let Some(job) = &mut baker.job {
        job.frames += 1;
        // B142: a part whose pipeline is still compiling isn't drawn (a mod's first MASK material: Emi's body and
        // hair), and an uncapped menu runs `wait` frames in milliseconds; count from the last compile
        if job.reading.is_none() && compiling.is_some_and(|c| c.busy()) {
            job.frames = 0;
        }
        let wait = if baker.jobs == 0 { 30 } else { 4 };
        let ticked = fixed.elapsed_secs() - job.start >= SETTLE_TICKS as f32 / 60.0;
        let data = job.done.lock().unwrap().take();
        if job.warm && data.is_some() {
            gone.0.extend(preview_entities(job.cam, &cams, &parents));
            gone.0.extend(job.reading.take());
            baker.job = None;
            baker.jobs += 1;
        } else if job.drawn {
            // Z1: the PNG encodes (~20 ms) run on the IO pool; the next job waits for the files
            if job.saving.iter().all(|t| t.is_finished()) {
                let ok: Vec<bool> = job.saving.drain(..).map(bevy::tasks::block_on).collect();
                if ok.first() == Some(&true) {
                    info!("baked {}", job.path.display());
                } else {
                    baker.failed.insert(job.key);
                }
                card.baked += 1;
                baker.job = None;
                baker.jobs += 1;
            }
        } else if let Some(data) = data {
            if let Some(r) = job.reading.take() {
                gone.0.push(r);
            }
            let (bake, face) = sizes();
            let size = if job.face { face } else { bake };
            let rgba = straight(&data, size);
            if !job.face && let Some(drawn) = image::RgbaImage::from_raw(size.x, size.y, rgba.clone()).and_then(|i| inspect::drawn_share(&i)) {
                loader.drawn.insert(job.key, drawn);
            }
            let path = if job.face { face_path(&job.path) } else { job.path.clone() };
            // B176: framed on the rig's head bone
            let head = cams.get(job.cam).ok().and_then(|p| inspect::head_px(p, bake.as_vec2(), &rigs, &globals));
            let square = (!job.face).then(|| image::RgbaImage::from_raw(size.x, size.y, rgba.clone())).flatten().and_then(|i| inspect::face_square(&i, head))
                .map(|sq| if job.key.0 == Who::Disc(0) { inspect::grow_square(sq, ASHLEY_ZOOM, size.x, size.y) } else { sq });
            job.saving.push(IoTaskPool::get().spawn(async move { save(rgba, size, &path) }));
            // B160: the same drawing's head square again at [`FACE`]
            if let (Some(sq), Ok(p)) = (square, cams.get(job.cam)) {
                let crop = inspect::sub_crop(p.crop, bake.as_vec2(), sq.as_rect());
                let image = inspect::target(&mut images, face);
                images.get_mut(&image).unwrap().texture_descriptor.usage |= TextureUsages::COPY_SRC;
                commands.entity(job.cam).insert((
                    Preview { rect: p.rect, crop, n: p.n, rig: p.rig, centre: p.centre },
                    bevy::camera::RenderTarget::Image(bevy::camera::ImageRenderTarget { handle: image.clone(), scale_factor: 1.0 }),
                ));
                (job.image, job.face, job.frames) = (image, true, 0);
            } else {
                gone.0.extend(preview_entities(job.cam, &cams, &parents));
                job.drawn = true;
            }
        } else if job.frames >= wait && ticked && job.reading.is_none() {
            let done = job.done.clone();
            let r = commands
                .spawn(Readback::texture(job.image.clone()))
                .observe(move |ev: On<ReadbackComplete>, mut commands: Commands| {
                    *done.lock().unwrap() = Some(ev.data.clone());
                    commands.entity(ev.entity).try_remove::<Readback>();
                })
                .id();
            job.reading = Some(r);
        }
        return;
    }
    // B335: a store mod's listing picture arrived: its drawing and close-up, else it's drawn as any other
    if baker.fetching {
        let Some((key, path, png)) = baker.got.lock().unwrap().take() else { return };
        baker.fetching = false;
        let head = match key.0 {
            Who::Mod(i) => loader.mod_at(&menu, i).and_then(|m| crate::mods::head_height(m, 0)),
            Who::Disc(_) => None,
        };
        if png.is_some_and(|b| from_store(&b, &path, head)) {
            loader.pngs.remove(&key);
            loader.png_order.retain(|k| *k != key);
            card.baked += 1;
        }
    }
    // M153: a reload waiting to swap its roster in
    if baker.hold {
        return;
    }
    // the next key without a PNG
    while let Some(&key) = baker.queue.last() {
        if menu.screen != Screen::Chars && Some(key) != asked && !home.contains(&key) && !lent.contains(&key) && !fresh.contains(&key) && !view.contains(&key) && !picks.contains(&key) && !baker.reload.contains(&key) && baker.warmed {
            return;
        }
        let path = loader.path(key, &menu);
        // B160: a baked one without its face close-up (a run quit between the two) is drawn again
        let done = |p: &PathBuf| cached(p) && cached(&face_path(p));
        let Some(path) = path.filter(|p| !done(p) && !baker.failed.contains(&key)) else {
            pop(baker);
            continue;
        };
        let m = match key.0 {
            Who::Mod(i) => loader.mod_at(&menu, i).cloned(),
            Who::Disc(_) => None,
        };
        // B335: a store mod's costume 0 is its listing's picture (a phone ran out of memory drawing 40 mods)
        if let Some(m) = m.as_ref().filter(|_| key.1 == 0 && baker.tried.insert(key)) {
            let (got, p) = (baker.got.clone(), path.clone());
            if crate::modstore::installed_preview(&m.dir, &m.id, move |png| *got.lock().unwrap() = Some((key, p, png))) {
                baker.fetching = true;
                return;
            }
        }
        loader.want(key, m.as_ref());
        match loader.model(key).cloned() {
            None => return,
            Some(None) => {
                baker.failed.insert(key);
                pop(baker);
            }
            Some(Some((data, hand))) => {
                // B187: drawn from the frame after its load (in the browser a load runs inside a frame), not on top
                if *loaded != Some(key) {
                    *loaded = Some(key);
                    return;
                }
                pop(baker);
                let c = match key.0 {
                    Who::Disc(c) => c,
                    Who::Mod(i) => loader.mod_at(&menu, i).map_or(0, |m| m.donor),
                };
                baker.job = Some(Job::start(&mut commands, &mut images, key, path, &data, c, hand, fixed.elapsed_secs(), false));
                baker.warmed = true;
                return;
            }
        }
    }
    // B187: every card cached: the first one drawn anyway at the menu's start, for its pipelines
    if !baker.warmed {
        let key = (Who::Disc(GRID[0].0), 0);
        loader.want(key, None);
        match loader.model(key).cloned() {
            None => return,
            Some(None) => baker.warmed = true,
            Some(Some((data, hand))) => {
                baker.job = Some(Job::start(&mut commands, &mut images, key, PathBuf::new(), &data, GRID[0].0, hand, fixed.elapsed_secs(), true));
                baker.warmed = true;
                return;
            }
        }
    }
    if std::env::var("HST_BAKE").is_ok_and(|v| v == "all") {
        info!("baked every preview");
        exit.write(AppExit::Success);
    }
}

/// The baker's read-back (`size`, `Rgba16Float`: GS-encoded colour, alpha −1 where nothing drew, as `inspect.wesl`
/// reads it) as sRGB bytes with straight alpha: what `inspect.wesl` would draw.
fn straight(data: &[u8], size: UVec2) -> Vec<u8> {
    let half = |b: &[u8]| {
        let h = u16::from_le_bytes([b[0], b[1]]);
        let (s, e, m) = ((h >> 15) as u32, ((h >> 10) & 0x1f) as u32, (h & 0x3ff) as u32);
        let f = match e {
            0 => (m as f32) * 2f32.powi(-24),
            31 => f32::INFINITY,
            _ => f32::from_bits((e + 112) << 23 | m << 13),
        };
        if s == 1 { -f } else { f }
    };
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut rgba = Vec::with_capacity((size.x * size.y * 4) as usize);
    for px in data.as_chunks::<8>().0.iter().take((size.x * size.y) as usize) {
        rgba.extend([byte(half(&px[0..])), byte(half(&px[2..])), byte(half(&px[4..])), byte(half(&px[6..]) + 1.0)]);
    }
    rgba
}

/// [`straight`]'s bytes as a PNG at `path`. False if nothing drew.
fn save(rgba: Vec<u8>, size: UVec2, path: &Path) -> bool {
    if !rgba.as_chunks::<4>().0.iter().any(|p| p[3] > 0) {
        warn!("{}: the preview drew nothing", path.display());
        return false;
    }
    // B120: fast deflate (~4× quicker than the default, a bigger file): in the browser the encode runs inside a frame
    let mut png = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new_with_quality(&mut png, image::codecs::png::CompressionType::Fast, image::codecs::png::FilterType::Adaptive);
    let r = image::ImageEncoder::write_image(encoder, &rgba, size.x, size.y, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string());
    match r.and_then(|()| write(path, png).map_err(|e| e.to_string())) {
        Ok(()) => true,
        Err(e) => {
            warn!("{}: {e}", path.display());
            false
        }
    }
}

/// Bumped when how a mod's card or face close-up is made changes, so every mod's is made again.
const CUT: u32 = 1;

/// B569: a drawn head's hair-to-bone height over its rest height ([`crate::mods::head_height`]): the preview's pose bows the
/// head a little. The median over every store mod's second costume, its bone-framed close-up against its rest height
/// (±4% for most; hair spikes and hats off the bone's column make a few up to 25% looser).
const HEAD_BOW: f32 = 0.96;

/// B160: a baked preview's face close-up beside it (`d05-0.png` → `d05-0-face.png`).
fn face_path(preview: &Path) -> PathBuf {
    let stem = preview.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    preview.with_file_name(format!("{stem}-face.png"))
}

/// B335: a store mod's listing picture (`preview.png`, the uploader's baked card) as `path`'s drawing at this
/// device's size and its close-up (the head found by [`inspect::face_square`] without a head bone). B569: sized on
/// the costume's head, `head` m above its head bone at rest ([`crate::mods::head_height`]), as the bone frames a drawn one
/// (a fixed square cut Get a Grip's big heads at the chin).
fn from_store(png: &[u8], path: &Path, head: Option<f32>) -> bool {
    use image::imageops::{self, FilterType};
    let Ok(img) = image::load_from_memory_with_format(png, image::ImageFormat::Png) else { return false };
    let (bake, face) = sizes();
    let img = imageops::resize(&img.into_rgba8(), bake.x, bake.y, FilterType::Triangle);
    let sq = match head {
        Some(m) => inspect::face_square_sized(&img, m * HEAD_BOW * inspect::metre_px(bake.as_vec2())),
        None => inspect::face_square(&img, None),
    };
    let Some(sq) = sq else { return false };
    let head = imageops::resize(&imageops::crop_imm(&img, sq.min.x, sq.min.y, sq.width(), sq.height()).to_image(), face.x, face.y, FilterType::Triangle);
    save(head.into_raw(), face, &face_path(path)) && save(img.into_raw(), bake, path)
}

/// B160: a face icon (`inner` out of 64, [`inspect::face_icon`]) from `preview`'s close-up, else cut from the preview
/// itself; None until baked.
fn face_from(preview: &Path, inner: u32) -> Option<Image> {
    match read(&face_path(preview)) {
        Some(b) => inspect::icon(&b, inner),
        None => inspect::face_icon(&read(preview)?, inner),
    }
}

/// Whether the card cache has `path`: a file natively, an OPFS file in the browser (B120, `web.rs`).
fn cached(path: &Path) -> bool {
    #[cfg(target_arch = "wasm32")]
    return crate::web::card(&card_name(path)).is_some();
    #[cfg(not(target_arch = "wasm32"))]
    path.is_file()
}

fn read(path: &Path) -> Option<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    return crate::web::card(&card_name(path)).map(|b| b.to_vec());
    #[cfg(not(target_arch = "wasm32"))]
    std::fs::read(path).ok()
}

fn write(path: &Path, png: Vec<u8>) -> std::io::Result<()> {
    #[cfg(target_arch = "wasm32")]
    return crate::web::put_card(card_name(path), png);
    // B571: written whole, then named: a run quit mid-write left a cut PNG that counted as baked and never decoded
    #[cfg(not(target_arch = "wasm32"))]
    {
        // the folder again if it was cleared while the game ran
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
        let part = path.with_extension("png.part");
        std::fs::write(&part, png)?;
        std::fs::rename(&part, path)
    }
}

/// B571: drop a cached drawing and its close-up that don't decode, so the baker draws them again.
fn forget(path: &Path) {
    #[cfg(not(target_arch = "wasm32"))]
    for p in [face_path(path), path.to_path_buf()] {
        let _ = std::fs::remove_file(p);
    }
    #[cfg(target_arch = "wasm32")]
    crate::web::cards_drop(|n| n == card_name(path) || n == card_name(&face_path(path)));
}

/// A cache path's OPFS file name (no folders there): `<folder>~<file>`.
#[cfg(target_arch = "wasm32")]
fn card_name(path: &Path) -> String {
    path.to_string_lossy().replace(['/', '\\'], "~")
}

/// Previews to despawn, in `Last`: by then every `Update`/`PostUpdate` system that reacted to a new rig (noise,
/// shade, …) has had its commands applied, so none lands on a despawned entity.
#[derive(Resource, Default)]
struct Gone(Vec<Entity>);

fn despawn(mut commands: Commands, mut gone: ResMut<Gone>) {
    for e in gone.0.drain(..) {
        commands.entity(e).try_despawn();
    }
}

/// A preview's UI node.
#[derive(Component)]
struct Shot;

/// M148: each card's live model drawn with its [`Fits`] framing (the picture's crop, [`inspect::CROP`], otherwise),
/// reactions too.
fn fit_live(fits: Res<Fits>, mut cams: Query<(&mut Preview, &Card)>) {
    for (mut p, Card(i)) in &mut cams {
        let crop = fits.0[*i].map_or(inspect::CROP, |(part, _)| framed(part));
        if p.crop != crop {
            p.crop = crop;
        }
    }
}

/// M148: a card's model while it plays a reaction (an emote, win / loss) slid along x so its hips stay where the
/// pose has them, the fitted frame kept on the figure; back on its spot at the pose. Read from where the hips were
/// drawn last frame (one frame behind the motion: no flicker at 60 a second).
fn follow(cams: Query<&Preview, With<Card>>, mut rigs: Query<(&character::Rig, &Motion, &mut Transform)>, globals: Query<&GlobalTransform>, mut rest: Local<HashMap<Entity, f32>>) {
    // the original's own centring (`inspect`'s, two characters) already holds the hips
    for p in cams.iter().filter(|p| !p.centre) {
        let Ok((rig, m, mut tf)) = rigs.get_mut(p.rig) else { continue };
        let Some(hips) = rig.data.joint("Bip01Pelvis").and_then(|j| globals.get(rig.joints[j]).ok()) else { continue };
        // the hips' x off the model's own (the parent space leaves x alone)
        let off = hips.translation().x - tf.translation.x;
        let x = if m.id == character::POSE {
            rest.insert(p.rig, off);
            0.0
        } else {
            rest.get(&p.rig).map_or(0.0, |r| r - off)
        };
        if tf.translation.x != x {
            tf.translation.x = x;
        }
    }
}

/// M148: the original's frame that `part` (shares) of a card's picture shows.
fn framed(part: Rect) -> Rect {
    let size = BAKE.as_vec2();
    inspect::sub_crop(inspect::CROP, size, Rect::from_corners(part.min * size, part.max * size))
}

/// A preview camera's player.
#[derive(Component)]
pub(super) struct Card(pub(super) usize);

/// Each seated pad's right stick up / down on its own preview (B422: off R2 / L2, the roster's section jumps): a flick
/// past half way, again once the stick has come back. B475: the keyboard has none (its R / F unbound; the emote keys
/// are its hint's only caps).
#[allow(clippy::too_many_arguments)]
pub(super) fn buttons(
    menu: Res<Menu>,
    mut held: Local<HashMap<Entity, i8>>,
    pads: Query<&Gamepad>,
    mut cams: Query<(&mut Preview, &Card)>,
    data: Query<&character::Rig>,
    mut rigs: Query<(&mut Motion, &mut Transform, &mut inspect::UvClock)>,
    mut pending: ResMut<Pending>,
    (args, sound, mut voices): (Res<Args>, Option<Res<Sound>>, ResMut<Voices>),
    (mut commands, time): (Commands, Res<Time>),
) {
    if menu.screen != Screen::Chars {
        return;
    }
    for player in 0..4 {
        let Some(dev) = menu.seats[player] else { continue };
        let flick = match dev {
            Dev::Keys => 0,
            Dev::Pad(e) => {
                let y = pads.get(e).map_or(0.0, |g| g.right_stick().y);
                let now = if y > 0.5 { 1 } else if y < -0.5 { -1 } else { 0 };
                let was = held.insert(e, now).unwrap_or(0);
                if now != was { now } else { 0 }
            }
            Dev::Open => 0,
        };
        // a ready human picking for a computer player poses that computer's card
        let card = menu.driven(dev).unwrap_or(player);
        match flick {
            1 => pending.0[card] = Some(Act::Win),
            -1 => pending.0[card] = Some(Act::Loss),
            _ => {}
        }
    }
    // a card still on its PNG keeps the press until `sync` has loaded and spawned its live model
    for (mut p, Card(player)) in &mut cams {
        let Some(act) = pending.0[*player] else { continue };
        let Ok(rig) = data.get(p.rig) else { continue };
        pending.0[*player] = None;
        // the original drops a press, motion and all, while that screen's R2/L2 voice still sounds
        let busy = |id: u64| id != 0 && sound.as_ref().is_some_and(|s| s.playing(id));
        if busy(voices.playing[*player]) {
            continue;
        }
        let d = rig.data.clone();
        // B945: nor while the card's last reaction (an emote, a win / loss) still plays
        if rigs.get(p.rig).is_ok_and(|(m, ..)| super::plate_emote::reacting(m, &d)) {
            continue;
        }
        inspect::apply(&mut p, act, &mut rigs, &d);
        let Some(s) = &sound else { continue };
        if let Some((bank, mut play)) = voice(act, menu.pick(*player).0, menu.pick(*player).1, &menu.mods, &mut voices.banks, Path::new(&args.iso)) {
            // a mod's take with a line of its own says that one, and its mouth moves with it
            if let Ok((m, ..)) = rigs.get(p.rig) {
                let Some(k) = character::Talk::key(&d, &bank, play.program, m.id, m.sets, play.key) else { continue };
                play.key = k;
            }
            // B594: the same motions as the emotes, so the same one voice per card: a plate emote's line is cut
            let id = s.emote(*player, |s| s.play_centre(&bank, play));
            voices.playing[*player] = id;
            if let Some(talk) = character::Talk::of(&d, &bank, play.program, play.key, id, time.elapsed_secs_f64()) {
                commands.entity(p.rig).insert(talk);
            }
        }
    }
}

/// Each card's last R2/L2 voice (play id), and the banks it came from.
#[derive(Resource, Default)]
pub(super) struct Voices {
    playing: [u64; 4],
    /// Each card's last lock-in line (an index into its [`pick_voice`] list), so the next one differs.
    last_line: [usize; 4],
    /// The lock-in line sounding (play id) and the mixer it's on, cut when the menu ends (the loading screen).
    line: u64,
    sound: Option<Sound>,
    banks: HashMap<String, Option<Arc<SoundBank>>>,
}

impl Drop for Voices {
    fn drop(&mut self) {
        if let Some(s) = &self.sound {
            s.stop(self.line);
        }
    }
}

/// The voice a press on a card plays as its motion starts (B86a), as the original's Data → Items → Characters screen,
/// whose inspect the cards copy: R2 / L2 key 0 / 1 (the happy / upset take; pad bits 0x200 / 0x100) of program 0 of
/// the character's `itgNN_n` bank (bank slot 0x16; `_c` from costume 5 on, the Costumes tab). △ shows the stats, no
/// voice (user 2026-10-12). A mod: R2 / L2 its own `voice/` program 9 / 10 key 0 (the match's voices
/// for the same motions, 0x2e / 0x2f); a take it lacks, or a mod with no voice at all: silent, never its donor's
/// (B181). A costume pack (`costume_of`) is its disc character: that character's costume-0 R2 / L2.
fn voice(act: Act, who: Who, costume: usize, mods: &[Mod], banks: &mut HashMap<String, Option<Arc<SoundBank>>>, iso: &Path) -> Option<(Arc<SoundBank>, sound::Play)> {
    let (c, costume) = match who {
        Who::Disc(c) => (c, costume),
        Who::Mod(i) => {
            let m = mods.get(i).filter(|m| crate::modfs::ready(&m.dir))?;
            let own = banks.entry(format!("mod {} {}", m.dir.join(&m.voice).display(), crate::voices::chosen())).or_insert_with(|| crate::mods::voice(m).map(Arc::new)).clone();
            let program: u8 = match act { Act::Win => 9, Act::Loss => 10, Act::Pose => return None };
            if let Some(own) = own.filter(|o| o.wav.contains_key(&(program as usize))) {
                return Some((own, sound::Play { slot: 0x16, program, key: 0, volume: 0x80, speed: 1.0 }));
            }
            (m.disc_voice()?, 0)
        }
    };
    if act == Act::Pose {
        return None;
    }
    let v = if costume >= 5 { 'c' } else { 'n' };
    let (xb, hd) = (format!("SND/VOICE/MENU/ITG{c:02}_{}.XB0", v.to_ascii_uppercase()), format!("data/sound/VOICE/MENU/itg{c:02}_{v}.hd"));
    let play = sound::Play { slot: 0x16, program: 0, key: (act == Act::Loss) as u8, volume: 0x80, speed: 1.0 };
    let bank = banks.entry(hd.clone()).or_insert_with(|| Iso::open(iso).ok().and_then(|mut iso| SoundBank::load(&mut iso, &xb, &hd)).map(Arc::new)).clone()?;
    Some((bank, play))
}

/// The menu banks holding one line per disc character (key = character): the lock-in lines `MVC_CH0` / `MVC_CH1`,
/// `MVC_CS0`, and the Characters / Costumes tabs' voice samples `MVC_IT0` / `MVC_IT1`.
const LINES: [&str; 5] = ["CH0", "CH1", "CS0", "IT0", "IT1"];

/// A player locking in a character (not Random) says one of its [`pick_voice`] lines at random, never the card's last
/// one twice running (B181: a mod with none is silent, never a donor's voice). One line sounds at a time: each pick
/// cuts the one before.
fn picked(menu: Res<Menu>, mut was: Local<[bool; 4]>, (args, sound, mut voices): (Res<Args>, Option<Res<Sound>>, ResMut<Voices>)) {
    let ready = std::array::from_fn(|p| menu.players[p].ready);
    let Some(s) = &sound else { return *was = ready };
    // not for the Random card: its pick stays a surprise
    // online, the last of this machine's players to lock in goes straight on to the lobby (`online_ready`) the same update
    let picking = |p: usize| menu.screen == Screen::Chars || (menu.screen == Screen::Lobby && menu.mine(p));
    for p in (0..4).filter(|&p| picking(p) && ready[p] && !was[p] && !menu.players[p].random) {
        let who = menu.pick(p).0;
        // the session dice (pinned by a bug recording); menu only, never the sim's RNG
        let roll = crate::bug_record::dice() as usize;
        let mut lines = pick_voice(who, &menu.mods, &mut voices.banks, Path::new(&args.iso));
        if lines.is_empty() {
            continue;
        }
        let n = if lines.len() == 1 { 0 } else { (voices.last_line[p] + 1 + roll % (lines.len() - 1)) % lines.len() };
        let (bank, play) = lines.swap_remove(n);
        voices.last_line[p] = n;
        s.stop(voices.playing[p]);
        s.stop(voices.line);
        voices.line = s.play_centre(&bank, play);
        voices.sound.get_or_insert_with(|| Sound::clone(s));
    }
    *was = ready;
}

/// Every line `who` can say on locking in: a disc character's take in each of [`LINES`]; a mod its own point / set
/// won takes (programs 7 and 9, any key), else its costume pack's disc character's, else none.
fn pick_voice(who: Who, mods: &[Mod], banks: &mut HashMap<String, Option<Arc<SoundBank>>>, iso: &Path) -> Vec<(Arc<SoundBank>, sound::Play)> {
    let c = match who {
        Who::Disc(c) => c,
        Who::Mod(i) => {
            let Some(m) = mods.get(i).filter(|m| crate::modfs::ready(&m.dir)) else { return Vec::new() };
            let own = banks.entry(format!("mod {} {}", m.dir.join(&m.voice).display(), crate::voices::chosen())).or_insert_with(|| crate::mods::voice(m).map(Arc::new)).clone();
            let takes: Vec<_> = own
                .iter()
                .flat_map(|o| [7u8, 9].into_iter().flat_map(move |p| (0..o.wav.get(&(p as usize)).map_or(0, Vec::len)).map(move |k| (o.clone(), sound::Play { slot: 0x16, program: p, key: k as u8, volume: 0x80, speed: 1.0 }))))
                .collect();
            if !takes.is_empty() {
                return takes;
            }
            let Some(c) = m.disc_voice() else { return Vec::new() };
            c
        }
    };
    LINES
        .iter()
        .filter_map(|line| {
            let (xb, hd) = (format!("SND/VOICE/MENU/MVC_{line}.XB0"), format!("data/sound/VOICE/MENU/mvc_{}.hd", line.to_ascii_lowercase()));
            let bank = banks.entry(hd.clone()).or_insert_with(|| Iso::open(iso).ok().and_then(|mut iso| SoundBank::load(&mut iso, &xb, &hd)).map(Arc::new)).clone()?;
            Some((bank, sound::Play { slot: 0x16, program: 0, key: c as u8, volume: 0x80, speed: 1.0 }))
        })
        .collect()
}

/// Each player's R2/L2 pressed on a card not yet showing its live model.
#[derive(Resource, Default)]
pub(super) struct Pending(pub(super) [Option<Act>; 4]);

/// The cards whose live model is loaded but still hidden (under its picture, or waiting for its framing): an emote
/// waits for it to show, else it plays out unseen under its voice.
#[derive(Resource, Default)]
pub(super) struct Hidden(pub(super) [bool; 4]);

/// `HST_SELECT=c,c,c,c`: every player seated on the keyboard, hovering those characters (grid order is not
/// character order: each is looked up); `c/k` on costume `k`; a trailing `!` swaps the hand (B140).
fn hover_all(mut menu: ResMut<Menu>) {
    let Ok(list) = std::env::var("HST_SELECT") else { return };
    for (p, c) in list.split(',').map(str::trim).take(4).enumerate() {
        let (c, swap) = c.strip_suffix('!').map_or((c, false), |c| (c, true));
        menu.players[p].swap = swap;
        let (c, k) = c.split_once('/').unwrap_or((c, "0"));
        menu.players[p].costume = k.parse().unwrap_or(0);
        if let Some(i) = c.strip_prefix('m').and_then(|i| i.parse::<usize>().ok()).filter(|&i| i < menu.mods.len()) {
            menu.players[p].pick = i;
            menu.players[p].modded = true;
            menu.seats[p] = Some(Dev::Keys);
        } else if let Some(cursor) = c.parse::<usize>().ok().and_then(|c| super::GRID.iter().position(|g| g.0 == c)) {
            menu.players[p].cursor = cursor;
            menu.seats[p] = Some(Dev::Keys);
        }
    }
}

/// `HST_STRESS=<seconds>` (with `HST_MENU=chars`): every frame, player 1's keyboard and the other three cards jump
/// to a random character, costume, page or mod, as fast as the select can go, then the app quits (B86's crash hunt).
fn stress(secs: f32) -> impl FnMut(ResMut<Menu>, Res<Time>, MessageWriter<AppExit>, Local<u64>) {
    let mut hold = 0.0;
    move |mut menu, time, mut exit, mut seed| {
        if time.elapsed_secs() > secs {
            let [bad, good, unbaked] = CHECK.each_ref().map(|c| c.load(std::sync::atomic::Ordering::Relaxed));
            info!("stress: {bad} card-frames not showing the hovered key, {good} showing it, {unbaked} waiting for a bake");
            exit.write(AppExit::Success);
            return;
        }
        let mut rnd = |n: usize| {
            // xorshift
            *seed = if *seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { *seed };
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            (*seed % n.max(1) as u64) as usize
        };
        // its own presses never leave the select (nor save settings: their effects are dropped)
        menu.screen = Screen::Chars;
        let m = &mut *menu;
        // now and then the cards hold still long enough for their live models
        if time.elapsed_secs() < hold {
            return;
        }
        if rnd(120) == 0 {
            hold = time.elapsed_secs() + 0.4 + rnd(10) as f32 * 0.1;
            return;
        }
        let press = match rnd(6) {
            0 => super::Press { right: true, ..default() },
            1 => super::Press { down: true, ..default() },
            2 => super::Press { next: true, ..default() },
            3 => super::Press { prev: true, ..default() },
            4 if rnd(20) == 0 => super::Press { page: true, ..default() },
            _ => super::Press { left: true, ..default() },
        };
        m.step(Dev::Keys, press);
        m.screen = Screen::Chars;
        for p in 1..m.players() {
            m.seats[p] = Some(Dev::Keys);
            let pl = &mut m.players[p];
            pl.modded = !m.mods.is_empty() && rnd(2) == 1;
            if pl.modded {
                pl.pick = rnd(m.mods.len());
            } else {
                pl.cursor = rnd(GRID.len());
            }
            let n = if pl.modded { m.mods[pl.pick].costumes.len() } else { super::COSTUMES };
            pl.costume = rnd(n);
        }
    }
}

/// `HST_SHOTS=<dir>`: every frame's window as `<dir>/NNNN.png`, frames 1–299 (with `HST_STRESS` 60–299: after the
/// stress run's first second; B140: alone, a card's PNG → live swap).
fn shots(dir: String, from: u32) -> impl FnMut(Commands, Local<u32>) {
    move |mut commands, mut n| {
        *n += 1;
        if (from..300).contains(&*n) {
            let path = format!("{dir}/{:04}.png", *n);
            commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B814: a page a home tile opened says who's playing on its title band (F53): Challenge's opponent card's live node
    /// takes its box's draw order with that chip drawn, as the screen draws it (laid out without it, the node went
    /// under the box's fill and the card showed empty).
    #[test]
    fn a_card_takes_its_boxs_draw_order_under_the_title_chip() {
        use hst_data::challenge::{Match, Opponent};
        let t = super::super::pointer::tests::text_with_mods(0);
        let foe = Opponent { ai_row: 2, formation: 0, costume: Some(1), handicap: None, weak_row: None };
        let table = vec![Match { id: 0, rank: 0, wins_needed: 2, needs: [None, None], doubles: false, court: None, sets: 1, games: 4, grade: None, handicap: None, reward: None, fixed_camera: false, markers_off: false, opponents: vec![foe] }];
        let mut m = Menu::default();
        m.challenge.progress = Some(crate::play::challenge::Progress::new(&table));
        m.challenge.table = Arc::new(table);
        let mut slide = super::super::slide::Slide::default();
        let tile = super::super::slide::Tile { rect: [20.0, 100.0, 178.0, 68.0], hue: [60.0; 3], name: [32.0, 110.0], size: 22.0, label: "Challenge" };
        slide.flow(super::super::slide::Page::of(&m), Some(tile), Vec::new(), 1.0);
        m.screen = Screen::Challenge;
        slide.flow(super::super::slide::Page::of(&m), None, Vec::new(), 1.0);
        assert!(m.page_chip(slide.label(super::super::slide::Page::of(&m))).is_some(), "the page shows a chip");
        let at = |quads: &[super::super::Quad]| quads.iter().position(|q| q.tex == Tex::Preview(0)).expect("an opponent card");
        let bare = at(&layout(&m, &t, &Bindings::default(), &[], 0.0).0);
        let shown = at(&shown_layout(&m, &t, &Bindings::default(), &slide));
        assert!(shown > bare, "the chip's quads come before the card: {shown} vs {bare}");
    }

    /// A mod's broken costume is reported before anyone hovers it, and its verdict is cached: a second start reads
    /// the cache, not the file (here a file that no longer opens but keeps its size and time stays as cached).
    #[test]
    fn broken_mod_costumes_are_found_up_front_and_cached() {
        let root = std::env::temp_dir().join(format!("hst-check-mods-{}", std::process::id()));
        let (dir, cache) = (root.join("mods/x"), root.join("cache/mod_checks.txt"));
        std::fs::create_dir_all(dir.join("model")).unwrap();
        std::fs::write(dir.join("model/c00.glb"), b"not a glb").unwrap();
        std::fs::write(dir.join("mod.json"), r#"{"standard":1,"id":"x","name":"X","costumes":["model/c00.glb"],"donor":3,"hand":"right","params":{"base":3},"ai_row":3,"face":"morph","voice":"voice/"}"#).unwrap();
        let run = || {
            let (tx, rx) = std::sync::mpsc::channel();
            check_mods(&root.join("mods"), &cache, &tx);
            rx.try_iter().collect::<Vec<_>>()
        };
        assert_eq!(run(), [dir.join("model/c00.glb")]);
        let text = std::fs::read_to_string(&cache).unwrap();
        assert!(text.starts_with("bad\t"), "{text}");
        // forged verdict, same stamp: the cache is believed
        std::fs::write(&cache, text.replacen("bad", "ok", 1)).unwrap();
        assert!(run().is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// B335: a store picture (any size) becomes this device's drawing and a close-up of its head.
    #[test]
    fn a_store_picture_stands_in_for_a_drawing() {
        let mut img = image::RgbaImage::new(200, 250);
        for (x, y, p) in img.enumerate_pixels_mut() {
            if (90..110).contains(&x) && y > 40 {
                *p = image::Rgba([200, 100, 50, 255]);
            }
        }
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let dir = std::env::temp_dir().join(format!("hst-b335-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("m-x-0.png");
        assert!(from_store(&png, &path, None) && !from_store(b"not a png", &dir.join("m-y-0.png"), None));
        let dims = |p: &Path| image::open(p).unwrap().into_rgba8().dimensions();
        assert_eq!(dims(&path), (BAKE.x, BAKE.y));
        assert_eq!(dims(&face_path(&path)), (FACE.x, FACE.y));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// B571: a drawing is written whole (no `.part` left), and one that doesn't read is forgotten with its close-up,
    /// so it's baked again.
    #[test]
    fn a_cut_drawing_is_baked_again() {
        let dir = std::env::temp_dir().join(format!("hst-b571-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("m-x-0.png");
        write(&path, b"whole".to_vec()).unwrap();
        assert!(cached(&path) && !path.with_extension("png.part").exists());
        write(&face_path(&path), b"cut".to_vec()).unwrap();
        assert!(face_from(&path, 64).is_none());
        forget(&path);
        assert!(!cached(&path) && !cached(&face_path(&path)));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// B589: a mod Random drew (made as the player readied, the select left at once) is drawn on the confirm and while
    /// the launch waits, on the costume it drew.
    #[test]
    fn a_random_draw_is_drawn_past_the_select() {
        let mut menu = Menu { screen: Screen::Chars, ..default() };
        menu.mods = vec![Mod {
            dir: PathBuf::from("mods/a"),
            id: "a".into(),
            name: "a".into(),
            source: String::new(),
            costumes: vec!["model/c00.glb".into(), "model/c01.glb".into()],
            donor: 0,
            hand: 1.0,
            base: 0,
            overrides: Vec::new(),
            ai_row: 0,
            texture_face: false,
            no_face: false,
            voice: String::new(),
            motions: None,
            costume_of: None,
            skeleton: None,
            emotes: None, voice_takes: None,
            upscale: true,
            build: Default::default(),
        }];
        assert!(picks_past_select(&menu).is_empty(), "the select draws its own (tiles on view, the picks)");
        (menu.players[1].random, menu.players[1].modded, menu.players[1].pick, menu.players[1].costume) = (true, true, 0, 1);
        for screen in [Screen::Confirm, Screen::Playing] {
            menu.screen = screen;
            assert!(picks_past_select(&menu).contains(&(Who::Mod(0), 1)));
        }
    }

    /// A mod rebuilt on disk after its face was drawn: the launch waits on a drawing under its new stamp (the one the
    /// match looks for), not the kept one, and is done once that's there.
    #[test]
    fn a_rebuilt_pick_is_drawn_again_for_the_match() {
        let dir = std::env::temp_dir().join(format!("hst-rebuilt-{}", std::process::id()));
        let mod_dir = dir.join("a");
        std::fs::create_dir_all(&mod_dir).unwrap();
        std::fs::write(mod_dir.join("mod.json"), "{}").unwrap();
        let mut menu = Menu { screen: Screen::Playing, ..default() };
        menu.mods = vec![Mod {
            dir: mod_dir.clone(),
            id: "a".into(),
            name: "a".into(),
            source: String::new(),
            costumes: vec!["model/c00.glb".into()],
            donor: 0,
            hand: 1.0,
            base: 0,
            overrides: Vec::new(),
            ai_row: 0,
            texture_face: false,
            no_face: false,
            voice: String::new(),
            motions: None,
            costume_of: None,
            skeleton: None,
            emotes: None, voice_takes: None,
            upscale: true,
            build: Default::default(),
        }];
        (menu.players[0].modded, menu.players[0].pick, menu.players[0].costume) = (true, 0, 0);
        let (tx, _) = std::sync::mpsc::channel();
        let (_, rx) = std::sync::mpsc::channel();
        let mut loader = Loader { ask: tx, done: Mutex::new(rx), found: Mutex::new(std::sync::mpsc::channel().1), bad: Vec::new(), asked: default(), drawn: default(), models: default(), model_order: default(), pngs: default(), png_order: default(), dir: dir.clone(), stamps: default(), extra: Vec::new() };
        let old = stamp(&menu.mods[0]);
        loader.stamps.insert(0, old.clone());
        write(&face_path(&mod_png(&dir, 0, &old)), b"old".to_vec()).unwrap();
        // the other player's disc pick is drawn already
        let disc = loader.path(menu.pick(1), &menu).unwrap();
        write(&face_path(&disc), b"disc".to_vec()).unwrap();
        std::fs::write(mod_dir.join("mod.json"), "{\"version\": 2}").unwrap();
        let baker = Baker::default();
        assert!(!picks_drawn(&menu, &mut loader, &baker), "the old stamp's face doesn't count");
        let new = stamp(&menu.mods[0]);
        assert_ne!(old, new);
        assert_eq!(loader.path((Who::Mod(0), 0), &menu), Some(mod_png(&dir, 0, &new)), "the baker draws under the new stamp");
        write(&face_path(&mod_png(&dir, 0, &new)), b"new".to_vec()).unwrap();
        assert!(picks_drawn(&menu, &mut loader, &baker));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// B571: a mod installed since the start gets its own index after the roster (the same one each frame), which the
    /// baker draws on the Mods and main pages; a roster mod keeps its place.
    #[test]
    fn a_new_install_is_drawn_before_it_joins_the_roster() {
        let m = |id: &str| Mod {
            dir: PathBuf::from("mods").join(id),
            id: id.into(),
            name: id.into(),
            source: String::new(),
            costumes: vec!["model/c00.glb".into()],
            donor: 0,
            hand: 1.0,
            base: 0,
            overrides: Vec::new(),
            ai_row: 0,
            texture_face: false,
            no_face: false,
            voice: String::new(),
            motions: None,
            costume_of: None,
            skeleton: None,
            emotes: None, voice_takes: None,
            upscale: true,
            build: Default::default(),
        };
        let mut menu = Menu { screen: Screen::Mods, ..default() };
        menu.mods = vec![m("a")];
        menu.add.set_list(vec![m("a"), m("b")]);
        let (tx, _) = std::sync::mpsc::channel();
        let (_, rx) = std::sync::mpsc::channel();
        let mut loader = Loader { ask: tx, done: Mutex::new(rx), found: Mutex::new(std::sync::mpsc::channel().1), bad: Vec::new(), asked: default(), drawn: default(), models: default(), model_order: default(), pngs: default(), png_order: default(), dir: PathBuf::new(), stamps: default(), extra: Vec::new() };
        let new: Vec<_> = super::super::mods_screen::unrostered(&menu).into_iter().cloned().collect();
        assert_eq!(new.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["b"]);
        assert_eq!((loader.extra_index(&menu, &new[0], false), loader.extra_index(&menu, &new[0], false)), (1, 1));
        assert_eq!(loader.extra_index(&menu, &menu.mods[0].clone(), true), 0);
        assert_eq!(loader.mod_at(&menu, 1).map(|m| m.id.as_str()), Some("b"));
    }

    /// A card's load (B102) has the preview's motions (B460: and the lobby's other two emotes), the same as a full load's, for every disc character.
    #[test]
    fn preview_loads_only_its_motions() {
        let Ok(mut disc) = hst_data::fixture::iso() else { return };
        let (mut m, mut t, mut i, mut b) = (Assets::<Mesh>::default(), Assets::<StandardMaterial>::default(), Assets::<Image>::default(), Assets::<SkinnedMeshInverseBindposes>::default());
        for (c, ..) in GRID {
            let part = character::load_disc_with(&mut disc, c, 0, &mut m, &mut t, &mut i, &mut b, Some(&inspect::MOTIONS)).unwrap();
            let full = character::load_disc(&mut disc, c, 0, &mut m, &mut t, &mut i, &mut b).unwrap();
            let mut ids: Vec<usize> = part.motions.keys().copied().collect();
            ids.sort();
            assert_eq!(ids, [0x2c, 0x2d, 0x2e, 0x2f, character::POSE], "character {c}");
            for id in ids {
                assert_eq!(part.motions[&id].length, full.motions[&id].length, "character {c} motion {id:#x}");
                assert_eq!(part.motions[&id].locals(&part.skeleton, 3.0), full.motions[&id].locals(&full.skeleton, 3.0), "character {c} motion {id:#x}");
            }
            assert_eq!(part.faces.keys().collect::<HashSet<_>>(), full.faces.keys().filter(|k| inspect::MOTIONS.contains(k)).collect(), "character {c} faces");
        }
    }

    /// B259: a mod's stamp follows any file's change, a store update (store.json) and an added file; its old
    /// drawings (and only its) are stale.
    #[test]
    fn updated_mod_gets_a_new_stamp() {
        let dir = Path::new("t_b259/anya");
        let put = |f: &str, b: &[u8]| crate::modfs::add(&dir.join(f), b.to_vec().into());
        put("mod.json", b"{}");
        put("textures/body.png", b"one");
        let a = dir_stamp(dir);
        assert_eq!(a, dir_stamp(dir));
        put("textures/body.png", b"three");
        let b = dir_stamp(dir);
        put("store.json", br#"{"sha256":"1"}"#);
        let c = dir_stamp(dir);
        put("store.json", br#"{"sha256":"2"}"#);
        let d = dir_stamp(dir);
        put("voice/win.ogg", b"x");
        let e = dir_stamp(dir);
        let all = [&a, &b, &c, &d, &e];
        assert!(all.iter().enumerate().all(|(i, x)| x.starts_with("anya-") && all[..i].iter().all(|y| y != x)), "{all:?}");
        let now = [e.clone(), "zed-00".into()];
        assert!(stale(&format!("m-{a}-0.png"), &now) && stale(&format!("m-{d}-1-face.png"), &now));
        assert!(!stale(&format!("m-{e}-0.png"), &now) && !stale(&format!("m-{e}-2-face.png"), &now) && !stale("d05-0.png", &now));
        crate::modfs::remove(Path::new("t_b259"));
    }

    /// R2 / L2 on a disc character and a mod start the matching voice (B86a).
    #[test]
    fn presses_start_voices() {
        let iso = Path::new(hst_data::fixture::ISO_PATH);
        let Ok(mut disc) = hst_data::fixture::iso() else { return };
        let sound = Sound::test(&mut disc);
        let dir = std::env::temp_dir().join(format!("hst-b86a-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("voice")).unwrap();
        // a 0.1 s silent PCM16 mono wav as the mod's R2 voice (program 9); no L2 take, so L2 is silent
        let mut wav = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x22\x56\0\0\x44\xac\0\0\x02\0\x10\0data".to_vec();
        wav.extend((4410u32 * 2).to_le_bytes());
        wav.extend(vec![0u8; 4410 * 2]);
        std::fs::write(dir.join("voice/9_0.wav"), &wav).unwrap();
        let m = |voice: &str| Mod {
            dir: dir.clone(), id: "t".into(), name: "t".into(), source: String::new(), costumes: vec![], donor: 3, hand: 1.0, base: 3,
            overrides: vec![], ai_row: 3, texture_face: false, no_face: false, voice: voice.into(), motions: None, costume_of: None, skeleton: None, emotes: None, voice_takes: None, upscale: true, build: Default::default(),
        };
        let mods = [m("voice/"), m("none/")];
        let mut banks = HashMap::new();
        let mut go = |act, who, costume| {
            let (bank, play) = voice(act, who, costume, &mods, &mut banks, iso).unwrap_or_else(|| panic!("no voice {act:?} {who:?} {costume}"));
            let id = sound.play_centre(&bank, play);
            assert!(sound.playing(id), "{act:?} {who:?} {costume}");
            (Arc::as_ptr(&bank), play.slot, play.program, play.key)
        };
        let (win, s, p, k) = go(Act::Win, Who::Disc(2), 0);
        // B105: R2 the happy take (key 0), L2 the upset one (key 1), as the original's 0x200 / 0x100 handlers
        assert_eq!((s, p, k), (0x16, 0, 0));
        assert_eq!(go(Act::Loss, Who::Disc(2), 0), (win, 0x16, 0, 1));
        assert_ne!(go(Act::Win, Who::Disc(2), 5).0, win, "costume 5 on: the _c bank");
        let tail = |(_, s, p, k)| (s, p, k);
        assert!(voice(Act::Pose, Who::Disc(2), 0, &mods, &mut HashMap::new(), iso).is_none(), "△ is the stats, no voice");
        // the mod: its own R2 take; L2 silent (B181: it lacks that take, never its donor's); no voice → silent
        assert_eq!(tail(go(Act::Win, Who::Mod(0), 7)), (0x16, 9, 0));
        let none = |act, who| voice(act, who, 7, &mods, &mut HashMap::new(), iso).is_none();
        assert!(none(Act::Loss, Who::Mod(0)));
        assert!(none(Act::Pose, Who::Mod(0)));
        assert!(none(Act::Win, Who::Mod(1)) && none(Act::Loss, Who::Mod(1)));
        // a costume pack is its disc character: that character's takes
        let donor = go(Act::Win, Who::Disc(3), 0).0;
        let mods = [Mod { costume_of: Some(3), ..m("none/") }];
        let (bank, play) = voice(Act::Loss, Who::Mod(0), 7, &mods, &mut banks, iso).unwrap();
        assert_eq!((Arc::as_ptr(&bank), play.program, play.key), (donor, 0, 1));
        // locking a character in: its take in each of LINES; a mod its own won takes, a costume pack its disc character's
        for c in 0..14 {
            let lines = pick_voice(Who::Disc(c), &mods, &mut banks, iso);
            assert_eq!(lines.len(), LINES.len());
            for (bank, play) in lines {
                assert_eq!((play.slot, play.program, play.key), (0x16, 0, c as u8));
                assert!(sound.playing(sound.play_centre(&bank, play)), "pick voice of {c}");
            }
        }
        assert!(pick_voice(Who::Mod(0), &mods, &mut banks, iso).iter().all(|l| l.1.key == 3));
        let own = [m("voice/"), m("none/")];
        assert_eq!(pick_voice(Who::Mod(0), &own, &mut banks, iso).iter().map(|l| l.1.program).collect::<Vec<_>>(), [9]);
        assert!(pick_voice(Who::Mod(1), &own, &mut HashMap::new(), iso).is_empty());
        // the menu ending (the loading screen coming in) cuts the lock-in line
        let (bank, play) = pick_voice(Who::Disc(0), &mods, &mut banks, iso).swap_remove(0);
        let line = sound.play_centre(&bank, play);
        drop(Voices { line, sound: Some(sound.clone()), last_line: [0; 4], playing: [0; 4], banks: HashMap::new() });
        assert!(!sound.playing(line));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
