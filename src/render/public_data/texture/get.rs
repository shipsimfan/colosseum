use crate::render::{GpuAllocatedMemory, Texture};
use alexandria::gpu::{VulkanImage, VulkanImageView};

impl Texture {
    /// Get a reference to the image view of the texture
    pub(in crate::render) fn image_view(&self) -> &VulkanImageView {
        &self.image_view
    }

    /// Get a reference to the image of the texture
    pub(in crate::render) fn image(&self) -> &VulkanImage {
        self.image_view.image()
    }

    /// Get the device memory containing the image
    pub(in crate::render) fn memory(self) -> GpuAllocatedMemory {
        self.memory
    }
}
