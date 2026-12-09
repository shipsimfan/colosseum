use crate::{
    Result,
    render::{LoadingTexture, public_data::texture::loading::LoadingTextureState},
};

impl LoadingTexture {
    /// Wait for the transfer to complete
    pub(in crate::render) fn wait(&self) -> Result<()> {
        match &self.inner {
            LoadingTextureState::Transferring {
                receiver,
                generate_mipmaps,
            } => {
                assert!(
                    !*generate_mipmaps,
                    "cannot wait on a texture that requires mip-map generation"
                );

                receiver.as_ref().unwrap().wait_no_take()
            }
            LoadingTextureState::GeneratingMipmaps { .. } => {
                panic!("cannot wait on a texture that is generating mipmaps")
            }
            LoadingTextureState::Error(_) | LoadingTextureState::ReadingFile { .. } => {
                panic!("cannot wait on a file-based texture")
            }
        }
    }
}
