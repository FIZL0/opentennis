//! B371: player names over the players in a match. A named player's "1P".."4P" marker (`markers`) is swapped for
//! the name set as the original's own tag (B541, [`Style::Head`]): white words leaning right in a grey outline with
//! the marker's pointer under them, tinted with the player's panel colour, a camera-facing quad hung at the marker's
//! spot (the pointer's tip on its anchor), as tall as the marker and as wide as the name needs. Unnamed players keep
//! the original's marker. The names come from the main menu's name picker (`--names a,,b`, by match slot); without
//! any the match looks as before. The point boards' plates, the final board and the result screen set the name where
//! the slot label was (`take`, `labels`), as that label is drawn ([`Style::Plate`]). Drawing only: nothing here
//! touches the sim.

use bevy::prelude::*;
use tiny_skia::{Color as SkColor, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform as SkTransform};

use super::markers::{self, Marker};
use super::menu_art::{self, Look};
use super::panel::Colours;
use super::Game;

pub mod fit;
pub mod phone;

/// The players' names by match slot (empty: no name, the marker shows).
#[derive(Resource, Clone, Default, Debug, PartialEq)]
pub struct Names(pub Vec<String>);

impl Names {
    /// `a,,b` → ["a", "", "b"].
    pub fn parse(s: &str) -> Self {
        Self(s.split(',').map(|n| n.trim().to_string()).collect())
    }

    /// Player `i`'s name, if they have one.
    pub fn get(&self, i: usize) -> Option<&str> {
        self.0.get(i).map(String::as_str).filter(|n| !n.is_empty())
    }
}

/// B541: which of the original's seat tags a name is set as. The disc has these tags' words only ("1P".."4P",
/// "COM"), so a name is set in the menus' remastered font (`menu_art`) in the tag's colours, outline and size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    /// Over the player's head (`i_playerinfo`'s 40×32 cells): white leaning words (3 px across their height) in a
    /// grey (64) 2-px outline, 18 px tall with it, from 1 px down; the pointer under them.
    Head,
    /// The point boards' slot labels (`inpane_p`) and the result screen's (the stats sheet): upright white words in
    /// a near-black (30) 2-px outline, 19 px tall with it.
    Plate,
}

impl Style {
    fn look(self) -> Look {
        let (edge, slant) = match self {
            Style::Head => (64, 0.27),
            Style::Plate => (30, 0.0),
        };
        Look { top: [255; 3], bottom: [255; 3], edge: [edge; 3], ring: [0; 3], ew: 2.0, rw: 0.0, slant }
    }

    /// The words' box (outline included) and its top in the tag, disc px.
    fn words(self) -> (f32, f32) {
        match self {
            Style::Head => (18.0, 1.0),
            Style::Plate => (PLATE_H, 0.0),
        }
    }
}

/// The plate tag's words' box height (disc px, outline included): its image's height less an accent's or a
/// descender's rows.
pub const PLATE_H: f32 = 19.0;
/// How narrow a plate's words get (`squeeze`) before a long name shrinks instead: a condensed face, still the tag's
/// height (F101: 85 %, [`fit::SQUEEZE`]).
const CONDENSE: f32 = fit::SQUEEZE;
/// A tag's room for the words' antialiased edge either side (disc px).
const PAD: f32 = 1.0;
/// The head tag's cell (`i_playerinfo`): no narrower than the original's, as tall.
const HEAD: [f32; 2] = [40.0, 32.0];
/// F101: a named player's slot tag on a pill, this much its own height, over the name in the rank row.
const SMALL_TAG: f32 = 0.7;
/// B1088: the most a phone's small tag grows to (its words' foot stays clear of the name under it).
const PHONE_SMALL_TAG: f32 = 0.9;
/// F101: a pill's name lines under the small tag: their box's top and bottom in the label's cell (disc px; the pill
/// is twice the cell's height), and the tallest a line gets.
const PILL_NAME: [f32; 2] = [16.0, 46.0];
const PILL_LINE: f32 = 17.0;
/// F101: a ribbon's name lines: the tallest a line gets (disc px).
pub const RIBBON_LINE: f32 = 18.0;

/// `name` set as `style`'s tag: its size in disc px (the head tag's pointer tip mid-bottom) and how far above the
/// tag's own top an accent reaches (the image's extra rows, included in the size).
pub fn tag_size(name: &str, style: Style) -> ([f32; 2], f32) {
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    let l = style.look();
    let (h, _) = style.words();
    let m = l.ew + l.rw;
    let (Some(path), Some(caps)) = (menu_art::text_path(&font, name), menu_art::text_path(&font, "H")) else {
        return (if style == Style::Head { HEAD } else { [2.0 * (m + PAD), h] }, 0.0);
    };
    let (b, cap) = (path.bounds(), -caps.bounds().top());
    let sy = (h - 2.0 * m) / cap;
    let w = b.width() * sy + l.slant * (h - 2.0 * m) + 2.0 * (m + PAD);
    // accents over the caps, descenders under the baseline (font y is 0 at the baseline, down positive); a round
    // glyph's or a digit's overshoot (under a px) stays in the outline's rows
    let above = ((-b.top() - cap) * sy - 1.0).max(0.0).ceil();
    let below = (b.bottom() * sy - 1.0).max(0.0).ceil();
    match style {
        // a descender runs into the pointer, as it would on the disc's art
        Style::Head => ([w.max(HEAD[0]), HEAD[1] + above], above),
        Style::Plate => ([w, h + above + below], above),
    }
}

/// `name` set as `style`'s tag at `menu_art::art_k()`× ([`tag_size`]; its words `squeeze` as wide, ≤ 1), white and grey for
/// a tint to colour as the original's art.
pub fn tag_image(name: &str, style: Style, squeeze: f32) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    let ([w, h], above) = tag_size(name, style);
    let w = w * squeeze.min(1.0);
    let k = menu_art::art_k() as f32;
    let mut out = Pixmap::new((w * k).ceil() as u32, (h * k).ceil() as u32).expect("tag pixmap");
    let (wh, top) = style.words();
    if style == Style::Head {
        pointer(&mut out, w / 2.0, above);
    }
    menu_art::stamp(&mut out, &font, [PAD, top + above, w - 2.0 * PAD, wh], name, &style.look());
    let px = out.pixels().iter().flat_map(|c| {
        let c = c.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    Image::new(
        Extent3d { width: out.width(), height: out.height(), depth_or_array_layers: 1 },
        TextureDimension::D2,
        px.collect(),
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
}

/// The head tag's pointer under the words, its middle at `cx` (disc px), `above` rows down: as `i_playerinfo`'s, a
/// white triangle 14 px across at row 22 narrowing to its tip at row 29, in the words' 2-px grey outline.
fn pointer(out: &mut Pixmap, cx: f32, above: f32) {
    let k = menu_art::art_k() as f32;
    let mut pb = PathBuilder::new();
    pb.move_to((cx - 7.0) * k, (22.0 + above) * k);
    pb.line_to((cx + 7.0) * k, (22.0 + above) * k);
    pb.line_to(cx * k, (29.0 + above) * k);
    pb.close();
    let path = pb.finish().expect("pointer");
    let mut paint = Paint { anti_alias: true, ..Paint::default() };
    paint.set_color(SkColor::from_rgba8(64, 64, 64, 255));
    out.stroke_path(&path, &paint, &Stroke { width: 4.0 * k, line_join: LineJoin::Miter, line_cap: LineCap::Butt, ..Stroke::default() }, SkTransform::identity(), None);
    paint.set_color(SkColor::WHITE);
    out.fill_path(&path, &paint, FillRule::Winding, SkTransform::identity(), None);
}

/// One named player's head tag: its quad's material, the tag's size (disc px).
#[derive(Component)]
pub(super) struct Tag {
    i: usize,
    material: Handle<StandardMaterial>,
    size: [f32; 2],
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Plates>()
        .init_resource::<Rehearsal>()
        .add_systems(Update, (setup, draw).chain().after(markers::draw))
        // after every Update draw that fills `Plates`
        .add_systems(PostUpdate, labels.before(bevy::ui::UiSystems::Prepare));
}

/// B1093: plate sets the score boards can show this match (`popups::rehearse`), filled under the loading screen: their
/// pictures are made there.
#[derive(Resource, Default)]
pub(super) struct Rehearsal(pub Vec<Vec<Plate>>);

/// A named player's slot label on a HUD this frame (640×448 rect, its cell on its sheet, tint and alpha out of 128):
/// `labels` sets the name there instead.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Plate {
    /// The player's name, else their slot's label ("1P".."4P", "COM"): every label is set in our tag.
    text: String,
    /// A name: on a pill it takes the (human's empty) rank row too.
    named: bool,
    dst: [f32; 4],
    src: [f32; 4],
    rgb: [f32; 3],
    alpha: f32,
    /// Disc px right of the label's cell that are clear for a left-half name (a human's row has no rank under it).
    extra: f32,
    /// F101: the match player it is for, and how it is set.
    player: usize,
    kind: Kind,
}

impl Plate {
    /// B1093: its words and how they're set (the boards' rehearsal tests read them).
    #[cfg(test)]
    pub(super) fn look(&self) -> (&str, Kind) {
        (&self.text, self.kind)
    }
}

/// F101 (concept K22, option B): how a plate's words are set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    /// Where the slot label was, its size.
    Tag,
    /// A named player's slot tag on a pill: smaller, at the top of the label's row, the name under it.
    SmallTag,
    /// A pill's name (`text`), in its rank row under the small tag: lines in this rect (640×448), from its inner end.
    PillName([f32; 4]),
    /// A board card's name ribbon: the player's name, else their character's, centred in this rect (640×448).
    Ribbon([f32; 4]),
}

/// F101: whether a slot label drawn to `dst` from its cell `src` is a board card's name ribbon: a ribbon's rect is
/// the band along the card's foot, never the cell's own shape.
pub fn is_ribbon(dst: [f32; 4], src: [f32; 4]) -> bool {
    (dst[2] / src[2] - dst[3] / src[3]).abs() > 0.01 * (dst[3] / src[3])
}

/// Which HUD a pool of labels is on.
pub(super) const BOARDS: usize = 0;
pub(super) const RESULT: usize = 1;
/// The score panel before a serve (`panel.rs`): pinned to the screen's sides, as its quads.
pub(super) const PANEL: usize = 2;

/// Each HUD's plates this frame (`BOARDS`, `RESULT`, `PANEL`).
#[derive(Resource, Default)]
pub(super) struct Plates(pub(super) [Vec<Plate>; 3]);

/// A name label in a HUD's pool: the HUD and its index.
#[derive(Component)]
struct Label(usize, usize);

/// Spawns `hud`'s labels under its 4:3 root, after its quads so they draw over them.
pub(super) fn pool(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, hud: usize) {
    // F101: a named player's pill sets two (the small tag and the name)
    for k in 0..8 {
        p.spawn((Label(hud, k), ImageNode { image_mode: NodeImageMode::Stretch, ..default() }, Node { position_type: PositionType::Absolute, ..default() }, Visibility::Hidden));
    }
}

/// Takes the slot labels out of `quads`, to set each as our tag (the player's name, else the slot's label): `label`
/// gives a quad's slot (0..3, 4 COM) if it is a slot label, `parts` its rect, cell, tint and alpha; `slots` is each
/// match player's slot (humans 0..3, unique). The rest stay as they are.
pub(super) fn take<Q>(
    quads: &mut Vec<Q>,
    names: Option<&Names>,
    slots: &[usize],
    extra: f32,
    label: impl Fn(&Q) -> Option<usize>,
    parts: impl Fn(&Q) -> ([f32; 4], [f32; 4], [f32; 3], f32),
) -> Vec<Plate> {
    let mut out = Vec::new();
    // F101: CPUs share the COM slot: its n-th label (of a kind, ribbons apart) is the n-th CPU's
    let mut seen = [[0usize; 5]; 2];
    quads.retain(|q| {
        let Some(s) = label(q).filter(|&s| s <= 4) else { return true };
        let (dst, src, rgb, alpha) = parts(q);
        let n = &mut seen[is_ribbon(dst, src) as usize][s];
        let nth = if s < 4 { 0 } else { *n };
        let Some(player) = slots.iter().enumerate().filter(|&(_, &x)| x == s).map(|(i, _)| i).nth(nth) else { return true };
        *n += 1;
        let name = names.and_then(|n| n.get(player)).filter(|_| s < 4);
        let plate = |text: String, kind| Plate { text, named: name.is_some(), dst, src, rgb, alpha, extra, player, kind };
        match name {
            // F101: a board card's ribbon names the player (`labels` sets a character's name for one without)
            _ if is_ribbon(dst, src) => out.push(plate(name.unwrap_or_default().to_string(), Kind::Ribbon(dst))),
            // F101: on a pill the tag stays, smaller, and the name takes the rank row under it
            Some(n) if src[2] == 40.0 && extra > 0.0 => {
                out.push(plate(slot_label(s).to_string(), Kind::SmallTag));
                out.push(plate(n.to_string(), Kind::PillName(pill_name(dst, src, extra))));
            }
            _ => out.push(plate(name.map_or_else(|| slot_label(s).to_string(), str::to_string), Kind::Tag)),
        }
        false
    });
    out
}

/// F101: a pill's name box (640×448) under the small tag: from the label's words' left to the clear room past the
/// cell (`extra`), on either half (the pill's face, label and score run the same way on both).
fn pill_name([x, y, w, h]: [f32; 4], src: [f32; 4], extra: f32) -> [f32; 4] {
    let (kx, ky) = (w / src[2], h / src[3]);
    let [l, _, _] = ink(src);
    let (from, to) = (l - PAD, src[2] + extra);
    [x + from * kx, y + PILL_NAME[0] * ky, (to - from) * kx, (PILL_NAME[1] - PILL_NAME[0]) * ky]
}

/// Slot `s`'s label (0..3 humans, 4 COM).
pub fn slot_label(s: usize) -> &'static str {
    ["1P", "2P", "3P", "4P", "COM"][s.min(4)]
}

/// A slot label's words in its cell (disc px: left, top, right of their ink, outline included): `inpane_p`'s 40-px
/// cells or the stats sheet's 48-px rows.
fn ink(src: [f32; 4]) -> [f32; 3] {
    if src[2] == 48.0 { [0.0, 2.5, 32.0] } else { [5.0, 4.0, 33.0] }
}

/// Where a plate's name goes on its HUD (640×448), and how much its words are squeezed: the tag of `size` (disc px,
/// `above` of it over the words' top) scaled as the label's cell is, its words where the label's were, from their
/// left edge on the screen's left half, to their right edge on the right half (where the face is on the other side).
/// A name wider than the cell has room for from there (the next column, the set count) is condensed to fit, down to
/// [`CONDENSE`], then shrinks at that aspect round the words' middle.
fn place(p: &Plate, size: [f32; 2], above: f32, phone: f32) -> ([f32; 4], f32) {
    let ([x, y, w, h], [_, _, sw, sh]) = (p.dst, p.src);
    let (kx, ky) = (w / sw, h / sh);
    let [l, t, r] = ink(p.src);
    // F101: a named player's tag on a pill: smaller, its words' top 3 px into the cell, the name under it
    // B1088: bigger on a phone (`phone::factor`), up to [`PHONE_SMALL_TAG`]
    let small = if phone > 1.0 { (SMALL_TAG * phone).min(PHONE_SMALL_TAG) } else { SMALL_TAG };
    let (big, t) = if p.kind == Kind::SmallTag { (small, 3.0 + (small - 1.0) * PLATE_H / 2.0) } else { (1.0, t) };
    let (size, above) = ([size[0] * big, size[1] * big], above * big);
    let right = x + w / 2.0 > 320.0;
    let room = if right { r + PAD } else { sw - l + PAD + p.extra };
    // in twentieths (down), so a HUD's few cells make few images
    let squeeze = ((room / size[0] * 20.0 + 1e-3).floor() / 20.0).clamp(CONDENSE, 1.0);
    let f = (room / (size[0] * squeeze)).min(1.0);
    let tw = size[0] * squeeze * f * kx;
    let left = if right { x + (r + PAD) * kx - tw } else { x + (l - PAD) * kx };
    let mid = y + (t + PLATE_H / 2.0) * ky;
    ([left, mid - (above + big * PLATE_H / 2.0) * f * ky, tw, size[1] * f * ky], squeeze)
}

/// F101: each name plate's lines on a HUD (ribbons and pill names), every one of a kind the same size
/// ([`fit::fit_all`]); None for a tag.
fn fits(plates: &[Plate], character: impl Fn(usize) -> String, phone: f32) -> Vec<Option<(String, fit::Fit, [f32; 4], f32)>> {
    let text = |p: &Plate| if p.text.is_empty() { character(p.player) } else { p.text.clone() };
    let mut out: Vec<Option<(String, fit::Fit, [f32; 4], f32)>> = vec![None; plates.len()];
    for ribbon in [true, false] {
        let of: Vec<(usize, String, [f32; 4])> = plates
            .iter()
            .enumerate()
            .filter_map(|(i, p)| match p.kind {
                Kind::Ribbon(r) if ribbon => Some((i, text(p), r)),
                Kind::PillName(r) if !ribbon => Some((i, text(p), r)),
                _ => None,
            })
            .collect();
        let rooms: Vec<(&str, [f32; 2])> = of.iter().map(|(_, t, r)| (t.as_str(), [r[2], r[3]])).collect();
        // B1088: a pill's name bigger on a phone (its box still holds it)
        let cap = if ribbon { RIBBON_LINE } else { PILL_LINE * phone };
        for ((i, t, r), f) in of.iter().zip(fit::fit_all(&rooms, cap)) {
            // a pill's name from the label's left (the face's side, on either half), a ribbon's centred
            let align = if ribbon { 0.5 } else { 0.0 };
            out[*i] = Some((t.clone(), f, *r, align));
        }
    }
    out
}

/// Sets each HUD's plates' names where their labels were ([`place`]), in the label's tint; F101: ribbons and pill
/// names as their lines in their rects, white.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn labels(
    plates: Res<Plates>,
    mut images: ResMut<Assets<Image>>,
    mut sizes: Local<std::collections::HashMap<String, ([f32; 2], f32)>>,
    mut made: Local<std::collections::HashMap<(String, u8), Handle<Image>>>,
    mut lines: Local<std::collections::HashMap<LineKey, (Handle<Image>, [f32; 2], f32)>>,
    mut q: Query<(&Label, &mut Node, &mut ImageNode, &mut Visibility)>,
    window: Query<&Window>,
    (args, mods): (Option<Res<crate::Args>>, Option<Res<crate::mods::MatchMod>>),
    device: Option<Res<hst_base::device::Device>>,
    (loading, rehearsal): (Query<(), With<crate::mode::Loading>>, Option<Res<Rehearsal>>),
) {
    let room = super::panel::Room::of(&window);
    // B1088: the portraits' names bigger on a phone (the score panel's and the boards'); the result screen as it was
    let k = phone::of(&window, device.as_deref());
    let phone = |h: usize| if h == RESULT { 1.0 } else { k };
    let character = |i: usize| args.as_deref().map_or_else(String::new, |a| super::match_stats::plate::character(a, mods.as_deref(), i));
    if !loading.is_empty() {
        let boards = rehearsal.as_deref().map_or(&[][..], |r| &r.0[..]);
        let sets = plates.0.iter().enumerate().map(|(h, p)| (h, &p[..])).chain(boards.iter().map(|p| (BOARDS, &p[..])));
        premake(sets, &character, &phone, &mut made, &mut lines, &mut images);
    }
    let fitted: [Vec<_>; 3] = std::array::from_fn(|h| fits(&plates.0[h], character, phone(h)));
    for (Label(h, k), mut node, mut img, mut vis) in &mut q {
        let Some((p, name)) = plates.0[*h].get(*k).map(|p| (p, p.text.as_str())) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        let ([x, y, w, hh], handle, rgb) = if let Some((_, f, rect, align)) = fitted[*h][*k].as_ref() {
            let (handle, size, top) = lines
                .entry(line_key(f, *align))
                .or_insert_with(|| line_image(&mut images, f, *align))
                .clone();
            (fit::place(f, size, top, *rect, *align), handle, [128.0; 3])
        } else {
            let (size, above) = *sizes.entry(name.to_string()).or_insert_with(|| tag_size(name, Style::Plate));
            let (at, squeeze) = place(p, size, above, phone(*h));
            let made = made.entry((name.to_string(), (squeeze * 20.0).round() as u8)).or_insert_with(|| {
                let h = images.add(tag_image(name, Style::Plate, squeeze));
                crate::mid_match_load::label(h.id(), || format!("name tag {name:?} at {squeeze:.2}"));
                h
            });
            (at, made.clone(), p.rgb)
        };
        if *h == PANEL {
            let [left, top, width, height] = room.place([x, y, w, hh]);
            super::widescreen::put(&mut node, left, top, width, height);
        } else {
            let placed = Node { left: Val::Percent(x / 6.4), top: Val::Percent(y / 4.48), width: Val::Percent(w / 6.4), height: Val::Percent(hh / 4.48), ..node.clone() };
            node.set_if_neq(placed);
        }
        if img.image != handle {
            img.image = handle;
        }
        let [r, g, b] = rgb.map(|c| (c / 128.0).min(1.0));
        let colour = Color::srgba(r, g, b, p.alpha / 128.0);
        if img.color != colour {
            img.color = colour;
        }
        vis.set_if_neq(Visibility::Inherited);
    }
}

/// A name-lines picture's cache key: its lines, line height, squeeze and alignment.
type LineKey = (Vec<String>, u32, u8, u8);

fn line_key(f: &fit::Fit, align: f32) -> LineKey {
    (f.lines.clone(), (f.h * 64.0).round() as u32, (f.squeeze * 20.0).round() as u8, (align * 2.0) as u8)
}

/// A name-lines picture, its size and top, made now.
fn line_image(images: &mut Assets<Image>, f: &fit::Fit, align: f32) -> (Handle<Image>, [f32; 2], f32) {
    let (img, size, top) = fit::image(f, align);
    let h = images.add(img);
    crate::mid_match_load::label(h.id(), || format!("name lines {:?} at {:.2}", f.lines, f.squeeze));
    (h, size, top)
}

/// B1093: under the loading screen, the pictures each HUD's plate set (`sets`: HUD, plates) can need made now: every
/// tag at each squeeze [`place`] can pick, and ribbons' and pill names' lines as [`labels`] fits them.
fn premake<'a>(
    sets: impl Iterator<Item = (usize, &'a [Plate])>,
    character: &impl Fn(usize) -> String,
    phone: &impl Fn(usize) -> f32,
    made: &mut std::collections::HashMap<(String, u8), Handle<Image>>,
    lines: &mut std::collections::HashMap<LineKey, (Handle<Image>, [f32; 2], f32)>,
    images: &mut Assets<Image>,
) {
    for (h, plates) in sets {
        for (p, fitted) in plates.iter().zip(fits(plates, character, phone(h))) {
            if let Some((_, f, _, align)) = fitted {
                lines.entry(line_key(&f, align)).or_insert_with(|| line_image(images, &f, align));
            } else if !p.text.is_empty() {
                for step in (CONDENSE * 20.0).round() as u8..=20 {
                    made.entry((p.text.clone(), step)).or_insert_with(|| images.add(tag_image(&p.text, Style::Plate, step as f32 / 20.0)));
                }
            }
        }
    }
}

/// Spawns the players' head tags (the name, else the slot's label): each its own quad (bottom edge on the anchor) and
/// material, as the markers.
fn setup(
    mut commands: Commands,
    g: Res<Game>,
    pads: Res<super::Pads>,
    names: Option<Res<Names>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut done: Local<bool>,
) {
    if *done || g.players.is_empty() {
        return;
    }
    *done = true;
    let quad = meshes.add(Rectangle::new(1.0, 1.0).mesh().build().translated_by(Vec3::Y * 0.5));
    for i in 0..g.players.len() {
        let slot = slot_label(pads.slot_of(i, g.players.len()).unwrap_or(4));
        let name = names.as_ref().and_then(|n| n.get(i)).unwrap_or(slot);
        let (size, _) = tag_size(name, Style::Head);
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(tag_image(name, Style::Head, 1.0))),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            double_sided: true,
            cull_mode: None,
            depth_bias: markers::LAST,
            ..default()
        });
        commands.spawn((Tag { i, material: material.clone(), size }, Mesh3d(quad.clone()), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, crate::twin_view::Billboard::TURNED));
    }
}

/// Hangs each head tag where its player's marker would be (`markers::draw`), the marker's height and the tag's
/// width at the marker's scale, tinted as the marker; the disc's markers stay hidden.
#[allow(clippy::type_complexity)]
fn draw(
    g: Res<Game>,
    colours: Option<Res<Colours>>,
    time: Res<Time<Fixed>>,
    cam: Query<&Transform, (With<crate::Orbit>, Without<Marker>, Without<Tag>)>,
    mut markers: Query<(&Marker, &mut Visibility), Without<Tag>>,
    mut tags: Query<(Entity, &Tag, &mut Transform, &mut Visibility), Without<Marker>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut second: crate::twin_view::Second,
    (window, device): (Query<&Window>, Option<Res<hst_base::device::Device>>),
) {
    for (_, mut vis) in &mut markers {
        *vis = Visibility::Hidden;
    }
    let (Ok(cam), Some(colours)) = (cam.single(), colours) else { return };
    let on = markers::shown(&g);
    let a = time.overstep_fraction();
    let t = g.cam.view.fov.tan();
    // B1088: bigger on a phone, growing up from the anchor
    let k = phone::of(&window, device.as_deref());
    for (e, tag, mut tr, mut vis) in &mut tags {
        let Some(p) = g.players.get(tag.i).filter(|_| on) else {
            *vis = Visibility::Hidden;
            continue;
        };
        let at = Vec3::from(p.prev).lerp(Vec3::from(p.pos), a);
        let anchor = Vec3::new(at.x, (g.reaches[tag.i].base + 0.65) * g.offbeat.scale(), -at.z);
        let pose = |cam: &Transform| {
            let s = markers::half_width((anchor - cam.translation).dot(*cam.forward()), t);
            // the marker's 40×32 cell is 2s × 1.68s
            let scale = Vec3::new(2.0 * s * k * tag.size[0] / HEAD[0], 2.0 * 0.84 * s * k * tag.size[1] / HEAD[1], 1.0);
            Transform { translation: anchor, rotation: cam.rotation, scale }
        };
        *tr = pose(cam);
        if let Some(c) = second.eye().copied() {
            second.pose(e, pose(&c));
        }
        let [r, gg, b] = colours.0[tag.i].map(|c| c as f32 / 128.0);
        let colour = Color::srgb(r, gg, b);
        // written only when it changes (B328)
        if materials.get(&tag.material).is_some_and(|mat| mat.base_color != colour)
            && let Some(mut mat) = materials.get_mut(&tag.material)
        {
            mat.base_color = colour;
        }
        *vis = Visibility::Visible;
    }
}

/// B671: the pause screen's score panel words (ours, in the menus' font): `words` white in an `ew`-px `edge`
/// outline, `h` disc px tall with it (a descender's tail inside), as wide as they need. The image (at `menu_art::art_k()`×)
/// and its width in disc px.
pub fn panel_words(words: &str, edge: [u8; 3], h: f32, ew: f32) -> (Image, f32) {
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    let l = Look { top: [255; 3], bottom: [255; 3], edge, ring: edge, ew, rw: 0.0, slant: 0.0 };
    let w = ink_width(&font, words, h - 2.0 * ew) + 2.0 * (ew + PAD);
    let k = menu_art::art_k() as f32;
    let mut out = Pixmap::new((w * k).ceil() as u32, (h * k).ceil() as u32).expect("panel words pixmap");
    menu_art::stamp(&mut out, &font, [PAD, 0.0, w - 2.0 * PAD, h], words, &l);
    (pixmap_image(out), w)
}

/// B671: `words` white on a `fill` pill `h` disc px tall (the words half its height, as much again either side of
/// them); the image (at `menu_art::art_k()`×) and its width in disc px.
pub fn panel_pill(words: &str, fill: [u8; 3], h: f32) -> (Image, f32) {
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    let l = Look { top: [255; 3], bottom: [255; 3], edge: [255; 3], ring: [255; 3], ew: 0.0, rw: 0.0, slant: 0.0 };
    let (th, side) = (h * 0.5, h * 0.5);
    // the caps one size whatever the words: a descender's tail hangs under them, into the pill's foot
    let cell = th * (1.0 + tail(&font, words));
    let tw = ink_width(&font, words, cell);
    let w = tw + 2.0 * side;
    let k = menu_art::art_k() as f32;
    let mut out = Pixmap::new((w * k).ceil() as u32, (h * k).ceil() as u32).expect("panel pill pixmap");
    let (pw, ph) = (out.width() as f32, out.height() as f32);
    menu_art::fill_rgb(&mut out, &menu_art::rounded(0.0, 0.0, pw, ph, ph / 2.0), fill, SkTransform::identity());
    menu_art::stamp(&mut out, &font, [side, (h - th) / 2.0, tw, cell], words, &l);
    (pixmap_image(out), w)
}

/// A descender's tail under the baseline as a share of the caps' height (0 without one).
fn tail(font: &ab_glyph::FontRef, words: &str) -> f32 {
    let (Some(path), Some(caps)) = (menu_art::text_path(font, words), menu_art::text_path(font, "H")) else { return 0.0 };
    if words.contains(['g', 'j', 'p', 'q', 'y']) { path.bounds().bottom().max(0.0) / -caps.bounds().top() } else { 0.0 }
}

/// How wide `words` set `h` disc px tall come out in `stamp` (caps, and a descender's tail, filling the height).
fn ink_width(font: &ab_glyph::FontRef, words: &str, h: f32) -> f32 {
    let (Some(path), Some(caps)) = (menu_art::text_path(font, words), menu_art::text_path(font, "H")) else { return 0.0 };
    let b = path.bounds();
    let tail = if words.contains(['g', 'j', 'p', 'q', 'y']) { b.bottom().max(0.0) } else { 0.0 };
    b.width() * h / (-caps.bounds().top() + tail)
}

/// B671a: the pause panel's Offbeat rules tab, in disc px: its rim (the score frame's own, drawn from its art by the
/// pause screen), padding, the label's cap
/// height, a chip's height (white ring included) and the gaps between chips and rows.
pub const TAB_RIM: f32 = 8.0;
const TAB_PAD: [f32; 2] = [4.0, 1.0];
const TAB_LABEL_H: f32 = 5.5;
pub const TAB_CHIP_H: f32 = 12.0;
const TAB_GAP: [f32; 2] = [4.0, 3.0];
const TAB_LABEL: &str = "OFFBEAT RULES";
const TAB_YELLOW: [u8; 3] = [0xf6, 0xd6, 0x4a];
const TAB_ORANGE: [u8; 3] = [0xf0, 0x7a, 0x2c];

/// B671a: where the tab's label (item 0) and each chip go, set in rows no wider than `max_w` (the tab's whole width,
/// rims included), a chip never split or dropped: each item's [x, y, w] from the tab's top left (the row's height is
/// `TAB_CHIP_H`), and the tab's size.
pub fn tab_flow(widths: &[f32], max_w: f32) -> (Vec<[f32; 3]>, [f32; 2]) {
    let left = TAB_RIM + TAB_PAD[0];
    let (mut x, mut y, mut right) = (left, TAB_RIM + TAB_PAD[1], 0.0f32);
    let mut out = Vec::with_capacity(widths.len());
    for &w in widths {
        if x > left && x + w > max_w - left {
            (x, y) = (left, y + TAB_CHIP_H + TAB_GAP[1]);
        }
        out.push([x, y, w]);
        right = right.max(x + w);
        x += w + TAB_GAP[0];
    }
    (out, [right + TAB_PAD[0] + TAB_RIM, y + TAB_CHIP_H + TAB_PAD[1]])
}

/// B671a: the tab's words: "OFFBEAT RULES" in yellow, then an orange, white-ringed chip per rule, wrapping into more
/// rows as `tab_flow` sets them, on clear ground (the pause screen draws the frame's own rim and fill under them). The
/// image (at `menu_art::art_k()`×) and its size in disc px.
pub fn rules_tab(chips: &[&str], max_w: f32) -> (Image, [f32; 2]) {
    let font = ab_glyph::FontRef::try_from_slice(menu_art::HEAVY).expect("menu font");
    let side = TAB_CHIP_H * 0.5;
    let th = TAB_CHIP_H * 0.5 - 1.0;
    let mut widths = vec![ink_width(&font, TAB_LABEL, TAB_LABEL_H)];
    widths.extend(chips.iter().map(|c| ink_width(&font, c, th * (1.0 + tail(&font, c))) + 2.0 * side));
    let (at, [w, h]) = tab_flow(&widths, max_w);
    let k = menu_art::art_k() as f32;
    let mut out = Pixmap::new((w * k).ceil() as u32, (h * k).ceil() as u32).expect("rules tab pixmap");
    let id = SkTransform::identity();
    let look = |c: [u8; 3]| Look { top: c, bottom: c, edge: c, ring: c, ew: 0.0, rw: 0.0, slant: 0.0 };
    let [x, y, lw] = at[0];
    menu_art::stamp(&mut out, &font, [x, y + (TAB_CHIP_H - TAB_LABEL_H) / 2.0, lw, TAB_LABEL_H], TAB_LABEL, &look(TAB_YELLOW));
    for (c, &[x, y, cw]) in chips.iter().zip(&at[1..]) {
        menu_art::fill_rgb(&mut out, &menu_art::rounded(x * k, y * k, (x + cw) * k, (y + TAB_CHIP_H) * k, TAB_CHIP_H * k / 2.0), [255; 3], id);
        let ring = 1.0;
        let inner = menu_art::rounded((x + ring) * k, (y + ring) * k, (x + cw - ring) * k, (y + TAB_CHIP_H - ring) * k, (TAB_CHIP_H / 2.0 - ring) * k);
        menu_art::fill_rgb(&mut out, &inner, TAB_ORANGE, id);
        let cell = th * (1.0 + tail(&font, c));
        menu_art::stamp(&mut out, &font, [x + side, y + (TAB_CHIP_H - th) / 2.0, cw - 2.0 * side, cell], c, &look([255; 3]));
    }
    (pixmap_image(out), [w, h])
}

fn pixmap_image(out: Pixmap) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let size = Extent3d { width: out.width(), height: out.height(), depth_or_array_layers: 1 };
    Image::new(size, TextureDimension::D2, menu_art::unpremultiply(out), TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::RENDER_WORLD)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B1176: `--no-hud` takes the head tags (1P..4P, COM, names) down.
    #[test]
    fn no_hud_covers_the_head_tags() {
        let mut w = World::new();
        let e = w.spawn(Tag { i: 0, material: Handle::default(), size: HEAD }).id();
        let mut q = w.query_filtered::<Entity, crate::play::no_hud::Heads>();
        assert!(q.iter(&w).any(|x| x == e));
    }

    /// B671a: the rules tab sets its items in rows no wider than it may be, each whole and in order, a new row under
    /// the last; one row is a chip's height and the padding.
    #[test]
    fn rules_tab_wraps() {
        let (at, [w, h]) = tab_flow(&[60.0, 40.0, 40.0], 400.0);
        assert_eq!((at.iter().map(|a| a[1]).collect::<Vec<_>>(), h), (vec![9.0; 3], 9.0 + TAB_CHIP_H + 1.0));
        assert_eq!(w, 12.0 + 60.0 + 4.0 + 40.0 + 4.0 + 40.0 + 12.0);
        let widths = [60.0, 40.0, 45.0, 40.0, 30.0, 30.0, 50.0, 30.0];
        let (at, [w, h]) = tab_flow(&widths, 150.0);
        assert!(w <= 150.0 && at.iter().all(|a| a[0] + a[2] <= 150.0 - 12.0));
        let rows: Vec<f32> = at.iter().map(|a| a[1]).collect();
        assert!(rows.windows(2).all(|r| r[1] >= r[0]) && rows[7] > rows[0]);
        assert_eq!(h, rows[7] + TAB_CHIP_H + 1.0);
        // a chip too wide for any row still shows, on its own
        let (at, _) = tab_flow(&[60.0, 200.0], 150.0);
        assert_eq!((at[1][0], at[1][2]), (12.0, 200.0));
        // every rule on fits the pause panel's tab in two rows at most
        let all = ["Bounce", "Slow-mo", "Turbo", "Ghost", "Tiny", "Fast", "Sweet spot", "All F"];
        let (img, [w, h]) = rules_tab(&all, 424.0);
        assert!(w <= 424.0 && h <= 9.0 + 2.0 * TAB_CHIP_H + 3.0 + 1.0 && img.width() > 0);
    }

    #[test]
    fn parse() {
        let n = Names::parse("ANNA,,BO B");
        assert_eq!(n.get(0), Some("ANNA"));
        assert_eq!(n.get(1), None);
        assert_eq!(n.get(2), Some("BO B"));
        assert_eq!(n.get(3), None);
    }

    /// Every player's slot label comes out of the quads: a named human's as the name, a nameless one's and a COM's
    /// as its label; other quads stay.
    #[test]
    fn takes_slot_labels() {
        let names = Names::parse("ANNA,,BO");
        // players 0..3 on slots 1, 0, 4 (COM), and slot labels for each plus another quad
        let mut quads = vec![(Some(1), 10.0), (Some(0), 20.0), (Some(4), 30.0), (None, 40.0)];
        let got = take(&mut quads, Some(&names), &[1, 0, 4], 0.0, |q| q.0, |q| ([q.1, 0.0, 40.0, 24.0], [0.0, 0.0, 40.0, 24.0], [128.0; 3], 128.0));
        assert_eq!(got.iter().map(|p| (p.text.as_str(), p.named, p.dst[0])).collect::<Vec<_>>(), [("ANNA", true, 10.0), ("1P", false, 20.0), ("COM", false, 30.0)]);
        assert_eq!(quads.iter().map(|q| q.1).collect::<Vec<_>>(), [40.0]);
    }

    /// F101: on a pill (room past its label) a named player's tag stays, smaller, and the name gets the rank row
    /// under it, from the label's words to the room's end; a ribbon-shaped label is a ribbon, the player's name or
    /// (empty) their character's; elsewhere the name takes the label's place.
    #[test]
    fn named_pills_keep_their_tag() {
        let names = Names::parse("ANNA,,BO");
        let mut quads = vec![(Some(1), [100.0, 100.0, 40.0, 24.0]), (Some(0), [200.0, 100.0, 82.0, 40.0]), (Some(4), [300.0, 100.0, 40.0, 24.0])];
        let got = take(&mut quads, Some(&names), &[1, 0, 4], 32.0, |q| q.0, |q| (q.1, [0.0, 0.0, 40.0, 24.0], [128.0; 3], 128.0));
        let kinds: Vec<_> = got.iter().map(|p| (p.text.as_str(), p.kind)).collect();
        assert_eq!(kinds, [("2P", Kind::SmallTag), ("ANNA", Kind::PillName([104.0, 116.0, 68.0, 30.0])), ("", Kind::Ribbon([200.0, 100.0, 82.0, 40.0])), ("COM", Kind::Tag)]);
        // two CPUs' ribbons: each its own player
        let mut quads = vec![(Some(4), [0.0, 0.0, 82.0, 34.0]), (Some(4), [0.0, 50.0, 82.0, 34.0])];
        let got = take(&mut quads, None, &[0, 4, 1, 4], 0.0, |q| q.0, |q| (q.1, [0.0, 0.0, 40.0, 24.0], [128.0; 3], 128.0));
        assert_eq!(got.iter().map(|p| p.player).collect::<Vec<_>>(), [1, 3]);
        let mut quads = vec![(Some(1), [100.0, 100.0, 40.0, 24.0])];
        let got = take(&mut quads, Some(&names), &[1], 0.0, |q| q.0, |q| (q.1, [0.0, 0.0, 40.0, 24.0], [128.0; 3], 128.0));
        assert_eq!(got.iter().map(|p| (p.text.as_str(), p.kind)).collect::<Vec<_>>(), [("ANNA", Kind::Tag)]);
        // the small tag's words sit at the cell's top, 0.7 of the tag's height
        let ([_, t, _, h], _) = place(&got[0].clone().with(Kind::SmallTag), [30.0, PLATE_H], 0.0, 1.0);
        assert!((t - 103.0).abs() < 1e-3 && (h - 0.7 * PLATE_H).abs() < 1e-3, "{t} {h}");
        // B1088: on a phone bigger, up to 0.9, its words' top still 3 px into the cell
        let ([_, t, _, h], _) = place(&got[0].clone().with(Kind::SmallTag), [30.0, PLATE_H], 0.0, 1.6);
        assert!((t - 103.0).abs() < 1e-3 && (h - 0.9 * PLATE_H).abs() < 1e-3, "{t} {h}");
    }

    /// A plate's name starts where the label's words did (left half) or ends where they did (right half); a long
    /// one is condensed to 0.85, then shrinks into the cell's room round the middle.
    #[test]
    fn plates_fit_their_cells() {
        let plate = |x: f32, extra: f32| Plate { text: String::new(), named: true, dst: [x, 100.0, 80.0, 48.0], src: [0.0, 0.0, 40.0, 24.0], rgb: [128.0; 3], alpha: 128.0, extra, player: 0, kind: Kind::Tag };
        let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3);
        // 30 wide in 36 + 40 of room: whole, its middle on the words' middle
        let (r, squeeze) = place(&plate(100.0, 40.0), [30.0, PLATE_H], 0.0, 1.0);
        assert!(close(r, [108.0, 100.0 + 2.0 * (4.0 + PLATE_H / 2.0) - PLATE_H, 60.0, 2.0 * PLATE_H]) && squeeze == 1.0, "{r:?}");
        // right half: no extra, condensed to 0.9 of 30 into 34... whole at 30 ending where the words did
        let ([l, _, w, _], squeeze) = place(&plate(400.0, 40.0), [36.0, PLATE_H], 0.0, 1.0);
        assert!((l + w - (400.0 + 34.0 * 2.0)).abs() < 1e-3 && squeeze == 0.90, "{l} {w} {squeeze}");
        // 72 wide in 36: condensed to 0.85, then shrunk, its middle still the words'
        let ([_, t, _, h], squeeze) = place(&plate(100.0, 0.0), [72.0, PLATE_H], 0.0, 1.0);
        assert!(squeeze == 0.85 && (h - 2.0 * PLATE_H * 36.0 / (72.0 * 0.85)).abs() < 1e-3 && (t + h / 2.0 - (100.0 + 2.0 * (4.0 + PLATE_H / 2.0))).abs() < 1e-3, "{t} {h}");
    }

    /// B648: on the game and set boards (no room past a label: its stripe's bar) every slot's label, COM the widest,
    /// stays in its 40-px slot on either side: the left plate's label at 208 or 144, the right one's at 392 or 456.
    #[test]
    fn board_labels_stay_in_their_slots() {
        for s in 0..5 {
            let text = slot_label(s);
            let (size, above) = tag_size(text, Style::Plate);
            for x in [208.0, 144.0, 392.0, 456.0] {
                let p = Plate { text: text.into(), named: false, dst: [x, 278.0, 40.0, 24.0], src: [s as f32 * 40.0, 0.0, 40.0, 24.0], rgb: [128.0; 3], alpha: 128.0, extra: 0.0, player: 0, kind: Kind::Tag };
                let ([l, _, w, _], _) = place(&p, size, above, 1.0);
                assert!(l >= x - 1e-3 && l + w <= x + 40.0 + 1e-3, "{text} at {x}: {l}..{}", l + w);
            }
        }
    }

    impl Plate {
        fn with(mut self, kind: Kind) -> Self {
            self.kind = kind;
            self
        }
    }

    /// B541: "1P" set as either tag comes out the size of the disc's own (the head cell 40×32; the plate's words
    /// 25–28 px across with their outline, 19 tall), a six-letter name is wider but no taller, and an accent or a
    /// descender gets its own rows. `HST_TAG_ART=DIR` saves the tags as PNGs to look at.
    #[test]
    fn tags_are_the_originals_size() {
        let (head, _) = tag_size("1P", Style::Head);
        assert_eq!(head, HEAD);
        let ([w, h], above) = tag_size("1P", Style::Plate);
        assert!((25.0..=32.0).contains(&w) && h == 19.0 && above == 0.0, "{w} {h} {above}");
        let ([w, h], _) = tag_size("WWWWWW", Style::Head);
        assert!(w > 80.0 && h == HEAD[1], "{w} {h}");
        let ([_, h], above) = tag_size("Éy", Style::Plate);
        assert!(above > 0.0 && h > 19.0 + above, "{h} {above}");
        for (name, style) in [("1P", Style::Head), ("ANNA", Style::Head), ("WWWWWW", Style::Head), ("Jégy", Style::Head), ("1P", Style::Plate), ("KIM-LI", Style::Plate), ("Jégy", Style::Plate), ("Grass", Style::Plate)] {
            let img = tag_image(name, style, 1.0);
            let k = menu_art::art_k() as f32;
            let ([w, h], _) = tag_size(name, style);
            assert_eq!((img.width(), img.height()), ((w * k).ceil() as u32, (h * k).ceil() as u32));
            let px = img.data.as_ref().unwrap();
            // white words, a darker outline: both there
            assert!(px.chunks(4).any(|c| c == [255, 255, 255, 255]) && px.chunks(4).any(|c| c[3] == 255 && c[0] < 100), "{name}");
            if let Ok(dir) = std::env::var("HST_TAG_ART") {
                let _ = image::save_buffer(format!("{dir}/{name}-{style:?}.png"), px, img.width(), img.height(), image::ColorType::Rgba8);
            }
        }
    }
}
