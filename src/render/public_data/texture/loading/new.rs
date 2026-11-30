use crate::{
    ReadImageFile, SingleValueReceiver,
    render::{LoadingTexture, Texture, public_data::texture::loading::LoadingTextureState},
};

impl LoadingTexture {
    /// Create a new [`LoadingTexture`] in the reading state
    pub(in crate::render) fn new_reading(op: ReadImageFile, name: String) -> LoadingTexture {
        LoadingTexture {
            inner: LoadingTextureState::ReadingFile { op: Some(op), name },
        }
    }

    /// Create a new [`LoadingTexture`] in the transferring state
    pub(in crate::render) fn new_transfer(
        receiver: SingleValueReceiver<(Texture, Option<u64>)>,
    ) -> LoadingTexture {
        LoadingTexture {
            inner: LoadingTextureState::Transferring(receiver),
        }
    }
}
