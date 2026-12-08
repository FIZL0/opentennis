//! B1023: the instant replay still shot's speed lines (`hst-play` `replay_camera/speed_lines.rs`) laid as the original
//! lays them: over the court floor and the sky, under the props and players. The original draws the fan after the floor
//! and the sky and before what stands on the court; here every floor and sky mesh is drawn again with the fan worked
//! out per pixel from where it falls on the picture, after the floor's and the sky's own blended draws and before
//! anything else's, depth-tested, so a prop or player in front hides it.
//!
//! Two draws per mesh, so a pixel covered by several floor and sky layers (a decal on the ground, the sky behind a
//! fence of the hole model) gets the fan once: the first ([`SpeedLinesMaterial::add`] false) only clears the target's
//! alpha on every such pixel, the second adds the fan where the alpha is still clear and sets it. Nothing reads the
//! scene's alpha after the 3D draws (the composite takes its colour only).

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, DepthBiasState, RenderPipelineDescriptor,
    ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

pub fn plugin(app: &mut App) {
    bevy::asset::embedded_asset!(app, "speed_lines.wesl");
    app.add_plugins(MaterialPlugin::<SpeedLinesMaterial>::default());
}

/// The blended-draw sort offsets (`GsMaterial::order`): after the hole's draws (−1e6 + 1e3 per material) and its
/// projected shadows (−5e5), before everything standing on the court; the alpha clears all go before the adds.
pub const CLEAR_ORDER: f32 = -4.5e5;
pub const ADD_ORDER: f32 = -4.0e5;

#[derive(ShaderType, Clone, Copy, Debug, Default, PartialEq)]
pub struct Lines {
    /// x, y: the fan's middle in half picture heights from the picture's middle (x right, y up).
    pub centre: Vec4,
    /// Bands round the full turn, the brightest band's added value (encoded 0..1), the clear middle's reach and the
    /// distance from which they're at full strength (half picture heights).
    pub shape: Vec4,
}

/// Which of a mesh's two draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpeedLinesKey {
    add: bool,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(SpeedLinesKey)]
pub struct SpeedLinesMaterial {
    #[uniform(0)]
    pub lines: Lines,
    /// The adding draw (else the alpha clear before it).
    pub add: bool,
}

impl From<&SpeedLinesMaterial> for SpeedLinesKey {
    fn from(m: &SpeedLinesMaterial) -> Self {
        SpeedLinesKey { add: m.add }
    }
}

/// The blend of a mesh's draw: the clear leaves the colour and zeroes the alpha; the add puts the fan on where the
/// alpha is clear (colour + fan · (1 − alpha)) and sets the alpha.
fn blend(add: bool) -> BlendState {
    let c = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: BlendOperation::Add };
    if add {
        BlendState { color: c(BlendFactor::OneMinusDstAlpha, BlendFactor::One), alpha: c(BlendFactor::One, BlendFactor::Zero) }
    } else {
        BlendState { color: c(BlendFactor::Zero, BlendFactor::One), alpha: c(BlendFactor::Zero, BlendFactor::Zero) }
    }
}

impl Material for SpeedLinesMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://hst_base/speed_lines.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://hst_base/speed_lines.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        if self.add { ADD_ORDER } else { CLEAR_ORDER }
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        // the same triangles as the court's, through another shader: pulled a little towards the eye (reversed Z)
        if let Some(ds) = descriptor.depth_stencil.as_mut() {
            ds.depth_write_enabled = Some(false);
            ds.bias = DepthBiasState { constant: 16, slope_scale: 1.0, clamp: 0.0 };
        }
        let b = blend(key.bind_group_data.add);
        for t in descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut().flatten()) {
            t.blend = Some(b);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The blends' sums on one pixel, as the GPU does them: (colour, alpha) after a clear and then two layers' adds.
    fn layered(fan: f32, layers: usize) -> (f32, f32) {
        let (mut c, mut a) = (0.4, 0.7);
        let apply = |b: BlendState, (c, a): (f32, f32), src: f32| {
            let f = |k: BlendFactor, dst_a: f32| match k {
                BlendFactor::Zero => 0.0,
                BlendFactor::One => 1.0,
                BlendFactor::OneMinusDstAlpha => 1.0 - dst_a,
                _ => unreachable!(),
            };
            (src * f(b.color.src_factor, a) + c * f(b.color.dst_factor, a), f(b.alpha.src_factor, a) + a * f(b.alpha.dst_factor, a))
        };
        for _ in 0..layers {
            (c, a) = apply(blend(false), (c, a), fan);
        }
        for _ in 0..layers {
            (c, a) = apply(blend(true), (c, a), fan);
        }
        (c, a)
    }

    #[test]
    fn the_fan_goes_on_once_however_many_floor_layers_cover_a_pixel() {
        for layers in 1..4 {
            let (c, a) = layered(0.15, layers);
            assert!((c - 0.55).abs() < 1e-6 && a == 1.0, "{layers}: {c} {a}");
        }
    }

    #[test]
    fn the_fan_draws_after_the_floor_and_its_shadows_and_before_what_stands_on_it() {
        // the hole's last material, the projected shadows, a prop at 500 m
        const { assert!(-1.0e6 + 200.0 * 1.0e3 < CLEAR_ORDER && -5.0e5 < CLEAR_ORDER) };
        const { assert!(CLEAR_ORDER + 1.0e3 < ADD_ORDER && ADD_ORDER + 1.0e3 < -500.0) };
    }
}
