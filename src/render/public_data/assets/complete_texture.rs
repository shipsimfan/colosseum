use crate::{
    Result,
    render::{Assets, LoadingTexture, Texture},
};
use alexandria::Id;

impl Assets {
    /// Complete the transfer of a texture to the GPU
    pub fn complete_texture(&mut self, texture: LoadingTexture) -> Result<Id<Texture>> {
        let id = self.textures.insert(texture.take()?);
        self.transferred_textures.push(id);
        Ok(id)
    }
}
