//! The menus' letters, set from our own font (M PLUS Rounded 1c Bold, OFL) at `K`×: every letter `word_label::FONT`
//! has, twice: plain, and again with its dark outline round it, so outlined words are one quad a letter with a
//! clean round ring (B646a: kept as two channels, `hud_gamma::letters`; draw it with that colour). Units are the disc sheet's: a line is 32 high, the baseline 28 down, a capital 22 tall.
//! B1180: while the names shown are the Japanese disc's (`hst_data::names::kana`), the katakana and ・ ー too, as a
//! block of their own under the sheet (its plain letters, then the outlined ones as far down as the sheet's), so the
//! sheet only grows for that disc.

use super::menu_art::{BOLD, K, kana_for};
#[cfg(test)]
use super::menu_art::{outline, text_path, unpremultiply};
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use std::collections::HashMap;
#[cfg(test)]
use tiny_skia::{Color as SkColor, Paint, Pixmap, Transform};

/// Room round each letter's line box (units): its outline and the odd accent above a capital.
pub const PAD: f32 = 8.0;
/// The outline's width (units): 2 px at a 16-px line, 4 on a 32-px title, thick as the original's.
#[cfg(test)]
const RING: f32 = 4.0;
/// The outline's colour (the menus' near-black).
#[cfg(test)]
const INK: u8 = crate::hud_gamma::LETTER_INK;
#[cfg(test)]
const BASELINE: f32 = 28.0;
const CAP: f32 = 22.0;
/// The sheet's width (units).
const WIDE: f32 = 1024.0;

/// Each letter's pen origin on the plain half (x, line top) and its advance, and how far down the outlined half is.
pub struct Glyphs {
    pub map: HashMap<char, (f32, f32, f32)>,
    pub outlined: f32,
}

/// Where each letter goes, without drawing it: with the katakana while the names shown are in kana.
pub fn glyphs() -> &'static Glyphs {
    glyphs_for(hst_data::names::kana())
}

/// [`glyphs`], with the katakana or without.
fn glyphs_for(kana: bool) -> &'static Glyphs {
    static G: [std::sync::OnceLock<Glyphs>; 2] = [std::sync::OnceLock::new(), std::sync::OnceLock::new()];
    G[kana as usize].get_or_init(|| {
        let mut g = layout().0;
        if kana {
            g.map.extend(kana_block().0.iter().map(|(&c, &at)| (c, at)));
        }
        g
    })
}

fn layout() -> (Glyphs, f32, f32) {
    let font = ab_glyph::FontRef::try_from_slice(BOLD).expect("menu font");
    let em = em(&font);
    let (map, half) = lay_out(&font, em, &super::word_label::FONT.concat(), 0.0);
    (Glyphs { map, outlined: half }, em, half)
}

/// `letters` in rows across the sheet from `top` down (units), each in its cell (an em of `em` units): where each
/// goes, and the rows' height. A letter the font lacks is left out.
fn lay_out(font: &ab_glyph::FontRef, em: f32, letters: &str, top: f32) -> (HashMap<char, (f32, f32, f32)>, f32) {
    use ab_glyph::Font;
    let unit = em / font.units_per_em().unwrap_or(1000.0);
    let (mut x, mut y, mut map) = (0.0, top, HashMap::new());
    let line = 32.0 + 2.0 * PAD;
    for ch in letters.chars() {
        let id = font.glyph_id(ch);
        if id.0 == 0 || map.contains_key(&ch) {
            continue;
        }
        let adv = (font.h_advance_unscaled(id) * unit).round();
        if x + adv + 2.0 * PAD > WIDE {
            (x, y) = (0.0, y + line);
        }
        map.insert(ch, (x + PAD, y + PAD, adv));
        x += adv + 2.0 * PAD;
    }
    (map, y + line - top)
}

/// B1180: the katakana and ・ ー, the letters `hst_data::names::is_kana` says the Japanese disc's names hold.
fn kana_letters() -> String {
    ('\u{30a1}'..='\u{30f6}').chain(['・', 'ー']).collect()
}

/// B1180: the kana block's letters (placed from the sheet's foot down, as [`Glyphs::map`]) and the block's height:
/// their plain rows, then room down to their outlined ones, [`Glyphs::outlined`] under them as on the sheet.
fn kana_block() -> &'static (HashMap<char, (f32, f32, f32)>, f32) {
    static B: std::sync::OnceLock<(HashMap<char, (f32, f32, f32)>, f32)> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let (_, em, half) = layout();
        let font = kana_for(&ab_glyph::FontRef::try_from_slice(BOLD).expect("menu font"));
        let (map, rows) = lay_out(font, em, &kana_letters(), 2.0 * half);
        (map, half + rows)
    })
}

/// The sheet's height (units): both halves, and the kana block under them if `kana`.
fn high(kana: bool) -> f32 {
    2.0 * glyphs_for(false).outlined + if kana { kana_block().1 } else { 0.0 }
}

/// The font's size (units an em) that makes a capital `CAP` tall.
fn em(font: &ab_glyph::FontRef) -> f32 {
    use ab_glyph::Font;
    let h = font.outline(font.glyph_id('H')).map_or(0.7 * font.units_per_em().unwrap_or(1000.0), |o| (o.bounds.max.y - o.bounds.min.y).abs());
    CAP * font.units_per_em().unwrap_or(1000.0) / h
}

static KEPT: std::sync::Mutex<Option<Handle<Image>>> = std::sync::Mutex::new(None);

/// B1002: lets go of the kept sheet, so the next [`image`] builds it again. Its pixels went to the GPU and aren't
/// kept on the CPU, so a graphics device made again after a loss can't be given the old one.
pub fn forget() {
    *KEPT.lock().unwrap() = None;
}

/// The sheet ([`glyphs`] says where each letter is), its levels down to a quarter, `textures::ours` scaled.
/// B645: built once and kept: the menus and the match's pause screen each want it, and drawing it again on every
/// switch between them (a 4096-wide sheet and its levels) was the biggest part of a start's memory peak in the browser,
/// where the heap never shrinks. B1180: with the kana block while the names are in kana (load the disc's names, as
/// `hst_data::names::load`, first): a new sheet when that changes, as [`glyphs`]' letters do.
pub fn image(images: &mut Assets<Image>) -> Handle<Image> {
    let mut kept = KEPT.lock().unwrap();
    let k = scale();
    let kana = hst_data::names::kana();
    // the sheet's own size, so a handle another app's store gave out (tests) isn't taken for it
    let size = ((WIDE * k as f32) as u32, (high(kana) * k as f32) as u32);
    if let Some(h) = kept.as_ref().filter(|h| images.get(h.id()).is_some_and(|i| (i.width(), i.height()) == size)) {
        return h.clone();
    }
    let handle = images.add(baked(k, kana));
    crate::textures::ours(handle.id(), Vec2::splat(k as f32));
    *kept = Some(handle.clone());
    handle
}

/// The sheet's scale: `K`, or half that where memory is short (B644: 2048 px wide, ~12 MB with its levels instead of
/// ~50; the menus' text is at most 2× the disc's on a phone's screen, so it looks the same there).
fn scale() -> u32 {
    if crate::textures::low_memory() { K / 2 } else { K }
}

/// B646b: the sheet as baked into the game ([`BAKED`]), every level read straight into one buffer sized for them
/// all: no drawing or filtering at start, and nothing held beside the sheet but the PNG decoder's own state.
/// B1180: with `kana`, each level's kana block ([`BAKED_KANA`]) read in under it.
fn baked(k: u32, kana: bool) -> Image {
    let w = (WIDE * k as f32) as u32;
    let h = (high(kana) * k as f32) as u32;
    let levels = crate::mips::levels_to_1x(k as f32 / 0.25);
    let pick = |baked: &[(u32, &'static [u8])]| baked.iter().find(|b| b.0 == k).expect("a baked letter sheet at this scale").1;
    let mut data = Vec::with_capacity(crate::mips::room(w, h, levels) / 2);
    let main_h = (2.0 * glyphs_for(false).outlined * k as f32) as u32;
    let mut parts = vec![(pick(&BAKED), (w, main_h))];
    if kana {
        parts.push((pick(&BAKED_KANA), (w, h - main_h)));
    }
    for _ in 0..levels {
        // a level's rows: the sheet's, then the kana block's (each its own levels, the pad round every letter keeping
        // one's filter off the other's)
        for (rest, size) in &mut parts {
            read_level(rest, *size, &mut data);
            *size = ((size.0 / 2).max(1), (size.1 / 2).max(1));
        }
    }
    let mut img = Image::new_uninit(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
    img.data = Some(data);
    img.texture_descriptor.mip_level_count = levels;
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { mipmap_filter: ImageFilterMode::Linear, ..ImageSamplerDescriptor::linear() });
    img
}

/// A baked level (its length, `u32` little-endian, then a grey-and-alpha PNG of `size`) off the front of `rest`, its
/// texels onto `data`.
fn read_level(rest: &mut &[u8], size: (u32, u32), data: &mut Vec<u8>) {
    use image::ImageDecoder;
    let n = u32::from_le_bytes(rest[..4].try_into().expect("baked letter sheet")) as usize;
    let png = image::codecs::png::PngDecoder::new(std::io::Cursor::new(&rest[4..4 + n])).expect("baked letter sheet");
    assert_eq!((png.dimensions(), png.color_type()), (size, image::ColorType::La8), "baked letter sheet is stale: {STALE}");
    let at = data.len();
    data.resize(at + size.0 as usize * size.1 as usize * 2, 0);
    png.read_image(&mut data[at..]).expect("baked letter sheet");
    *rest = &rest[4 + n..];
}

/// The sheet at each scale ([`scale`]) as `sheet` and `two_channels` make it, baked by `bake` (tests): in git, since
/// it's drawn from our own font. `baked_sheets_are_current` fails when they no longer match what the code draws.
static BAKED: [(u32, &[u8]); 2] = [
    (K, include_bytes!("../../../hst/assets/fonts/letters-k4.bin")),
    (K / 2, include_bytes!("../../../hst/assets/fonts/letters-k2.bin")),
];
/// B1180: the kana block at each scale, as `kana_sheet` draws it, baked the same way.
static BAKED_KANA: [(u32, &[u8]); 2] = [
    (K, include_bytes!("../../../hst/assets/fonts/letters-kana-k4.bin")),
    (K / 2, include_bytes!("../../../hst/assets/fonts/letters-kana-k2.bin")),
];
const STALE: &str = "redraw it with HST_BAKE_LETTERS=1 tools/check.sh -p hst-play baked_sheets_are_current";

#[cfg(test)]
fn sheet(k: u32) -> Image {
    let (g, _, half) = layout();
    draw(k, &g.map, 0.0, 2.0 * half)
}

#[cfg(test)]
/// B1180: the kana block alone, from the sheet's foot ([`kana_block`]).
fn kana_sheet(k: u32) -> Image {
    let (map, rows) = kana_block();
    draw(k, map, high(false), *rows)
}

#[cfg(test)]
/// `letters` drawn plain and again outlined [`Glyphs::outlined`] under them, on a sheet `rows` high (units) whose top
/// is `top` units down the whole one; and its levels.
fn draw(k: u32, letters: &HashMap<char, (f32, f32, f32)>, top: f32, rows: f32) -> Image {
    use ab_glyph::Font;
    let font = ab_glyph::FontRef::try_from_slice(BOLD).expect("menu font");
    let (_, em, half) = layout();
    let k = k as f32;
    let (w, h) = ((WIDE * k) as u32, (rows * k) as u32);
    let levels = crate::mips::levels_to_1x(k / 0.25);
    // B646: its buffer has room for the levels from the start, so they go in without it being copied to a bigger one
    let mut px = Vec::with_capacity(crate::mips::room(w, h, levels));
    px.resize(w as usize * h as usize * 4, 0);
    let mut out = Pixmap::from_vec(px, tiny_skia::IntSize::from_wh(w, h).expect("glyph sheet")).expect("glyph sheet");
    let s = em / font.units_per_em().unwrap_or(1000.0) * k;
    let mut white = Paint::default();
    white.set_color(SkColor::WHITE);
    let ink = SkColor::from_rgba8(INK, INK, INK, 255);
    for (&ch, &(x, y, _)) in letters {
        // a kana from the kana font of this weight (`text_path`)
        let Some(path) = text_path(&font, &ch.to_string()) else { continue };
        for (top, ring) in [(y - top, false), (y - top + half, true)] {
            let at = Transform::from_scale(s, s).post_translate(x * k, (top + BASELINE) * k);
            if ring && let Some(p) = path.clone().transform(at) {
                outline(&mut out, &p, ink, RING * k);
            }
            out.fill_path(&path, &white, tiny_skia::FillRule::Winding, at, None);
        }
    }
    let img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, unpremultiply(out), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    crate::mips::MipSteps::new(img, levels, None, 1.5).finish()
}

#[cfg(test)]
/// B646a: the sheet (`Rgba8UnormSrgb`, straight, all its levels) as `Rg8Unorm` in the same buffer: R the white's
/// coverage, G the letter's, linear and premultiplied (`hud_gamma::letters`): half the bytes, here and on the GPU.
/// Each texel is white over the ink, so its colour and alpha say how much of each it holds.
fn two_channels(mut img: Image) -> Image {
    let ink = crate::hud_gamma::letter_ink();
    let lin: [f32; 256] = std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    });
    if let Some(data) = img.data.as_mut() {
        let n = data.len() / 4;
        // texel i's two bytes land at or before its own four, so it's read before anything writes over it
        for i in 0..n {
            let (c, a) = (data[i * 4], data[i * 4 + 3]);
            let cover = a as f32 / 255.0;
            let white = ((lin[c as usize] - ink) / (1.0 - ink) * cover).clamp(0.0, cover);
            (data[i * 2], data[i * 2 + 1]) = ((white * 255.0 + 0.5) as u8, a);
        }
        data.truncate(n * 2);
        data.shrink_to_fit();
    }
    img.texture_descriptor.format = TextureFormat::Rg8Unorm;
    img
}

#[cfg(test)]
/// A sheet's levels as baked: each one a grey-and-alpha PNG (grey the white's coverage, alpha the letter's: the
/// `Rg8Unorm` texels as they are) after its length (`u32`, little-endian).
fn bake(img: &Image) -> Vec<u8> {
    use image::ImageEncoder;
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let (mut w, mut h) = (img.width(), img.height());
    let data = img.data.as_deref().unwrap_or_default();
    let (mut at, mut out) = (0, Vec::new());
    for _ in 0..img.texture_descriptor.mip_level_count {
        let n = w as usize * h as usize * 2;
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Best, FilterType::Adaptive)
            .write_image(&data[at..at + n], w, h, image::ExtendedColorType::La8)
            .expect("baked letter sheet");
        out.extend_from_slice(&(png.len() as u32).to_le_bytes());
        out.extend_from_slice(&png);
        (at, w, h) = (at + n, (w / 2).max(1), (h / 2).max(1));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A baked file's levels as one `Rg8Unorm` image (its sampler as [`baked`] gives it).
    fn read_baked(mut file: &[u8], (w, h): (u32, u32), levels: u32) -> Image {
        let (mut data, mut size) = (Vec::new(), (w, h));
        for _ in 0..levels {
            read_level(&mut file, size, &mut data);
            size = ((size.0 / 2).max(1), (size.1 / 2).max(1));
        }
        let mut img = Image::new_uninit(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, TextureFormat::Rg8Unorm, RenderAssetUsages::RENDER_WORLD);
        img.data = Some(data);
        img.texture_descriptor.mip_level_count = levels;
        img.sampler = baked(K / 2, false).sampler;
        img
    }

    /// B646b: the baked sheets are what the code draws now (font, `FONT`, layout, outline, levels): exact but for the
    /// odd texel a step off (another machine's float maths in the filter). With `HST_BAKE_LETTERS=1` it rewrites them.
    #[test]
    fn baked_sheets_are_current() {
        let bake_them = std::env::var("HST_BAKE_LETTERS").is_ok_and(|v| v == "1");
        for (k, kana) in BAKED.iter().map(|b| (b.0, false)).chain(BAKED_KANA.iter().map(|b| (b.0, true))) {
            let drawn = two_channels(if kana { kana_sheet(k) } else { sheet(k) });
            if bake_them {
                let path = format!("{}/../hst/assets/fonts/letters-{}k{k}.bin", env!("CARGO_MANIFEST_DIR"), if kana { "kana-" } else { "" });
                std::fs::write(&path, bake(&drawn)).unwrap();
                continue;
            }
            let file = if kana { &BAKED_KANA } else { &BAKED }.iter().find(|b| b.0 == k).unwrap().1;
            let read = read_baked(file, (drawn.width(), drawn.height()), drawn.texture_descriptor.mip_level_count);
            let dims = |i: &Image| (i.width(), i.height(), i.texture_descriptor.mip_level_count, i.texture_descriptor.format);
            assert_eq!(dims(&read), dims(&drawn), "{STALE}");
            let (a, b) = (read.data.as_ref().unwrap(), drawn.data.as_ref().unwrap());
            assert_eq!(a.len(), b.len(), "{STALE}");
            let off: Vec<u8> = a.iter().zip(b).map(|(x, y)| x.abs_diff(*y)).filter(|&d| d > 0).collect();
            assert!(off.iter().all(|&d| d <= 2) && off.len() * 1000 <= a.len(), "{} of {} bytes differ (most {}): {STALE}", off.len(), a.len(), off.iter().max().unwrap_or(&0));
            assert!(matches!(&read.sampler, ImageSampler::Descriptor(d) if d.mipmap_filter == ImageFilterMode::Linear));
        }
    }

    /// Every letter a name can hold is on the sheet, none overlapping the next or running off it.
    #[test]
    fn every_letter_has_its_own_cell() {
        let g = glyphs();
        let missing: String = super::super::word_label::FONT.concat().chars().filter(|c| !g.map.contains_key(c)).collect();
        assert!(missing.chars().all(|c| "˜".contains(c)), "missing {missing}");
        let mut cells: Vec<_> = g.map.values().map(|&(x, y, a)| (y, x - PAD, x + a + PAD)).collect();
        cells.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for w in cells.windows(2) {
            assert!(w[0].0 != w[1].0 || w[0].2 <= w[1].1, "{w:?} overlap");
        }
        assert!(cells.iter().all(|c| c.2 <= WIDE));
    }

    /// B1180: with kana, every katakana and ・ ー has its own cell in the block under the sheet, the sheet's own letters
    /// where they were; without, none.
    #[test]
    fn kana_have_their_own_cells_under_the_sheet() {
        let (plain, with) = (glyphs_for(false), glyphs_for(true));
        assert!(kana_letters().chars().all(|c| !plain.map.contains_key(&c)));
        assert!(plain.map.iter().all(|(c, at)| with.map.get(c) == Some(at)));
        assert_eq!(plain.outlined, with.outlined);
        let foot = 2.0 * plain.outlined;
        let mut cells = Vec::new();
        for c in kana_letters().chars() {
            let &(x, y, a) = with.map.get(&c).unwrap_or_else(|| panic!("no {c}"));
            // its outlined copy, `outlined` under it, inside the block too
            assert!(y - PAD >= foot && y - PAD + 32.0 + 2.0 * PAD + with.outlined <= high(true) && x + a + PAD <= WIDE, "{c} at {x},{y}");
            cells.push((y, x - PAD, x + a + PAD));
        }
        cells.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(cells.windows(2).all(|w| w[0].0 != w[1].0 || w[0].2 <= w[1].1), "kana cells overlap");
    }

    /// B1180: the sheet with kana is the sheet as ever, its levels each with the kana block's under them: エ inked
    /// plain and outlined where [`glyphs`] puts it, and the sheet's part the same bytes as the sheet without kana.
    #[test]
    fn the_kana_sheet_holds_the_sheet_and_the_kana() {
        let k = K / 2;
        let (with, without) = (baked(k, true), baked(k, false));
        let kf = k as f32;
        assert_eq!((with.width(), with.height()), ((WIDE * kf) as u32, (high(true) * kf) as u32));
        assert_eq!(with.texture_descriptor.mip_level_count, without.texture_descriptor.mip_level_count);
        let (a, b) = (with.data.as_ref().unwrap(), without.data.as_ref().unwrap());
        assert_eq!(a.len(), crate::mips::room(with.width(), with.height(), with.texture_descriptor.mip_level_count) / 2);
        assert_eq!(a[..(without.width() * without.height() * 2) as usize], b[..(without.width() * without.height() * 2) as usize]);
        let (x, y, adv) = glyphs_for(true).map[&'エ'];
        // the coverage of the texel at (u, v) units, level 0
        let cover = |u: f32, v: f32| a[(((v * kf) as u32 * with.width() + (u * kf) as u32) * 2 + 1) as usize];
        // エ's middle stroke: across its middle at the cap's height
        let inked = |top: f32| (0..adv as u32).any(|i| cover(x + i as f32, top + BASELINE - CAP / 2.0) > 128);
        assert!(inked(y) && inked(y + glyphs_for(true).outlined), "エ plain and outlined");
        assert_eq!(cover(x - PAD / 2.0, y + 2.0), 0, "the pad round it is clear");
    }

    /// B1180: words in either weight take a katakana from its kana font: エレノア comes out four letters wide.
    #[test]
    fn katakana_words_have_outlines() {
        for font in [BOLD, super::super::menu_art::HEAVY] {
            let font = ab_glyph::FontRef::try_from_slice(font).unwrap();
            let one = text_path(&font, "エ").unwrap().bounds().width();
            let name = text_path(&font, "エレノア").unwrap().bounds();
            assert!(one > 500.0 && name.width() > 3.0 * one && name.top() < -600.0, "{:?}", name);
        }
    }

    /// B644: the low-memory sheet is the same layout at half the scale: a quarter of the pixels, `H` still drawn where
    /// [`glyphs`] puts it.
    #[test]
    fn the_half_scale_sheet_keeps_the_layout() {
        let k = K / 2;
        let img = sheet(k);
        let half = glyphs().outlined;
        assert_eq!((img.width(), img.height()), ((WIDE * k as f32) as u32, (2.0 * half * k as f32) as u32));
        let (x, y, adv) = glyphs().map[&'H'];
        let kf = k as f32;
        let px = |u: f32, v: f32| img.data.as_ref().unwrap()[(((v * kf) as u32 * img.width() + (u * kf) as u32) * 4 + 3) as usize];
        assert!(px(x + adv / 2.0 - 0.0, y + BASELINE - CAP / 2.0) > 0 || px(x + 3.0, y + BASELINE - CAP / 2.0) > 0, "H's stem or bar");
        assert_eq!(px(x - PAD / 2.0, y + 2.0), 0, "the pad round it is clear");
    }

    /// B645: the sheet is drawn once and handed out again while its store holds it; a store that doesn't gets its own.
    #[test]
    fn the_sheet_is_drawn_once() {
        let mut images = Assets::<Image>::default();
        let a = image(&mut images);
        assert_eq!(image(&mut images), a);
        assert_eq!(images.len(), 1);
        let mut other = Assets::<Image>::default();
        let b = image(&mut other);
        assert!(other.get(&b).is_some_and(|i| i.data == images.get(&a).unwrap().data));
    }

    /// B645: straight alpha in the pixmap's own buffer, as each pixel's own `demultiply`.
    #[test]
    fn unpremultiplied_in_place() {
        let mut p = Pixmap::new(37, 23).unwrap();
        let path = text_path(&ab_glyph::FontRef::try_from_slice(BOLD).unwrap(), "Ag").unwrap();
        let mut paint = Paint::default();
        paint.set_color(SkColor::from_rgba8(200, 90, 30, 170));
        p.fill_path(&path, &paint, tiny_skia::FillRule::Winding, Transform::from_scale(0.02, 0.02).post_translate(2.0, 20.0), None);
        let want: Vec<u8> = p.pixels().iter().map(|c| c.demultiply()).flat_map(|c| [c.red(), c.green(), c.blue(), c.alpha()]).collect();
        assert!(want.chunks(4).any(|c| c[3] > 0 && c[3] < 255), "no part-covered pixel to check");
        assert_eq!(unpremultiply(p), want);
    }

    /// B646a: white is all white, the ink none, the half-covered keep their coverage; the sheet comes back with its
    /// levels at half the bytes, a texel's colour rebuilt from the two (as the UI shader does) within a step of it.
    #[test]
    fn two_channels_halve_the_sheet() {
        let ink = crate::hud_gamma::letter_ink();
        let lin = |c: u8| {
            let c = c as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let px = [[255, 255, 255, 200], [INK, INK, INK, 255], [0; 4], [180, 180, 180, 128]];
        let img = Image::new(Extent3d { width: 2, height: 2, depth_or_array_layers: 1 }, TextureDimension::D2, px.concat(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
        let rg = two_channels(img);
        let d = rg.data.as_ref().unwrap();
        assert_eq!(rg.texture_descriptor.format, TextureFormat::Rg8Unorm);
        assert_eq!(&d[..6], &[200, 200, 0, 255, 0, 0]);
        let (white, cover) = (d[6] as f32 / 255.0, d[7] as f32 / 255.0);
        assert_eq!(d[7], 128);
        assert!(((white + (cover - white) * ink) / cover - lin(180)).abs() < 2e-3);
        let k = K / 2;
        let rgba = sheet(k);
        let two = two_channels(rgba.clone());
        assert_eq!(two.texture_descriptor.mip_level_count, rgba.texture_descriptor.mip_level_count);
        assert_eq!(two.data.as_ref().unwrap().len() * 2, rgba.data.as_ref().unwrap().len());
    }
}
