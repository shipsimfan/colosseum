use crate::render::RenderGpuTransferQueue;
use alexandria::gpu::VulkanSemaphore;
use std::sync::Arc;

impl RenderGpuTransferQueue {
    /// Get the texture semaphore
    pub(in crate::render::transfer) fn texture_semaphore(&self) -> Option<&Arc<VulkanSemaphore>> {
        self.texture_semaphore
            .as_ref()
            .map(|(semaphore, _)| semaphore)
    }
}
