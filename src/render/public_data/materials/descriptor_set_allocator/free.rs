use crate::{
    Result,
    render::{MAX_FRAMES_IN_FLIGHT, public_data::materials::DescriptorSetAllocator},
};
use alexandria::gpu::VulkanDescriptorSet;

impl DescriptorSetAllocator {
    /// Free a previously allocated descriptor set
    pub fn free(
        &mut self,
        index: usize,
        descriptor_sets: [VulkanDescriptorSet; MAX_FRAMES_IN_FLIGHT],
    ) -> Result<()> {
        self.pools[index].free(descriptor_sets)
    }
}
