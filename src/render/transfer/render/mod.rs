use crate::render::transfer::{GpuTransferCommand, StagingBuffer};
use alexandria::{
    Id,
    gpu::{VulkanCommandBuffer, VulkanCommandPool, VulkanFence, VulkanSemaphore},
};
use std::sync::{Arc, mpsc::Receiver};

mod get;
mod handle_command;
mod new;
mod system;

/// The transfer queue as used on the render or transfer thread
pub(in crate::render) struct RenderGpuTransferQueue {
    /// The receiver for transfer commands
    receiver: Receiver<GpuTransferCommand>,

    /// The command pool used for transfer commands
    command_pool: VulkanCommandPool,

    /// The id of the command buffer used for transfer commands
    command_buffer_id: Id<VulkanCommandBuffer>,

    /// The fence used to wait for transfer commands to complete
    fence: VulkanFence,

    /// The staging buffer to copy data with
    staging_buffer: StagingBuffer,

    /// The source queue family for image transfer operations
    source_queue_family: u32,

    /// The destination queue family for image transfer operations
    destination_queue_family: u32,

    /// The timeline semaphore and its current value for synchronizing texture transfers
    texture_semaphore: Arc<VulkanSemaphore>,

    /// The current value of the texture semaphore for synchronizing texture transfers
    texture_semaphore_value: u64,
}
