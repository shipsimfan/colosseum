use crate::{
    Result, UserEvent,
    render::{GpuTransferQueue, GraphicsDevice, RenderGpuTransferQueue},
};
use alexandria::gpu::{VK_QUEUE_FAMILY_IGNORED, VulkanQueue};
use colosseum_core::{ThreadManager, logger};
use std::sync::{Arc, mpsc::channel};

impl GpuTransferQueue {
    /// Create a new [`GpuTransferQueue`] with a dedicated transfer queue
    pub(in crate::render) fn new_dedicated(
        thread_manager: &ThreadManager<UserEvent>,
        mut device_queue: VulkanQueue,
        device: &Arc<GraphicsDevice>,
        destination_queue_family: u32,
    ) -> Result<GpuTransferQueue> {
        let (transfer_queue, render_transfer_queue) =
            GpuTransferQueue::new(&mut device_queue, device, Some(destination_queue_family))?;

        let logger = logger!("gpu-transfer");
        thread_manager.spawn(
            format!("GPU Transfer"),
            move |shared_state| {
                GpuTransferQueue::thread(shared_state, device_queue, render_transfer_queue, logger)
            },
            || {},
        )?;

        Ok(transfer_queue)
    }

    /// Create a new [`GpuTransferQueue`] without a dedicated transfer queue
    pub(in crate::render) fn new(
        device_queue: &mut VulkanQueue,
        device: &Arc<GraphicsDevice>,
        destination_queue_family: Option<u32>,
    ) -> Result<(GpuTransferQueue, RenderGpuTransferQueue)> {
        let (queue, receiver) = channel();

        let render_transfer_queue =
            RenderGpuTransferQueue::new(device_queue, device, receiver, destination_queue_family)?;

        let transfer_queue = GpuTransferQueue {
            queue,
            src_queue_family_index: match destination_queue_family {
                Some(_) => device_queue.queue_family(),
                None => VK_QUEUE_FAMILY_IGNORED,
            },
            dst_queue_family_index: destination_queue_family.unwrap_or(VK_QUEUE_FAMILY_IGNORED),
            texture_semaphore: render_transfer_queue.texture_semaphore().cloned(),
        };

        Ok((transfer_queue, render_transfer_queue))
    }
}
