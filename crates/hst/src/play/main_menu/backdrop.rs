//! F50 (concept K11 round 2, approved 2026-12-01): the menu backdrops: NASA astronaut photos from orbit (US government
//! works, public domain; credited in CREDITS.md), baked soft and tinted by `tools/backdrops.py`, behind Challenge,
//! Gauntlet and the tournament bracket, the way the original sat its Challenge Mode on a soft photo of Earth. Each
//! covers the screen at any shape, cropped about its middle, never stretched; the stage or sky drawn under it shows if
//! a picture can't be read.

use bevy::prelude::*;

use super::{Draw, Tex};

/// Which backdrop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Backdrop {
    /// Challenge: cloud tops over the Philippine Sea, Soft.
    Orbit,
    /// Gauntlet: a sunset seen from the space station, Soft.
    Dusk,
    /// The tournament bracket: the Milky Way over Earth's edge (ISS044-E-45215), Mid.
    Night,
}

/// The baked pictures' size.
const SIZE: [f32; 2] = [1280.0, 720.0];

const JPGS: [&[u8]; 3] = [
    include_bytes!("../../../assets/backdrops/orbit.jpg"),
    include_bytes!("../../../assets/backdrops/dusk.jpg"),
    include_bytes!("../../../assets/backdrops/night.jpg"),
];

/// The backdrops' images, in `Backdrop` order (`Tex::Backdrop`); one that couldn't be read is missing.
#[derive(Resource)]
pub(super) struct Backdrops(pub [Option<Handle<Image>>; 3]);

impl Backdrops {
    pub(super) fn get(&self, b: Backdrop) -> Option<Handle<Image>> {
        self.0[b as usize].clone()
    }
}

/// Reads one baked picture into an image.
fn read(jpg: &[u8]) -> Option<Image> {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let img = image::load_from_memory_with_format(jpg, image::ImageFormat::Jpeg).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    let mut i = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, img.into_raw(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    i.sampler = bevy::image::ImageSampler::linear();
    Some(i)
}

pub(super) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(Backdrops(JPGS.map(|j| read(j).map(|i| images.add(i)))));
}

/// The part of the picture that covers a `w` × `h` view: all of one side, the other cropped evenly.
fn cover(w: f32, h: f32) -> [f32; 4] {
    let [pw, ph] = SIZE;
    if w * ph > h * pw {
        let ch = pw * h / w;
        [0.0, (ph - ch) / 2.0, pw, ch]
    } else {
        let cw = ph * w / h;
        [(pw - cw) / 2.0, 0.0, cw, ph]
    }
}

/// Draws backdrop `b` over the whole of `view` (`[l, t, r, b]`).
pub(super) fn draw(d: &mut Draw, b: Backdrop, [l, t, r, bot]: [f32; 4]) {
    let (w, h) = (r - l, bot - t);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    d.q(Tex::Backdrop(b), cover(w, h), [l, t, w, h], [128.0; 3], 128.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backdrops_read() {
        for j in JPGS {
            let i = read(j).expect("a baked backdrop reads");
            assert_eq!(i.size().as_vec2().to_array(), SIZE);
        }
    }

    #[test]
    fn backdrop_covers_without_stretching() {
        for (w, h) in [(640.0, 448.0), (1920.0, 1080.0), (2560.0, 1080.0), (1080.0, 2400.0)] {
            let [x, y, cw, ch] = cover(w, h);
            assert!((cw / ch - w / h).abs() < 1e-3, "{w}x{h} keeps its shape");
            assert!(x >= 0.0 && y >= 0.0 && x + cw <= SIZE[0] + 1e-3 && y + ch <= SIZE[1] + 1e-3, "{w}x{h} stays inside the picture");
            assert!((cw - SIZE[0]).abs() < 1e-3 || (ch - SIZE[1]).abs() < 1e-3, "{w}x{h} uses one whole side");
        }
    }
}
