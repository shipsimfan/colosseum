use crate::render::{Assets, Texture};
use alexandria::Id;

impl Assets {
    /// Remove a texture by its ID
    pub fn remove_texture(&mut self, texture: Id<Texture>) {
        if let Some(texture) = self.textures.remove(texture) {
            self.texture_allocator.free(texture.memory());
        }
    }
}
