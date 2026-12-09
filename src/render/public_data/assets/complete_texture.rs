use crate::{
    Result,
    render::{Assets, LoadingTexture, Texture},
};
use alexandria::Id;

impl Assets {
    /// Complete the transfer of a texture to the GPU
    pub fn complete_texture(&mut self, texture: LoadingTexture) -> Result<Id<Texture>> {
        // Take the result of the texture transfer
        let (texture, semaphore_value, mipmaps_generated) = texture.take(self)?;

        // If mipmaps were generated, handle accordingly
        if mipmaps_generated {
            self.completed_mip_maps = self.completed_mip_maps.max(semaphore_value);
        }
        Ok(texture)
    }
}
