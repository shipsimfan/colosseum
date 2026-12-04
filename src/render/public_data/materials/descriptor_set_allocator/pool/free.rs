use crate::{Result, render::public_data::materials::descriptor_set_allocator::DescriptorSetPool};
use alexandria::gpu::VulkanDescriptorSet;
use colosseum_core::new_error;

impl DescriptorSetPool {
    /// Frees a descriptor set back to the pool
    pub fn free(&mut self, descriptor_set: VulkanDescriptorSet) -> Result<()> {
        self.pool
            .free_descriptor_set(descriptor_set)
            .map_err(|error| new_error!("unable to free a texture descriptor set - {}", error))?;

        self.free += 1;
        Ok(())
    }
}
