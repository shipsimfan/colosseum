use crate::{
    Result,
    render::{
        DescriptorSetLayoutInfo, DescriptorSetLayouts, GraphicsDevice, MAX_FRAMES_IN_FLIGHT,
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
        descriptor_set_layouts: &DescriptorSetLayouts,
        device: &GraphicsDevice,
    ) -> Result<DescriptorSetAllocator> {
        let mut pool_sizes = Vec::with_capacity(L::BINDINGS.len());
        for binding in L::BINDINGS {
            pool_sizes.push(VulkanDescriptorPoolSize::new(
                binding.r#type(),
                binding.count() * SETS_PER_POOL * MAX_FRAMES_IN_FLIGHT as u32,
            ));
        }

        let pools = vec![DescriptorSetPool::new(
            name,
            0,
            SETS_PER_POOL,
            &pool_sizes,
            device,
        )?];

        let layout = descriptor_set_layouts.get::<L>().clone();

        Ok(DescriptorSetAllocator {
            name,
            sets_per_pool: SETS_PER_POOL,
            layout,
            pool_sizes,
            pools,
        })
    }
}
