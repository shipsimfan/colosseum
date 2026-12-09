use crate::{
    Result,
    render::{Assets, LoadingTexture, Texture, public_data::texture::loading::LoadingTextureState},
};
use alexandria::Id;
use colosseum_core::new_error;

impl LoadingTexture {
    /// Take the result of the texture transfer
    ///
    /// The returned tuple contains the texture, the semaphore value, and a boolean indicating whether mipmaps were generated
    pub(in crate::render::public_data) fn take(
        self,
        assets: &mut Assets,
    ) -> Result<(Id<Texture>, u64, bool)> {
        match self.inner {
            LoadingTextureState::Transferring {
                receiver,
                generate_mipmaps,
            } => {
                assert!(
                    !generate_mipmaps,
                    "cannot take texture which requires mip-map generation without generating the mipmaps first"
                );

                let (texture, semaphore_value) = receiver.unwrap().take();
                let texture = assets.insert_texture(texture, semaphore_value);

                Ok((texture, semaphore_value, false))
            }
            LoadingTextureState::GeneratingMipmaps {
                texture,
                semaphore,
                value,
            } => {
                // Validate that the semaphore has reached the expected value before taking the texture
                if semaphore.get_counter_value().map_err(|error| {
                    new_error!("unable to read mip map semaphore counter value - {}", error)
                })? < value
                {
                    panic!("mip map generation not complete");
                }

                Ok((texture, value, true))
            }
            LoadingTextureState::ReadingFile { .. } => {
                panic!("cannot take texture while still reading file")
            }
            LoadingTextureState::Error(error) => Err(error),
        }
    }
}
