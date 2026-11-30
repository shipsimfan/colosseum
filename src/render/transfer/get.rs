use crate::render::GpuTransferQueue;
use alexandria::gpu::VulkanSemaphore;
use std::sync::Arc;

impl GpuTransferQueue {
    /// Get the source queue family index for transferred textures
    pub(in crate::render) fn src_queue_family_index(&self) -> u32 {
        self.src_queue_family_index
    }

    /// Get the destination queue family index for transferred textures
    pub(in crate::render) fn dst_queue_family_index(&self) -> u32 {
        self.dst_queue_family_index
    }

    /// Get the timeline semaphore for transferred textures
    pub(in crate::render) fn texture_semaphore(&self) -> Option<&Arc<VulkanSemaphore>> {
        self.texture_semaphore.as_ref()
    }
}
