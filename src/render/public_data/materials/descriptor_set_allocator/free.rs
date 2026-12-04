use crate::{Result, render::public_data::materials::DescriptorSetAllocator};
use alexandria::gpu::VulkanDescriptorSet;

impl DescriptorSetAllocator {
    /// Free a previously allocated descriptor set
    pub fn free(&mut self, index: usize, descriptor_set: VulkanDescriptorSet) -> Result<()> {
        self.pools[index].free(descriptor_set)
    }
}
