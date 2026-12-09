#[cfg(debug_assertions)]
use std::ffi::CString;

use crate::{
    Result,
    render::{Assets, LoadingTexture, Texture},
};
use alexandria::gpu::{
    VulkanComponentMapping, VulkanFormat, VulkanImageAspectFlag, VulkanImageLayout,
    VulkanImageTiling, VulkanImageType, VulkanImageUsageFlag, VulkanImageViewType,
    VulkanSampleCountFlag, VulkanSharingMode,
};
use colosseum_core::new_error;
use mosaic::Image;

impl Assets {
    /// Create a new texture
    ///
    /// The texture cannot be used in rendering until the [`LoadingTexture`] has completed
    pub fn create_texture<I: Into<Image>>(
        &mut self,
        name: &str,
        image: I,
        generate_mipmaps: bool,
    ) -> Result<LoadingTexture> {
        let image = image.into().into_image4(u8::MAX);

        // Create the Vulkan image
        let mut usage = VulkanImageUsageFlag::Sampled | VulkanImageUsageFlag::TransferDst;
        let mip_levels = if generate_mipmaps {
            usage |= VulkanImageUsageFlag::TransferSrc;
            image.width().max(image.height()).ilog2() + 1
        } else {
            1
        };
        let mut vk_image = self
            .device
            .create_image(
                0,
                VulkanImageType::_2d,
                VulkanFormat::R8G8B8A8Srgb,
                (image.width() as u32, image.height() as u32, 1).into(),
                mip_levels,
                1,
                VulkanSampleCountFlag::_1,
                VulkanImageTiling::Optimal,
                usage,
                VulkanSharingMode::Exclusive,
                &[],
                VulkanImageLayout::Undefined,
            )
            .map_err(|error| {
                new_error!(
                    "unable to create a texture buffer for \"{}\" - {}",
                    name,
                    error
                )
            })?;
        #[cfg(debug_assertions)]
        self.device
            .set_object_name(
                &mut vk_image,
                &CString::new(format!("\"{}\" Image", name)).unwrap(),
            )
            .map_err(|error| {
                new_error!("unable to name the \"{}\" texture buffer - {}", name, error)
            })?;

        // Allocate memory for the Vulkan image
        let memory_requirements = vk_image.get_memory_requirements();
        let memory = self
            .texture_allocator
            .allocate(&memory_requirements, name)?;
        memory.bind_image(&mut vk_image)?;

        // Create the Vulkan image view
        let mut image_view = vk_image
            .create_image_view(
                0,
                VulkanImageViewType::_2d,
                VulkanFormat::R8G8B8A8Srgb,
                VulkanComponentMapping::default(),
                VulkanImageAspectFlag::Color,
                0,
                mip_levels,
                0,
                1,
            )
            .map_err(|error| {
                new_error!(
                    "unable to create a texture view for \"{}\" - {}",
                    name,
                    error
                )
            })?;

        #[cfg(debug_assertions)]
        self.device
            .set_object_name(
                &mut image_view,
                &CString::new(format!("\"{}\" Image View", name)).unwrap(),
            )
            .map_err(|error| {
                new_error!("unable to name the \"{}\" texture view - {}", name, error)
            })?;

        // Create the texture
        Texture::new(
            image,
            mip_levels,
            image_view,
            memory,
            &self.gpu_transfer_queue,
        )
    }
}
