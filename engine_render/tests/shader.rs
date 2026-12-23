use wgpu::naga::front::wgsl;
use wgpu::naga::valid::{Capabilities, ValidationFlags, Validator};

#[test]
fn rect_shader_is_valid() {
    let source = include_str!("../src/gpu/gpu_rect.wgsl");
    let module = wgsl::parse_str(source).unwrap();

    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .unwrap();
}
