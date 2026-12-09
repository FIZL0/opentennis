// B1023: the instant replay still shot's speed lines (speed_lines.rs), drawn on a court floor or sky mesh: a fan of
// soft light bands round `centre`, worked out from where the pixel falls on the picture.
import bevy_pbr::render::{
    mesh_view_bindings as view_bindings,
    mesh_bindings::mesh,
    mesh_functions,
    morph,
    forward_io::{Vertex, UncompressedVertex, decompress_vertex},
    view_transformations::position_world_to_clip,
};

struct Lines {
    // x, y: the fan's middle, in half picture heights from the picture's middle (x right, y up)
    centre: vec4<f32>,
    // bands round the full turn, the brightest band's added value, clear inside this distance, full from this one
    shape: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> lines: Lines;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) clip: vec4<f32>,
}

// the court mesh where its morph targets (water) put it, as gs.wesl draws it
fn morphed(vertex_in: UncompressedVertex, instance_index: u32) -> UncompressedVertex {
    var vertex = vertex_in;
    let vertex_index = vertex.index - mesh[instance_index].first_vertex_index;
    let descriptor = mesh[instance_index].morph_descriptor_index;
    @if(!SKINS_USE_UNIFORM_BUFFERS)
    if descriptor == 0xffffffffu {
        return vertex;
    }
    for (var i = 0u; i < morph::layer_count(descriptor); i++) {
        let weight = morph::weight_at(i, descriptor);
        if weight != 0.0 {
            vertex.position += weight * morph::morph_position(vertex_index, i, descriptor);
        }
    }
    return vertex;
}

@vertex
fn vertex(vertex_in: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let instance = vertex_in.instance_index;
    let flat = decompress_vertex(vertex_in, instance);
    @if(MORPH_TARGETS)
    let vertex = morphed(flat, instance);
    @else
    let vertex = flat;
    let world_from_local = mesh_functions::get_world_from_local(instance);
    let world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    out.position = position_world_to_clip(world.xyz);
    out.clip = out.position;
    return out;
}

// a fixed random value 0..1 for `x`
fn hash(x: u32) -> f32 {
    let s = x * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return f32((w >> 22u) ^ w) / 4294967296.0;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ndc = in.clip.xy / in.clip.w;
    // across in half picture heights, whatever the aspect
    let wide = view_bindings::view.clip_from_view[1][1] / view_bindings::view.clip_from_view[0][0];
    let d = vec2(ndc.x * wide, ndc.y) - lines.centre.xy;
    let bands = lines.shape.x;
    // nothing inside the clear middle, rising to full strength
    let out_from = clamp((length(d) - lines.shape.z) / (lines.shape.w - lines.shape.z), 0.0, 1.0);
    // which band's cell the pixel is in round the turn, and where in it
    let t = (atan2(d.y, d.x) / 6.2831853 + 0.5) * bands;
    let i = u32(floor(t)) % u32(bands);
    let f = t - floor(t);
    // each band a share of its cell, off its middle by up to the rest, of its own strength
    let width = 0.5 + 0.3 * hash(i * 3u);
    let mid = 0.5 + (1.0 - width) * (hash(i * 3u + 1u) - 0.5);
    let strength = lines.shape.y * (0.55 + 0.45 * hash(i * 3u + 2u));
    // full over its middle, nothing at its sides
    let across = clamp((0.5 - abs(f - mid) / width) / 0.3, 0.0, 1.0);
    return vec4(vec3(strength * across * out_from), 1.0);
}
