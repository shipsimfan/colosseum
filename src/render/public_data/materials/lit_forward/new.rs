use crate::{
    Result,
    render::{
        GraphicsDevice, LitForwardMaterial, LitForwardShader,
        public_data::materials::DescriptorSetAllocator,
    },
};
use alexandria::math::{Color3f, Linear};
use std::sync::Arc;

impl LitForwardMaterial {
    /// Create a new [`LitForwardMaterial`]
    pub(in crate::render::public_data::materials) fn new(
        name: &str,
        color: Color3f<Linear>,
        specular_strength: f32,
        shininess: f32,
        shader: Arc<LitForwardShader>,
        desciptor_set_allocator: &mut DescriptorSetAllocator,
        device: &GraphicsDevice,
    ) -> Result<LitForwardMaterial> {
        let (descriptor_set, descriptor_pool_index) =
            desciptor_set_allocator.allocate(name, device)?;

        Ok(LitForwardMaterial {
            color,
            specular_strength,
            shininess,
            shader,
            descriptor_set,
            descriptor_pool_index,
        })
    }
}
