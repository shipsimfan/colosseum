use crate::{
    Result,
    render::{LoadingTexture, Texture, public_data::texture::loading::LoadingTextureState},
};

impl LoadingTexture {
    /// Take the result of the texture transfer
    pub(in crate::render::public_data) fn take(self) -> Result<(Texture, Option<u64>)> {
        match self.inner {
            LoadingTextureState::Transferring(receiver) => Ok(receiver.take()),
            LoadingTextureState::ReadingFile { .. } => {
                panic!("cannot take texture while still reading file")
            }
            LoadingTextureState::Error(error) => Err(error),
        }
    }
}
