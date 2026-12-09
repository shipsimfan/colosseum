use crate::render::{Assets, Texture};
use alexandria::{Id, gpu::VulkanSemaphore};
use std::sync::Arc;

impl Assets {
    /// Inserts a texture into the asset manager
    pub(in crate::render::public_data) fn insert_texture(
        &mut self,
        texture: Texture,
        transfer_semaphore_value: u64,
    ) -> Id<Texture> {
        let texture = self.textures.insert(texture);
        self.transferred_textures
            .push((texture, transfer_semaphore_value));
        texture
    }

    /// Inserts a texture into the asset manager for mip-map generation
    pub(in crate::render::public_data) fn insert_texture_for_mip_maps(
        &mut self,
        texture: Texture,
        transfer_semaphore_value: u64,
    ) -> (Id<Texture>, Arc<VulkanSemaphore>, u64) {
        let texture = self.textures.insert(texture);

        self.mip_map_semaphore_value += 1;
        self.mip_map_textures.push((
            texture,
            transfer_semaphore_value,
            self.mip_map_semaphore_value,
        ));

        (
            texture,
            self.mip_map_semaphore.clone(),
            self.mip_map_semaphore_value,
        )
    }
}
