use crate::{
    Result,
    render::{
        DescriptorSetLayoutInfo, GraphicsDevice,
        public_data::materials::{
            DescriptorSetAllocator, descriptor_set_allocator::DescriptorSetPool,
        },
    },
};
use alexandria::gpu::VulkanDescriptorPoolSize;

const SETS_PER_POOL: u32 = 128;

impl DescriptorSetAllocator {
    /// Create a new [`DescriptorSetAllocator`]
    pub fn new<L: DescriptorSetLayoutInfo>(
        name: &'static str,
        device: &GraphicsDevice,
    ) -> Result<DescriptorSetAllocator> {
        let mut pool_sizes = Vec::with_capacity(L::BINDINGS.len());
        for (i, binding) in L::BINDINGS.iter().enumerate() {
            pool_sizes.push(VulkanDescriptorPoolSize::new(
                binding.r#type(),
                binding.count(),
            ));
        }

        let pools = vec![DescriptorSetPool::new(
            name,
            0,
            SETS_PER_POOL,
            &pool_sizes,
            device,
        )?];

        Ok(DescriptorSetAllocator {
            name,
            sets_per_pool: SETS_PER_POOL,
            pool_sizes,
            pools,
        })
    }
}
