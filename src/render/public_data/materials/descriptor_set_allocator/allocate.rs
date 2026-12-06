use crate::{
    Result,
    render::{
        GraphicsDevice, MAX_FRAMES_IN_FLIGHT,
        public_data::materials::{
            DescriptorSetAllocator, descriptor_set_allocator::DescriptorSetPool,
        },
    },
};
use alexandria::gpu::VulkanDescriptorSet;

impl DescriptorSetAllocator {
    /// Allocate a new descriptor set from the allocator
    pub fn allocate(
        &mut self,
        name: &str,
        device: &GraphicsDevice,
    ) -> Result<([VulkanDescriptorSet; MAX_FRAMES_IN_FLIGHT], usize)> {
        for i in 0..self.pools.len() {
            if let Some(descriptor_sets) =
                self.pools[i].allocate(name, self.layout.handle(), device)?
            {
                return Ok((descriptor_sets, i));
            }
        }

        let i = self.pools.len();
        self.pools.push(DescriptorSetPool::new(
            self.name,
            self.pools.len(),
            self.sets_per_pool,
            &self.pool_sizes,
            device,
        )?);

        self.pools[i]
            .allocate(name, self.layout.handle(), device)
            .map(|descriptor_set| (descriptor_set.unwrap(), i))
    }
}
