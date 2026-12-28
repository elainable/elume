const SHAPE_RECT: u32 = 0u;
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
    @location(7) radius: f32,
    @location(8) stroke: f32,
    @location(9) clip: vec4<f32>,
    @location(10) clip_rotation: f32,
    @location(11) color_end: vec4<f32>,
    @location(12) gradient: vec3<f32>,
};

struct Fragment {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) local: vec2<f32>,
    @location(3) @interpolate(flat) shape: u32,
    @location(4) pixel: vec2<f32>,
    @location(5) @interpolate(flat) size: vec2<f32>,
    @location(6) @interpolate(flat) radius: f32,
    @location(7) @interpolate(flat) bounds: vec4<f32>,
    @location(8) @interpolate(flat) stroke: f32,
    @location(9) @interpolate(flat) clip_rotation: f32,
    @location(10) @interpolate(flat) color_end: vec4<f32>,
    @location(11) @interpolate(flat) gradient: vec3<f32>,
};

@group(0) @binding(0) var<uniform> screen: Screen;
@group(1) @binding(0) var texture: texture_2d<f32>;
@group(1) @binding(1) var texture_sampler: sampler;

fn rounded_distance(p: vec2<f32>, half: vec2<f32>, radius: f32) -> f32 {
    let r = min(radius, min(half.x, half.y));
    let q = abs(p) - half + r;
    return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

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
    out.pixel = pixel;
    out.size = quad.size;
    out.radius = quad.radius;
    out.bounds = quad.clip;
    out.stroke = quad.stroke;
    out.clip_rotation = quad.clip_rotation;
    out.color_end = quad.color_end;
    out.gradient = quad.gradient;
    return out;
}

@fragment
fn fs_main(in: Fragment) -> @location(0) vec4<f32> {
    let direction = vec2(cos(in.gradient.x), sin(in.gradient.x));
    let fade = clamp(dot(in.local - 0.5 - in.gradient.yz, direction) + 0.5, 0.0, 1.0);
    let tint = mix(in.color, in.color_end, fade);
    var color = textureSample(texture, texture_sampler, in.uv) * tint;

    let distance = length(in.local * 2.0 - 1.0);
    let edge = fwidth(distance);
    let ellipse = 1.0 - smoothstep(1.0 - edge, 1.0, distance);

    let half = in.size * 0.5;
    let rounded_edge = rounded_distance((in.local - 0.5) * in.size, half, in.radius);
    let rounded_width = fwidth(rounded_edge);
    let rounded = clamp(0.5 - rounded_edge / rounded_width, 0.0, 1.0);
    let hollow = clamp(0.5 + (rounded_edge + in.stroke) / rounded_width, 0.0, 1.0);

    let from_clip = rotate(in.pixel - in.bounds.xy, -in.clip_rotation);
    let inside = all(abs(from_clip) < in.bounds.zw);

    color.a *= select(1.0, ellipse, in.shape == SHAPE_ELLIPSE);
    color.a *= select(1.0, rounded, in.shape == SHAPE_RECT && in.radius > 0.0);
    color.a *= select(1.0, hollow, in.shape == SHAPE_RECT && in.stroke > 0.0);
    color.a *= select(0.0, 1.0, inside);
    return color;
}
