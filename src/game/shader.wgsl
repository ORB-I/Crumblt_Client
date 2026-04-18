// This would be a separate file, but included here as string literal reference
// Create this file in src/game/shader.wgsl:

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct Uniforms {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    light_pos: vec3<f32>,
    light_color: vec3<f32>,
    ambient_color: vec3<f32>,
}

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) world_position: vec3<f32>,
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let world_position = uniforms.model * vec4<f32>(in.position, 1.0);
    out.world_position = world_position.xyz;
    out.world_normal = normalize((uniforms.model * vec4<f32>(in.normal, 0.0)).xyz);
    out.color = in.color;
    out.clip_position = uniforms.view_proj * world_position;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let light_dir = normalize(uniforms.light_pos - in.world_position);
    let normal = normalize(in.world_normal);

    let diffuse = max(dot(normal, light_dir), 0.0);
    let lighting = uniforms.ambient_color + diffuse * uniforms.light_color;

    return vec4<f32>(in.color * lighting, 1.0);
}
