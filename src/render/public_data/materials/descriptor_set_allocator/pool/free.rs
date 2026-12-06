use crate::{
    Result,
    render::{
        MAX_FRAMES_IN_FLIGHT, public_data::materials::descriptor_set_allocator::DescriptorSetPool,
    },
};
use alexandria::gpu::VulkanDescriptorSet;
use colosseum_core::new_error;

impl DescriptorSetPool {
    /// Frees a descriptor set back to the pool
    pub fn free(
        &mut self,
        descriptor_sets: [VulkanDescriptorSet; MAX_FRAMES_IN_FLIGHT],
    ) -> Result<()> {
        for descriptor_set in descriptor_sets {
            self.pool
                .free_descriptor_set(descriptor_set)
                .map_err(|error| {
                    new_error!("unable to free a texture descriptor set - {}", error)
                })?;
        }

        self.free += 1;
        Ok(())
    }
}
