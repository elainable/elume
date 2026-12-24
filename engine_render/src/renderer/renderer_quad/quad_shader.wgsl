const SHAPE_ELLIPSE: u32 = 1u;

const CORNERS = array<vec2<f32>, 6>(
    vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0),
    vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(1.0, 1.0),
);

struct Screen {
    size: vec2<f32>,
};

struct Instance {
    @location(0) position: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) uv_position: vec2<f32>,
    @location(3) uv_size: vec2<f32>,
    @location(4) color: vec4<f32>,
    @location(5) rotation: f32,
    @location(6) shape: u32,
};

struct Fragment {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) local: vec2<f32>,
    @location(3) @interpolate(flat) shape: u32,
};

@group(0) @binding(0) var<uniform> screen: Screen;
@group(1) @binding(0) var texture: texture_2d<f32>;
@group(1) @binding(1) var texture_sampler: sampler;

fn rotate(v: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec2(v.x * c - v.y * s, v.x * s + v.y * c);
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32, quad: Instance) -> Fragment {
    let corner = CORNERS[index];
    let offset = (corner - 0.5) * quad.size;
    let pixel = quad.position + quad.size * 0.5 + rotate(offset, quad.rotation);
    let ndc = pixel / screen.size * 2.0 - 1.0;

    var out: Fragment;
    out.clip = vec4(ndc.x, -ndc.y, 0.0, 1.0);
    out.uv = quad.uv_position + corner * quad.uv_size;
    out.color = quad.color;
    out.local = corner;
    out.shape = quad.shape;
    return out;
}

@fragment
fn fs_main(in: Fragment) -> @location(0) vec4<f32> {
    var color = textureSample(texture, texture_sampler, in.uv) * in.color;

    let distance = length(in.local * 2.0 - 1.0);
    let edge = fwidth(distance);
    let ellipse = 1.0 - smoothstep(1.0 - edge, 1.0, distance);

    color.a *= select(1.0, ellipse, in.shape == SHAPE_ELLIPSE);
    return color;
}
