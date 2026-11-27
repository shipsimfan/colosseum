use crate::{
    Result,
    render::{GpuAllocatedMemory, GpuTransferQueue, LoadingTexture, Texture},
};
use alexandria::gpu::VulkanImageView;
use mosaic::Image4;

impl Texture {
    /// Create a new [`Texture`]
    pub(in crate::render::public_data) fn new(
        image: Image4,
        image_view: VulkanImageView,
        memory: GpuAllocatedMemory,
        transfer_queue: &GpuTransferQueue,
    ) -> Result<LoadingTexture> {
        let texture = Texture { image_view, memory };

        transfer_queue.transfer_texture(image, texture)
    }
}
