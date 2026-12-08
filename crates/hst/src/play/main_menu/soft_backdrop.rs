//! B999: the Clubhouse backdrop's soft court photo, drawn as one picture. The backdrop is the hour's sky with the court
//! photo softened over it as five offset see-through copies (`clubhouse::backdrop`), six full-screen layers and ten
//! while one court fades into the next: a Mali-G57 phone spent ~60 ms a frame drawing the menu. Here each disc court's
//! photo is mixed once, with the same five copies over the same sky, into a picture of its own the size of the photo
//! (`Tex::Soft`), drawn opaque in their place: one full-screen layer, two in a fade. It's mixed again when the hour's
//! sky or the window's shape (how far apart the copies are, which rows the sky spans) changes. The press-start splash
//! softens the same way over black, dimmed ([`Look::Splash`]). A court mod's photo (read later, from its folder) keeps
//! the five copies.

use super::*;
use std::sync::Mutex;

/// The disc's court photo size, the units `court_picture`'s source rect is in.
const PHOTO: [f32; 2] = [568.0, 256.0];

/// The softening's copies: offsets in menu units and, in drawing order, each one's share of what's under it is
/// `strength / (n + 1)`.
pub(super) const TAPS: [[f32; 2]; 5] = [[0.0, 0.0], [5.0, 0.0], [-5.0, 0.0], [0.0, 5.0], [0.0, -5.0]];

/// Which screen's softening: each keeps its own pictures (the splash and the Clubhouse soften differently).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Look {
    /// The Clubhouse's backdrop (`clubhouse::backdrop`).
    Clubhouse,
    /// The press-start splash (`splash`).
    Splash,
}

/// How a photo is softened: the sky's top and foot colours under it (out of 128, as drawn) over the photo rows `rows`
/// (top, height; clamped past them), the five copies' offsets (which photo texel a screen point shows, against the
/// unmoved photo) each over what's under it at `strength / (n + 1)`, each tinted `tint` (out of 128).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Recipe {
    pub top: [f32; 3],
    pub low: [f32; 3],
    pub rows: [f32; 2],
    pub offsets: [[f32; 2]; 5],
    pub strength: f32,
    pub tint: f32,
}

impl Recipe {
    /// The Clubhouse's: the hour's sky `top`/`low`/`wash` under the photo drawn from `src` (photo texels) over `dst`
    /// (menu units), the copies [`TAPS`] units apart.
    pub(super) fn clubhouse(top: [f32; 3], low: [f32; 3], wash: f32, src: [f32; 4], dst: [f32; 4]) -> Recipe {
        let k = src[2] / dst[2].max(1e-3);
        // a copy drawn `d` units right shows the photo's texel `d` units left
        let offsets = TAPS.map(|[dx, dy]| [-dx * k, -dy * k]);
        Recipe { top, low, rows: [src[1], src[3]], offsets, strength: ((128.0 - wash) / 128.0).clamp(0.0, 1.0), tint: 128.0 }
    }

    /// What it's mixed for, rounded to what shows (a sixteenth of a texel, of a colour step).
    fn key(&self) -> [i32; 18] {
        let q = |v: f32| (v * 16.0).round() as i32;
        let mut k = [0; 18];
        for i in 0..3 {
            k[i] = q(self.top[i]);
            k[3 + i] = q(self.low[i]);
        }
        k[6] = q(self.rows[0]);
        k[7] = q(self.rows[1]);
        for (j, [x, y]) in self.offsets.into_iter().enumerate() {
            k[8 + 2 * j] = q(x);
            k[9 + 2 * j] = q(y);
        }
        k[16] = q(self.strength * 128.0);
        k[17] = q(self.tint);
        k
    }
}

/// Per soft picture (a look's court): the recipe it was last asked for and the one it holds.
struct State {
    asked: [Option<[i32; 18]>; PICTURES],
    held: [Option<[i32; 18]>; PICTURES],
    recipes: [Option<Recipe>; PICTURES],
}

const PICTURES: usize = 2 * COURTS;

static STATE: Mutex<State> = Mutex::new(State { asked: [None; PICTURES], held: [None; PICTURES], recipes: [None; PICTURES] });

/// The disc courts' photos as read (sRGB RGBA8, with their size) and the soft pictures (`Tex::Soft`: a look's
/// courts in turn).
#[derive(Resource)]
pub(super) struct SoftCourts {
    photos: Vec<Option<(Vec<u8>, [u32; 2])>>,
    pub(super) pictures: Vec<Handle<Image>>,
}

/// At `read_sheets`, while the photos' pixels are still on the CPU: keeps a copy of each for mixing.
pub(super) fn keep_photos(commands: &mut Commands, images: &mut Assets<Image>, art: &[Handle<Image>]) {
    use bevy::render::render_resource::TextureFormat;
    let photos = (0..COURTS)
        .map(|k| {
            let img = images.get(art.get(2 + EXTRA + 2 + k)?)?;
            let ok = matches!(img.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb);
            let (w, h) = (img.width(), img.height());
            img.data.as_ref().filter(|d| ok && d.len() == (w * h * 4) as usize).map(|d| (d.clone(), [w, h]))
        })
        .collect();
    let pictures = (0..PICTURES).map(|_| images.add(picture(vec![0; 4], [1, 1]))).collect();
    *STATE.lock().unwrap() = State { asked: [None; PICTURES], held: [None; PICTURES], recipes: [None; PICTURES] };
    commands.insert_resource(SoftCourts { photos, pictures });
}

fn picture(rgba: Vec<u8>, [w, h]: [u32; 2]) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, rgba, TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::RENDER_WORLD);
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

/// Disc court `k`'s soft picture for `look` mixed by `recipe`: its `Tex::Soft` if it holds that mix, else `None`
/// (and it's asked for, mixed a frame or two later).
pub(super) fn soft(look: Look, k: usize, recipe: Recipe) -> Option<Tex> {
    if k >= COURTS {
        return None;
    }
    let i = look as usize * COURTS + k;
    let key = recipe.key();
    let mut s = STATE.lock().unwrap();
    if s.asked[i] != Some(key) {
        s.asked[i] = Some(key);
        s.recipes[i] = Some(recipe);
    }
    (s.held[i] == Some(key)).then_some(Tex::Soft(i))
}

/// Court value `court`'s photo over `rect` as its Clubhouse soft picture over the sky (`top`, `low`, `wash`), opaque,
/// if it's a disc court and its picture holds this mix; else `None`.
pub(super) fn soft_photo(d: &mut Draw, m: &Menu, court: usize, rect: [f32; 4], top: [f32; 3], low: [f32; 3], wash: f32) -> Option<Quad> {
    let n = d.out.len();
    court_picture(d, m, court, rect);
    let q = d.out.drain(n..).next()?;
    let Tex::Sheet(i) = q.tex else { return None };
    let k = i.checked_sub(EXTRA + 2)?;
    let tex = soft(Look::Clubhouse, k, Recipe::clubhouse(top, low, wash, q.src, q.dst))?;
    Some(Quad { tex, ..q })
}

/// Each frame: mixes one asked-for picture that isn't held yet (one a frame: a few ms each).
pub(super) fn mix_asked(soft: Option<Res<SoftCourts>>, mut images: ResMut<Assets<Image>>) {
    let Some(soft) = soft else { return };
    let next = {
        let s = STATE.lock().unwrap();
        // a court whose photo wasn't kept (not RGBA8 sRGB) is never mixed: it keeps the copies, the rest go on
        (0..PICTURES)
            .filter(|&i| matches!(soft.photos.get(i % COURTS), Some(Some(_))))
            .find_map(|i| s.asked[i].filter(|&a| s.held[i] != Some(a)).zip(s.recipes[i]).map(|(a, r)| (i, a, r)))
    };
    let Some((i, key, recipe)) = next else { return };
    let Some((rgba, size)) = soft.photos.get(i % COURTS).and_then(Option::as_ref) else {
        return;
    };
    let out = soften(rgba, *size, &recipe);
    if images.insert(&soft.pictures[i], picture(out, *size)).is_ok() {
        STATE.lock().unwrap().held[i] = Some(key);
    }
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// The photo (`rgba`, sRGB, `w`×`h`) mixed by `r` as the screen draws it: the sky's rows, then each copy over what's
/// under it at its share, in linear light as the screen blends; opaque.
pub(super) fn soften(rgba: &[u8], [w, h]: [u32; 2], r: &Recipe) -> Vec<u8> {
    let (wu, hu) = (w as usize, h as usize);
    let lut: Vec<f32> = (0..256).map(|v| to_linear(v as f32 / 255.0)).collect();
    let lin: Vec<[f32; 4]> = rgba.as_chunks::<4>().0.iter().map(|p| [lut[p[0] as usize], lut[p[1] as usize], lut[p[2] as usize], p[3] as f32 / 255.0]).collect();
    // the photo's texels per disc texel (a replaced, larger photo)
    let (kx, ky) = (w as f32 / PHOTO[0], h as f32 / PHOTO[1]);
    let [r0, rn] = [r.rows[0] * ky, (r.rows[1] * ky).max(1.0)];
    let tint = to_linear((r.tint / 128.0).clamp(0.0, 1.0));
    let at = |x: f32, y: f32| -> [f32; 4] {
        // bilinear, edges clamped, at texel-centre coordinates
        let (x, y) = ((x - 0.5).clamp(0.0, (wu - 1) as f32), (y - 0.5).clamp(0.0, (hu - 1) as f32));
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(wu - 1), (y0 + 1).min(hu - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let p = |x: usize, y: usize| lin[y * wu + x];
        let (a, b, c, d) = (p(x0, y0), p(x1, y0), p(x0, y1), p(x1, y1));
        [0, 1, 2, 3].map(|i| (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy)
    };
    let mut out = Vec::with_capacity(wu * hu * 4);
    for y in 0..hu {
        let f = ((y as f32 + 0.5 - r0) / rn).clamp(0.0, 1.0);
        let sky = [0, 1, 2].map(|i| to_linear(((r.top[i] + (r.low[i] - r.top[i]) * f) / 128.0).clamp(0.0, 1.0)));
        for x in 0..wu {
            let mut c = sky;
            for (j, [ox, oy]) in r.offsets.into_iter().enumerate() {
                let t = at(x as f32 + 0.5 + ox * kx, y as f32 + 0.5 + oy * ky);
                let a = r.strength / (j + 1) as f32 * t[3];
                c = [0, 1, 2].map(|i| t[i] * tint * a + c[i] * (1.0 - a));
            }
            out.extend(c.map(|v| (to_srgb(v.clamp(0.0, 1.0)) * 255.0).round() as u8));
            out.push(255);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mix(wash: f32) -> Recipe {
        Recipe::clubhouse([50.0, 90.0, 128.0], [110.0, 125.0, 128.0], wash, [9.9, 17.0, 528.6, 222.0], [-216.3, -1.3, 1072.7, 450.5])
    }

    #[test]
    fn one_colour_photo_mixes_as_the_five_copies_over_the_sky() {
        // a flat photo: every copy the same colour, so each texel is the sky with five see-through layers of it
        let (w, h) = (16u32, 8u32);
        let rgba: Vec<u8> = (0..w * h).flat_map(|_| [200u8, 100, 50, 255]).collect();
        let m = mix(40.0);
        let out = soften(&rgba, [w, h], &m);
        let s = (128.0 - 40.0) / 128.0;
        let keep: f32 = (0..5).map(|j| 1.0 - s / (j + 1) as f32).product();
        // row 0 (above the sky's span): the sky's top colour
        let sky = [50.0f32, 90.0, 128.0].map(|c| to_linear(c / 128.0));
        let photo = [200u8, 100, 50].map(|c| to_linear(c as f32 / 255.0));
        let want: Vec<u8> = (0..3).map(|i| (to_srgb(photo[i] * (1.0 - keep) + sky[i] * keep) * 255.0).round() as u8).collect();
        for (got, want) in out[..3].iter().zip(&want) {
            assert!(got.abs_diff(*want) <= 1, "{:?} vs {want:?}", &out[..3]);
        }
        assert!(out.chunks(4).all(|p| p[3] == 255), "opaque");
    }

    #[test]
    fn unwashed_photo_hides_the_sky_and_blurs() {
        // no wash: the first copy covers the sky, the five average to a blur; a one-texel line spreads to its sides
        let (w, h) = (568u32, 8u32); // the disc photo's width: its steps in its texels
        let rgba: Vec<u8> = (0..w * h).flat_map(|i| if i % w == 300 { [255u8, 255, 255, 255] } else { [0, 0, 0, 255] }).collect();
        let out = soften(&rgba, [w, h], &mix(0.0));
        let row = |x: usize| out[(4 * w as usize + x) * 4];
        assert!(row(300) < 255 && row(300) > 0, "the line softened");
        assert!(row(297) > 0 || row(298) > 0, "spread left");
        assert!(row(302) > 0 || row(303) > 0, "spread right");
        assert_eq!(row(20), 0, "far from it: the photo's black, no sky");
    }

    #[test]
    fn recipe_follows_the_sky_and_the_copies_step() {
        assert_eq!(mix(40.0).key(), mix(40.0).key());
        assert_ne!(mix(40.0).key(), mix(60.0).key());
        // ~2.46 photo texels between copies at this size, the one drawn right showing the photo left
        assert!((mix(40.0).offsets[1][0] + 5.0 * 528.6 / 1072.7).abs() < 1e-4);
        assert_eq!(mix(40.0).offsets[0], [0.0, 0.0]);
    }
}
