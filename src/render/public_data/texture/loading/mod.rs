use crate::{ReadImageFile, SingleValueReceiver, render::Texture};
use colosseum_core::Error;

mod is_complete;
mod new;
mod take;
mod wait;

/// A texture being loaded
pub struct LoadingTexture {
    /// The current state of the transfer
    inner: LoadingTextureState,
}

/// The state of a texture being loaded
enum LoadingTextureState {
    /// The texture is being read from the file
    ReadingFile {
        /// The read texture file operation
        op: Option<ReadImageFile>,

        /// The name of the texture
        name: String,
    },

    /// The texture is being transferred to the GPU
    Transferring(SingleValueReceiver<(Texture, Option<u64>)>),

    /// Error
    Error(Error),
}
