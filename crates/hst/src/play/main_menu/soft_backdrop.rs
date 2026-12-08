//! B999: the Clubhouse backdrop's soft court photo, drawn as one picture. The backdrop is the hour's sky with the court
//! photo softened over it as five offset see-through copies (`clubhouse::backdrop`), six full-screen layers and ten
//! while one court fades into the next: a Mali-G57 phone spent ~60 ms a frame drawing the menu. Here each disc court's
//! photo is mixed once, with the same five copies over the same sky, into a picture of its own the size of the photo
//! (`Tex::Soft`), drawn opaque in their place: one full-screen layer, two in a fade. It's mixed again when the hour's
//! sky or the window's shape (how far apart the copies are, which rows the sky spans) changes. The press-start splash
//! softens the same way over black, dimmed ([`Look::Splash`]). B1001: a court mod's own picture too, kept as
//! `court_mods::load` reads it from its folder ([`Src::Mod`]).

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

/// Whose photo a soft picture softens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Src {
    /// Disc court `k` (`court_pic`).
    Disc(usize),
    /// B1001: court mod `i`'s own picture (`Tex::CourtMod`, `court_mods::Pics`), by `Menu::court_mods` index.
    Mod(usize),
}

/// A photo's pixels as read (sRGB RGBA8) and its size; shared, so it's mixed outside the lock.
type Photo = std::sync::Arc<(Vec<u8>, [u32; 2])>;

/// Per soft picture (`Tex::Soft(i)`: a look's disc courts in turn, then each court mod's two looks): the recipe it was
/// last asked for and the one it holds; and the court mods' photos (`keep_mod_photos`).
#[derive(Default)]
struct State {
    asked: Vec<Option<[i32; 18]>>,
    held: Vec<Option<[i32; 18]>>,
    recipes: Vec<Option<Recipe>>,
    mods: Vec<Option<Photo>>,
    /// Counts the court mod lists kept: a mix of the last list's photo isn't held for the next's.
    lists: u64,
}

/// The disc courts' soft pictures: the mods' come after.
const DISC: usize = 2 * COURTS;

/// Soft picture `src` for `look`'s index, if it can have one.
fn index(look: Look, src: Src) -> Option<usize> {
    match src {
        Src::Disc(k) => (k < COURTS).then_some(look as usize * COURTS + k),
        Src::Mod(i) => Some(DISC + 2 * i + look as usize),
    }
}

impl State {
    const fn new() -> State {
        State { asked: Vec::new(), held: Vec::new(), recipes: Vec::new(), mods: Vec::new(), lists: 0 }
    }

    /// Soft picture `i` asked for `recipe`: whether it holds that mix.
    fn ask(&mut self, i: usize, recipe: Recipe) -> bool {
        let key = recipe.key();
        if self.asked.len() <= i {
            self.asked.resize(i + 1, None);
            self.held.resize(i + 1, None);
            self.recipes.resize(i + 1, None);
        }
        if self.asked[i] != Some(key) {
            self.asked[i] = Some(key);
            self.recipes[i] = Some(recipe);
        }
        self.held[i] == Some(key)
    }

    /// Soft picture `i`'s photo (disc ones from `disc`) and the units its recipe's rows and offsets are in: the disc
    /// photo's texels for a disc court (a replaced, larger photo is scaled to them), a mod picture's own pixels.
    fn photo(&self, disc: &[Option<Photo>], i: usize) -> Option<(Photo, [f32; 2])> {
        if i < DISC {
            disc.get(i % COURTS)?.clone().map(|p| (p, PHOTO))
        } else {
            self.mods.get((i - DISC) / 2)?.clone().map(|p| {
                let units = p.1.map(|v| v as f32);
                (p, units)
            })
        }
    }

    /// The first asked-for picture that isn't held and has a photo: its index, the recipe and its key, the photo and
    /// its units.
    fn next(&self, disc: &[Option<Photo>]) -> Option<(usize, [i32; 18], Recipe, Photo, [f32; 2])> {
        // a court whose photo wasn't kept (not RGBA8 sRGB) is never mixed: it keeps the copies, the rest go on
        (0..self.asked.len()).find_map(|i| {
            let (a, r) = self.asked[i].filter(|&a| self.held[i] != Some(a)).zip(self.recipes[i])?;
            let (p, units) = self.photo(disc, i)?;
            Some((i, a, r, p, units))
        })
    }

    /// The court mods' photos are now `mods`: their soft pictures are mixed again.
    fn keep_mods(&mut self, mods: Vec<Option<Photo>>) {
        for v in [&mut self.asked, &mut self.held] {
            v.iter_mut().skip(DISC).for_each(|k| *k = None);
        }
        self.recipes.iter_mut().skip(DISC).for_each(|r| *r = None);
        self.mods = mods;
        self.lists += 1;
    }

    /// Picture `i` now holds the mix keyed `key`, made from mod list `lists`'s photo.
    fn hold(&mut self, i: usize, key: [i32; 18], lists: u64) {
        if i < DISC || lists == self.lists {
            self.held[i] = Some(key);
        }
    }
}

static STATE: Mutex<State> = Mutex::new(State::new());

/// The disc courts' photos as read and the soft pictures (`Tex::Soft`, by [`index`]; made as they're first mixed).
#[derive(Resource)]
pub(super) struct SoftCourts {
    photos: Vec<Option<Photo>>,
    pub(super) pictures: Vec<Handle<Image>>,
}

/// An image's pixels if they're sRGB RGBA8 (all a photo is mixed from).
fn rgba8(img: &Image) -> Option<Photo> {
    use bevy::render::render_resource::TextureFormat;
    let ok = matches!(img.texture_descriptor.format, TextureFormat::Rgba8UnormSrgb);
    let (w, h) = (img.width(), img.height());
    img.data.as_ref().filter(|d| ok && d.len() == (w * h * 4) as usize).map(|d| std::sync::Arc::new((d.clone(), [w, h])))
}

/// At `read_sheets`, while the photos' pixels are still on the CPU: keeps a copy of each for mixing.
pub(super) fn keep_photos(commands: &mut Commands, images: &mut Assets<Image>, art: &[Handle<Image>]) {
    let photos = (0..COURTS).map(|k| images.get(art.get(2 + EXTRA + 2 + k)?).and_then(rgba8)).collect();
    let mut s = STATE.lock().unwrap();
    let (mods, lists) = (std::mem::take(&mut s.mods), s.lists);
    *s = State { mods, lists, ..State::new() };
    commands.insert_resource(SoftCourts { photos, pictures: Vec::new() });
}

/// B1001: at `court_mods::load`, while the court mods' pictures (by `Menu::court_mods` index) are still on the CPU:
/// keeps a copy of each for mixing, in place of the last list's.
pub(super) fn keep_mod_photos(read: &[Option<Image>]) {
    STATE.lock().unwrap().keep_mods(read.iter().map(|r| r.as_ref().and_then(rgba8)).collect());
}

fn picture(rgba: Vec<u8>, [w, h]: [u32; 2]) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut img = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, rgba, TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::RENDER_WORLD);
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

/// `src`'s soft picture for `look` mixed by `recipe` (rows and offsets in the disc photo's texels for a disc court, in
/// the mod picture's pixels for a court mod): its `Tex::Soft` if it holds that mix, else `None` (and it's asked for,
/// mixed a frame or two later).
pub(super) fn soft(look: Look, src: Src, recipe: Recipe) -> Option<Tex> {
    let i = index(look, src)?;
    STATE.lock().unwrap().ask(i, recipe).then_some(Tex::Soft(i))
}

/// Whose photo a drawn court picture is (`court_picture`'s quad).
fn source(tex: Tex) -> Option<Src> {
    match tex {
        Tex::Sheet(i) => i.checked_sub(EXTRA + 2).filter(|&k| k < COURTS).map(Src::Disc),
        Tex::CourtMod(i) => Some(Src::Mod(i)),
        _ => None,
    }
}

/// Court value `court`'s photo over `rect` as its Clubhouse soft picture over the sky (`top`, `low`, `wash`), opaque,
/// if it's a disc court or a court mod with its own picture, and its soft picture holds this mix; else `None`.
pub(super) fn soft_photo(d: &mut Draw, m: &Menu, court: usize, rect: [f32; 4], top: [f32; 3], low: [f32; 3], wash: f32) -> Option<Quad> {
    let n = d.out.len();
    court_picture(d, m, court, rect);
    let q = d.out.drain(n..).next()?;
    let tex = soft(Look::Clubhouse, source(q.tex)?, Recipe::clubhouse(top, low, wash, q.src, q.dst))?;
    Some(Quad { tex, ..q })
}

/// Each frame: mixes one asked-for picture that isn't held yet (one a frame: a few ms each).
pub(super) fn mix_asked(soft: Option<ResMut<SoftCourts>>, mut images: ResMut<Assets<Image>>) {
    let Some(mut soft) = soft else { return };
    let (next, lists) = {
        let s = STATE.lock().unwrap();
        (s.next(&soft.photos), s.lists)
    };
    let Some((i, key, recipe, photo, units)) = next else { return };
    let (rgba, size) = &*photo;
    let out = soften(rgba, *size, units, &recipe);
    while soft.pictures.len() <= i {
        let h = images.add(picture(vec![0; 4], [1, 1]));
        soft.pictures.push(h);
    }
    if images.insert(&soft.pictures[i], picture(out, *size)).is_ok() {
        // B1013: the picture is the photo's size, which a texture pack's photo (halved on a phone) needn't be; the quad's
        // source rect is in the recipe's units, so the UI scales it to the picture as it does the photo's
        hst_base::textures::ours(soft.pictures[i].id(), rect_scale(*size, units));
        STATE.lock().unwrap().hold(i, key, lists);
    }
}

/// B1013: a soft picture `size` pixels big against the `units` its quads' source rects are in: their scale onto it.
fn rect_scale([w, h]: [u32; 2], units: [f32; 2]) -> Vec2 {
    Vec2::new(w as f32 / units[0].max(1.0), h as f32 / units[1].max(1.0))
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// The photo (`rgba`, sRGB, `w`×`h`) mixed by `r` (its rows and offsets in `units`, the photo's size in them) as the
/// screen draws it: the sky's rows, then each copy over what's under it at its share, in linear light as the screen
/// blends; opaque.
pub(super) fn soften(rgba: &[u8], [w, h]: [u32; 2], units: [f32; 2], r: &Recipe) -> Vec<u8> {
    let (wu, hu) = (w as usize, h as usize);
    let lut: Vec<f32> = (0..256).map(|v| to_linear(v as f32 / 255.0)).collect();
    let lin: Vec<[f32; 4]> = rgba.as_chunks::<4>().0.iter().map(|p| [lut[p[0] as usize], lut[p[1] as usize], lut[p[2] as usize], p[3] as f32 / 255.0]).collect();
    // the photo's texels per unit (a replaced, larger disc photo)
    let (kx, ky) = (w as f32 / units[0], h as f32 / units[1]);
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
        let out = soften(&rgba, [w, h], PHOTO, &m);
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
        let out = soften(&rgba, [w, h], PHOTO, &mix(0.0));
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

    fn court(n: usize) -> crate::mods_court::Court {
        crate::mods_court::Court { dir: format!("mods/c{n}").into(), id: format!("c{n}"), name: format!("C{n}"), source: "Game".into(), layout: 4, light: None, sky: false, gimmick: false, bgm: None, ambience: Vec::new(), lens_flare: None, people: None, flyover: None, scroll: Vec::new() }
    }

    /// B1001: a court mod's own picture is softened into one opaque picture like a disc court's (the Clubhouse then
    /// draws no sky bands or five copies under it), mixed from its own pixels.
    #[test]
    fn court_mod_photo_mixes_into_a_soft_picture() {
        use bevy::ecs::system::RunSystemOnce;
        let (w, h) = (64u32, 36u32);
        let m = Menu { court_mods: (0..6).map(court).collect(), court_pics: (0..6).map(|i| (i == 5).then_some([w as f32, h as f32])).collect(), ..default() };
        let mut photo = picture((0..w * h).flat_map(|_| [200u8, 100, 50, 255]).collect(), [w, h]);
        photo.asset_usage = bevy::asset::RenderAssetUsages::all();
        keep_mod_photos(&(0..6).map(|i| (i == 5).then(|| photo.clone())).collect::<Vec<_>>());
        let text = super::super::pointer::tests::text_with_mods(0);
        let mut d = Draw { out: Vec::new(), text: &text, said: String::new(), anchor: Anchor::Centre, hits: Vec::new(), outside: None, clock: 0.0 };
        // a sky no other test's hour has, so their draws never share this mix
        let (top, low, rect) = ([1.25, 2.5, 3.75], [4.5, 5.25, 6.5], [0.0, 0.0, 640.0, 360.0]);
        assert!(soft_photo(&mut d, &m, COURTS + 6, rect, top, low, 40.0).is_none(), "asked, not mixed yet");
        assert!(soft_photo(&mut d, &m, COURTS + 1, rect, top, low, 40.0).is_none(), "a mod without its own picture: its layout's, not mixed yet");
        let mut world = World::new();
        world.init_resource::<Assets<Image>>();
        world.insert_resource(SoftCourts { photos: vec![None; COURTS], pictures: Vec::new() });
        for _ in 0..PICTURES_SEEN {
            world.run_system_once(mix_asked).unwrap();
        }
        let q = soft_photo(&mut d, &m, COURTS + 6, rect, top, low, 40.0).expect("mixed: one opaque picture");
        let Tex::Soft(i) = q.tex else { panic!("{:?}", q.tex) };
        assert_eq!(i, index(Look::Clubhouse, Src::Mod(5)).unwrap());
        let pic = world.resource::<SoftCourts>().pictures[i].clone();
        let img = world.resource::<Assets<Image>>().get(&pic).unwrap();
        assert_eq!((img.width(), img.height()), (w, h), "in the mod picture's own pixels");
        assert!(d.out.is_empty(), "nothing else drawn");
        // a new mod list: mixed again from its photos
        keep_mod_photos(&(0..6).map(|i| (i == 5).then(|| photo.clone())).collect::<Vec<_>>());
        assert!(soft_photo(&mut d, &m, COURTS + 6, rect, top, low, 40.0).is_none(), "the new list's picture isn't mixed yet");
    }

    /// Frames enough to mix whatever the other tests asked for before this test's picture.
    const PICTURES_SEEN: usize = 64;

    #[test]
    fn a_mix_of_the_last_mod_list_is_not_held_for_the_next() {
        let mut s = State::new();
        let photo: Photo = std::sync::Arc::new((vec![255; 16], [2, 2]));
        s.keep_mods(vec![Some(photo.clone())]);
        let i = index(Look::Splash, Src::Mod(0)).unwrap();
        assert!(!s.ask(i, mix(40.0)));
        let (j, key, _, p, units) = s.next(&[]).unwrap();
        assert_eq!((j, units), (i, [2.0, 2.0]), "a mod picture's units are its pixels");
        assert!(std::sync::Arc::ptr_eq(&p, &photo));
        let lists = s.lists;
        s.keep_mods(vec![Some(photo)]);
        s.hold(j, key, lists);
        assert!(!s.ask(i, mix(40.0)), "mixed from the old list: not held");
        assert_eq!(index(Look::Clubhouse, Src::Disc(COURTS)), None, "Random has no photo");
        assert_eq!(source(Tex::CourtMod(3)), Some(Src::Mod(3)));
        assert_eq!(source(Tex::Sheet(EXTRA + 2 + 4)), Some(Src::Disc(4)));
    }

    /// B1013: a texture pack's court photo halved to a phone's 512-pixel cap (284×128) makes a soft picture half the
    /// disc photo's size, so the quad's rect (in the disc photo's units) is halved onto it, not drawn over a picture
    /// twice its size (the left half of the screen, the bottom rows smeared); a pack photo at full size is scaled up,
    /// a court mod's own picture (its own pixels) not at all.
    #[test]
    fn a_soft_pictures_rect_scales_to_its_size() {
        assert_eq!(rect_scale([284, 128], PHOTO), Vec2::splat(0.5), "pack photo halved on a phone");
        assert_eq!(rect_scale([2272, 1024], PHOTO), Vec2::splat(4.0), "pack photo at full size");
        assert_eq!(rect_scale([568, 256], PHOTO), Vec2::ONE, "the disc's photo");
        assert_eq!(rect_scale([640, 360], [640.0, 360.0]), Vec2::ONE, "a court mod's picture");
    }
}
