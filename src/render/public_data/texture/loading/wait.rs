use crate::{
    Result,
    render::{LoadingTexture, public_data::texture::loading::LoadingTextureState},
};

impl LoadingTexture {
    /// Wait for the transfer to complete
    pub(in crate::render) fn wait(&self) -> Result<()> {
        match &self.inner {
            LoadingTextureState::Transferring(receiver) => receiver.wait_no_take(),
            LoadingTextureState::Error(_) | LoadingTextureState::ReadingFile { .. } => {
                panic!("cannot wait on a file-based texture")
            }
        }
    }
}
