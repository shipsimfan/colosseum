use crate::{
    Result,
    render::{GraphicsDevice, public_data::materials::descriptor_set_allocator::DescriptorSetPool},
};
use alexandria::gpu::{VulkanDescriptorSet, VulkanDescriptorSetLayout};
use colosseum_core::new_error;
#[cfg(debug_assertions)]
use std::ffi::CString;

impl DescriptorSetPool {
    /// Allocates a descriptor set from the pool
    pub fn allocate(
        &mut self,
        name: &str,
        layout: &VulkanDescriptorSetLayout,
        device: &GraphicsDevice,
    ) -> Result<Option<VulkanDescriptorSet>> {
        if self.free == 0 {
            return Ok(None);
        }

        let mut descriptor_set = self.pool.allocate_descriptor_set(layout).map_err(|error| {
            new_error!(
                "unable to allocate a material descriptor set for \"{}\" - {}",
                name,
                error
            )
        })?;

        self.free -= 1;

        #[cfg(debug_assertions)]
        device
            .set_object_name(
                &mut descriptor_set,
                &CString::new(format!("\"{}\" Texture Descriptor Set", name)).unwrap(),
            )
            .map_err(|error| {
                new_error!(
                    "unable to set name of \"{}\" texture descriptor set - {}",
                    name,
                    error
                )
            })?;

        Ok(Some(descriptor_set))
    }
}
