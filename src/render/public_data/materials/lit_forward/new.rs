use crate::{
    Result,
    render::{
        GraphicsDevice, LitForwardMaterial, LitForwardShader, MAX_FRAMES_IN_FLIGHT, Texture,
        public_data::materials::DescriptorSetAllocator,
    },
};
use alexandria::{
    Id,
    math::{Color3f, Linear},
};
use std::sync::Arc;

impl LitForwardMaterial {
    /// Create a new [`LitForwardMaterial`]
    pub(in crate::render::public_data::materials) fn new(
        name: &str,
        color: Color3f<Linear>,
        specular_strength: f32,
        shininess: f32,
        shader: Arc<LitForwardShader>,
        albedo: Id<Texture>,
        desciptor_set_allocator: &mut DescriptorSetAllocator,
        device: &GraphicsDevice,
    ) -> Result<LitForwardMaterial> {
        let (descriptor_sets, descriptor_pool_index) =
            desciptor_set_allocator.allocate(name, device)?;

        Ok(LitForwardMaterial {
            color,
            specular_strength,
            shininess,
            albedo,
            shader,
            descriptor_sets,
            descriptor_set_textures: [Id::INVALID; MAX_FRAMES_IN_FLIGHT],
            descriptor_pool_index,
        })
    }
}
