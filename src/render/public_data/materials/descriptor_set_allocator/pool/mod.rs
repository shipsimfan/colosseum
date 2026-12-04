use alexandria::gpu::VulkanDescriptorPool;

mod allocate;
mod free;
mod new;

/// A fixed sized pool of descriptor sets
pub(in crate::render::public_data::materials::descriptor_set_allocator) struct DescriptorSetPool {
    /// The underlying Vulkan descriptor set pool
    pool: VulkanDescriptorPool,

    /// The number of free descriptor sets in the pool
    free: u32,
}
