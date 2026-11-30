use crate::{
    Result,
    render::{Assets, LoadingTexture, Texture},
};
use alexandria::Id;

impl Assets {
    /// Complete the transfer of a texture to the GPU
    pub fn complete_texture(&mut self, texture: LoadingTexture) -> Result<Id<Texture>> {
        // Take the result of the texture transfer
        let (texture, semaphore_value) = texture.take()?;

        // Insert the texture into the set of loaded textures and mark it as transferred
        let id = self.textures.insert(texture);
        if let Some(semaphore_value) = semaphore_value {
            self.transferred_textures.push((id, semaphore_value));
        }
        Ok(id)
    }
}
