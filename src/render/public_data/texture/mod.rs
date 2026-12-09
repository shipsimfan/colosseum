use crate::render::GpuAllocatedMemory;
use alexandria::{gpu::VulkanImageView, math::Vector2u};

mod loading;

mod get;
mod new;

pub use loading::*;

/// A texture resource accessible to games
pub struct Texture {
    /// The image view for sampling this texture
    image_view: VulkanImageView,

    /// The device memory containing the image
    memory: GpuAllocatedMemory,

    /// The size of the texture in pixels
    size: Vector2u,

    /// The number of mip levels in the texture
    mip_levels: u32,
}
