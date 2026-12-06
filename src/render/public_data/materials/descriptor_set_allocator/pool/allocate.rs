use crate::{
    Result,
    render::{
        GraphicsDevice, MAX_FRAMES_IN_FLIGHT,
        public_data::materials::descriptor_set_allocator::DescriptorSetPool,
    },
};
use alexandria::gpu::{VulkanDescriptorSet, VulkanDescriptorSetLayout};
use colosseum_core::new_error;
#[cfg(debug_assertions)]
use std::ffi::CString;
use std::mem::MaybeUninit;

impl DescriptorSetPool {
    /// Allocates a descriptor set from the pool
    pub fn allocate(
        &mut self,
        name: &str,
        layout: &VulkanDescriptorSetLayout,
        device: &GraphicsDevice,
    ) -> Result<Option<[VulkanDescriptorSet; MAX_FRAMES_IN_FLIGHT]>> {
        if self.free == 0 {
            return Ok(None);
        }

        let mut descriptor_sets = [const { MaybeUninit::uninit() }; MAX_FRAMES_IN_FLIGHT];
        for i in 0..MAX_FRAMES_IN_FLIGHT {
            let mut descriptor_set =
                self.pool.allocate_descriptor_set(layout).map_err(|error| {
                    new_error!(
                        "unable to allocate a material descriptor set for \"{}\" - {}",
                        name,
                        error
                    )
                })?;

            #[cfg(debug_assertions)]
            device
                .set_object_name(
                    &mut descriptor_set,
                    &CString::new(format!("\"{}\" Texture Descriptor Set {}", name, i)).unwrap(),
                )
                .map_err(|error| {
                    new_error!(
                        "unable to set name of \"{}\" texture descriptor set - {}",
                        name,
                        error
                    )
                })?;

            descriptor_sets[i] = MaybeUninit::new(descriptor_set);
        }

        self.free -= 1;

        Ok(Some(unsafe {
            MaybeUninit::from(descriptor_sets).assume_init()
        }))
    }
}
