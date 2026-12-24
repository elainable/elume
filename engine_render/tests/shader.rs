use wgpu::naga::front::wgsl;
use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};

#[test]
fn quad_shader_is_valid() {
    let source = include_str!("../src/renderer/renderer_quad/quad_shader.wgsl");
    let module = wgsl::parse_str(source).unwrap();

    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap();
}
