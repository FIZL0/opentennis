//! F130: the touch pad's match art. In a match the face buttons bound to a shot show its art (Topspin, Slice, Lob, and
//! □'s Replay while it asks for one) in the colour of that shot's hit effect, with the word on a shelf at the bottom;
//! Edit Touch Layout previews them. The top row in a match is icon-only frosted pills: Pause bars, Camera camcorder,
//! L1 Cheer (a golden smiling face with sparkles), R1 Taunt (a coral grumpy face with a sweat drop). Menus and the
//! pause keep the plain ✕ ○ □ △ symbols and words. `web/touch.js` draws the same: the same PNGs (`web/touch/`) and
//! the row icons from the same path data (`ROW_SVG` there).

use super::{EditUi, FACE, Glyph, KeyNode, Root, StickNode};
use bevy::prelude::*;
use std::sync::Mutex;

/// The shot words with art, in the order of `shot_png` (`web/touch/<name>.png`, lower case).
pub(super) const SHOTS: [&str; 4] = ["Topspin", "Slice", "Lob", "Replay"];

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

/// Which of the 8 pictures (`pictures`: the 4 shots, then Pause, Camera, Cheer, Taunt) button `k` shows, and the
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
                (_, "Pause") => Some(4),
                (_, "Camera") => Some(5),
                (4, "Emote") => Some(6),
                (5, "Emote") => Some(7),
                _ => None,
            }
        } else {
            None
        }
    });
    (art, words)
}

/// A frosted pill's fill (a row button with its icon), and pressed.
pub(super) const FROST: Color = Color::srgba(0.86, 0.92, 1.0, 0.26);
pub(super) const FROST_ON: Color = Color::srgba(0.92, 0.96, 1.0, 0.5);

/// A button's look with its art (`art`) or without: its border width, how its children sit (the word on the shelf
/// under the shot art, 9 % of the button's `width` up from its bottom, else centred), its padding and fill (`pressed`,
/// `wash` / `on` its plain fills). In px: a percentage padding is the parent's width (the window), not the button's.
pub(super) fn key_look(k: usize, art: Option<usize>, width: f32, pressed: bool, wash: Color, on: Color) -> (UiRect, JustifyContent, UiRect, Color) {
    match art {
        Some(_) if k < FACE => (UiRect::ZERO, JustifyContent::FlexEnd, UiRect::bottom(Val::Px((width * 0.09).round())), if pressed { on } else { Color::NONE }),
        Some(_) => (UiRect::all(Val::Px(2.0)), JustifyContent::Center, UiRect::ZERO, if pressed { FROST_ON } else { FROST }),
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
            for i in 0..4 {
                let h = shot_image(i).map_or_else(Handle::default, |im| images.add(im));
                self.pictures.push(h);
            }
            for i in 0..4 {
                self.pictures.push(images.add(row_image(i)));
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
        Node { height: Val::Percent(86.0), aspect_ratio: Some(1.0), display: Display::None, ..default() }
    };
    b.spawn((Deco::Art(k), node, ImageNode::default()));
}

/// Shot `i`'s art (`SHOTS` order), 192 px square: embedded in the native apps; the browser loads `web/touch/`.
#[cfg(not(target_arch = "wasm32"))]
fn shot_png(i: usize) -> Option<&'static [u8]> {
    const PNG: [&[u8]; 4] = [
        include_bytes!("../../../hst/assets/touch/topspin.png"),
        include_bytes!("../../../hst/assets/touch/slice.png"),
        include_bytes!("../../../hst/assets/touch/lob.png"),
        include_bytes!("../../../hst/assets/touch/replay.png"),
    ];
    PNG.get(i).copied()
}

#[cfg(target_arch = "wasm32")]
fn shot_png(_: usize) -> Option<&'static [u8]> {
    None
}

/// Shot `i`'s art as a texture.
fn shot_image(i: usize) -> Option<Image> {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let rgba = image::load_from_memory(shot_png(i)?).ok()?.to_rgba8();
    let (w, h) = rgba.dimensions();
    Some(Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, rgba.into_raw(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD))
}

/// One shape of a row icon on a 96-unit square: an SVG path (absolute M L H V Q C Z) or a circle, its fill and its
/// stroke (colour, width). `web/touch.js`'s `ROW_SVG` draws the same shapes.
enum Shape {
    Path(&'static str),
    Circle(f32, f32, f32),
}
type Part = (Shape, Option<[u8; 3]>, Option<([u8; 3], f32)>);

const WHITE: [u8; 3] = [255; 3];
const GOLD: [u8; 3] = [0xff, 0xc9, 0x3c];
const GOLD_RIM: [u8; 3] = [0xe8, 0xa2, 0x1e];
const BROWN: [u8; 3] = [0x6b, 0x34, 0x10];
const SPARK: [u8; 3] = [0xff, 0xf6, 0xb0];
const CORAL: [u8; 3] = [0xff, 0x6f, 0x5e];
const CORAL_RIM: [u8; 3] = [0xe0, 0x4b, 0x3c];
const DARK: [u8; 3] = [0x5a, 0x1a, 0x12];
const SWEAT: [u8; 3] = [0x7f, 0xd0, 0xff];

/// The row icons: Pause, Camera, Cheer, Taunt.
fn row_parts(i: usize) -> Vec<Part> {
    use Shape::*;
    match i {
        0 => vec![(Path("M34 22 Q28 22 28 28 V68 Q28 74 34 74 H36 Q42 74 42 68 V28 Q42 22 36 22 Z M60 22 Q54 22 54 28 V68 Q54 74 60 74 H62 Q68 74 68 68 V28 Q68 22 62 22 Z"), Some(WHITE), None)],
        1 => vec![
            (Path("M20 28 Q10 28 10 38 V58 Q10 68 20 68 H52 Q62 68 62 58 V38 Q62 28 52 28 Z"), Some(WHITE), None),
            (Path("M67 42 L85 31 V65 L67 54 Z"), Some(WHITE), Some((WHITE, 6.0))),
        ],
        2 => vec![
            (Circle(48.0, 52.0, 30.0), Some(GOLD), Some((GOLD_RIM, 3.0))),
            (Path("M34 49 Q39 40 44 49 M52 49 Q57 40 62 49"), None, Some((BROWN, 4.0))),
            (Path("M35 58 Q48 77 61 58 Z"), Some(BROWN), Some((BROWN, 2.0))),
            (Path("M14 15 Q14 24 23 24 Q14 24 14 33 Q14 24 5 24 Q14 24 14 15 Z"), Some(SPARK), None),
            (Path("M84 13 Q84 20 91 20 Q84 20 84 27 Q84 20 77 20 Q84 20 84 13 Z"), Some(SPARK), None),
            (Path("M86 57 Q86 62 91 62 Q86 62 86 67 Q86 62 81 62 Q86 62 86 57 Z"), Some(SPARK), None),
        ],
        _ => vec![
            (Circle(44.0, 54.0, 30.0), Some(CORAL), Some((CORAL_RIM, 3.0))),
            (Path("M28 42 L41 47 M60 42 L47 47"), None, Some((DARK, 4.0))),
            (Circle(35.0, 53.0, 3.5), Some(DARK), None),
            (Circle(53.0, 53.0, 3.5), Some(DARK), None),
            (Path("M33 69 Q44 60 55 69"), None, Some((DARK, 4.0))),
            (Path("M80 14 C74 25 71 31 74 36 C77 41 85 41 87 35 C89 30 86 24 80 14 Z"), Some(SWEAT), Some((WHITE, 2.0))),
        ],
    }
}

/// An SVG path's absolute commands (M L H V Q C Z, separated by spaces) as a tiny_skia path.
fn svg_path(d: &str) -> Option<tiny_skia::Path> {
    let mut pb = tiny_skia::PathBuilder::new();
    let mut toks = d.split_whitespace().peekable();
    let (mut x, mut y) = (0.0f32, 0.0f32);
    let mut cmd = 'M';
    let num = |t: &str| t.parse::<f32>().ok();
    while let Some(t) = toks.next() {
        let (c, rest) = match t.chars().next()? {
            c if c.is_ascii_alphabetic() => (c, &t[1..]),
            _ => (cmd, t),
        };
        cmd = c;
        if c == 'Z' {
            pb.close();
            continue;
        }
        // the numbers this command takes: the first may be glued to its letter
        let want = match c {
            'H' | 'V' => 1,
            'M' | 'L' => 2,
            'Q' => 4,
            'C' => 6,
            _ => return None,
        };
        let mut v = Vec::with_capacity(want);
        if !rest.is_empty() {
            v.push(num(rest)?);
        }
        while v.len() < want {
            v.push(num(toks.next()?)?);
        }
        match c {
            'M' => pb.move_to(v[0], v[1]),
            'L' => pb.line_to(v[0], v[1]),
            'H' => pb.line_to(v[0], y),
            'V' => pb.line_to(x, v[0]),
            'Q' => pb.quad_to(v[0], v[1], v[2], v[3]),
            _ => pb.cubic_to(v[0], v[1], v[2], v[3], v[4], v[5]),
        }
        match c {
            'H' => x = v[0],
            'V' => y = v[0],
            _ => (x, y) = (v[want - 2], v[want - 1]),
        }
    }
    pb.finish()
}

/// Row icon `i` (Pause, Camera, Cheer, Taunt) drawn on a clear square.
fn row_pixmap(i: usize) -> tiny_skia::Pixmap {
    const S: u32 = 96;
    let mut p = tiny_skia::Pixmap::new(S, S).expect("size");
    let t = tiny_skia::Transform::identity();
    for (shape, fill, stroke) in row_parts(i) {
        let path = match shape {
            Shape::Path(d) => svg_path(d),
            Shape::Circle(cx, cy, r) => tiny_skia::PathBuilder::from_circle(cx, cy, r),
        }
        .expect("icon path");
        if let Some(c) = fill {
            super::super::menu_art::fill_rgb(&mut p, &path, c, t);
        }
        if let Some((c, w)) = stroke {
            super::super::menu_art::stroke_rgb(&mut p, &path, c, w, t);
        }
    }
    p
}

/// Row icon `i` as a texture.
fn row_image(i: usize) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let p = row_pixmap(i);
    let (w, h) = (p.width(), p.height());
    Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, super::super::menu_art::unpremultiply(p), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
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
        assert_eq!(art, [Some(0), Some(1), Some(3), Some(2), Some(6), Some(7), Some(5), Some(4)]);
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

    #[test]
    fn row_icons_draw() {
        for i in 0..4 {
            let p = row_pixmap(i);
            let inked = p.pixels().iter().filter(|c| c.alpha() > 128).count();
            assert!(inked > 96 * 96 / 8, "icon {i}: {inked} px");
            assert_eq!(p.pixel(0, 95).unwrap().alpha(), 0, "icon {i}: clear corner");
        }
        assert!(svg_path("M0 0 X1").is_none());
    }
}
