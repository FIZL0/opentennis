//! The original's "Now Loading..." screen before a match (B43): the court's picture (`MENU/WALL/SUBnn.XB`, a
//! 640×448 BMP) full screen, the HST logo panel and a white pane from `Loading.tm2` (`MENU/MENU00B.XB0`) sliced
//! nine ways, one hint (`MENU/WALL/WALLnn.XB0` → `L_txtNN.tm2`, 512×256, text and pictures baked in) on the pane, and
//! "Now Loading..." bottom right. Rects are the original's, on its 640×448 screen; the screen is the centred 4:3
//! picture (`widescreen.rs`), the court picture covers the window at 4:3. Shown only while the port loads (`mode.rs`).
//! M117: a court mod's own picture (`mods_court::LOADING`, any size) stands in for its layout court's, covering the
//! window at its own aspect (cropped, never stretched); a mod without one shows the layout court's.
//!
//! Which hint: the original keeps a "seen" bit per hint and game mode in the save (here `hints.txt` beside the disc).
//! Hint 0 (the welcome) comes first; then the mode's first list in order while any of it is unseen; then a random
//! unseen one of its second list; once all are seen, a random one of both. Challenge puts its own hints over that pick:
//! court sizes and teamwork in an unseen doubles match, "don't give up" after a third loss, announcers past rank 5.
//! F121 (ours, not the original's): Fun Time's and Challenge's second lists hold every hint not in their first list,
//! but the Challenge-only overrides (28/29 doubles, 32 announcers, 33 don't give up, 34 Training), so every hint can
//! show; Fun Time keeps 28/29, which its original list had. Training is unchanged.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use hst_data::{iso::Iso, tim2, xb::Archive};

const HINTS: usize = 38;
/// The welcome hint, shown first in every mode.
const WELCOME: usize = 0;
/// Challenge: court sizes in singles and doubles, then doubles teamwork (shown before it).
const COURT_SIZES: usize = 28;
const TEAMWORK: usize = 29;
/// Challenge: choosing announcers, once the rank is past [`ANNOUNCER_RANK`].
const ANNOUNCERS: usize = 32;
const ANNOUNCER_RANK: u8 = 5;
/// Challenge: "don't give up", after the third loss of a match. The caller lowers its third-loss flag when this is the
/// hint shown.
pub const DONT_GIVE_UP: usize = 33;

/// The game mode a loading hint is picked for: each has its own two lists, and its own bit in a hint's seen flags
/// (Fun Time 4; Challenge and Training share 2, so one seen in either counts for both; 1 is "seen in any mode").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code, reason = "Training reaches the loading screen with its own screens")]
pub enum HintMode {
    #[default]
    FunTime,
    /// `doubles`: a doubles match; `third_loss`: the progress's third-loss flag; `rank`: the player's Challenge rank.
    Challenge { doubles: bool, third_loss: bool, rank: u8 },
    Training,
}

impl HintMode {
    /// The first list (shown in order while any of it is unseen), the second (then drawn among its unseen ones), and
    /// the mode's seen bit.
    fn lists(self) -> (&'static [usize], &'static [usize], u8) {
        match self {
            // F121: each second list is every hint not in its first, but the Challenge-only overrides; Fun Time keeps
            // the doubles pair (28, 29) its original list had
            Self::FunTime => (
                &[1, 2, 3, 7],
                &[4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 35, 36, 37],
                4,
            ),
            Self::Challenge { .. } => (
                &[1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 7],
                &[13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 30, 31, 35, 36, 37],
                2,
            ),
            Self::Training => (&[34], &[1, 2, 3, 13, 17, 19, 20, 24], 2),
        }
    }
}

/// B1084: the hints that name a PS2 button or show the controller (the stick and its pad, ✕ / ○ / △ / □ shots and
/// serves, □ replays, START at the umpire select): none of them shows while the touch screen plays.
const BUTTON_HINTS: [usize; 8] = [1, 2, 7, 11, 12, 20, 26, ANNOUNCERS];

/// [`pick_on`] with a controller or the keyboard playing.
#[cfg(test)]
fn pick(mode: HintMode, seen: &mut [u8; HINTS], rand: u32) -> usize {
    pick_on(mode, seen, rand, false)
}

/// Picks a hint for `mode` and marks it seen; `rand` is the original's random number (bits 16..30 taken, mod the list).
/// B1084: `touch`: the touch screen plays, so the hints that name a PS2 button ([`BUTTON_HINTS`]) are left out, as if
/// the mode's lists hadn't them.
fn pick_on(mode: HintMode, seen: &mut [u8; HINTS], rand: u32, touch: bool) -> usize {
    let (first, second, bit) = mode.lists();
    let keep = |l: &[usize]| l.iter().copied().filter(|h| !touch || !BUTTON_HINTS.contains(h)).collect::<Vec<_>>();
    let (first, second) = (keep(first), keep(second));
    let (first, second) = (&first[..], &second[..]);
    let unseen_in = |h: usize| seen[h] & bit == 0;
    let unseen = |l: &[usize]| l.iter().copied().filter(|&h| unseen_in(h)).collect::<Vec<_>>();
    let all: Vec<usize> = first.iter().chain(second).copied().collect();
    let (any, first, second) = (unseen(&all), unseen(first), unseen(second));
    let r = (rand >> 16 & 0x7fff) as usize;
    let mut h = if any.is_empty() {
        all[r % all.len()]
    } else if first.is_empty() {
        second[r % second.len()]
    } else {
        first[0]
    };
    // Challenge's overrides, each replacing the pick before it
    if let HintMode::Challenge { doubles, third_loss, rank } = mode {
        for c in [TEAMWORK, COURT_SIZES] {
            if doubles && unseen_in(c) {
                h = c;
            }
        }
        if third_loss {
            h = DONT_GIVE_UP;
        }
        if rank > ANNOUNCER_RANK && unseen_in(ANNOUNCERS) && !touch {
            h = ANNOUNCERS;
        }
    }
    if unseen_in(WELCOME) {
        h = WELCOME;
    }
    seen[h] |= bit | 1;
    if h == WELCOME {
        seen[WELCOME] |= 7;
    }
    h
}

fn path(iso: &str) -> std::path::PathBuf {
    crate::store::path(iso, "hints.txt")
}

/// The next hint for `mode`, its seen flag saved (`hints.txt`: one hex byte per hint).
fn next_hint(iso: &str, mode: HintMode) -> usize {
    let mut seen = [0u8; HINTS];
    if let Ok(t) = crate::store::read_to_string(path(iso)) {
        for (s, b) in seen.iter_mut().zip(t.trim().as_bytes().chunks(2)) {
            *s = std::str::from_utf8(b).ok().and_then(|b| u8::from_str_radix(b, 16).ok()).unwrap_or(0);
        }
    }
    // the bug recording's dice (front end, not the sim's RNG)
    let rand = crate::bug_record::dice() as u32;
    let h = pick_on(mode, &mut seen, rand, crate::play::legend::touch_now());
    let text: String = seen.iter().map(|b| format!("{b:02x}")).collect();
    if let Err(e) = crate::store::write(path(iso), text) {
        warn!("hints.txt: {e}");
    }
    h
}

fn entry(iso: &mut Iso, archive: &str, name: &str) -> Option<Vec<u8>> {
    let data = iso.read(archive).ok()?;
    let arc = Archive::parse(&data).ok()?;
    let e = arc.entries.iter().find(|e| e.name.to_ascii_lowercase().replace('\\', "/").ends_with(name))?;
    arc.read(e).ok()
}

fn image(rgba: Vec<u8>, w: u32, h: u32) -> Image {
    let size = Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, rgba, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// A menu sheet (alpha authored 0–255, as the INPANE ones), replaced if the texture replacements have it (B670).
fn sheet(images: &mut Assets<Image>, data: &[u8]) -> Option<Handle<Image>> {
    let p = tim2::decode_alpha8(data).ok()?.into_iter().next()?;
    Some(crate::textures::add_tim2(images, image(p.rgba.clone(), p.width, p.height), &p))
}

/// An 8-bit palettised Windows BMP (the court pictures), replaced as [`sheet`].
fn bmp(images: &mut Assets<Image>, data: &[u8]) -> Option<Handle<Image>> {
    let (w, h, rgba) = hst_data::bmp::decode(data)?;
    Some(crate::textures::add_bmp(images, image(rgba, w, h), data))
}

/// M117: a court mod's loading picture (PNG).
fn png(d: &[u8]) -> Option<Image> {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    Image::from_buffer(d, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD).ok()
}

/// M117: a `w × h` picture covering the window at its own aspect, centred and cropped: as wide as the window or as
/// the window's height at that aspect, whichever is more. B629: the whole window, past the HUD's view into a fixed
/// Aspect Ratio's bars and the safe area's strips (`Backdrop`, `widescreen::Bleed`), not just the view.
fn covering(w: f32, h: f32) -> (Node, Backdrop, hst_base::widescreen::Bleed) {
    let aspect = w / h.max(1.0);
    let node = Node { position_type: PositionType::Absolute, ..default() };
    (node, Backdrop(aspect), hst_base::widescreen::Bleed { order: (1 << 21) + 1, on: true })
}

/// B629: the court picture behind the loading screen, at its aspect, kept covering the window (`follow_window`).
#[derive(Component)]
struct Backdrop(f32);

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, follow_window.before(bevy::ui::UiSystems::Layout));
}

/// Keeps each `Backdrop` covering the whole window (its node in percent of the HUD's view, the cover's root).
fn follow_window(window: Query<&Window, With<bevy::window::PrimaryWindow>>, mut q: Query<(&Backdrop, &mut Node)>) {
    let Ok(w) = window.single() else { return };
    let size = Vec2::new(w.width(), w.height());
    for (b, mut node) in &mut q {
        let [l, t, wd, h] = hst_base::widescreen::cover_window(b.0, size);
        hst_base::widescreen::put(&mut node, l, t, wd, h);
    }
}

/// B606: the 640×448 screen, the largest centred 4:3 box in the window: as wide as the window but at most 4/3 of its
/// height, and as tall as 3/4 of its width but at most the window's, so it scales uniformly at any aspect (a box at
/// 100% height and a 4:3 aspect squashed when a portrait window's max width cut it).
fn screen_43() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Vw(100.0),
        max_width: Val::Vh(400.0 / 3.0),
        height: Val::Vw(75.0),
        max_height: Val::Vh(100.0),
        ..default()
    }
}

/// A piece of `Loading.tm2`: source rect, destination rect on the 640×448 screen, alpha.
type Piece = ([f32; 4], [f32; 4], f32);

/// Nine pieces of a frame: `uv` the four u and v cuts (u0 v0 u1 v1 u2 v2 u3 v3), centred at `cx, cy`, `w × h`.
fn nine(uv: [f32; 8], cx: f32, cy: f32, w: f32, h: f32, alpha: f32) -> Vec<Piece> {
    let (u, v) = ([uv[0], uv[2], uv[4], uv[6]], [uv[1], uv[3], uv[5], uv[7]]);
    let x = [cx - w / 2.0, cx - w / 2.0 + u[1] - u[0], cx + w / 2.0 - (u[3] - u[2]), cx + w / 2.0];
    let y = [cy - h / 2.0, cy - h / 2.0 + v[1] - v[0], cy + h / 2.0 - (v[3] - v[2]), cy + h / 2.0];
    let mut out = vec![];
    for j in 0..3 {
        for i in 0..3 {
            out.push(([u[i], v[j], u[i + 1] - u[i], v[j + 1] - v[j]], [x[i], y[j], x[i + 1] - x[i], y[j + 1] - y[j]], alpha));
        }
    }
    out
}

/// The pane and logo panel, back to front: the white pane and its rim (the sheet's own alpha lets the court show
/// through at ~0.4, as in PCSX2), then the logo panel over them.
fn pieces() -> Vec<Piece> {
    let mut p = nine([184.0, 0.0, 200.0, 16.0, 216.0, 32.0, 232.0, 48.0], 320.0, 223.0, 524.0, 302.0, 1.0);
    p.extend(nine([184.0, 48.0, 200.0, 64.0, 216.0, 80.0, 232.0, 96.0], 320.0, 223.0, 516.0, 294.0, 1.0));
    p.extend(nine([0.0, 0.0, 144.0, 104.0, 160.0, 120.0, 184.0, 152.0], 312.0, 200.0, 560.0, 368.0, 1.0));
    p
}

const WORDS: Piece = ([0.0, 152.0, 256.0, 104.0], [416.0, 392.0, 256.0, 104.0], 1.0);
const HINT: [f32; 4] = [64.0, 96.0, 512.0, 256.0];

/// F13: a hint picked ahead by [`choose`], for the next cover.
static CHOSEN: std::sync::Mutex<Option<usize>> = std::sync::Mutex::new(None);

/// F13: the next match's hint picked (and marked seen) now for `mode`; the next cover shows it, whatever mode it is
/// built for. The menu calls it for a Challenge match, whose loading screen is built by the match's own start.
pub fn choose(iso: &str, mode: HintMode) -> usize {
    let h = next_hint(iso, mode);
    *CHOSEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(h);
    h
}

/// What to draw on the loading cover before a match on `court` (the disc's `COURT/nn`); `picture`: a court mod's
/// own loading picture, drawn in place of the court's (M117).
pub fn cover(iso: String, court: usize, picture: Option<std::path::PathBuf>) -> impl FnOnce(&mut World, Entity) + Send + Sync {
    cover_in(iso, court, picture, HintMode::FunTime).1
}

/// [`cover`], its hint picked (and marked seen) now for `mode`; also returns that hint, so a Challenge caller lowers
/// its third-loss flag when it is [`DONT_GIVE_UP`].
pub fn cover_in(iso: String, court: usize, picture: Option<std::path::PathBuf>, mode: HintMode) -> (usize, impl FnOnce(&mut World, Entity) + Send + Sync) {
    let hint = CHOSEN.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_else(|| next_hint(&iso, mode));
    (hint, move |world: &mut World, root: Entity| {
        let Ok(mut disc) = Iso::open(&iso) else { return };
        let wall = entry(&mut disc, &format!("MENU/WALL/WALL{:02}.XB0", hint + 1), &format!("/l_txt{hint:02}.tm2"));
        // a mod picture that won't read or decode falls back to the court's
        let own = picture.and_then(|p| crate::modfs::read(&p).map_err(|e| warn!("{}: {e}", p.display())).ok()).and_then(|d| png(&d));
        let back = own.is_none().then(|| court.checked_sub(1).and_then(|c| entry(&mut disc, &format!("MENU/WALL/SUB{court:02}.XB"), &format!("/l_bg{c:02}.bmp")))).flatten();
        let art = entry(&mut disc, "MENU/MENU00B.XB0", "/loading.tm2");
        let mut images = world.resource_mut::<Assets<Image>>();
        let own = own.map(|i| (covering(i.width() as f32, i.height() as f32), images.add(i)));
        let [wall, back] = [(wall.as_deref(), sheet as fn(&mut Assets<Image>, &[u8]) -> Option<Handle<Image>>), (back.as_deref(), bmp)].map(|(d, f)| {
            let d = d?;
            let h = f(&mut images, d)?;
            crate::asset_use::source(h.id(), d, "loading");
            Some(h)
        });
        let art = art.map(|d| crate::play::menu_art::image(&mut images, &d, "loading"));
        let abs = |[x, y, w, h]: [f32; 4]| Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(x / 6.4),
            top: Val::Percent(y / 4.48),
            width: Val::Percent(w / 6.4),
            height: Val::Percent(h / 4.48),
            ..default()
        };
        world.entity_mut(root).insert(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            overflow: Overflow::clip(),
            ..default()
        });
        world.entity_mut(root).with_children(|p| {
            // the court picture covers the window at 4:3 (B606: cropped top and bottom when wider, sides when taller;
            // stretched, as its 640×448 pixels would otherwise keep their own shape and leave bars)
            if let Some((node, own)) = own {
                p.spawn((ImageNode::new(own), node));
            } else if let Some(back) = back {
                p.spawn((ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(back) }, covering(4.0, 3.0)));
            }
            // the 640×448 screen as a centred 4:3 picture, as the HUD (`widescreen.rs`)
            let screen = screen_43();
            p.spawn(screen).with_children(|s| {
                let Some(art) = art else { return };
                let piece = |s: &mut ChildSpawner, (src, dst, a): Piece| {
                    let img = ImageNode { image: art.clone(), rect: Some(Rect::new(src[0], src[1], src[0] + src[2], src[1] + src[3])), color: Color::WHITE.with_alpha(a), image_mode: NodeImageMode::Stretch, ..default() };
                    s.spawn((img, abs(dst)));
                };
                for x in pieces() {
                    piece(s, x);
                }
                if let Some(wall) = wall {
                    s.spawn((ImageNode::new(wall), abs(HINT)));
                }
                piece(s, WORDS);
            });
        });
    })
}

/// F123: how many loading hints the disc has.
pub const HINT_COUNT: usize = HINTS;

/// F123: hint `hint`'s picture (0-based), read from the disc and replaced as the loading screen's is (the texture
/// pack's upscale where it has one); nothing is marked seen.
pub fn hint_picture(disc: &mut Iso, images: &mut Assets<Image>, hint: usize) -> Option<Handle<Image>> {
    let d = entry(disc, &format!("MENU/WALL/WALL{:02}.XB0", hint + 1), &format!("/l_txt{hint:02}.tm2"))?;
    let h = sheet(images, &d)?;
    crate::asset_use::source(h.id(), &d, "loading");
    Some(h)
}

/// F123: disc court `court`'s loading picture (1-based, as [`cover`]'s), replaced as the loading screen's is.
pub fn court_picture(disc: &mut Iso, images: &mut Assets<Image>, court: usize) -> Option<Handle<Image>> {
    let c = court.checked_sub(1)?;
    let d = entry(disc, &format!("MENU/WALL/SUB{court:02}.XB"), &format!("/l_bg{c:02}.bmp"))?;
    let h = bmp(images, &d)?;
    crate::asset_use::source(h.id(), &d, "loading");
    Some(h)
}

/// F123: the loading screen's pane art (`Loading.tm2`), for [`pane_nodes`].
pub fn pane_art(disc: &mut Iso, images: &mut Assets<Image>) -> Option<Handle<Image>> {
    entry(disc, "MENU/MENU00B.XB0", "/loading.tm2").map(|d| crate::play::menu_art::image(images, &d, "loading"))
}

/// F123: the loading screen's 640×448 screen, the largest centred 4:3 box in the window.
pub fn screen_node() -> Node {
    screen_43()
}

/// F123: a rect on the 640×448 screen as a node of [`screen_node`].
pub fn screen_rect([x, y, w, h]: [f32; 4]) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(x / 6.4),
        top: Val::Percent(y / 4.48),
        width: Val::Percent(w / 6.4),
        height: Val::Percent(h / 4.48),
        ..default()
    }
}

/// F123: the pane and logo panel as the loading screen draws them, back to front, then the hint `wall` on the pane;
/// not "Now Loading...". Children of a [`screen_node`].
pub fn pane_nodes(art: &Handle<Image>, wall: Option<Handle<Image>>) -> Vec<(ImageNode, Node)> {
    let mut out: Vec<_> = pieces()
        .into_iter()
        .map(|(src, dst, a)| {
            let img = ImageNode { image: art.clone(), rect: Some(Rect::new(src[0], src[1], src[0] + src[2], src[1] + src[3])), color: Color::WHITE.with_alpha(a), image_mode: NodeImageMode::Stretch, ..default() };
            (img, screen_rect(dst))
        })
        .collect();
    out.extend(wall.map(|w| (ImageNode::new(w), screen_rect(HINT))));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FT: HintMode = HintMode::FunTime;
    const CH: HintMode = HintMode::Challenge { doubles: false, third_loss: false, rank: 0 };

    /// Seen flags with the welcome already shown.
    fn welcomed() -> [u8; HINTS] {
        let mut seen = [0u8; HINTS];
        seen[WELCOME] = 7;
        seen
    }

    #[test]
    fn hint_order() {
        let mut seen = [0u8; HINTS];
        let (first, second, _) = FT.lists();
        // the welcome, then the first list in order, then the second list's unseen ones at random
        assert_eq!(pick(FT, &mut seen, 0), 0);
        assert_eq!(seen[0], 7);
        assert_eq!([1, 2, 3, 4].map(|_| pick(FT, &mut seen, 0)), first);
        let mut rest: Vec<usize> = (0..second.len()).map(|k| pick(FT, &mut seen, (k as u32 * 7) << 16)).collect();
        rest.sort();
        assert_eq!(rest, second);
        // all seen: any of both lists
        assert_eq!(pick(FT, &mut seen, 5 << 16), second[1]);
        // another mode's welcome bit doesn't count
        let mut other = [0u8; HINTS];
        other[0] = 2 | 1;
        assert_eq!(pick(FT, &mut other, 0), 0);
    }

    /// Challenge and Training: their lists in order, then the second at random, then both; one shared seen bit.
    #[test]
    fn challenge_and_training_lists() {
        for mode in [CH, HintMode::Training] {
            let mut seen = [0u8; HINTS];
            let (first, second, bit) = mode.lists();
            assert_eq!(bit, 2);
            assert_eq!(pick(mode, &mut seen, 0), WELCOME);
            assert_eq!(seen[WELCOME], 7);
            let shown: Vec<usize> = first.iter().map(|_| pick(mode, &mut seen, 0)).collect();
            assert_eq!(shown, first);
            assert!(first.iter().all(|&h| seen[h] == 2 | 1));
            let mut rest: Vec<usize> = (0..second.len()).map(|k| pick(mode, &mut seen, (k as u32 * 7) << 16)).collect();
            rest.sort();
            let mut want = second.to_vec();
            want.sort();
            assert_eq!(rest, want);
            let all: Vec<usize> = first.iter().chain(second).copied().collect();
            assert_eq!(pick(mode, &mut seen, 3 << 16), all[3 % all.len()]);
        }
        let (first, second, _) = CH.lists();
        assert_eq!(first, [1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 7]);
        assert_eq!(second, [13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 30, 31, 35, 36, 37]);
        // a hint seen in Training counts as seen in Challenge, not in Fun Time
        let mut seen = welcomed();
        assert_eq!(pick(HintMode::Training, &mut seen, 0), 34);
        assert_eq!(pick(HintMode::Training, &mut seen, 0), 1);
        assert_eq!(pick(CH, &mut seen, 0), 2);
        assert_eq!(pick(FT, &mut seen, 0), 1);
    }

    /// Override 1: a doubles match shows court sizes, then teamwork, before the list's pick.
    #[test]
    fn challenge_doubles() {
        let doubles = HintMode::Challenge { doubles: true, third_loss: false, rank: 0 };
        let mut seen = welcomed();
        assert_eq!(pick(doubles, &mut seen, 0), COURT_SIZES);
        assert_eq!(pick(doubles, &mut seen, 0), TEAMWORK);
        assert_eq!(pick(doubles, &mut seen, 0), 1);
        // singles: neither
        let mut seen = welcomed();
        assert_eq!(pick(CH, &mut seen, 0), 1);
        // seen in Fun Time only: still unseen here
        let mut seen = welcomed();
        seen[COURT_SIZES] = 4 | 1;
        seen[TEAMWORK] = 4 | 1;
        assert_eq!(pick(doubles, &mut seen, 0), COURT_SIZES);
    }

    /// Override 2: the third-loss flag shows "don't give up", over the doubles hints, seen or not.
    #[test]
    fn challenge_third_loss() {
        let lost = HintMode::Challenge { doubles: true, third_loss: true, rank: 0 };
        let mut seen = welcomed();
        assert_eq!(pick(lost, &mut seen, 0), DONT_GIVE_UP);
        assert_eq!(seen[DONT_GIVE_UP], 2 | 1);
        assert_eq!(pick(lost, &mut seen, 0), DONT_GIVE_UP);
        // shown, so the caller lowered the flag: back to the doubles hints
        let lowered = HintMode::Challenge { doubles: true, third_loss: false, rank: 0 };
        assert_eq!(pick(lowered, &mut seen, 0), COURT_SIZES);
        // the welcome still comes first, and isn't 33: the flag stays raised for the next match
        let mut seen = [0u8; HINTS];
        assert_ne!(pick(lost, &mut seen, 0), DONT_GIVE_UP);
        assert_eq!(pick(lost, &mut seen, 0), DONT_GIVE_UP);
    }

    /// Override 3: past rank 5, announcers once, over the third loss and doubles.
    #[test]
    fn challenge_announcers() {
        let top = HintMode::Challenge { doubles: true, third_loss: true, rank: ANNOUNCER_RANK + 1 };
        let mut seen = welcomed();
        assert_eq!(pick(top, &mut seen, 0), ANNOUNCERS);
        assert_eq!(pick(top, &mut seen, 0), DONT_GIVE_UP);
        let rank5 = HintMode::Challenge { doubles: false, third_loss: false, rank: ANNOUNCER_RANK };
        let mut seen = welcomed();
        assert_eq!(pick(rank5, &mut seen, 0), 1);
        // the welcome still comes first
        let mut seen = [0u8; HINTS];
        assert_eq!(pick(top, &mut seen, 0), WELCOME);
    }

    /// F121: every hint but the Challenge-only overrides is reachable in Fun Time; Challenge reaches all but those.
    #[test]
    fn every_hint_reachable() {
        let overrides = [COURT_SIZES, TEAMWORK, ANNOUNCERS, DONT_GIVE_UP, 34];
        let reach = |mode: HintMode| {
            let mut seen = [0u8; HINTS];
            let mut shown = std::collections::BTreeSet::new();
            for k in 0..2000u32 {
                shown.insert(pick(mode, &mut seen, k.wrapping_mul(2_654_435_761)));
            }
            shown
        };
        let ft = reach(FT);
        for h in (1..HINTS).filter(|h| !overrides.contains(h)) {
            assert!(ft.contains(&h), "hint {h} never shows in Fun Time");
        }
        let ch = reach(CH);
        for h in 0..HINTS {
            assert_eq!(ch.contains(&h), !overrides.contains(&h), "hint {h} in Challenge");
        }
        // Fun Time's second list: all not in its first, but the overrides other than its own doubles pair
        let (first, second, _) = FT.lists();
        let want: Vec<usize> =
            (1..HINTS).filter(|h| !first.contains(h) && ![ANNOUNCERS, DONT_GIVE_UP, 34].contains(h)).collect();
        assert_eq!(second, want);
    }

    /// B1084: played by touch, no hint that names a PS2 button shows, in any mode, seen or not (Challenge's announcer
    /// hint neither, past its rank); with a controller they all still can.
    #[test]
    fn no_button_hints_on_touch() {
        let top = HintMode::Challenge { doubles: true, third_loss: false, rank: 9 };
        for mode in [FT, CH, HintMode::Training, top] {
            let mut seen = [0u8; HINTS];
            for k in 0..400u32 {
                let h = pick_on(mode, &mut seen, k.wrapping_mul(2_654_435_761), true);
                assert!(!BUTTON_HINTS.contains(&h), "hint {h} on touch in {mode:?}");
            }
        }
        let mut seen = welcomed();
        assert_eq!(pick_on(FT, &mut seen, 0, false), 1, "the stick's hint first with a controller");
        let mut seen = welcomed();
        assert_eq!(pick_on(FT, &mut seen, 0, true), 3, "on touch Fun Time's first list starts at the timing icons");
        let mut seen = welcomed();
        assert_eq!(pick_on(top, &mut seen, 0, true), COURT_SIZES, "no announcer hint on touch");
    }
}
