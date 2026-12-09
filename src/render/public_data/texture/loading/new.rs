use crate::{
    ReadImageFile, SingleValueReceiver,
    render::{LoadingTexture, Texture, public_data::texture::loading::LoadingTextureState},
};

impl LoadingTexture {
    /// Create a new [`LoadingTexture`] in the reading state
    pub(in crate::render) fn new_reading(
        op: ReadImageFile,
        name: String,
        generate_mipmaps: bool,
    ) -> LoadingTexture {
        LoadingTexture {
            inner: LoadingTextureState::ReadingFile {
                op: Some(op),
                name,
                generate_mipmaps,
            },
        }
    }

    /// Create a new [`LoadingTexture`] in the transferring state
    pub(in crate::render) fn new_transfer(
        receiver: SingleValueReceiver<(Texture, u64)>,
        generate_mipmaps: bool,
    ) -> LoadingTexture {
        LoadingTexture {
            inner: LoadingTextureState::Transferring {
                receiver: Some(receiver),
                generate_mipmaps,
            },
        }
    }
}
