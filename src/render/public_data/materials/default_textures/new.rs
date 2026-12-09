use crate::{
    Result,
    render::{Assets, DefaultTextures, RenderGpuTransferQueue, Texture},
};
use alexandria::{
    Id,
    gpu::VulkanQueue,
    math::{Color4u, Srgb},
};
use mosaic::Image4;
use std::sync::Arc;

impl DefaultTextures {
    /// Create a new collection of [`DefaultTextures`]
    pub(in crate::render::public_data) fn new(
        assets: &mut Assets,
        mut gpu_transfer_queue: Option<(&mut RenderGpuTransferQueue, &mut VulkanQueue)>,
    ) -> Result<Arc<DefaultTextures>> {
        let albedo = create_default_texture(
            "Default Albedo",
            (255, 255, 255, 255),
            assets,
            &mut gpu_transfer_queue,
        )?;

        Ok(Arc::new(DefaultTextures { albedo }))
    }
}

/// Create a default texture
fn create_default_texture<C: Into<Color4u<Srgb>>>(
    name: &str,
    color: C,
    assets: &mut Assets,
    gpu_transfer_queue: &mut Option<(&mut RenderGpuTransferQueue, &mut VulkanQueue)>,
) -> Result<Id<Texture>> {
    // Start the transfer
    let mut loading_texture = assets.create_texture(name, Image4::filled(color, 1, 1), false)?;

    // Wait for the transfer to complete
    match gpu_transfer_queue {
        Some((transfer_queue, queue)) => {
            while !loading_texture.is_complete(assets)? {
                transfer_queue.handle_command(queue, true)?;
            }
        }
        None => {
            loading_texture.wait()?;
        }
    }

    // Insert into the assets
    assets.complete_texture(loading_texture)
}
