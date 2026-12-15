//! F130: the touch pad's match art. In a match the face buttons bound to a shot show its art (Topspin, Slice, Lob, and
//! □'s Replay while it asks for one) in the colour of that shot's hit effect, with the word on a shelf at the bottom;
//! Edit Touch Layout previews them. The top row in a match is icon-only glossy pills (F133a: Pause, Camera, L1 Cheer,
//! R1 Taunt pictures), and the stick is a frosted notched ring with a glossy knob. Menus and the pause keep the plain
//! ✕ ○ □ △ symbols and words. `web/touch.js` draws the same from the same PNGs (`web/touch/`).

use super::{EditUi, FACE, Glyph, KeyNode, Root, StickNode};
use bevy::prelude::*;
use std::sync::Mutex;

/// The shot words with art, in the order of `shot_png` (`web/touch/<name>.png`, lower case), F133c: then a playing
/// instant replay's Skip, Camera and Next (`skip.png`, `replay_camera.png`, `replay_next.png`).
pub(super) const SHOTS: [&str; 7] = ["Topspin", "Slice", "Lob", "Replay", "Skip", "Camera", "Next"];

/// The art PNG is wider than its button: its neon rim sits at 83 / 96 of its half width, so drawn at 115.6 % of the
/// button, 7.8 % past each edge, the rim lands on the button's own circle and the glow feathers outside it.
pub(super) const ART_SCALE: f32 = 115.6;
pub(super) const ART_INSET: f32 = -7.8;

/// What `draw` puts on a button besides its word: the shot art or row icon (`Art`, by `KEYS` index) and a face
/// button's ✕ ○ □ △ symbol (`Sym`), off while the art is on.
#[derive(Component, Clone, Copy)]
pub(super) enum Deco {
    Art(usize),
    Sym(usize),
}

/// F130: in Edit Touch Layout, the face buttons' words as a match would have them (□ as Replay), so the edit
/// previews every shot's art whatever screen it opened over. `relabel` sets them.
static PREVIEW: Mutex<[String; FACE]> = Mutex::new([const { String::new() }; FACE]);

/// Keep the edit preview's words (`play` the face buttons' match words, □ asking for a replay).
pub(super) fn set_preview(play: &[String; 8]) {
    let mut p = PREVIEW.lock().unwrap();
    if p[..] != play[..FACE] {
        *p = std::array::from_fn(|k| play[k].clone());
    }
}

/// Which of the pictures (`pictures`: the `SHOTS`, then the `PILLS` Pause, Camera, Cheer, Taunt) button `k` shows, and the
/// words the buttons say: in a match (`play`) a face button's shot word gets its art and a row button its icon; while
/// editing the face buttons preview their match words and art; else none (the symbols and words).
pub(super) fn pick(play: bool, editing: bool, words: &[String; 8]) -> ([Option<usize>; 8], [String; 8]) {
    let mut words = words.clone();
    if editing {
        let p = PREVIEW.lock().unwrap();
        words[..FACE].clone_from_slice(&p[..]);
    }
    let art = std::array::from_fn(|k| {
        let w = words[k].as_str();
        if k < FACE {
            (play || editing).then(|| SHOTS.iter().position(|s| *s == w)).flatten()
        } else if play && !editing {
            match (k, w) {
                (_, "Pause") => Some(SHOTS.len()),
                (_, "Camera") => Some(SHOTS.len() + 1),
                (4, "Emote") => Some(SHOTS.len() + 2),
                (5, "Emote") => Some(SHOTS.len() + 3),
                _ => None,
            }
        } else {
            None
        }
    });
    (art, words)
}

/// A row button's fill behind its pill while pressed.
pub(super) const FROST_ON: Color = Color::srgba(0.92, 0.96, 1.0, 0.5);

/// A button's look with its art (`art`) or without: its border width, how its children sit (the word on the shelf
/// under the shot art, 9 % of the button's `width` up from its bottom, else centred), its padding and fill (`pressed`,
/// `wash` / `on` its plain fills). In px: a percentage padding is the parent's width (the window), not the button's.
pub(super) fn key_look(k: usize, art: Option<usize>, width: f32, pressed: bool, wash: Color, on: Color) -> (UiRect, JustifyContent, UiRect, Color) {
    match art {
        Some(_) if k < FACE => (UiRect::ZERO, JustifyContent::FlexEnd, UiRect::bottom(Val::Px((width * 0.09).round())), if pressed { on } else { Color::NONE }),
        Some(_) => (UiRect::ZERO, JustifyContent::Center, UiRect::ZERO, if pressed { FROST_ON } else { Color::NONE }),
        None => (UiRect::all(Val::Px(2.0)), JustifyContent::Center, UiRect::ZERO, if pressed { on } else { wash }),
    }
}

/// `draw`'s part for the art: the decorations and the pictures (made on first use).
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Icons<'w, 's> {
    deco: Query<'w, 's, (&'static Deco, &'static mut Node, &'static mut ImageNode), (Without<KeyNode>, Without<Glyph>, Without<StickNode>, Without<EditUi>, Without<Root>)>,
    pictures: Local<'s, Vec<Handle<Image>>>,
}

impl Icons<'_, '_> {
    /// Show each button's art (`art`, from `pick`) or its symbol.
    pub(super) fn show(&mut self, images: &mut Assets<Image>, art: &[Option<usize>; 8]) {
        if self.pictures.is_empty() {
            for png in (0..SHOTS.len()).map(shot_png).chain((0..PILLS.len()).map(pill_png)) {
                let h = png.and_then(png_image).map_or_else(Handle::default, |im| images.add(im));
                self.pictures.push(h);
            }
        }
        for (d, mut n, mut img) in &mut self.deco {
            let (k, on) = match *d {
                Deco::Art(k) => (k, art[k].is_some()),
                Deco::Sym(k) => (k, art[k].is_none()),
            };
            let display = if on { Display::Flex } else { Display::None };
            if n.display != display {
                n.display = display;
            }
            if let (Deco::Art(_), Some(i)) = (d, art[k]) {
                let h = &self.pictures[i];
                if img.image != *h {
                    img.image = h.clone();
                }
            }
        }
    }
}

/// Button `k`'s art node, under its symbol and word: a face button's shot art (absolute, past its edge so the rim
/// sits on its circle), a row button's icon (in its middle).
pub(super) fn spawn_art(b: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, k: usize) {
    let node = if k < FACE {
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(ART_INSET),
            top: Val::Percent(ART_INSET),
            width: Val::Percent(ART_SCALE),
            height: Val::Percent(ART_SCALE),
            display: Display::None,
            ..default()
        }
    } else {
        // the pill keeps its own shape, centred on the button (a little wider than it: the row buttons run 2.2 : 1)
        Node { position_type: PositionType::Absolute, height: Val::Percent(PILL_SCALE), aspect_ratio: Some(PILL_ASPECT), display: Display::None, ..default() }
    };
    b.spawn((Deco::Art(k), node, ImageNode::default()));
}

/// Shot `i`'s art (`SHOTS` order), 192 px square: embedded in the native apps; the browser loads `web/touch/`.
#[cfg(not(target_arch = "wasm32"))]
fn shot_png(i: usize) -> Option<&'static [u8]> {
    const PNG: [&[u8]; SHOTS.len()] = [
        include_bytes!("../../../hst/assets/touch/topspin.png"),
        include_bytes!("../../../hst/assets/touch/slice.png"),
        include_bytes!("../../../hst/assets/touch/lob.png"),
        include_bytes!("../../../hst/assets/touch/replay.png"),
        include_bytes!("../../../hst/assets/touch/skip.png"),
        include_bytes!("../../../hst/assets/touch/replay_camera.png"),
        include_bytes!("../../../hst/assets/touch/replay_next.png"),
    ];
    PNG.get(i).copied()
}

#[cfg(target_arch = "wasm32")]
fn shot_png(_: usize) -> Option<&'static [u8]> {
    None
}

/// A PNG as a texture.
fn png_image(png: &[u8]) -> Option<Image> {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let rgba = image::load_from_memory(png).ok()?.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, rgba.into_raw(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD))
}

/// The top row's glossy pills in a match (Pause, Camera, Cheer, Taunt; `web/touch/pill_<name>.png`), 208 x 96 px
/// frosted glass with a 3 px shadow margin round the pill: drawn at `PILL_SCALE` % of the button's height, the pill's
/// top and bottom land on the button's (its sides about 1 % past, the buttons being a little narrower than the pill).
const PILLS: [&str; 4] = ["pause", "camera", "cheer", "taunt"];
pub(super) const PILL_SCALE: f32 = 106.7;
const PILL_ASPECT: f32 = 208.0 / 96.0;

#[cfg(not(target_arch = "wasm32"))]
fn pill_png(i: usize) -> Option<&'static [u8]> {
    const PNG: [&[u8]; 4] = [
        include_bytes!("../../../hst/assets/touch/pill_pause.png"),
        include_bytes!("../../../hst/assets/touch/pill_camera.png"),
        include_bytes!("../../../hst/assets/touch/pill_cheer.png"),
        include_bytes!("../../../hst/assets/touch/pill_taunt.png"),
    ];
    PNG.get(i).copied()
}

#[cfg(target_arch = "wasm32")]
fn pill_png(_: usize) -> Option<&'static [u8]> {
    None
}

/// The stick's pictures: its frosted base ring with eight notches (256 px) and its glossy knob (128 px), drawn the
/// size of the base's and knob's circles.
#[cfg(not(target_arch = "wasm32"))]
fn stick_png(knob: bool) -> Option<&'static [u8]> {
    Some(if knob { include_bytes!("../../../hst/assets/touch/stick_knob.png") } else { include_bytes!("../../../hst/assets/touch/stick_base.png") })
}

#[cfg(target_arch = "wasm32")]
fn stick_png(_: bool) -> Option<&'static [u8]> {
    None
}

/// The stick's base (`knob` false) or knob picture as a texture.
pub(super) fn stick_image(knob: bool) -> Option<Image> {
    png_image(stick_png(knob)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(w: [&str; 8]) -> [String; 8] {
        w.map(String::from)
    }

    #[test]
    fn shot_art_in_a_match_symbols_on_menus() {
        let play = words(["Topspin", "Slice", "Replay", "Lob", "Emote", "Emote", "Camera", "Pause"]);
        let (art, said) = pick(true, false, &play);
        assert_eq!(art, [Some(0), Some(1), Some(3), Some(2), Some(9), Some(10), Some(8), Some(7)]);
        assert_eq!(said, play);
        // a blank □ and Select (no camera to switch) get nothing
        let (art, _) = pick(true, false, &words(["Topspin", "Slice", "", "Lob", "Emote", "Emote", "", "Pause"]));
        assert_eq!((art[2], art[6]), (None, None));
        // a menu, the pause included, keeps the symbols even if a word matches a shot's
        let menu = words(["Choose", "Back", "Page", "Lob", "Costume", "Costume", "Hand", "Resume"]);
        assert_eq!(pick(false, false, &menu).0, [None; 8]);
    }

    #[test]
    fn edit_previews_every_shot() {
        set_preview(&words(["Topspin", "Slice", "Replay", "Lob", "Emote", "Emote", "", "Pause"]));
        let (art, said) = pick(false, true, &words(["Choose", "Back", "", "", "", "", "", ""]));
        assert_eq!(art, [Some(0), Some(1), Some(3), Some(2), None, None, None, None]);
        assert_eq!(said[..FACE], ["Topspin", "Slice", "Replay", "Lob"]);
    }

    #[test]
    fn shot_art_rim_lands_on_the_button() {
        for (i, name) in SHOTS.iter().enumerate() {
            let im = image::load_from_memory(shot_png(i).unwrap()).unwrap().to_rgba8();
            assert_eq!(im.dimensions(), (192, 192));
            let a = |r: f32| im.get_pixel((96.0 + r) as u32, 96)[3];
            assert_eq!(a(95.0), 0, "{name}: clear corner");
            assert!(a(83.0) > 200, "{name}: the rim at 83 / 96");
            // 115.6 % of the button with the rim at 83 / 96 of its half: the rim on the button's edge
            assert!((ART_SCALE / 100.0 * 83.0 / 96.0 - 1.0).abs() < 0.002);
            assert!((ART_INSET + (ART_SCALE - 100.0) / 2.0).abs() < 1e-4);
        }
    }

    /// F133c: a playing replay's face words get their own art (face buttons only: the row's Camera stays its pill).
    #[test]
    fn replay_buttons_have_art() {
        let w = words(["Next", "Skip", "Replay", "Camera", "Emote", "Emote", "Camera", "Pause"]);
        let (art, _) = pick(true, false, &w);
        assert_eq!(art[..FACE], [Some(6), Some(4), Some(3), Some(5)]);
        assert_eq!(art[6], Some(SHOTS.len() + 1));
        for (i, name) in SHOTS.iter().enumerate().skip(4) {
            assert_eq!(image::load_from_memory(shot_png(i).unwrap()).unwrap().to_rgba8().dimensions(), (192, 192), "{name}");
        }
    }

    #[test]
    fn pills_and_stick_load() {
        for (i, name) in PILLS.iter().enumerate() {
            let im = image::load_from_memory(pill_png(i).unwrap()).unwrap().to_rgba8();
            assert_eq!(im.dimensions(), (208, 96), "{name}");
            // the shadow fades out at the edge; the pill's rim sits 3 px in
            assert!(im.get_pixel(0, 48)[3] < 16 && im.get_pixel(3, 48)[3] > 200 && im.get_pixel(104, 3)[3] > 200, "{name}: shadow margin");
        }
        assert!((PILL_ASPECT * 96.0 - 208.0).abs() < 1e-3);
        // drawn at 106.7 % of the button's height, the pill's rim (3 px in of 96) lands on the button's edge
        assert!((PILL_SCALE / 100.0 * (96.0 - 6.0) / 96.0 - 1.0).abs() < 0.005);
        let (base, knob) = (stick_image(false).unwrap(), stick_image(true).unwrap());
        assert_eq!((base.width(), knob.width()), (256, 128));
    }
}
