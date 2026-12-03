//! A dissolve's composite: a picture another camera drew (the outgoing shot) laid over the scene at a weight, on the
//! encoded values as the GS blends (`hud_gamma.rs`). The picture's own alpha is ignored: a 3D camera leaves the
//! players' texel alpha in it, not coverage.
//!
//! Presentation only: nothing here reads or writes the match.

use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError};
use bevy::shader::ShaderRef;

/// Render side, so in the base app (as `effects::Fx`'s, B148).
pub fn plugin(app: &mut App) {
    bevy::asset::embedded_asset!(app, "dissolve.wesl");
    app.add_plugins(MaterialPlugin::<DissolveMaterial>::default());
}

/// A full-screen quad's material (a 2×2 `Rectangle`, whatever its transform: its corners are the screen's): the
/// picture's colour at `weight.x` over what the scene drew, the rest kept.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct DissolveMaterial {
    #[uniform(0)]
    pub weight: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub picture: Handle<Image>,
}

impl Material for DissolveMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://hst_base/dissolve.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://hst_base/dissolve.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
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
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        // over everything its camera's depth holds
        if let Some(ds) = descriptor.depth_stencil.as_mut() {
            ds.depth_write_enabled = Some(false);
            ds.depth_compare = Some(CompareFunction::Always);
            ds.bias.constant = 0;
        }
        Ok(())
    }
}
