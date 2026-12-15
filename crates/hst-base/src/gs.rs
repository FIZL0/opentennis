//! Court models drawn the way the PS2's GS draws them: each material's registers as the game sets them up from its
//! MTL header and name, each batch's PRIM bits from the MDL.
//!
//! - ALPHA: default `(Cs − Cd)·As + Cd`, a name with `@add` `Cs·As + Cd`, with `@sub` `Cd − Cs·As` (tested last, wins).
//! - TEST (header +0x1e): 10..19 keep only A ≥ 0x40; 20..29 write Z only where A ≥ 0x70, colour everywhere; any
//!   other value passes everything. `@add`/`@sub` never pass the test and write colour without Z.
//! - TEX0 TFX: HIGHLIGHT2 (alpha = texture alpha) when the material colour's alpha is 0x80 and the name has no
//!   `@vert`, else MODULATE (alpha = texture × vertex alpha).
//! - PRIM (batch header +0x31): TME textured, ABE blended, FGE fogged (every court batch, sky included).
//! - Fog: `envir_cNN.dat` (CMN.XB) row k (time of day) at 0x290 + k·0x60: byte 0 set turns it off, FOGCOL RGB at
//!   +0x18, F at the near/far end +0x28/+0x2c, view depths +0x38/+0x3c. VU1 gives each vertex F = the depth (clip
//!   w) mapped linearly from near to far and clamped between the two values; the GS takes ⌊F⌋ and draws
//!   (F·C + (255 − F)·FOGCOL) >> 8. With the eye higher than 30 m both ends move 2 %/m (up to 70 %) towards 255.
//! - TEX1: MMAG linear, MMIN linear-mipmap-nearest, LCM 0, L 0, MXL from the texture header (mtl.rs), K from the
//!   model's material header (mdl.rs). Q = 1/w (VU1), so a pixel's level is ⌊log2(view depth m) + K + ½⌋ clamped
//!   to 0..MXL.
//! - Colour = texture × vertex colour × material colour × light in 8-bit PS2 units (0x80 = 1.0), clamped, in gamma
//!   space. VU1 lights each vertex with two directional lights and an ambient (gs.wesl's vertex stage: a
//!   skinned vertex with its bones' pre-weighted normals summed, not normalised); its specular term,
//!   scaled by header +0x14, goes out as the vertex alpha, which HIGHLIGHT2 adds to the colour (untextured: added to
//!   the colour directly). The specular exponent is max(1, 128·(header +0x10)^1.65).
//!
//! - Shadows (see shadow.rs): caster draws go into the sun's shadow map through `gs_prepass.wesl`, which keeps the
//!   alpha test; receiver draws (`shadow` > 0) multiply their colour by 1 − `shadow` where the sun is blocked.
//!
//! ponytail: textured MODULATE draws keep vertex × material alpha; on VU1 their vertex alpha is the highlight too.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use hst_data::mtl;
use hst_sim::weather::Look;

pub fn plugin(app: &mut App) {
    bevy::asset::embedded_asset!(app, "gs.wesl");
    bevy::asset::embedded_asset!(app, "gs_prepass.wesl");
    app.add_plugins(MaterialPlugin::<GsMaterial>::default())
        .add_systems(PostUpdate, reextract_morphed.after(bevy::camera::visibility::VisibilitySystems::CheckVisibility));
}

/// B277: Bevy (0.19, WebGPU path) builds a morphed mesh's instance before its morph descriptor on the frame it shows
/// again, and keeps that "no descriptor" until the mesh is extracted again (a changed transform, ...). In a frozen
/// match (the online wait pop-up) that is never, and browsers read another mesh's morphs in its place. Marking every
/// shown morphed mesh changed re-extracts it each frame, so it has its descriptor from its second frame on.
fn reextract_morphed(mut q: Query<(&mut GlobalTransform, &ViewVisibility), With<bevy::mesh::morph::MeshMorphWeights>>) {
    for (mut t, v) in &mut q {
        if v.get() {
            t.set_changed();
        }
    }
}

/// Which pixels pass the alpha test, and what a failing one writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Test {
    /// Every pixel, colour and Z.
    Always,
    /// A ≥ 0x40, colour and Z; the rest nothing.
    Ge40,
    /// A ≥ 0x70, colour and Z (the Z-writing half of TEST mode 20..29).
    Ge70,
    /// A < 0x70, colour only (its other half).
    Lt70,
    /// A ≥ 0x60, colour and Z (the moving clouds' TEST: GEQUAL 0x60, FB_ONLY on fail).
    Ge60,
    /// A < 0x60, colour only (its other half).
    Lt60,
    /// Nothing passes: every pixel writes colour only.
    Never,
    /// A ≥ 0x80, colour and Z (the effect textures' TEST: GEQUAL 0x80, FB_ONLY on fail).
    Ge80,
    /// A < 0x80, colour only (its other half).
    Lt80,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GsKey {
    pub textured: bool,
    /// TFX MODULATE (else HIGHLIGHT2).
    pub modulate: bool,
    pub test: Test,
    /// ABE: `None` replaces the frame buffer.
    pub blend: Option<mtl::Blend>,
    /// PRIM FGE.
    pub fog: bool,
    /// One-sided (material header +0x24 = 0): VU1 drops back faces.
    pub cull: bool,
    /// Drawn through a mirrored matrix (a left-hander's x scale −1): the winding flips, so the faces kept flip too.
    pub mirror: bool,
    /// A court model other than the hole model: VU1 drops every triangle with a vertex outside its guard band
    /// (gs.wesl, `GS_GUARD`).
    pub guard: bool,
    /// M129: a court mod's court and gimmicks, not drawn where a piece is a big blocker right in front of the eye or
    /// the eye is inside it (gs.wesl, `GS_CLEAR`). Stock courts never.
    pub clear: bool,
}

#[derive(ShaderType, Clone, Copy, Debug)]
pub struct GsUniform {
    /// Material colour, 1.0 = 0x80.
    pub color: Vec4,
    /// Specular exponent, max(1, 128·(header +0x10)^1.65).
    pub shininess: f32,
    /// Highlight strength, header +0x14.
    pub highlight: f32,
    /// Shadow receiver: how much a shadow takes off the colour (0 = not a receiver).
    pub shadow: f32,
    /// Texture coordinate offset (a court `.UVA`).
    pub uv_offset: Vec2,
    /// F at the near and far depth, the near and far view depth (m); `NO_FOG` draws as without FGE.
    pub fog: Vec4,
    /// FOGCOL, 1.0 = 0xff.
    pub fog_color: Vec4,
    /// TEX1 K, the mipmap LOD bias (the model's material header, `mdl::Model::lod_k`).
    pub lod_k: f32,
    /// VU1's light: direction (game space, light → surface), its colour and the ambient colour (1.0 = ×1).
    pub light_dir: Vec4,
    pub light_color: Vec4,
    pub ambient: Vec4,
    /// VU1's second light (the "third" factor): its direction and colour; no specular.
    pub light2_dir: Vec4,
    pub light2_color: Vec4,
    /// 1: the light and ambient dim when the camera looks within ~37° of the light (the light block's glare flag, off in
    /// rain): x = (−forward·light_dir − 0.8)/0.2 > 0 takes ambient ×(1 − x/2) and light ×(1 − 0.6x).
    pub glare: f32,
    /// 1: VU1 skips the normal transform (object flag bit 1: the batch's `mdl::Packet::flags`, and every sky and
    /// background draw), so N' = (1, 0, 0): colour = vc · mat · (ambient + light), no second light or specular.
    pub unlit: f32,
    /// Not 0: the texture has mip levels the GS never had (main.rs `cutout_mips`), picked by the on-screen texel size,
    /// this many levels up (1; the net's shadow decal more, `net_decal`).
    pub screen_lod: f32,
    /// What the key switches in the shaders, filled from it at upload (`From<&GsMaterial>`): `FLAG_*` bits.
    pub flags: u32,
    /// The alpha test on the 8-bit A: a pixel passes with `alpha_min` ≤ A < `alpha_max`.
    pub alpha_min: f32,
    pub alpha_max: f32,
}

/// [`GsUniform::flags`]. These were shader defs, one compiled program per combination; WebGL2 compiles each on
/// the main thread (0.5–1 s apiece on an iPhone), so a key's switches are uniform branches and court, character and
/// effect draws share a handful of programs.
pub const FLAG_TEXTURED: u32 = 1;
pub const FLAG_MODULATE: u32 = 2;
pub const FLAG_FOG: u32 = 4;
/// `@add`/`@sub`: Cs·As premultiplied in the shader.
pub const FLAG_PREMUL: u32 = 8;
pub const FLAG_SUB: u32 = 16;
/// Writes no Z: the shadow pass drops every pixel.
pub const FLAG_NO_Z: u32 = 32;
/// TEST A < 0x80: alpha 0 is left out too, before the blend (P32).
pub const FLAG_CLEAR_ZERO: u32 = 64;

/// The light VU1 has outside a match camera (direction, colour, ambient): white, from (1, 2, 1)/√6.
pub const DEFAULT_LIGHT: (Vec4, Vec4, Vec4) =
    (Vec4::new(0.408248, 0.816497, 0.408248, 0.0), Vec4::new(0.49, 0.49, 0.49, 1.0), Vec4::new(0.5, 0.5, 0.5, 1.0));

/// A court's light from its `envir_cNN.dat` (the light row `court_clear` reads) in weather `w`:
/// (colour, ambient, second) = the row's RGB × +0x10 (× the weather's scale), × +0xc and × +0x14; rain greys the RGB
/// to its mean. The direction is the sun's (`shadow::Sun::light`), the second light's the opposite.
pub fn court_light(envir: &[u8], w: &Look) -> Option<(Vec4, Vec4, Vec4)> {
    let (rgb, ambient, intensity) = light_row(envir, w)?;
    let row = light_rgb(envir, w)?.1;
    let third = f32::from_le_bytes(envir.get(row + 0x14..row + 0x18)?.try_into().ok()?);
    Some(((rgb * intensity).extend(1.0), (rgb * ambient).extend(1.0), (rgb * third).extend(1.0)))
}

/// The light VU1 has for the match's characters and ball (the game copies the court's light for them with factors of
/// their own): (colour, ambient, second) = the light row's RGB × +0x1c, × +0x18 and × +0x20, each the court's +0x10 /
/// +0xc / +0x14 where 0, and not × the weather's scale. A model's light scale (`shade`) multiplies the colour. The
/// second light is the court's, opposite the sun.
pub fn model_light(envir: &[u8], w: &Look) -> Option<(Vec4, Vec4, Vec4)> {
    let (rgb, row) = light_rgb(envir, w)?;
    let f = |o: usize| Some(f32::from_le_bytes(envir.get(o..o + 4)?.try_into().ok()?));
    let or = |a: f32, b: f32| if a != 0.0 { a } else { b };
    let k = |own: usize, court: usize| Some((rgb * or(f(row + own)?, f(row + court)?)).extend(1.0));
    Some((k(0x1c, 0x10)?, k(0x18, 0xc)?, k(0x20, 0x14)?))
}

/// The ball's light: the court's own ([`court_light`]: the light row's RGB × its ambient and × its intensity), no
/// second; drawn unlit, so it shows ambient + light (the light scaled by the sun-shade). B1168a: across courts 4, 7,
/// 9 and 10 the original's ball (÷ the row's RGB) follows the court's ambient + intensity (1.2, 1.2, 1.82, 1.44:
/// 1 : 1 : 1.52 : 1.2, shots 1 : 1.04 : 1.5 : 1.17), not the models' ambient (0.8, 0.53, 0.99, 0.69), which drew it
/// ~30 % dull on court 7.
pub fn ball_light(envir: &[u8], w: &Look) -> Option<(Vec4, Vec4, Vec4)> {
    let (light, ambient, _) = court_light(envir, w)?;
    Some((light, ambient, Vec4::ZERO))
}

/// The light VU1 has for the match's players: (colour, ambient) = the light row's RGB × the court's own player factors
/// (`exe::Game::player_light`: [ambient, light, second, fog near F]), not the row's model factors and not × the
/// weather's scale: (colour, ambient, second). The second light shines along the court towards the player's end:
/// direction (0, 0, z) with z the sign of the player's game z (`player_light2`).
pub fn player_light(envir: &[u8], w: &Look, factors: [f32; 4]) -> Option<(Vec4, Vec4, Vec4)> {
    let (rgb, _) = light_rgb(envir, w)?;
    Some(((rgb * factors[1]).extend(1.0), (rgb * factors[0]).extend(1.0), (rgb * factors[2]).extend(1.0)))
}

/// The players' second light direction for a player at game z `z`: the game's (0, 0, −end), end +1 on the −z half.
pub fn player_light2(z: f32) -> Vec4 {
    Vec4::new(0.0, 0.0, if z < 0.0 { -1.0 } else { 1.0 }, 0.0)
}

/// The court light's intensity in weather `w` (the row's +0x10 × the weather's scale).
pub fn court_intensity(envir: &[u8], w: &Look) -> Option<f32> {
    Some(light_row(envir, w)?.2)
}

/// The light row's RGB, ambient and intensity in weather `w`.
fn light_row(envir: &[u8], w: &Look) -> Option<(Vec3, f32, f32)> {
    let f = |o: usize| Some(f32::from_le_bytes(envir.get(o..o + 4)?.try_into().ok()?));
    let (rgb, row) = light_rgb(envir, w)?;
    Some((rgb, f(row + 0xc)?, hst_sim::ps2::mul(f(row + 0x10)?, w.scale)))
}

/// The light row's RGB in weather `w` (rain greys it to its mean) and the row's offset. The file has a threshold,
/// light and fog row per season, but the envir load copies season 0's rows over seasons 1–3, so singles (season 1)
/// and doubles alike read row 0.
fn light_rgb(envir: &[u8], w: &Look) -> Option<(Vec3, usize)> {
    let f = |o: usize| Some(f32::from_le_bytes(envir.get(o..o + 4)?.try_into().ok()?));
    let t = ((*envir.get(0x10)? as i8) < 1) as usize;
    let row = 0xd0 + t * 0x38;
    let mut rgb = Vec3::new(f(row)?, f(row + 4)?, f(row + 8)?);
    if w.grey {
        use hst_sim::ps2;
        rgb = Vec3::splat(ps2::div(ps2::add(ps2::add(rgb.x, rgb.y), rgb.z), 3.0));
    }
    Some((rgb, row))
}

/// The hole model's colour shift the court load applies (hue °, saturation %, lightness %): `envir_cNN.dat`
/// +0x4e8/+0x4ec/+0x4f0 + `envir_cNN_h01.dat` +0x60/+0x64/+0x68, hue mod 360 (C remainder), the others clamped to
/// ±100; None when it is no shift.
pub fn hole_hsl(envir: &[u8], hole: &[u8]) -> Option<[i32; 3]> {
    let i = |d: &[u8], o: usize| Some(i32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?));
    let k = [(0x4e8, 0x60), (0x4ec, 0x64), (0x4f0, 0x68)].map(|(a, b)| Some(i(envir, a)? + i(hole, b)?));
    let [h, s, l] = [k[0]?, k[1]?, k[2]?];
    let hsl = [h % 360, s.clamp(-100, 100), l.clamp(-100, 100)];
    (hsl != [0; 3]).then_some(hsl)
}

/// Where the court draw stands backdrop model `i` (0 sky, 1 `_clo`, 2 `_acc`, 3 `_bg`) each frame: at the camera's
/// eye + (0, lift, 0) game y, turned about game y by yaw. Yaw = `envir_cNN.dat` +0x450 + 4i − the hole's
/// `envir_cNN_h01.dat` +0x58 (degrees) × 0.017453292, wrapped to ±π; lift = the hole file's +0x10 + 4i. The load
/// copies season 0's rows over the other seasons', so every season uses these. With no hole file the lift is 370 and
/// the hole's turn 0. Returns (yaw, lift).
pub fn backdrop(envir: &[u8], hole: Option<&[u8]>, i: usize) -> (f32, f32) {
    use hst_sim::ps2::{add, mul, sub};
    let f = |d: &[u8], o: usize| d.get(o..o + 4).map_or(0.0, |b| f32::from_le_bytes(b.try_into().unwrap()));
    let (turn, lift) = hole.map_or((0.0, 370.0), |h| (f(h, 0x58), f(h, 0x10 + 4 * i)));
    let mut yaw = sub(add(f(envir, 0x450 + 4 * i), 0.0), mul(turn, 0.017453292));
    if yaw > std::f32::consts::PI {
        yaw = sub(yaw, 6.2831855);
    } else if yaw < -std::f32::consts::PI {
        yaw = add(yaw, 6.2831855);
    }
    (yaw, lift)
}

/// A vertex colour shifted by `hsl` ([`hole_hsl`]) as the game does it: to HSL from byte/255, hue + hue/360 (wrapped),
/// saturation and lightness + /100 (clamped to 0..1), back to RGB, each channel ×255 truncated.
pub fn hsl_shift(c: [u8; 3], [hue, sat, light]: [i32; 3]) -> [u8; 3] {
    use hst_sim::ps2::{add, div, msub, mul, sub};
    const S6: f32 = 0.16666667;
    const T1: f32 = 0.33333334;
    const T2: f32 = 0.6666667;
    let [r, g, b] = c.map(|x| div(x as f32, 255.0));
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = div(add(mx, mn), 2.0);
    let (mut h, mut s) = (0.0, 0.0);
    if mx != mn {
        let d = sub(mx, mn);
        s = if l <= 0.5 { div(d, add(mx, mn)) } else { div(d, sub(sub(2.0, mx), mn)) };
        let k = |x: f32| div(mul(sub(mx, x), S6), d);
        let (dr, dg, db) = (k(r), k(g), k(b));
        h = if r == mx { sub(db, dg) } else if g == mx { sub(add(dr, T1), db) } else { sub(add(dg, T2), dr) };
        if h < 0.0 {
            h = add(h, 1.0);
        }
        if h > 1.0 {
            h = sub(h, 1.0);
        }
    }
    h = add(h, div(hue as f32, 360.0));
    while h >= 1.0 {
        h = sub(h, 1.0);
    }
    while h < 0.0 {
        h = add(h, 1.0);
    }
    let s = add(s, div(sat as f32, 100.0)).clamp(0.0, 1.0);
    let l = add(l, div(light as f32, 100.0)).clamp(0.0, 1.0);
    let rgb = if s == 0.0 {
        [l; 3]
    } else {
        let q = if l <= 0.5 { mul(l, add(s, 1.0)) } else { msub(add(l, s), l, s) };
        let p = sub(mul(l, 2.0), q);
        let ch = |mut t: f32| {
            if t < 0.0 {
                t = add(t, 1.0);
            }
            if t > 1.0 {
                t = sub(t, 1.0);
            }
            if t < S6 {
                add(p, div(mul(t, sub(q, p)), S6))
            } else if t < 0.5 {
                q
            } else if t < T2 {
                add(p, div(mul(sub(T2, t), sub(q, p)), S6))
            } else {
                p
            }
        };
        [ch(add(h, T1)), ch(h), ch(sub(h, T1))]
    };
    rgb.map(|x| mul(x, 255.0) as u8)
}

/// Fog parameters that leave every pixel as it is.
pub const NO_FOG: Vec4 = Vec4::new(255.0, 255.0, 0.0, 1.0);

/// A court's fogs from its `envir_cNN.dat` (season 0's fog row, see `light_rgb`) in weather `w`:
/// `GsUniform::fog` for the court, for the background models (`_bg`, `_acc`) and for the sky (both flat: the same
/// F at every depth), and the `fog_color` they share (white in rain; × the weather's scale).
pub fn court_fog(envir: &[u8], w: &Look) -> Option<(Vec4, Vec4, Vec4, Vec4)> {
    let row = envir.get(0x290..0x2f0)?;
    let f = |o: usize| f32::from_le_bytes(row[o..o + 4].try_into().unwrap());
    let rgb = if w.grey { [255; 3] } else { [row[0x18], row[0x19], row[0x1a]] };
    let colour = Vec4::new(rgb[0] as f32, rgb[1] as f32, rgb[2] as f32, 255.0).map(|c| (c * w.scale) as u8 as f32) / 255.0;
    // off: the game sets (255, 255, 0, 0.001)
    const OFF: Vec4 = Vec4::new(255.0, 255.0, 0.0, 0.001);
    let (near, far, z0, mut z1) = if row[0] != 0 { OFF.into() } else { (f(0x28), w.far.unwrap_or(f(0x2c)), w.z[0].unwrap_or(f(0x38)), w.z[1].unwrap_or(f(0x3c))) };
    if z1 <= z0 {
        z1 = z0 + 1.0;
    }
    let flat = |off: u8, v: f32| if off != 0 { OFF } else { Vec4::new(v, v, 0.0, 1.0) };
    Some((Vec4::new(near, far, z0, z1), flat(row[1], w.bg.unwrap_or(f(0x30))), flat(row[2], w.sky.unwrap_or(f(0x34))), colour.with_w(1.0)))
}

/// The colour the game clears the screen to before a court frame (what shows above the sky dome's open top).
/// `sky` is the drawn sky's top-ring vertex colour × material colour / 128 (0..255). Per season the file has a
/// time-of-day threshold byte at 0x10 (sub-row 1 when it is below the hole, 1) and two light rows at 0xd0
/// (RGB, intensity, ambient); the sky fog's F (the fog row's +0x34, or the weather's) mixes in FOGCOL.
/// ponytail: the eye-height term that lifts F only matters off court (0 for a match camera).
pub fn court_clear(envir: &[u8], sky: [f32; 3], w: &Look) -> Option<[u8; 3]> {
    let (rgb, ambient, intensity) = light_row(envir, w)?;
    let (_, _, sky_fog, colour) = court_fog(envir, w)?;
    let (k, big_f) = (ambient + intensity, sky_fog.x);
    let mut out = [0; 3];
    for i in 0..3 {
        let v = sky[i] * rgb[i] * k * big_f + (colour[i] * 255.0).round() * (255.0 - big_f);
        out[i] = (v / 255.0).min(255.0) as u8;
    }
    Some(out)
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(GsKey)]
#[uniform(0, GsUniform)]
pub struct GsMaterial {
    pub uniform: GsUniform,
    /// Raw (non-sRGB) texels: the GS works on the stored values.
    #[texture(1)]
    #[sampler(2)]
    pub texture: Option<Handle<Image>>,
    pub key: GsKey,
    /// Added to the view depth the blended draws are sorted by (farthest first): the court hole's parts go first, in
    /// its material order, as the game draws them.
    pub order: f32,
}

impl From<&GsMaterial> for GsUniform {
    fn from(m: &GsMaterial) -> Self {
        let k = m.key;
        let bit = |on: bool, f: u32| if on { f } else { 0 };
        let flags = bit(k.textured, FLAG_TEXTURED)
            | bit(k.modulate, FLAG_MODULATE)
            | bit(k.fog, FLAG_FOG)
            | bit(matches!(k.blend, Some(mtl::Blend::Add | mtl::Blend::Sub)), FLAG_PREMUL)
            | bit(k.blend == Some(mtl::Blend::Sub), FLAG_SUB)
            | bit(matches!(k.test, Test::Lt60 | Test::Lt70 | Test::Lt80 | Test::Never), FLAG_NO_Z)
            | bit(k.test == Test::Lt80, FLAG_CLEAR_ZERO);
        let (alpha_min, alpha_max) = match k.test {
            Test::Always | Test::Never => (0.0, 256.0),
            Test::Ge40 => (64.0, 256.0),
            Test::Ge60 => (96.0, 256.0),
            Test::Lt60 => (0.0, 96.0),
            Test::Ge70 => (112.0, 256.0),
            Test::Lt70 => (0.0, 112.0),
            Test::Ge80 => (128.0, 256.0),
            Test::Lt80 => (0.0, 128.0),
        };
        GsUniform { flags, alpha_min, alpha_max, ..m.uniform }
    }
}

impl From<&GsMaterial> for GsKey {
    fn from(m: &GsMaterial) -> Self {
        m.key
    }
}

impl GsMaterial {
    /// The draws (one, or two for TEST mode 20..29) of material `m` in a batch with PRIM bits `prim`.
    pub fn for_batch(m: &mtl::Material, prim: u8, texture: Option<Handle<Image>>) -> Vec<GsMaterial> {
        let textured = prim & 0x10 != 0 && texture.is_some();
        let opaque_colour = m.color[3] * 128.0;
        let modulate = !(opaque_colour as i32 == 0x80 && !m.name.contains("@vert"));
        // `@add`/`@sub` batches without ABE (the court lines) still blend on the PS2 (compared on court 10)
        let blend = (prim & 0x40 != 0 || m.blend() != mtl::Blend::Normal).then(|| m.blend());
        let mode = i16::from_le_bytes([m.header[0x1e], m.header[0x1f]]);
        let tests = if m.blend() != mtl::Blend::Normal {
            vec![Test::Never]
        } else {
            match mode {
                10..=19 => vec![Test::Ge40],
                20..=29 => vec![Test::Ge70, Test::Lt70],
                _ => vec![Test::Always],
            }
        };
        let f = |o: usize| f32::from_le_bytes(m.header[o..o + 4].try_into().unwrap());
        let uniform = GsUniform { color: Vec4::from(m.color), shininess: (128.0 * f(0x10).powf(1.65)).max(1.0), highlight: f(0x14), shadow: 0.0, uv_offset: Vec2::ZERO, fog: NO_FOG, fog_color: Vec4::ONE, lod_k: 0.0, light_dir: DEFAULT_LIGHT.0, light_color: DEFAULT_LIGHT.1, ambient: DEFAULT_LIGHT.2, light2_dir: Vec4::ZERO, light2_color: Vec4::ZERO, glare: 0.0, unlit: 0.0, screen_lod: 0.0, flags: 0, alpha_min: 0.0, alpha_max: 0.0 };
        tests
            .into_iter()
            .map(|test| GsMaterial {
                uniform,
                texture: texture.clone().filter(|_| textured),
                key: GsKey { textured, modulate, test, blend, fog: prim & 0x20 != 0, cull: !m.two_sided, mirror: false, guard: false, clear: false },
                order: 0.0,
            })
            .collect()
    }

    /// [`Self::for_batch`] for a court model as the game loads and draws it. At load a MODULATE material turns on
    /// ABE in all its batches and an `@add` batch (ALPHA 0x48) drops FGE. The hole model (`hole`) is drawn faded:
    /// every batch ABE, TFX MODULATE, TEST "A ≥ 0x80: colour and Z, else colour only" (GEQUAL 0x80, FB_ONLY), with
    /// the model's vertex alpha (not the highlight) as the GS alpha, which fades the decals (grass, dirt) into the
    /// ground under them.
    pub fn for_court_batch(m: &mtl::Material, prim: u8, texture: Option<Handle<Image>>, hole: bool) -> Vec<GsMaterial> {
        let modulate = hole || (m.color[3] * 128.0) as i32 != 0x80 || m.name.contains("@vert");
        let mut prim = if modulate { prim | 0x40 } else { prim };
        if m.blend() == mtl::Blend::Add {
            prim &= !0x20;
        }
        let mut draws = Self::for_batch(m, prim, texture);
        // the hole model is exempt: on the indoor court it holds the hall's ceiling, which the original draws from
        // the low replay cameras looking up
        draws.iter_mut().for_each(|d| d.key.guard = !hole);
        if hole {
            let mut lt = draws.swap_remove(0);
            lt.key.modulate = true;
            lt.uniform.highlight = 0.0;
            // where A ≥ 0x80 = 1.0, the normal blend gives the source colour exactly
            let ge = GsMaterial { key: GsKey { test: Test::Ge80, blend: lt.key.blend.filter(|&b| b != mtl::Blend::Normal), ..lt.key }, ..lt.clone() };
            lt.key.test = Test::Lt80;
            draws = vec![ge, lt];
        }
        draws
    }
}

/// Which triangles of a hole batch's two draws ([`GsMaterial::for_court_batch`]) can draw a pixel. By gs.wesl's maths
/// the alpha tested is ⌊At·Af / 0x80⌋, At the sampled texel alpha (0..0x80: texel byte · 0x80/0xff, rounded) and Af
/// the vertex alpha (vertex × material colour, cut to 8 bits, interpolated); filtering and interpolation only mix
/// values between those of the texels and vertices around. So the blended `Test::Lt80` draw has nothing in a triangle
/// whose three vertices have Af ≥ 0x80 and whose texels (all its UVs can sample, at any level) are all 0xff, and the
/// `Test::Ge80` one nothing in a triangle whose vertices all have Af < 0x80, or Af ≤ 0x80 and no 0xff texel. P32: the
/// indoor court's hole model fills the screen and draws its floor faded (Af 0x6c), so every pixel was shaded by both.
pub struct SeeThrough {
    /// Per mip level: width, height and summed-area tables of the texels below 0xff and of those at 0xff.
    levels: Vec<(i64, i64, [Vec<u32>; 2])>,
    repeat: [bool; 2],
}

impl SeeThrough {
    /// From the texture as uploaded (RGBA8, its levels one after another); `None` if it isn't that.
    pub fn new(img: &Image) -> Option<SeeThrough> {
        let data = img.data.as_ref()?;
        if img.texture_descriptor.format.block_copy_size(None) != Some(4) {
            return None;
        }
        let (mut w, mut h) = (img.width() as i64, img.height() as i64);
        let (mut levels, mut at) = (Vec::new(), 0);
        for _ in 0..img.texture_descriptor.mip_level_count {
            let texels = data.get(at..at + (4 * w * h) as usize)?;
            let sat = |opaque: bool| {
                let mut sat = vec![0u32; ((w + 1) * (h + 1)) as usize];
                for y in 0..h {
                    let mut row = 0;
                    for x in 0..w {
                        row += ((texels[(4 * (y * w + x) + 3) as usize] == 0xff) == opaque) as u32;
                        sat[((y + 1) * (w + 1) + x + 1) as usize] = sat[(y * (w + 1) + x + 1) as usize] + row;
                    }
                }
                sat
            };
            levels.push((w, h, [sat(false), sat(true)]));
            at += (4 * w * h) as usize;
            (w, h) = ((w / 2).max(1), (h / 2).max(1));
        }
        let repeat = match &img.sampler {
            bevy::image::ImageSampler::Descriptor(d) => [d.address_mode_u, d.address_mode_v].map(|m| m == bevy::image::ImageAddressMode::Repeat),
            _ => [true; 2],
        };
        Some(SeeThrough { levels, repeat })
    }

    /// Whether a texel below 0xff (`opaque` false) or at 0xff (true) lies where UVs in `lo..=hi` can sample, at any
    /// level.
    fn any(&self, lo: [f32; 2], hi: [f32; 2], opaque: bool) -> bool {
        self.levels.iter().any(|(w, h, sats)| {
            let sat = &sats[opaque as usize];
            // the bilinear footprint (texel centres at +0.5) and a texel's margin for rounding
            let span = |l: f32, h: f32, n: i64, repeat: bool| -> Vec<(i64, i64)> {
                let (a, b) = ((l * n as f32 - 0.5).floor() as i64 - 1, (h * n as f32 - 0.5).floor() as i64 + 2);
                if !repeat {
                    return vec![(a.clamp(0, n - 1), b.clamp(0, n - 1))];
                }
                if b - a + 1 >= n {
                    return vec![(0, n - 1)];
                }
                let (a, b) = (a.rem_euclid(n), b.rem_euclid(n));
                if a <= b { vec![(a, b)] } else { vec![(a, n - 1), (0, b)] }
            };
            let at = |x: i64, y: i64| sat[(y * (w + 1) + x) as usize];
            span(lo[0], hi[0], *w, self.repeat[0]).into_iter().any(|(x0, x1)| {
                span(lo[1], hi[1], *h, self.repeat[1]).into_iter().any(|(y0, y1)| at(x1 + 1, y1 + 1) + at(x0, y0) > at(x0, y1 + 1) + at(x1 + 1, y0))
            })
        })
    }
}

/// [`SeeThrough`]: per triangle of `indices` (a list), whether the hole draw with `test` (`Test::Ge80` or
/// `Test::Lt80`) can draw a pixel of it, given the vertices' alphas and UVs (`alpha` empty: no vertex colours, 1.0) and
/// the material colour's alpha. `texture` `None`: untextured (At = 0x80). Where `Test::Lt80` can't, every pixel passes
/// `Test::Ge80`.
pub fn hole_triangles(test: Test, indices: &[u32], alpha: &[f32], uv: &[[f32; 2]], colour_a: f32, texture: Option<&SeeThrough>) -> Vec<bool> {
    // gs.wesl's vertex stage: the colour × material colour, FTOI to 8 bits
    let af = |i: u32| ((alpha.get(i as usize).copied().unwrap_or(1.0) * colour_a * 128.0).min(255.0) + 1e-3).floor();
    let lt = test == Test::Lt80;
    indices
        .chunks(3)
        .map(|t| {
            let (lo_a, hi_a) = t.iter().map(|&i| af(i)).fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), a| (l.min(a), h.max(a)));
            if lt && lo_a < 128.0 || !lt && hi_a > 128.0 {
                return true;
            }
            if !lt && hi_a < 128.0 {
                return false;
            }
            let Some(tex) = texture else { return !lt };
            let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
            for &i in t {
                let Some(&[u, v]) = uv.get(i as usize) else { return true };
                (lo, hi) = ([lo[0].min(u), lo[1].min(v)], [hi[0].max(u), hi[1].max(v)]);
            }
            !(lo[0].is_finite() && lo[1].is_finite() && hi[0].is_finite() && hi[1].is_finite()) || tex.any(lo, hi, !lt)
        })
        .collect()
}

/// B762: per triangle of `indices` (a list), whether any of its vertices has a GS alpha Af above 0 (vertex alpha ×
/// material colour alpha `colour_a`, cut to 8 bits as gs.wesl's vertex stage does; `alpha` empty: no vertex colours,
/// 1.0). Af interpolates between the three, so a triangle whose vertices are all at 0 has Af 0 at every pixel, and a
/// MODULATE draw's alpha (At·Af) is 0 there: a draw that leaves alpha 0 out ([`GsMaterial::blank_at_zero`]) draws
/// nothing of it.
pub fn drawn_triangles(indices: &[u32], alpha: &[f32], colour_a: f32) -> Vec<bool> {
    let af = |i: u32| ((alpha.get(i as usize).copied().unwrap_or(1.0) * colour_a * 128.0).min(255.0) + 1e-3).floor();
    indices.chunks(3).map(|t| t.iter().any(|&i| af(i) >= 1.0)).collect()
}

impl GsMaterial {
    /// B762: whether this draw leaves every pixel at alpha 0 as it was, colour and Z (and casts no shadow from it):
    /// MODULATE (HIGHLIGHT2's alpha ignores the vertex alpha) and either a test with a bound above 0 (the pixel fails
    /// and writes nothing) or a blended colour-only draw (A < bound, `Never`: alpha 0 blends to the frame buffer as it
    /// was). `Always` writes Z wherever it draws.
    pub fn blank_at_zero(&self) -> bool {
        self.key.modulate
            && match self.key.test {
                Test::Always => false,
                Test::Ge40 | Test::Ge60 | Test::Ge70 | Test::Ge80 => true,
                Test::Lt60 | Test::Lt70 | Test::Lt80 | Test::Never => self.key.blend.is_some(),
            }
    }
}

impl Material for GsMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://hst_base/gs.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://hst_base/gs.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://hst_base/gs_prepass.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://hst_base/gs_prepass.wesl".into()
    }

    fn depth_bias(&self) -> f32 {
        self.order
    }

    fn alpha_mode(&self) -> AlphaMode {
        // blended draws and those that write no Z (e.g. the unblended `line@add` court lines) go after the opaque
        // ones, back to front, as the PS2 draws them after the ground they lie on; specialize sets the real blend.
        // Alpha-tested ones are Mask so the shadow pass runs the test too.
        if self.key.blend.is_some() || matches!(self.key.test, Test::Lt60 | Test::Lt70 | Test::Lt80 | Test::Never) {
            AlphaMode::Blend
        } else if self.key.test == Test::Always {
            AlphaMode::Opaque
        } else {
            AlphaMode::Mask(0.5)
        }
    }

    fn enable_prepass() -> bool {
        true
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let k = key.bind_group_data;
        // ponytail: the shadow pass (Bevy's only DEPTH_PREPASS here) keeps both faces, as the shadows had before;
        // check against the game's caster draw if a one-sided prop's shadow looks wrong
        let shadow = descriptor.vertex.shader_defs.iter().any(|d| matches!(d, bevy::shader::ShaderDefVal::Bool(n, true) if n == "PREPASS_PIPELINE"));
        descriptor.primitive.cull_mode = (k.cull && !shadow).then_some(if k.mirror { bevy::render::render_resource::Face::Front } else { bevy::render::render_resource::Face::Back });
        if let Some(ds) = descriptor.depth_stencil.as_mut() {
            ds.depth_write_enabled = Some(!matches!(k.test, Test::Lt60 | Test::Lt70 | Test::Lt80 | Test::Never));
        }
        if k.guard && !shadow {
            descriptor.vertex.shader_defs.push("GS_GUARD".into());
            // B485: WebGL2 drops the guard band's triangles in the fragment stage, not by a NaN position; so does ARM
            // Linux (M155b: NaN positions stalled the Mali blob: frames of seconds, the screen black)
            #[cfg(any(target_arch = "wasm32", all(target_os = "linux", target_arch = "aarch64")))]
            for defs in [Some(&mut descriptor.vertex.shader_defs), descriptor.fragment.as_mut().map(|f| &mut f.shader_defs)].into_iter().flatten() {
                defs.push("GS_GUARD_DISCARD".into());
            }
        }
        // the browser build is WebGL2's (no noperspective), ARM Linux's GL ES too (M155b: the Mali blob refused it)
        #[cfg(any(target_arch = "wasm32", all(target_os = "linux", target_arch = "aarch64")))]
        for defs in [Some(&mut descriptor.vertex.shader_defs), descriptor.fragment.as_mut().map(|f| &mut f.shader_defs)].into_iter().flatten() {
            defs.push("GS_NO_LINEAR".into());
        }
        // the shadow pass has no fragment stage for draws that cannot discard
        let Some(fragment) = descriptor.fragment.as_mut() else { return Ok(()) };
        let defs = &mut fragment.shader_defs;
        // `HST_CLEAR=0`: drawn in the way as before, for A/B shots
        static CLEAR: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("HST_CLEAR").map_or(true, |v| v != "0"));
        if k.clear && *CLEAR {
            defs.push("GS_CLEAR".into());
        }
        // B886: an unblended draw writes alpha 1 past its test: what reads the target's alpha (the player shadow
        // pictures, the previews) wants coverage, and no blend reads it
        if k.blend.is_none() {
            defs.push("GS_OPAQUE".into());
        }
        // only the previews read the target's alpha (inspect.wesl): a blended draw over their −1 clear leaves 2a − 1,
        // so a part drawn only blended (a mod's BLEND cloth, M1k) still shows; over an opaque draw it stays ≥ 0
        let keep_alpha = BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::OneMinusSrcAlpha, operation: BlendOperation::Add };
        let color = |dst_factor, operation| BlendComponent { src_factor: BlendFactor::SrcAlpha, dst_factor, operation };
        // `@add`/`@sub` premultiply Cs·As in the shader, truncated as the GS does
        let premul = |operation| BlendComponent { src_factor: BlendFactor::One, dst_factor: BlendFactor::One, operation };
        let blend = k.blend.map(|b| BlendState {
            color: match b {
                mtl::Blend::Normal => color(BlendFactor::OneMinusSrcAlpha, BlendOperation::Add),
                mtl::Blend::Add => premul(BlendOperation::Add),
                // dst·1 − src·As
                mtl::Blend::Sub => premul(BlendOperation::ReverseSubtract),
            },
            alpha: keep_alpha,
        });
        for t in fragment.targets.iter_mut().flatten() {
            t.blend = blend;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Synthetic envir rows; the formula was checked against slot 5's RAM (court 10: the sky matrix at eye + 194,
    /// the bg's turned by envir +0x45c = 0.0874 with the hole's 0.0001°).
    #[test]
    fn backdrop_yaw_lift() {
        let mut envir = vec![0u8; 0x550];
        let mut hole = vec![0u8; 0xd0];
        envir[0x45c..0x460].copy_from_slice(&0.5f32.to_le_bytes());
        envir[0x450..0x454].copy_from_slice(&3.0f32.to_le_bytes());
        hole[0x58..0x5c].copy_from_slice(&(-90.0f32).to_le_bytes());
        hole[0x1c..0x20].copy_from_slice(&476.0f32.to_le_bytes());
        let (yaw, lift) = backdrop(&envir, Some(&hole), 3);
        assert_eq!(lift, 476.0);
        assert!((yaw - (0.5 + std::f32::consts::FRAC_PI_2)).abs() < 1e-6);
        // 3 + π/2 wraps below π
        assert!((backdrop(&envir, Some(&hole), 0).0 - (3.0 + std::f32::consts::FRAC_PI_2 - std::f32::consts::TAU)).abs() < 1e-5);
        assert_eq!(backdrop(&envir, None, 2), (0.0, 370.0));
    }

    #[test]
    fn hole_hsl_shift() {
        // court 4's hole model: lightness +8 (vertex colours read back from slot 4's RAM)
        for (c, want) in [([39, 39, 39], [59, 59, 59]), ([0, 2, 0], [0, 42, 0]), ([70, 60, 49], [93, 80, 65]), ([94, 98, 110], [112, 117, 131]), ([102, 105, 128], [121, 124, 148])] {
            assert_eq!(hsl_shift(c, [0, 0, 8]), want, "{c:?}");
        }
        let (mut envir, mut hole) = (vec![0; 0x4f4], vec![0; 0x6c]);
        assert_eq!(hole_hsl(&envir, &hole), None);
        envir[0x4e8..0x4ec].copy_from_slice(&350i32.to_le_bytes());
        hole[0x60..0x64].copy_from_slice(&20i32.to_le_bytes());
        hole[0x68..0x6c].copy_from_slice(&150i32.to_le_bytes());
        assert_eq!(hole_hsl(&envir, &hole), Some([10, 0, 100]));
    }

    fn material(name: &str, mode: i16, alpha: f32) -> mtl::Material {
        let mut header = [0; 0x30];
        header[0x1e..0x20].copy_from_slice(&mode.to_le_bytes());
        mtl::Material { texture: Some(0), color: [1.0, 1.0, 1.0, alpha], attributes: None, two_sided: false, name: name.into(), header }
    }

    #[test]
    fn for_batch_keys() {
        let tex = Some(Handle::default());
        let keys = |m: &mtl::Material, prim| GsMaterial::for_batch(m, prim, tex.clone()).iter().map(|g| g.key).collect::<Vec<_>>();
        // opaque material, textured unblended batch: HIGHLIGHT2, no test
        let k = keys(&material("grass", 5, 1.0), 0x30);
        assert_eq!(k, [GsKey { textured: true, modulate: false, test: Test::Always, blend: None, fog: true, cull: true, mirror: false, guard: false, clear: false }]);
        // mode 15 cut-out, translucent colour → MODULATE
        let k = keys(&material("leaf", 15, 0.5), 0x70);
        assert_eq!(k, [GsKey { textured: true, modulate: true, test: Test::Ge40, blend: Some(mtl::Blend::Normal), fog: true, cull: true, mirror: false, guard: false, clear: false }]);
        // mode 25: two draws
        assert_eq!(keys(&material("fence@vert", 25, 1.0), 0x70).iter().map(|k| k.test).collect::<Vec<_>>(), [Test::Ge70, Test::Lt70]);
        // court lines: @add without ABE still adds, no Z; @sub wins over @add; untextured batch
        let k = keys(&material("line@add@sub", 15, 0.4), 0x20);
        assert_eq!(k, [GsKey { textured: false, modulate: true, test: Test::Never, blend: Some(mtl::Blend::Sub), fog: true, cull: true, mirror: false, guard: false, clear: false }]);
        // specular exponent 128·(+0x10)^1.65, at least 1; highlight +0x14
        let mut m = material("crayline", 5, 1.0);
        m.header[0x10..0x14].copy_from_slice(&0.49f32.to_le_bytes());
        m.header[0x14..0x18].copy_from_slice(&0.9f32.to_le_bytes());
        let u = GsMaterial::for_batch(&m, 0x30, tex.clone())[0].uniform;
        assert!((u.shininess - 39.46).abs() < 0.05 && u.highlight == 0.9, "{u:?}");
        assert_eq!(GsMaterial::for_batch(&material("x", 5, 1.0), 0x30, tex.clone())[0].uniform.shininess, 1.0);
        assert!(!keys(&material("x", 5, 1.0), 0x10)[0].fog);
    }

    #[test]
    fn drawn_triangles_leave_out_alpha_zero() {
        let tri = [0, 1, 2, 3, 4, 5];
        // vertex alpha 0 everywhere in the first, one vertex at 1/128 in the second
        let alpha = [0.0, 0.0, 0.0, 0.0, 1.0 / 128.0, 0.0];
        assert_eq!(drawn_triangles(&tri, &alpha, 1.0), [false, true]);
        // × material alpha 0x40: 1/128 · 0.5 cuts to Af 0
        assert_eq!(drawn_triangles(&tri, &alpha, 0.5), [false, false]);
        assert_eq!(drawn_triangles(&tri, &[0.5, 0.0, 0.0, 0.0, 0.0, 0.0], 1.0 / 64.0), [true, false]);
        // no vertex colours: the material alpha alone
        assert_eq!(drawn_triangles(&tri, &[], 1.0 / 128.0), [true, true]);
        assert_eq!(drawn_triangles(&tri, &[], 0.0), [false, false]);
        // which court draws leave alpha 0 out: TEST 20..29's halves and 10..19 under MODULATE, not HIGHLIGHT2, not
        // an always-pass blended draw (it writes Z)
        let tex = Some(Handle::default());
        let blank = |m: &mtl::Material| GsMaterial::for_court_batch(m, 0x10, tex.clone(), false).iter().map(GsMaterial::blank_at_zero).collect::<Vec<_>>();
        assert_eq!(blank(&material("wallnet@vert", 20, 1.0)), [true, true]);
        assert_eq!(blank(&material("x", 15, 0.5)), [true]);
        assert_eq!(blank(&material("x", 20, 1.0)), [false, false]);
        assert_eq!(blank(&material("x", 0, 0.5)), [false]);
        assert_eq!(blank(&material("x@add", 0, 0.5)), [true]);
    }

    #[test]
    fn hole_triangles_where_a_pixel_can_pass() {
        use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
        // 16×16 with one see-through texel at (15, 0), and its 8×8 level 1 at (7, 0)
        let mut data = vec![0xff; 4 * 256];
        data[4 * 15 + 3] = 0xfe;
        let mut img = Image::new(Extent3d { width: 16, height: 16, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8Unorm, default());
        let data = img.data.as_mut().unwrap();
        data.extend([0xff; 4 * 64]);
        data[4 * 256 + 4 * 7 + 3] = 0x80;
        img.texture_descriptor.mip_level_count = 2;
        let tex = SeeThrough::new(&img).unwrap();
        let tri = [0, 1, 2];
        let (yes, no) = (vec![true], vec![false]);
        let rect = |x: [f32; 2], y: [f32; 2]| [[x[0], y[0]], [x[1], y[1]], [x[0], y[1]]];
        let (left, right) = (rect([0.0, 0.1], [0.4, 0.7]), rect([0.9, 0.95], [0.0, 0.05]));
        // repeating: the left middle is clear; the top right holds it, and so does a UV a turn further on
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &left, 1.0, Some(&tex)), no);
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &right, 1.0, Some(&tex)), yes);
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &rect([1.9, 1.95], [0.0, 0.05]), 1.0, Some(&tex)), yes);
        // a faded vertex or material keeps it; a brighter vertex alpha doesn't drop an untextured one below 0x80
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[1.0, 1.0, 127.0 / 128.0], &left, 1.0, Some(&tex)), yes);
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &left, 0.5, Some(&tex)), yes);
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[2.0, 1.0, 1.0], &[], 1.0, None), no);
        // all 0xff: nothing, however far the UVs run
        let opaque = Image::new(Extent3d { width: 2, height: 2, depth_or_array_layers: 1 }, TextureDimension::D2, vec![0xff; 16], TextureFormat::Rgba8Unorm, default());
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &[[-5.0, 0.0], [9.0, 3.0], [0.0, -7.0]], 1.0, Some(&SeeThrough::new(&opaque).unwrap())), no);
        // clamped: left of the texture is its left column; right of it, its right column
        img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::ClampToEdge, address_mode_v: ImageAddressMode::ClampToEdge, ..default() });
        let tex = SeeThrough::new(&img).unwrap();
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &rect([-1.0, -0.5], [0.0, 0.05]), 1.0, Some(&tex)), no);
        assert_eq!(hole_triangles(Test::Lt80, &tri, &[], &rect([1.5, 1.9], [0.0, 0.05]), 1.0, Some(&tex)), yes);
        // A ≥ 0x80: never with every vertex below 0x80 (the palace floor's 0x6c), whatever the texels; at 0x80 only
        // over a 0xff texel; a brighter vertex keeps it
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[108.0 / 128.0; 3], &left, 1.0, Some(&tex)), no);
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[108.0 / 128.0; 3], &[], 1.0, None), no);
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[1.0, 0.5, 0.5], &left, 1.0, Some(&tex)), yes);
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[], &[], 1.0, None), yes);
        let mut faint = Image::new(Extent3d { width: 2, height: 2, depth_or_array_layers: 1 }, TextureDimension::D2, vec![0x31; 16], TextureFormat::Rgba8Unorm, default());
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[], &left, 1.0, Some(&SeeThrough::new(&faint).unwrap())), no);
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[2.0, 1.0, 1.0], &left, 1.0, Some(&SeeThrough::new(&faint).unwrap())), yes);
        faint.data.as_mut().unwrap()[3] = 0xff;
        assert_eq!(hole_triangles(Test::Ge80, &tri, &[], &left, 1.0, Some(&SeeThrough::new(&faint).unwrap())), yes);
    }

    #[test]
    fn for_court_batch_keys() {
        // checked against the GS state the game loads for all 11 courts' models (RAM, slot-8 matches)
        let tex = Some(Handle::default());
        let keys = |m: &mtl::Material, prim, hole| GsMaterial::for_court_batch(m, prim, tex.clone(), hole).iter().map(|g| g.key).collect::<Vec<_>>();
        // opaque, no @vert: unchanged
        assert_eq!(keys(&material("grass", 5, 1.0), 0x30, false), GsMaterial::for_batch(&material("grass", 5, 1.0), 0x30, tex.clone()).iter().map(|g| GsKey { guard: true, ..g.key }).collect::<Vec<_>>());
        // MODULATE (translucent colour or @vert) → ABE on every batch
        assert_eq!(keys(&material("leaf", 5, 0.5), 0x30, false)[0].blend, Some(mtl::Blend::Normal));
        assert_eq!(keys(&material("fence@vert", 5, 1.0), 0x30, false)[0].blend, Some(mtl::Blend::Normal));
        // @add loses fog; @sub keeps it
        assert!(!keys(&material("glow@add", 5, 1.0), 0x30, false)[0].fog);
        assert!(keys(&material("line@add@sub", 5, 1.0), 0x30, false)[0].fog);
        // the hole: MODULATE, A ≥ 0x80 opaque with Z, below blended without, no guard band (B170)
        let k = keys(&material("abb_zassou", 5, 1.0), 0x30, true);
        let base = GsKey { textured: true, modulate: true, test: Test::Ge80, blend: None, fog: true, cull: true, mirror: false, guard: false, clear: false };
        assert_eq!(k, [base, GsKey { test: Test::Lt80, blend: Some(mtl::Blend::Normal), ..base }]);
        assert_eq!(GsMaterial::for_court_batch(&material("abb_zassou", 5, 1.0), 0x30, tex.clone(), true)[1].uniform.highlight, 0.0);
        // a hole @add batch keeps its add in both draws
        assert!(keys(&material("x@add", 25, 1.0), 0x30, true).iter().all(|k| k.blend == Some(mtl::Blend::Add) && !k.fog));
    }

    #[test]
    fn court_fog_row() {
        // court 10's row 0 as the game holds it in RAM during a match (slot 5): FOGCOL 0xdcd1b5, (255, 224.4, 40, 190)
        let mut envir = vec![0; 0x550];
        envir[0x2a8..0x2ab].copy_from_slice(&[0xb5, 0xd1, 0xdc]);
        for (o, v) in [(0x2b8, 255.0f32), (0x2bc, 224.4), (0x2c8, 40.0), (0x2cc, 190.0)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let (fog, _, _, colour) = court_fog(&envir, &Look::CLEAR).unwrap();
        assert_eq!(fog, Vec4::new(255.0, 224.4, 40.0, 190.0));
        assert_eq!((colour * 255.0).round(), Vec4::new(181.0, 209.0, 220.0, 255.0));
        // PINE, weather 3 forced: far 0x42cbffff, z 40..150; FOGCOL white × 0.65
        let rain = hst_sim::weather::look(3, [1.0, 0.7, 0.6, 40.0, 150.0, 0.65]);
        let (fog, bg, sky, colour) = court_fog(&envir, &rain).unwrap();
        assert_eq!(fog, Vec4::new(255.0, f32::from_bits(0x42cb_ffff), 40.0, 150.0));
        assert_eq!((bg, sky), (Vec4::new(76.5, 76.5, 0.0, 1.0), Vec4::new(0.0, 0.0, 0.0, 1.0)));
        assert_eq!((colour * 255.0).round(), Vec4::new(165.0, 165.0, 165.0, 255.0));
        envir[0x290] = 1;
        assert_eq!(court_fog(&envir, &Look::CLEAR).unwrap().0, Vec4::new(255.0, 255.0, 0.0, 0.001));
    }

    #[test]
    fn court_clear_colour() {
        // court 10 season 0 (its envir values) with greece00's sky (7, 17, 43) × 255/128: slot 5 RAM clears to 0x672811
        let mut envir = vec![0; 0x550];
        envir[0x10] = 18;
        for (o, v) in [(0xd0, 0.8627451f32), (0xd4, 0.8392157), (0xd8, 0.8392157), (0xdc, 0.74), (0xe0, 0.7), (0x2c4, 255.0)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        envir[0x2a8..0x2ab].copy_from_slice(&[0xb5, 0xd1, 0xdc]);
        let sky = [7.0, 17.0, 43.0].map(|c: f32| c * 255.0 / 128.0);
        assert_eq!(court_clear(&envir, sky, &Look::CLEAR), Some([0x11, 0x28, 0x67]));
        // PINE, weather 3: the light greys to 0.847059 and its intensity drops to 0x3ee8f5c0
        let rain = hst_sim::weather::look(3, [1.0, 0.7, 0.6, 40.0, 150.0, 0.65]);
        let (colour, _, _) = court_light(&envir, &rain).unwrap();
        // (within an ulp: the test's 0.7 and 0.65 literals may not be the files' exact bits)
        assert!(colour.x.to_bits().abs_diff((f32::from_bits(0x3f58_d8d8) * f32::from_bits(0x3ee8_f5c0)).to_bits()) <= 1);
        // sky fog F 0: the clear colour is the fog colour, white × 0.65
        assert_eq!(court_clear(&envir, sky, &rain), Some([165, 165, 165]));
        // threshold 0 (court 9 season 0) picks the second light row, all zero here
        envir[0x10] = 0;
        assert_eq!(court_clear(&envir, sky, &Look::CLEAR), Some([0, 0, 0]));
    }

    #[test]
    fn model_light_row() {
        // court 10 season 0: +0x18 0.69, +0x1c 0.62; slot 5 RAM holds the characters' light colour (0.5349, 0.52031)
        // and ambient (0.59529, 0.57906), where the court's is (0.60392, 0.58745) and (0.63843, 0.62102)
        let mut envir = vec![0; 0x550];
        envir[0x10] = 18;
        for (o, v) in [(0xd0, 0.8627451f32), (0xd4, 0.8392157), (0xd8, 0.8392157), (0xdc, 0.74), (0xe0, 0.7), (0xe8, 0.69), (0xec, 0.62)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let near = |a: Vec4, b: [f32; 3]| (a.truncate() - Vec3::from(b)).abs().max_element() < 1e-5;
        let (colour, ambient, _) = model_light(&envir, &Look::CLEAR).unwrap();
        assert!(near(colour, [0.5349, 0.52031, 0.52031]) && near(ambient, [0.59529, 0.57906, 0.57906]), "{colour} {ambient}");
        // 0 falls back to the court's factors
        envir[0xe8..0xf0].fill(0);
        let (colour, ambient, _) = model_light(&envir, &Look::CLEAR).unwrap();
        assert!(near(colour, [0.60392, 0.58745, 0.58745]) && near(ambient, [0.63843, 0.62102, 0.62102]), "{colour} {ambient}");
        // the players: court 10's own factors (0.7, 0.7); slot 5's GS dump draws them with ambient = light =
        // (0.60392, 0.58745), unlit (77, 75, 75) and at most (154, 150, 150) for vertex colour 0x80
        let (colour, ambient, _) = player_light(&envir, &Look::CLEAR, [0.7, 0.7, 0.0, 245.0]).unwrap();
        assert!(near(colour, [0.60392, 0.58745, 0.58745]) && near(ambient, [0.60392, 0.58745, 0.58745]), "{colour} {ambient}");
        assert_eq!((ambient * 128.0).truncate().as_uvec3().to_array(), [77, 75, 75]);
        assert_eq!(((ambient + colour) * 128.0).truncate().as_uvec3().to_array(), [154, 150, 150]);
    }

    #[test]
    fn ball_light_follows_the_courts_light() {
        // court 4 season 0: RGB 1, the court's ambient 0.7 and intensity 0.5 (the models' 0.8 and 1.0 don't count)
        let mut envir = vec![0; 0x550];
        envir[0x10] = 18;
        for (o, v) in [(0xd0, 1.0f32), (0xd4, 1.0), (0xd8, 1.0), (0xdc, 0.7), (0xe0, 0.5), (0xe4, 0.02), (0xe8, 0.8), (0xec, 1.0), (0xf0, 0.08)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let near = |a: Vec4, b: [f32; 3]| (a.truncate() - Vec3::from(b)).abs().max_element() < 1e-5;
        let (light, ambient, second) = ball_light(&envir, &Look::CLEAR).unwrap();
        assert!(near(light, [0.5; 3]) && near(ambient, [0.7; 3]) && second == Vec4::ZERO, "{light} {ambient}");
        // court 7 (the report): RGB (0.9412, 0.9412, 0.902), the court's ambient 0.59 and intensity 0.61, the models'
        // ambient only 0.53: the ball shows 1.2 × the RGB in the sun, as on court 4
        for (o, v) in [(0xd0, 0.9412f32), (0xd4, 0.9412), (0xd8, 0.902), (0xdc, 0.59), (0xe0, 0.61), (0xe4, 0.06), (0xe8, 0.53), (0xec, 0.36), (0xf0, 0.01)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let (light, ambient, _) = ball_light(&envir, &Look::CLEAR).unwrap();
        assert!(near(light + ambient, [0.9412 * 1.2, 0.9412 * 1.2, 0.902 * 1.2]), "{light} {ambient}");
        // court 9 season 0 (threshold 0: the second row): RGB (0.7451, 0.5882, 0.549), the court's ambient 0.82 and
        // intensity 1.0
        envir[0x10] = 0;
        for (o, v) in [(0x108, 0.7451f32), (0x10c, 0.5882), (0x110, 0.549), (0x114, 0.82), (0x118, 1.0), (0x11c, 0.0), (0x120, 0.99), (0x124, 0.79), (0x128, 0.02)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let (light, ambient, _) = ball_light(&envir, &Look::CLEAR).unwrap();
        assert!(near(ambient, [0.7451 * 0.82, 0.5882 * 0.82, 0.549 * 0.82]) && near(light, [0.7451, 0.5882, 0.549]), "{light} {ambient}");
    }

    #[test]
    fn second_light() {
        // court 4 season 0 (slot 4 RAM): RGB 1, court factors (ambient 0.7, light 0.5, second 0.02), the models' (0.8,
        // 1.0, 0.08), the players' table (0.75, 0.35, 0.1, 255); a player at end +1 (the −z half) has its second
        // light along (0, 0, −1), and its single-bone vertices in slot 4's GS dump match with it (119/121, 58 without)
        let mut envir = vec![0; 0x550];
        envir[0x10] = 18;
        for (o, v) in [(0xd0, 1.0f32), (0xd4, 1.0), (0xd8, 1.0), (0xdc, 0.7), (0xe0, 0.5), (0xe4, 0.02), (0xe8, 0.8), (0xec, 1.0), (0xf0, 0.08)] {
            envir[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let (c, a, t) = court_light(&envir, &Look::CLEAR).unwrap();
        assert_eq!((c.x, a.x, t.x), (0.5, 0.7, 0.02));
        let (c, a, t) = model_light(&envir, &Look::CLEAR).unwrap();
        assert_eq!((c.x, a.x, t.x), (1.0, 0.8, 0.08));
        envir[0xf0..0xf4].fill(0);
        assert_eq!(model_light(&envir, &Look::CLEAR).unwrap().2.x, 0.02);
        let (c, a, t) = player_light(&envir, &Look::CLEAR, [0.75, 0.35, 0.1, 255.0]).unwrap();
        assert_eq!((c.x, a.x, t.x), (0.35, 0.75, 0.1));
        assert_eq!((player_light2(-3.0).z, player_light2(10.0).z), (-1.0, 1.0));
    }
}
