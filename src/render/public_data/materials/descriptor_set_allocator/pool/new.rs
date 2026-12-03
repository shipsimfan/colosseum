use crate::{
    Result,
    render::{GraphicsDevice, public_data::materials::descriptor_set_allocator::DescriptorSetPool},
};
use alexandria::gpu::{VulkanDescriptorPoolCreateFlag, VulkanDescriptorPoolSize};
use colosseum_core::new_error;
#[cfg(debug_assertions)]
use std::ffi::CString;

impl DescriptorSetPool {
    /// Create a new [`DescriptorSetPool`]
    pub fn new(
        name: &str,
        index: usize,
        sets: u32,
        pool_sizes: &[VulkanDescriptorPoolSize],
        device: &GraphicsDevice,
    ) -> Result<DescriptorSetPool> {
        let mut pool = device
            .create_descriptor_pool(
                VulkanDescriptorPoolCreateFlag::FreeDescriptorSet,
                sets,
                pool_sizes,
            )
            .map_err(|error| {
                new_error!(
                    "unable to allocate a descriptor pool for \"{}\" - {}",
                    name,
                    error
                )
            })?;

        #[cfg(debug_assertions)]
        device
            .set_object_name(
                &mut pool,
                &CString::new(format!("{} Descriptor Pool {}", name, index)).unwrap(),
            )
            .map_err(|error| {
                new_error!(
                    "unable to set object name for \"{}\" descriptor pool - {}",
                    name,
                    error
                )
            })?;

        Ok(DescriptorSetPool { pool, free: sets })
    }
}
