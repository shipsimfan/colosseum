use crate::render::DescriptorSetLayout;
use alexandria::gpu::VulkanDescriptorPoolSize;
use pool::*;
use std::sync::Arc;

mod pool;

mod allocate;
mod free;
mod new;

/// The allocator for descriptor sets corresponding to a specific layout
pub(in crate::render::public_data::materials) struct DescriptorSetAllocator {
    /// The name for the pools
    name: &'static str,

    /// The number of descriptor sets per pool
    sets_per_pool: u32,

    /// The layout for the descriptor sets
    layout: Arc<DescriptorSetLayout>,

    /// The pool sizes used for creating descriptor set pools
    pool_sizes: Vec<VulkanDescriptorPoolSize>,

    /// The current pools
    pools: Vec<DescriptorSetPool>,
}
