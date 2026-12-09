use crate::{
    Result,
    render::{GpuAllocatedMemory, GpuTransferQueue, LoadingTexture, Texture},
};
use alexandria::{gpu::VulkanImageView, math::Vector2u};
use mosaic::Image4;

impl Texture {
    /// Create a new [`Texture`]
    pub(in crate::render::public_data) fn new(
        image: Image4,
        mip_levels: u32,
        image_view: VulkanImageView,
        memory: GpuAllocatedMemory,
        transfer_queue: &GpuTransferQueue,
    ) -> Result<LoadingTexture> {
        let texture = Texture {
            image_view,
            memory,
            size: Vector2u::new(image.width() as _, image.height() as _),
            mip_levels,
        };

        transfer_queue.transfer_texture(image, texture, mip_levels > 1)
    }
}
