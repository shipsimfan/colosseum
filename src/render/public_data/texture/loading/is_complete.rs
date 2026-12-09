use crate::{
    Result,
    render::{Assets, LoadingTexture, public_data::texture::loading::LoadingTextureState},
};
use colosseum_core::new_error;

impl LoadingTexture {
    /// Is the texture transfer complete?
    pub fn is_complete(&mut self, assets: &mut Assets) -> Result<bool> {
        match &mut self.inner {
            LoadingTextureState::ReadingFile {
                op,
                name,
                generate_mipmaps,
            } => {
                if !op.as_mut().unwrap().is_complete() {
                    return Ok(false);
                }

                match op.take().unwrap().result() {
                    Ok(image) => match assets.create_texture(name, image, *generate_mipmaps) {
                        Ok(transfer) => {
                            *self = transfer;
                            Ok(false)
                        }
                        Err(error) => {
                            self.inner = LoadingTextureState::Error(error);
                            Ok(true)
                        }
                    },
                    Err(error) => {
                        self.inner = LoadingTextureState::Error(error);
                        Ok(true)
                    }
                }
            }
            LoadingTextureState::Transferring {
                receiver,
                generate_mipmaps,
            } => {
                if !receiver.as_ref().unwrap().is_available() {
                    return Ok(false);
                }

                if !*generate_mipmaps {
                    return Ok(true);
                }

                let (texture, transfer_semaphore_value) = receiver.take().unwrap().take();

                let (texture, mip_map_semaphore, mip_map_semaphore_value) =
                    assets.insert_texture_for_mip_maps(texture, transfer_semaphore_value);

                self.inner = LoadingTextureState::GeneratingMipmaps {
                    texture,
                    semaphore: mip_map_semaphore,
                    value: mip_map_semaphore_value,
                };
                Ok(false)
            }
            LoadingTextureState::GeneratingMipmaps {
                semaphore, value, ..
            } => Ok(semaphore.get_counter_value().map_err(|error| {
                new_error!("unable to read mip map semaphore counter value - {}", error)
            })? >= *value),
            LoadingTextureState::Error(_) => Ok(true),
        }
    }
}
