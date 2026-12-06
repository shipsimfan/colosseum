use crate::{
    Result,
    render::{
        GraphicsDevice, MAX_FRAMES_IN_FLIGHT, Texture, UnlitMaterial, UnlitShader,
        public_data::materials::DescriptorSetAllocator,
    },
};
use alexandria::{
    Id,
    math::{Color3f, Linear},
};
use std::sync::Arc;

impl UnlitMaterial {
    /// Create a new [`UnlitMaterial`]
    pub(in crate::render::public_data::materials::unlit) fn new(
        name: &str,
        color: Color3f<Linear>,
        shader: Arc<UnlitShader>,
        albedo: Id<Texture>,
        desciptor_set_allocator: &mut DescriptorSetAllocator,
        device: &GraphicsDevice,
    ) -> Result<UnlitMaterial> {
        let (descriptor_sets, descriptor_pool_index) =
            desciptor_set_allocator.allocate(name, device)?;

        Ok(UnlitMaterial {
            color,
            shader,
            albedo,
            descriptor_sets,
            descriptor_set_textures: [Id::INVALID; MAX_FRAMES_IN_FLIGHT],
            descriptor_pool_index,
        })
    }
}
