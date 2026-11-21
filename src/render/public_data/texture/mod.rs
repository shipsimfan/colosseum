use crate::render::GpuAllocatedMemory;
use alexandria::gpu::{VulkanImage, VulkanImageView};

mod loading;

mod get;

pub use loading::*;

/// A texture resource accessible to games
pub struct Texture {
    /// The image on the GPU
    image: VulkanImage,

    /// The image view for sampling this texture
    image_view: VulkanImageView,

    /// The device memory containing the image
    memory: GpuAllocatedMemory,
}
