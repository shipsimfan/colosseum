use crate::{
    Result, UserEvent,
    render::{GpuTransferQueue, GraphicsDevice, RenderGpuTransferQueue},
};
use alexandria::gpu::VulkanQueue;
use colosseum_core::{ThreadManager, logger};
use std::sync::{Arc, mpsc::channel};

impl GpuTransferQueue {
    /// Create a new [`GpuTransferQueue`] with a dedicated transfer queue
    pub(in crate::render) fn new_dedicated(
        thread_manager: &ThreadManager<UserEvent>,
        mut device_queue: VulkanQueue,
        device: &Arc<GraphicsDevice>,
    ) -> Result<GpuTransferQueue> {
        let (transfer_queue, render_transfer_queue) =
            GpuTransferQueue::new(&mut device_queue, device)?;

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
    ) -> Result<(GpuTransferQueue, RenderGpuTransferQueue)> {
        let (queue, receiver) = channel();

        let transfer_queue = GpuTransferQueue { queue };
        let render_transfer_queue = RenderGpuTransferQueue::new(device_queue, device, receiver)?;

        Ok((transfer_queue, render_transfer_queue))
    }
}
