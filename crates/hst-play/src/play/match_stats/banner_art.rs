//! F39: the result banners drawn at the screen's own resolution in Lilita One (OFL, `crates/hst/assets/fonts/`): the
//! end screen's "Game, Set, Match!" ([`super::board`]) and the ceremony's result row ([`super::ceremony`]: Domination,
//! Annihilation, Victory, Defeat, Narrow Win, Narrow Loss). Each word is fitted to the box its ink fills on the disc's
//! picture (same width, letter height and gaps between words; a comma hangs below the line), filled top to bottom
//! with the colours measured off the disc's letters (`research/journal/2026-12-01-f39-crisp-banners/scripts/f39_banner_looks.py`, its `vivid` pick for the rows), a dark outline round it and a
//! white one round that. Drawn again whenever the window's pixels per screen unit change, so it stays as sharp as the
//! screen; `--original` keeps the disc's pictures. F62: "Game, Set, Match!" has the disc's gloss along every letter's
//! upward edges, and the results board sweeps a shine across it as the zoom-in's model does across its own.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::PrimaryWindow;
use hst_data::{mtl, texhash, tim2};
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use tiny_skia::{
    Color as SkColor, FillRule, GradientStop, LinearGradient, Paint, Pixmap, Point,
    PremultipliedColorU8, SpreadMode, Transform,
};

use super::super::menu_art;
use crate::effects::OnTop;

/// The banners' font (SIL OFL 1.1, `crates/hst/assets/fonts/LilitaOne-OFL.txt`).
static LILITA: &[u8] = include_bytes!("../../../../hst/assets/fonts/LilitaOne-Regular.ttf");

/// One word and the box its outline's outer edge fills on the disc's picture (disc px): left and right, the capitals'
/// top and the baseline. What hangs below the line (a comma) is outside the box.
pub(super) struct Word {
    pub text: &'static str,
    pub x: [f32; 2],
    pub y: [f32; 2],
}

/// A banner: its picture's size on the disc (px), its words, the fill's colours from the capitals' top (0) to the
/// baseline (1), the outline's colour and width and the white ring's width round it (disc px).
pub(super) struct Design {
    pub size: [f32; 2],
    pub words: &'static [Word],
    pub fill: &'static [(f32, [u8; 3])],
    pub edge: [u8; 3],
    pub ew: f32,
    pub rw: f32,
    /// F62: the gloss along every edge of a letter that faces up: colour and strength by depth below the edge (disc
    /// px), between stops; empty for none.
    pub gloss: &'static [(f32, [u8; 3], f32)],
}

/// F62: the disc's gloss on "Game, Set, Match!"'s letters: a near-white row just under each upward edge, a bright
/// yellow one under it, then the fill.
const GLOSS: &[(f32, [u8; 3], f32)] = &[
    (0.0, [254, 253, 249], 1.0),
    (0.8, [254, 253, 249], 1.0),
    (1.2, [254, 226, 95], 1.0),
    (1.8, [254, 226, 95], 1.0),
    (2.4, [254, 226, 95], 0.0),
];

const fn word(text: &'static str, x0: f32, x1: f32, y0: f32, y1: f32) -> Word {
    Word {
        text,
        x: [x0, x1],
        y: [y0, y1],
    }
}

/// "Game, Set, Match!": cream at the top, gold, orange, a darker orange band low down, lighter orange at the foot;
/// a dark-brown outline, white round it.
pub(super) const GAME_SET_MATCH: Design = Design {
    size: [256.0, 64.0],
    words: &[
        word("Game,", 4.0, 89.0, 23.0, 50.0),
        word("Set,", 97.0, 151.0, 23.0, 50.0),
        word("Match!", 160.0, 252.0, 23.0, 50.0),
    ],
    fill: &[
        (0.0, [245, 228, 184]),
        (0.12, [254, 226, 95]),
        (0.28, [238, 197, 39]),
        (0.45, [231, 159, 28]),
        (0.62, [224, 128, 23]),
        (0.76, [220, 100, 18]),
        (0.9, [220, 100, 18]),
        (1.0, [231, 140, 32]),
    ],
    edge: [62, 21, 19],
    ew: 2.0,
    rw: 2.0,
    gloss: GLOSS,
};

/// B835: the intro's "Start the Match!" (`i_gamestart_00`'s 256×64 picture, its words' boxes measured as above) in
/// "Game, Set, Match!"'s look: the same fill, outline and white ring (F62: no gloss: the disc's had none).
pub(super) const START_THE_MATCH: Design = Design {
    words: &[
        word("Start", 2.0, 84.0, 17.0, 52.0),
        word("the", 92.0, 142.0, 17.0, 52.0),
        word("Match!", 151.0, 253.0, 17.0, 52.0),
    ],
    gloss: &[],
    ..GAME_SET_MATCH
};

/// The ceremony's rows in `result_gameset05`'s order (`ceremony::Plan::row`), each 256×80: capitals with a gloss,
/// light at the top, darker low down, lighter again at the foot; outline 2 px in the row's own dark colour, white 3 px.
pub(super) const ROWS: [Design; 6] = [
    row(
        &[word("DOMINATION", 15.0, 244.0, 15.0, 63.0)],
        // B863: warm metallic gold: a cream highlight, bright gold, amber, a deep bronze band low down, lighter
        // bronze at the foot; a warm dark-brown outline.
        &stops([
            [255, 244, 206],
            [255, 218, 104],
            [246, 184, 44],
            [226, 146, 26],
            [184, 104, 18],
            [132, 70, 14],
            [186, 118, 38],
        ]),
        [58, 30, 8],
    ),
    row(
        &[word("ANNIHILATION", 11.0, 246.0, 18.0, 62.0)],
        &stops([
            [171, 173, 176],
            [160, 165, 168],
            [142, 150, 153],
            [116, 128, 133],
            [95, 110, 115],
            [85, 103, 107],
            [98, 113, 117],
        ]),
        [30, 30, 30],
    ),
    row(
        &[word("VICTORY", 12.0, 246.0, 17.0, 65.0)],
        &stops([
            [242, 205, 172],
            [220, 168, 126],
            [222, 150, 101],
            [222, 130, 88],
            [223, 103, 72],
            [218, 75, 56],
            [238, 92, 69],
        ]),
        [40, 20, 19],
    ),
    row(
        &[word("DEFEAT", 21.0, 240.0, 17.0, 65.0)],
        &stops([
            [211, 193, 225],
            [179, 149, 196],
            [172, 135, 191],
            [168, 129, 187],
            [161, 116, 177],
            [154, 105, 166],
            [177, 132, 193],
        ]),
        [40, 18, 59],
    ),
    row(
        &[
            word("NARROW", 14.0, 173.0, 16.0, 64.0),
            word("WIN", 181.0, 245.0, 17.0, 64.0),
        ],
        &stops([
            [217, 202, 169],
            [209, 189, 157],
            [214, 178, 141],
            [217, 168, 123],
            [212, 152, 105],
            [215, 151, 102],
            [230, 161, 111],
        ]),
        [46, 26, 18],
    ),
    row(
        &[
            word("NARROW", 8.0, 152.0, 20.0, 64.0),
            word("LOSS", 160.0, 247.0, 21.0, 64.0),
        ],
        &stops([
            [156, 203, 217],
            [108, 175, 196],
            [89, 167, 191],
            [81, 159, 184],
            [63, 137, 165],
            [57, 130, 159],
            [84, 147, 173],
        ]),
        [20, 21, 47],
    ),
];

const fn row(words: &'static [Word], fill: &'static [(f32, [u8; 3])], edge: [u8; 3]) -> Design {
    Design {
        size: [256.0, 80.0],
        words,
        fill,
        edge,
        ew: 2.0,
        rw: 3.0,
        gloss: &[],
    }
}

/// Seven colours at even heights.
const fn stops(c: [[u8; 3]; 7]) -> [(f32, [u8; 3]); 7] {
    let mut out = [(0.0, [0; 3]); 7];
    let mut i = 0;
    while i < 7 {
        out[i] = (i as f32 / 6.0, c[i]);
        i += 1;
    }
    out
}

/// `d` drawn at `scale` window px per disc px.
pub(super) fn draw(d: &Design, scale: f32) -> Pixmap {
    let (w, h) = (
        (d.size[0] * scale).ceil().max(1.0) as u32,
        (d.size[1] * scale).ceil().max(1.0) as u32,
    );
    let mut out = Pixmap::new(w, h).expect("banner pixmap");
    let font = ab_glyph::FontRef::try_from_slice(LILITA).expect("Lilita One");
    let Some(caps) = menu_art::text_path(&font, "H") else {
        return out;
    };
    let cap = -caps.bounds().top();
    // each word's fill: its ink's width and the capitals' height inside the outline, baseline on the box's foot
    let placed: Vec<(tiny_skia::Path, f32, f32)> = d
        .words
        .iter()
        .filter_map(|wd| {
            let path = menu_art::text_path(&font, wd.text)?;
            let b = path.bounds();
            let (left, top, base) = (
                (wd.x[0] + d.ew) * scale,
                (wd.y[0] + d.ew) * scale,
                (wd.y[1] - d.ew) * scale,
            );
            let sx = ((wd.x[1] - wd.x[0] - 2.0 * d.ew) * scale) / b.width();
            let sy = (base - top) / cap;
            let t = Transform::from_row(sx, 0.0, 0.0, sy, left - b.left() * sx, base);
            Some((path.transform(t)?, top, base))
        })
        .collect();
    let rgb = |c: [u8; 3]| SkColor::from_rgba8(c[0], c[1], c[2], 255);
    // the white rings first, then the outlines, then the fills, so no word's ring covers its neighbour's letters
    for (path, ..) in &placed {
        menu_art::outline(&mut out, path, SkColor::WHITE, (d.ew + d.rw) * scale);
    }
    for (path, ..) in &placed {
        menu_art::outline(&mut out, path, rgb(d.edge), d.ew * scale);
    }
    // the fills on their own layer, so the gloss can find each letter's upward edges
    let mut fills = Pixmap::new(w, h).expect("banner pixmap");
    for (path, top, base) in &placed {
        let stops = d
            .fill
            .iter()
            .map(|&(t, c)| GradientStop::new(t, rgb(c)))
            .collect();
        let paint = Paint {
            anti_alias: true,
            shader: LinearGradient::new(
                Point::from_xy(0.0, *top),
                Point::from_xy(0.0, *base),
                stops,
                SpreadMode::Pad,
                Transform::identity(),
            )
            .expect("gradient"),
            ..Paint::default()
        };
        fills.fill_path(path, &paint, FillRule::Winding, Transform::identity(), None);
    }
    gloss(&mut fills, d.gloss, scale);
    out.draw_pixmap(0, 0, fills.as_ref(), &tiny_skia::PixmapPaint::default(), Transform::identity(), None);
    out
}

/// F62: `stops`' gloss on the fills `p` (drawn at `scale`): each pixel takes the gloss colour by how deep it lies
/// under the nearest edge straight above it, so every letter, bowl and stroke that faces up shines along its top.
fn gloss(p: &mut Pixmap, stops: &[(f32, [u8; 3], f32)], scale: f32) {
    let Some(&(last, ..)) = stops.last() else {
        return;
    };
    let w = p.width() as usize;
    let mut run = vec![0usize; w];
    for (i, px) in p.pixels_mut().iter_mut().enumerate() {
        let x = i % w;
        let a = px.alpha();
        // pixels inside straight above this one, in disc px to this one's centre
        let depth = (run[x] as f32 + 0.5) / scale;
        run[x] = if a >= 128 { run[x] + 1 } else { 0 };
        if a == 0 || depth >= last {
            continue;
        }
        let k = stops.iter().position(|s| s.0 > depth).unwrap_or(stops.len() - 1).max(1);
        let ((d0, c0, s0), (d1, c1, s1)) = (stops[k - 1], stops[k]);
        let t = ((depth - d0) / (d1 - d0).max(1e-6)).clamp(0.0, 1.0);
        let s = s0 + (s1 - s0) * t;
        let mix = |old: u8, i: usize| {
            let g = (c0[i] as f32 + (c1[i] as f32 - c0[i] as f32) * t) * a as f32 / 255.0;
            (old as f32 + (g - old as f32) * s).round().min(a as f32) as u8
        };
        *px = PremultipliedColorU8::from_rgba(mix(px.red(), 0), mix(px.green(), 1), mix(px.blue(), 2), a)
            .expect("premultiplied");
    }
}

fn image(p: Pixmap) -> Image {
    let (w, h) = (p.width(), p.height());
    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        menu_art::unpremultiply(p),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// The first row's `Tex::Own` index: the rows follow the end screen's banner ([`super::board::BANNER`]).
pub(super) const ROW: u8 = super::board::BANNER + 1;

/// The banners' images (the end screen's, then the six rows), the 3D banner's glow (F51) and the scale they were last
/// drawn at (0: not yet).
#[derive(Resource)]
pub(super) struct Crisp {
    pub images: Vec<Handle<Image>>,
    glow: Handle<Image>,
    scale: f32,
    /// F62: the 3D banner's own copy of the end screen's banner (the model sweeps its own shine through the glow
    /// layer), the board's banner as last drawn with no shine on it, and whether the board's image has a shine on it.
    still: Handle<Image>,
    board: Option<Pixmap>,
    shining: bool,
}

/// Whether the banners are ours (not `--original`).
pub(super) fn on() -> bool {
    !menu_art::OFF.load(Ordering::Relaxed)
}

/// F52: the disc pictures our banners stand in for, as texture packs key them (key, PCSX2 names): the end screen's
/// banner (`i_gameset_00`'s texture) and the rows sheet (`result_gameset05`). Unknown until the screen's setup reads
/// them.
static PACK_KEYS: Mutex<[Option<(String, Vec<String>)>; 2]> = Mutex::new([None, None]);

/// F52: the end screen's banner as the disc's texture `t` is keyed.
pub(super) fn know_banner(t: &mtl::Texture) {
    know(0, t);
}

/// Known disc picture `i` is the disc's texture `t`.
fn know(i: usize, t: &mtl::Texture) {
    // (`textures::add_mtl` keys none without levels)
    if t.levels.is_empty() {
        return;
    }
    let g = t.gs();
    PACK_KEYS.lock().unwrap()[i] = Some((g.key(), g.pcsx2_names(t.width, texhash::TEXA)));
}

/// F52: the rows sheet as the disc's TIM2 `data` is keyed.
pub(super) fn know_rows(data: &[u8]) {
    if let Some(p) = tim2::decode_alpha8(data).ok().and_then(|p| p.into_iter().next()) {
        PACK_KEYS.lock().unwrap()[1] = Some((p.gs().key(), texhash::tim2_names(&p)));
    }
}

/// Whether a texture pack (or `texture-replacements/`) has its own picture of known disc picture `i`.
fn packed(i: usize) -> bool {
    crate::textures::replacing() && PACK_KEYS.lock().unwrap()[i].as_ref().is_some_and(|(k, n)| crate::textures::has(k, n))
}

/// F52: whether the end screen's banner is ours: not `--original`, and no texture pack replaces the disc's (a pack's
/// picture wins, as over the menus' rebuilt sheets). Asked each frame, so a pack installed or reordered shows without
/// a restart.
pub(super) fn banner_ours() -> bool {
    on() && !packed(0)
}

/// F52: [`banner_ours`] for the ceremony's rows.
pub(super) fn rows_ours() -> bool {
    on() && !packed(1)
}

/// F52: the end screen's banner as the disc has it (or a texture pack's), for when it isn't ours.
#[derive(Resource)]
pub(super) struct DiscBanner(pub Handle<Image>);

/// Every banner's image, empty until [`redraw`] draws it.
pub(super) fn reserve(images: &mut Assets<Image>) -> Crisp {
    let blank = || image(Pixmap::new(1, 1).expect("pixmap"));
    Crisp {
        images: (0..1 + ROWS.len()).map(|_| images.add(blank())).collect(),
        glow: images.add(blank()),
        scale: 0.0,
        still: images.add(blank()),
        board: None,
        shining: false,
    }
}

/// The scale to draw at for window `w`: its physical px per screen unit (448 to the 4:3 screen's height), in steps of
/// a quarter.
pub(super) fn scale_for(w: &Window) -> f32 {
    ((crate::widescreen::unit_px(w) * w.scale_factor()) * 4.0)
        .ceil()
        .max(4.0)
        / 4.0
}

/// Draws the banners again when the window's scale has changed (and the first time).
pub(super) fn redraw(
    window: Query<&Window, With<PrimaryWindow>>,
    crisp: Option<ResMut<Crisp>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(mut crisp), Ok(w)) = (crisp, window.single()) else {
        return;
    };
    let want = scale_for(w);
    if want == crisp.scale {
        return;
    }
    crisp.scale = want;
    let mut board = None;
    for (h, d) in crisp
        .images
        .iter()
        .zip(std::iter::once(&GAME_SET_MATCH).chain(&ROWS))
    {
        let p = draw(d, want);
        if std::ptr::eq(d, &GAME_SET_MATCH) {
            put(&mut images, &crisp.glow, glow(p.clone()), d);
            put(&mut images, &crisp.still, p.clone(), d);
            board = Some(p.clone());
        }
        put(&mut images, h, p, d);
    }
    // the board's banner is plain again until the next sweep
    crisp.board = board;
    crisp.shining = false;
}

/// Banner `d` drawn as `p` into `h`.
fn put(images: &mut Assets<Image>, h: &Handle<Image>, p: Pixmap, d: &Design) {
    let img = image(p);
    crate::textures::ours(
        h.id(),
        Vec2::new(
            img.width() as f32 / d.size[0],
            img.height() as f32 / d.size[1],
        ),
    );
    images.insert(h.id(), img).ok();
}

/// F51: the 3D banner's glow layer: the banner's shape in white, as the disc's second texture is (its letters' and
/// rings' coverage, no colours).
fn glow(mut p: Pixmap) -> Pixmap {
    for px in p.pixels_mut() {
        let a = px.alpha();
        *px = PremultipliedColorU8::from_rgba(a, a, a, a).expect("white is premultiplied");
    }
    p
}

/// F62: the results board's shine: the first sweep this many ticks after the end screen opens, then one every
/// [`SHINE_EVERY`], each crossing the banner in [`SHINE_PASS`] ticks, as the zoom-in's does.
const SHINE_FIRST: i32 = 30;
const SHINE_EVERY: i32 = 240;
const SHINE_PASS: i32 = 30;
/// The shine's half width (disc px) and its strength at its middle.
const SHINE_HALF: f32 = 28.0;
const SHINE_PEAK: f32 = 0.95;

/// F62: where the board's shine is `ticks` after the end screen opened: its middle's x on the banner (disc px), or
/// none between sweeps.
fn shine_at(ticks: i32) -> Option<f32> {
    let t = ticks - SHINE_FIRST;
    if t < 0 || t % SHINE_EVERY >= SHINE_PASS {
        return None;
    }
    let f = (t % SHINE_EVERY) as f32 / (SHINE_PASS - 1) as f32;
    Some(-SHINE_HALF + f * (GAME_SET_MATCH.size[0] + 2.0 * SHINE_HALF))
}

/// F62: a soft white band across `p` (drawn at `scale`), its middle at x `centre` (disc px), whitening the letters,
/// outlines and ring under it; their shape (alpha) stays.
fn shine(p: &mut Pixmap, centre: f32, scale: f32) {
    let w = p.width() as usize;
    let x0 = ((centre - SHINE_HALF) * scale).floor().max(0.0) as usize;
    let x1 = (((centre + SHINE_HALF) * scale).ceil().max(0.0) as usize).min(w);
    if x0 >= x1 {
        return;
    }
    let strength: Vec<f32> = (x0..x1)
        .map(|x| {
            let u = ((x as f32 + 0.5) / scale - centre) / SHINE_HALF;
            SHINE_PEAK * (1.0 - u * u).max(0.0).powi(2)
        })
        .collect();
    for row in p.pixels_mut().chunks_mut(w) {
        for (px, &s) in row[x0..x1].iter_mut().zip(&strength) {
            let a = px.alpha();
            if a == 0 {
                continue;
            }
            let up = |c: u8| (c as f32 + (a as f32 - c as f32) * s).round() as u8;
            *px = PremultipliedColorU8::from_rgba(up(px.red()), up(px.green()), up(px.blue()), a).expect("premultiplied");
        }
    }
}

/// F62: sweeps the shine across the results board's banner while the end screen is open (ours only: not with
/// `--original` or a texture pack's banner), and puts the plain banner back between sweeps.
pub(super) fn sweep(screen: Res<super::Screen>, crisp: Option<ResMut<Crisp>>, mut images: ResMut<Assets<Image>>) {
    let Some(mut crisp) = crisp else { return };
    let at = shine_at(screen.timer).filter(|_| screen.open && banner_ours());
    let Some(base) = crisp.board.as_ref() else { return };
    let p = match at {
        Some(c) => {
            let mut p = base.clone();
            shine(&mut p, c, crisp.scale);
            p
        }
        None if crisp.shining => base.clone(),
        None => return,
    };
    put(&mut images, &crisp.images[0], p, &GAME_SET_MATCH);
    crisp.shining = at.is_some();
}

/// F51: the ceremony's 3D Game, Set, Match! banner (`i_gameset_00`): per material, the disc's texture it draws (or a
/// texture pack's) and which of the model's two pictures that is (0 the banner, 1 its white glow layer), and what it
/// was last dressed as (ours or not, at what scale).
#[derive(Resource)]
pub(super) struct Model {
    layers: Vec<(Handle<OnTop>, Option<Handle<Image>>, Option<usize>)>,
    dressed: Option<(bool, f32)>,
}

impl Model {
    pub(super) fn new(layers: Vec<(Handle<OnTop>, Option<Handle<Image>>, Option<usize>)>) -> Self {
        Model { layers, dressed: None }
    }
}

/// F51: the 3D banner wears our banner and its glow unless `--original` (B845: even with a texture pack installed,
/// so it matches the results board's letters), else the disc's (or a texture pack's) pictures; its layers and their alpha animation stay the model's. Touched again
/// after each redraw, so the materials see the new size.
pub(super) fn dress(model: Option<ResMut<Model>>, crisp: Option<Res<Crisp>>, mut materials: ResMut<Assets<OnTop>>) {
    let (Some(mut model), Some(crisp)) = (model, crisp) else {
        return;
    };
    let want = (on(), crisp.scale);
    if want.1 == 0.0 || model.dressed == Some(want) {
        return;
    }
    model.dressed = Some(want);
    for (mat, disc, pic) in &model.layers {
        let Some(mut m) = materials.get_mut(mat) else { continue };
        m.base.base_color_texture = match (want.0, pic) {
            (true, Some(0)) => Some(crisp.still.clone()),
            (true, Some(1)) => Some(crisp.glow.clone()),
            _ => disc.clone(),
        };
    }
}

/// B835: the intro banner's model (`i_gamestart_00`, [`crate::play::intro`]): the materials drawing its words with
/// the disc's picture they had (its only one: no glow layer, the picture a texture pack may replace), our crisp words,
/// and what it was last dressed as (ours or not, at what scale).
#[derive(Resource)]
pub(in crate::play) struct StartWords {
    layers: Vec<(Handle<StandardMaterial>, Option<Handle<Image>>)>,
    image: Handle<Image>,
    dressed: Option<(bool, f32)>,
    /// The scale our words were last drawn at (0: not yet).
    drawn: f32,
}

impl StartWords {
    /// The model's materials `layers` that draw its words.
    pub(in crate::play) fn new(images: &mut Assets<Image>, layers: Vec<(Handle<StandardMaterial>, Option<Handle<Image>>)>) -> Self {
        StartWords { layers, image: images.add(image(Pixmap::new(1, 1).expect("pixmap"))), dressed: None, drawn: 0.0 }
    }
}

/// B835: the intro banner wears our "Start the Match!", drawn again whenever the window's scale changes, unless
/// `--original` (then the disc's picture, or a texture pack's); B851: ours wins over a texture pack, as the end
/// banner's 3D model does (B845). The model's alpha animation stays its own.
pub(in crate::play) fn dress_start(
    words: Option<ResMut<StartWords>>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Some(mut words), Ok(w)) = (words, window.single()) else {
        return;
    };
    let want = (on(), scale_for(w));
    if words.dressed == Some(want) {
        return;
    }
    if want.0 && words.drawn != want.1 {
        words.drawn = want.1;
        put(&mut images, &words.image, draw(&START_THE_MATCH, want.1), &START_THE_MATCH);
    }
    words.dressed = Some(want);
    for (mat, disc) in &words.layers {
        if let Some(mut m) = materials.get_mut(mat) {
            m.base_color_texture = if want.0 { Some(words.image.clone()) } else { disc.clone() };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Columns and rows of `p` with any pixel at least half covered.
    fn ink(p: &Pixmap) -> (Vec<bool>, Vec<bool>) {
        let (w, h) = (p.width() as usize, p.height() as usize);
        let a = |x: usize, y: usize| p.pixels()[y * w + x].alpha() >= 128;
        (
            (0..w).map(|x| (0..h).any(|y| a(x, y))).collect(),
            (0..h).map(|y| (0..w).any(|x| a(x, y))).collect(),
        )
    }

    /// Runs of true in `m`.
    fn runs(m: &[bool]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut start = None;
        for (i, &on) in m.iter().chain([false].iter()).enumerate() {
            match (on, start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    out.push((s, i - 1));
                    start = None;
                }
                _ => {}
            }
        }
        out
    }

    /// Each word's ink, ring included, fills its box widened by the ring on the disc picture, at 1× and at 4K's
    /// scale: the same width and place, words apart by the same gaps.
    #[test]
    fn words_fill_their_boxes() {
        for d in [&GAME_SET_MATCH, &START_THE_MATCH].into_iter().chain(&ROWS) {
            for scale in [1.0, 5.0] {
                let p = draw(d, scale);
                let (cols, _) = ink(&p);
                let got = runs(&cols);
                assert_eq!(got.len(), d.words.len(), "{}: {got:?}", d.words[0].text);
                for (wd, &(a, b)) in d.words.iter().zip(&got) {
                    let want = [(wd.x[0] - d.rw) * scale, (wd.x[1] + d.rw) * scale];
                    assert!(
                        (a as f32 - want[0]).abs() <= 1.5 * scale.max(1.0)
                            && (b as f32 + 1.0 - want[1]).abs() <= 1.5 * scale.max(1.0),
                        "{} at {scale}: {a}..{b} vs {want:?}",
                        wd.text
                    );
                }
            }
        }
    }

    /// The letters stand between the box's top and its baseline; "Game, Set, Match!"'s commas hang below it.
    #[test]
    fn letter_height_and_hanging_commas() {
        let scale = 4.0;
        for d in [&GAME_SET_MATCH, &START_THE_MATCH].into_iter().chain(&ROWS) {
            let p = draw(d, scale);
            let w = p.width() as usize;
            // every word's own top (NARROW WIN's and NARROW LOSS's second words start lower)
            for wd in d.words {
                let (x0, x1) = ((wd.x[0] * scale) as usize, (wd.x[1] * scale) as usize);
                let inked = |y: usize| (x0..x1).any(|x| p.pixels()[y * w + x].alpha() >= 128);
                let top = (0..p.height() as usize).find(|&y| inked(y)).unwrap() as f32 / scale;
                assert!((top - (wd.y[0] - d.rw)).abs() <= 1.5, "{}: top {top}", wd.text);
            }
        }
        let p = draw(&GAME_SET_MATCH, scale);
        let w = p.width() as usize;
        // below the baseline's ring, only the commas (in "Game," and "Set,"), nothing under "Match!"
        let y = ((GAME_SET_MATCH.words[0].y[1] + GAME_SET_MATCH.rw + 1.0) * scale) as usize;
        let inked: Vec<usize> = (0..w)
            .filter(|&x| p.pixels()[y * w + x].alpha() >= 128)
            .collect();
        assert!(!inked.is_empty());
        assert!(
            inked.iter().all(|&x| (x as f32) < 152.0 * scale),
            "{inked:?}"
        );
    }

    /// F51: the 3D banner's glow is the banner's own coverage, every covered pixel white.
    #[test]
    fn glow_is_the_banner_in_white() {
        let p = draw(&GAME_SET_MATCH, 2.0);
        let g = glow(p.clone());
        assert_eq!(ink(&g), ink(&p));
        for (a, b) in p.pixels().iter().zip(g.pixels()) {
            assert_eq!((b.alpha(), b.red(), b.green(), b.blue()), (a.alpha(), a.alpha(), a.alpha(), a.alpha()));
        }
    }

    /// The outline is the dark colour, the ring white, and the fill runs from cream at the top to orange low down.
    #[test]
    fn colours() {
        let scale = 4.0;
        let p = draw(&GAME_SET_MATCH, scale);
        let w = p.width() as usize;
        let at = |x: f32, y: f32| {
            p.pixels()[(y * scale) as usize * w + (x * scale) as usize].demultiply()
        };
        // "Match!"'s M: its left stem, ring, outline, then fill inward
        let m = &GAME_SET_MATCH.words[2];
        let row = (m.y[0] + m.y[1]) / 2.0;
        let x = (0..40)
            .map(|i| m.x[0] - GAME_SET_MATCH.rw + i as f32 / 4.0)
            .find(|&x| at(x, row).alpha() == 255)
            .unwrap();
        let c = at(x, row);
        assert!(
            c.red() > 240 && c.green() > 240 && c.blue() > 240,
            "ring {c:?}"
        );
        let e = at(m.x[0] + 1.0, row);
        assert!(e.red() < 90 && e.green() < 40, "outline {e:?}");
        let mid = m.x[0] + 4.0;
        let (hi, lo) = (at(mid, m.y[0] + 3.0), at(mid, m.y[1] - 4.0));
        assert!(hi.green() > lo.green() + 60, "top {hi:?} bottom {lo:?}");
    }

    /// B863: DOMINATION's fill is warm gold (red over green over blue all the way down, never yellow-green), light at
    /// the top and a deep bronze low down; its outline warm too.
    #[test]
    fn domination_is_warm_gold() {
        let d = &ROWS[0];
        for &(_, [r, g, b]) in d.fill {
            assert!(r >= g && g > b && r as i32 - b as i32 > 45, "{r},{g},{b}");
        }
        let luma = |c: [u8; 3]| c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32;
        assert!(luma(d.fill[0].1) > luma(d.fill[5].1) * 2);
        assert!(d.edge[0] > d.edge[1] && d.edge[1] > d.edge[2]);
    }

    /// F62: the gloss lights the letters' upward edges: "Match!"'s M is near white just under its top, its own
    /// fill colour lower down; "Start the Match!" has none.
    #[test]
    fn gloss_on_upward_edges() {
        let scale = 4.0;
        let fill_only = Design { gloss: &[], ..GAME_SET_MATCH };
        let (p, flat) = (draw(&GAME_SET_MATCH, scale), draw(&fill_only, scale));
        let w = p.width() as usize;
        let m = &GAME_SET_MATCH.words[2];
        let x = ((m.x[0] + 4.0) * scale) as usize;
        let at = |p: &Pixmap, y: f32| p.pixels()[(y * scale) as usize * w + x].demultiply();
        let top = m.y[0] + GAME_SET_MATCH.ew + 0.3;
        let (g, f) = (at(&p, top), at(&flat, top));
        assert!(g.blue() > 230 && g.blue() > f.blue() + 30, "gloss {g:?} vs {f:?}");
        let low = m.y[1] - 5.0;
        assert_eq!(at(&p, low), at(&flat, low));
        let s = draw(&START_THE_MATCH, scale);
        assert!(s.pixels().iter().zip(draw(&Design { gloss: &[], ..START_THE_MATCH }, scale).pixels()).all(|(a, b)| a == b));
    }

    /// F62: the board's shine crosses the banner left to right within its pass and is gone between passes.
    #[test]
    fn shine_sweeps_across() {
        assert_eq!(shine_at(0), None);
        assert_eq!(shine_at(SHINE_FIRST + SHINE_PASS), None);
        let a = shine_at(SHINE_FIRST).unwrap();
        let b = shine_at(SHINE_FIRST + SHINE_PASS - 1).unwrap();
        assert!(a + SHINE_HALF <= 0.0 && b - SHINE_HALF >= GAME_SET_MATCH.size[0], "{a} {b}");
        assert_eq!(shine_at(SHINE_FIRST + SHINE_EVERY + 5), shine_at(SHINE_FIRST + 5));
        // whitens what it covers, keeps the shape, leaves the rest
        let scale = 2.0;
        let base = draw(&GAME_SET_MATCH, scale);
        let mut p = base.clone();
        shine(&mut p, 120.0, scale);
        let w = p.width() as usize;
        let mut brighter = 0;
        for (i, (a, b)) in base.pixels().iter().zip(p.pixels()).enumerate() {
            assert_eq!(a.alpha(), b.alpha());
            let x = (i % w) as f32 / scale;
            if (x - 120.0).abs() > SHINE_HALF + 1.0 {
                assert_eq!(a, b);
            } else if b.blue() > a.blue() {
                brighter += 1;
            }
        }
        assert!(brighter > 1000, "{brighter}");
    }

    /// `HST_BANNER_ART=DIR`: every banner as PNG at 4× (for checking against the disc's).
    #[test]
    fn save_pngs() {
        let Ok(dir) = std::env::var("HST_BANNER_ART") else {
            return;
        };
        for (i, d) in [&GAME_SET_MATCH, &START_THE_MATCH].into_iter().chain(&ROWS).enumerate() {
            let p = draw(d, 4.0);
            image::save_buffer(
                format!("{dir}/banner{i}.png"),
                &menu_art::unpremultiply(p.clone()),
                p.width(),
                p.height(),
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
    }
}
