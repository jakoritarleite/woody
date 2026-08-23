use ash::vk;
use bytemuck::Pod;
use bytemuck::Zeroable;
use glam::Vec3;
use std::ops::Mul;

#[repr(C)]
#[derive(Debug, Clone, Copy, Zeroable, Pod)]
pub struct Vertex {
    position: Vec3,
}

impl Vertex {
    pub fn new(position: Vec3) -> Self {
        Self { position }
    }

    /// Returns the vertex buffer binding description for this vertex layout.
    pub fn binding_description() -> vk::VertexInputBindingDescription {
        vk::VertexInputBindingDescription::builder()
            .binding(0)
            .stride(std::mem::size_of::<Self>() as u32)
            .input_rate(vk::VertexInputRate::VERTEX)
            .build()
    }

    /// Returns the attribute descriptions for this vertex layout.
    pub fn attribute_descriptions() -> [vk::VertexInputAttributeDescription; 1] {
        [vk::VertexInputAttributeDescription::builder()
            .binding(0)
            .location(0)
            .format(vk::Format::R32G32B32_SFLOAT)
            .offset(0)
            .build()]
    }
}

impl Mul<f32> for Vertex {
    type Output = Vertex;

    fn mul(self, rhs: f32) -> Self::Output {
        Vertex { position: self.position * rhs }
    }
}

impl Mul<u32> for Vertex {
    type Output = Vertex;

    fn mul(self, rhs: u32) -> Self::Output {
        Vertex { position: self.position * rhs as f32 }
    }
}

impl From<[f32; 3]> for Vertex {
    fn from(value: [f32; 3]) -> Self {
        Vertex { position: value.into() }
    }
}

impl From<&[f32; 3]> for Vertex {
    fn from(value: &[f32; 3]) -> Self {
        Vertex { position: (*value).into() }
    }
}
