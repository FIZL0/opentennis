//! B974 prototype, debug only: a warp face. A texture face (standard §4b) normally swaps whole-face textures at half
//! weight ([`super::TextureFace::show`]); with `HST_FACE_WARP=DIR` (made by `research/journal/2026-12-07-b974-warp-face/scripts/b974_face_flow.py` from the
//! mod's face.json) its face draws the neutral texture read at each texel + Σ weightₖ · flowₖ instead, so a channel
//! grows with its weight, with no hold or blink-gap pacing. `HST_FACE_WEIGHTS=blink_eye=0.33,joy_eye=1` holds those
//! channels at those weights (snap or warp) for `--shot` frames. The folder is one mod's and every texture-face rig
//! drawn takes it, so use it with the one-character viewer (`--mod DIR`) on that mod. Neither changes the sim, stock
//! faces or replays: both only pick the texture a texture face's draws show.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

/// The neutral face and each channel's flow, from `HST_FACE_WARP`'s folder.
pub struct Warp {
    pub width: u32,
    pub height: u32,
    /// The neutral face's texels, RGBA, top row first.
    neutral: Vec<[f32; 4]>,
    /// Per channel name: per texel the offset (in texels) to read the neutral face at, at full weight.
    flows: HashMap<String, Vec<[f32; 2]>>,
}

/// The warp, when `HST_FACE_WARP` names a folder that loads (an error is printed once and the warp stays off).
pub fn warp() -> Option<&'static Warp> {
    static W: OnceLock<Option<Warp>> = OnceLock::new();
    W.get_or_init(|| {
        let dir = std::env::var_os("HST_FACE_WARP")?;
        Warp::load(Path::new(&dir)).map_err(|e| eprintln!("HST_FACE_WARP: {e}")).ok()
    })
    .as_ref()
}

/// `HST_FACE_WEIGHTS`'s channel weights by name.
pub fn forced() -> &'static [(String, f32)] {
    static F: OnceLock<Vec<(String, f32)>> = OnceLock::new();
    F.get_or_init(|| std::env::var("HST_FACE_WEIGHTS").map(|v| parse_weights(&v)).unwrap_or_default())
}

fn parse_weights(v: &str) -> Vec<(String, f32)> {
    v.split(',').filter_map(|e| e.split_once('=')).filter_map(|(k, x)| Some((k.trim().to_string(), x.trim().parse().ok()?))).collect()
}

/// The morph weights with `HST_FACE_WEIGHTS`'s applied: a named channel takes its weight, every other one 0 (the held
/// face alone, not the donor's track under it).
pub fn force<'a>(names: &[String], w: &'a [f32], out: &'a mut Vec<f32>) -> &'a [f32] {
    let f = forced();
    if f.is_empty() {
        return w;
    }
    out.clear();
    out.extend((0..w.len()).map(|k| names.get(k).and_then(|n| f.iter().find(|(c, _)| c == n)).map_or(0.0, |c| c.1)));
    out
}

impl Warp {
    fn load(dir: &Path) -> Result<Warp, String> {
        let png = image::open(dir.join("neutral.png")).map_err(|e| format!("{}: {e}", dir.join("neutral.png").display()))?.to_rgba8();
        let (width, height) = png.dimensions();
        let neutral = png.pixels().map(|p| p.0.map(|c| c as f32 / 255.0)).collect();
        let mut flows = HashMap::new();
        for e in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten() {
            let p = e.path();
            let (Some(name), Some("flow")) = (p.file_stem().and_then(|s| s.to_str()), p.extension().and_then(|s| s.to_str())) else { continue };
            let bytes = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            if bytes.len() != (width * height * 8) as usize {
                return Err(format!("{}: {} bytes, not {width}x{height} f32 pairs", p.display(), bytes.len()));
            }
            let f = bytes.as_chunks::<8>().0.iter().map(|c| [f32::from_le_bytes([c[0], c[1], c[2], c[3]]), f32::from_le_bytes([c[4], c[5], c[6], c[7]])]).collect();
            flows.insert(name.to_string(), f);
        }
        Ok(Warp { width, height, neutral, flows })
    }

    /// The neutral face read at each texel + Σ weight · flow over `channels` (name, weight), bilinear, wrapping as the
    /// face's sampler does; RGBA8, top row first.
    pub fn draw<'a>(&self, channels: impl Iterator<Item = (&'a str, f32)>) -> Vec<u8> {
        let (w, h) = (self.width as usize, self.height as usize);
        let mut off = vec![[0.0f32; 2]; w * h];
        for (name, x) in channels {
            let Some(f) = self.flows.get(name).filter(|_| x != 0.0) else { continue };
            for (o, d) in off.iter_mut().zip(f) {
                o[0] += x * d[0];
                o[1] += x * d[1];
            }
        }
        let at = |x: isize, y: isize| self.neutral[y.rem_euclid(h as isize) as usize * w + x.rem_euclid(w as isize) as usize];
        let mut out = Vec::with_capacity(w * h * 4);
        for (i, o) in off.iter().enumerate() {
            let (sx, sy) = ((i % w) as f32 + o[0], (i / w) as f32 + o[1]);
            let (x0, y0) = (sx.floor(), sy.floor());
            let (fx, fy) = (sx - x0, sy - y0);
            let (x0, y0) = (x0 as isize, y0 as isize);
            let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
            for k in 0..4 {
                let v = (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy;
                out.push((v * 255.0).round().clamp(0.0, 255.0) as u8);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> Warp {
        // 2x1: black, white; one channel that reads one texel to the right at full weight
        Warp { width: 2, height: 1, neutral: vec![[0.0, 0.0, 0.0, 1.0], [1.0; 4]], flows: HashMap::from([("blink_eye".to_string(), vec![[1.0, 0.0]; 2])]) }
    }

    #[test]
    fn face_warp_grows_with_the_weight() {
        let w = tiny();
        assert_eq!(w.draw(std::iter::empty()), [0, 0, 0, 255, 255, 255, 255, 255]);
        // a third of the way: a third of the neighbour, wrapping at the edge
        assert_eq!(&w.draw([("blink_eye", 1.0 / 3.0)].into_iter())[..4], [85, 85, 85, 255]);
        assert_eq!(w.draw([("blink_eye", 1.0)].into_iter()), [255, 255, 255, 255, 0, 0, 0, 255]);
        // a channel the folder has no flow for stays neutral
        assert_eq!(w.draw([("joy_eye", 1.0)].into_iter()), w.draw(std::iter::empty()));
    }

    #[test]
    fn face_weights_parse() {
        assert_eq!(parse_weights("blink_eye=0.5, joy_eye = 1,bad"), [("blink_eye".to_string(), 0.5), ("joy_eye".to_string(), 1.0)]);
    }
}
