use crate::{
    Result,
    render::{GraphicsDevice, transfer::StagingBuffer},
};
use alexandria::gpu::{
    VulkanBuffer, VulkanBufferUsageFlag, VulkanMappedMemory, VulkanMemoryPropertyFlag,
    VulkanSharingMode,
};
use colosseum_core::new_error;
use std::ffi::CStr;

impl StagingBuffer {
    /// Resize the staging buffer to the specified capacity
    pub fn resize(&mut self, new_size: usize) -> Result<()> {
        if self.memory.len() >= new_size {
            return Ok(());
        }

        let (buffer, memory) =
            StagingBuffer::allocate(&self.buffer_name, &self.memory_name, &self.device, new_size)?;

        self.buffer = buffer;
        self.memory = memory;

        Ok(())
    }

    /// Allocate a new staging buffer with the specified capacity
    pub(in crate::render::transfer::staging_buffer) fn allocate(
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] buffer_name: &CStr,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] memory_name: &str,
        device: &GraphicsDevice,
        size: usize,
    ) -> Result<(VulkanBuffer, VulkanMappedMemory<u8>)> {
        // Create the buffer
        let mut buffer = device
            .create_buffer(
                0,
                size as _,
                VulkanBufferUsageFlag::TransferSrc,
                VulkanSharingMode::Exclusive,
                &[],
            )
            .map_err(|error| new_error!("unable to create staging buffer - {}", error))?;
        #[cfg(debug_assertions)]
        device
            .set_object_name(&mut buffer, buffer_name)
            .map_err(|error| {
                new_error!("unable to set object name for staging buffer - {}", error)
            })?;

        // Allocate the memory for the buffer
        let memory_requirements = buffer.get_memory_requirements();
        let memory = device
            .allocate_memory(
                &memory_requirements,
                VulkanMemoryPropertyFlag::HostVisible | VulkanMemoryPropertyFlag::HostCoherent,
                memory_name,
            )
            .map_err(|error| {
                new_error!("unable to allocate memory for staging buffer - {}", error)
            })?;

        // Bind the buffer and memory
        buffer.bind_memory(&memory, 0).unwrap();

        // Map the memory
        let memory = memory
            .map(0, size, 0)
            .map_err(|(error, _)| new_error!("unable to map staging buffer memory - {}", error))?;

        Ok((buffer, memory))
    }
}
