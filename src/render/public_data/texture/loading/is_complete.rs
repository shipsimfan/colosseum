use crate::render::{Assets, LoadingTexture, public_data::texture::loading::LoadingTextureState};

impl LoadingTexture {
    /// Is the texture transfer complete?
    pub fn is_complete(&mut self, assets: &mut Assets) -> bool {
        match &mut self.inner {
            LoadingTextureState::ReadingFile { op, name } => {
                if !op.as_mut().unwrap().is_complete() {
                    return false;
                }

                match op.take().unwrap().result() {
                    Ok(image) => match assets.create_texture(name, image) {
                        Ok(transfer) => {
                            *self = transfer;
                            false
                        }
                        Err(error) => {
                            self.inner = LoadingTextureState::Error(error);
                            true
                        }
                    },
                    Err(error) => {
                        self.inner = LoadingTextureState::Error(error);
                        true
                    }
                }
            }
            LoadingTextureState::Transferring(receiver) => receiver.is_available(),
            LoadingTextureState::Error(_) => true,
        }
    }
}
