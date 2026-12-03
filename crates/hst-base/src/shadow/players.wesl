// B871: a player's own shadow texture (players.rs) projected along the sun on the ground around the court: the frame
// buffer × this colour.
import bevy_pbr::render::{mesh_functions, view_transformations::position_world_to_clip};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> darken: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var shadow_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> uv_from_world: mat4x4<f32>;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    out.position = position_world_to_clip(world.xyz);
    // the light view is orthographic: (u, v) is affine in the world position, so it interpolates exactly
    out.uv = (uv_from_world * vec4(world.xyz, 1.0)).xy;
    return out;
}

// whether a texel of the player's picture is covered (the clear is alpha 0)
fn covered(t: vec2<i32>, n: vec2<i32>) -> f32 {
    return select(0.0, 1.0, textureLoad(shadow_texture, clamp(t, vec2(0), n - 1), 0).a > 1.0 / 16.0);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    if any(in.uv <= vec2(0.0)) || any(in.uv >= vec2(1.0)) { discard; }
    // each texel in or out, then one texel of bilinear filter between them: a hard edge without stair steps
    let n = vec2<i32>(textureDimensions(shadow_texture));
    let p = in.uv * vec2<f32>(n) - 0.5;
    let i = vec2<i32>(floor(p));
    let f = p - floor(p);
    let top = mix(covered(i, n), covered(i + vec2(1, 0), n), f.x);
    let bottom = mix(covered(i + vec2(0, 1), n), covered(i + vec2(1, 1), n), f.x);
    let a = darken.x * mix(top, bottom, f.y);
    if a <= 0.0 { discard; }
    // the GS: (0 − Cd)·A + Cd
    return vec4(vec3(1.0 - a), 1.0);
}
