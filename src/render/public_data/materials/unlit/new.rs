use crate::{
    Result,
    render::{
        GraphicsDevice, UnlitMaterial, UnlitShader, public_data::materials::DescriptorSetAllocator,
    },
};
use alexandria::math::{Color3f, Linear};
use std::sync::Arc;

impl UnlitMaterial {
    /// Create a new [`UnlitMaterial`]
    pub(in crate::render::public_data::materials::unlit) fn new(
        name: &str,
        color: Color3f<Linear>,
        shader: Arc<UnlitShader>,
        desciptor_set_allocator: &mut DescriptorSetAllocator,
        device: &GraphicsDevice,
    ) -> Result<UnlitMaterial> {
        let (descriptor_set, descriptor_pool_index) =
            desciptor_set_allocator.allocate(name, device)?;

        Ok(UnlitMaterial {
            color,
            shader,
            descriptor_set,
            descriptor_pool_index,
        })
    }
}
