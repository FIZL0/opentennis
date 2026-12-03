// A dissolve's composite (dissolve.rs): the picture's colour at weight.x over the scene; its alpha ignored.

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> weight: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

// the 2x2 quad's corners are the screen's
@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4(vertex.position.xy, 0.5, 1.0);
    out.uv = vertex.uv;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(textureSample(picture, picture_sampler, in.uv).rgb, weight.x);
}
