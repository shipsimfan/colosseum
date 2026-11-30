use alexandria::gpu::VulkanSemaphore;
use commands::*;
use staging_buffer::*;
use std::sync::{Arc, mpsc::Sender};

mod commands;
mod render;
mod staging_buffer;

mod get;
mod new;
mod thread;
mod transfer;

pub(in crate::render) use render::*;

/// The queue for transferring data to the GPU
pub(crate) struct GpuTransferQueue {
    /// The sender for the transfer commands
    queue: Sender<GpuTransferCommand>,

    /// The source queue family index for transferred textures
    src_queue_family_index: u32,

    /// The destination queue family index for transferred textures
    dst_queue_family_index: u32,

    /// The timeline semaphore for texture transfers
    texture_semaphore: Option<Arc<VulkanSemaphore>>,
}
