use crate::{ReadImageFile, SingleValueReceiver, render::Texture};
use alexandria::{Id, gpu::VulkanSemaphore};
use colosseum_core::Error;
use std::sync::Arc;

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

        /// Will mip-maps be generated for this texture?
        generate_mipmaps: bool,
    },

    /// The texture is being transferred to the GPU
    Transferring {
        /// The receiver for the completion state
        receiver: Option<SingleValueReceiver<(Texture, u64)>>,

        /// Will mip-maps be generated for this texture?
        generate_mipmaps: bool,
    },

    /// Mip-maps are being generated for the texture
    GeneratingMipmaps {
        /// The texture for which mip-maps are being generated
        texture: Id<Texture>,

        /// The timeline semaphore for synchronization
        semaphore: Arc<VulkanSemaphore>,

        /// The value of the timeline semaphore when the mip-map generation should be considered complete
        value: u64,
    },

    /// The texture failed to load due to an error
    Error(Error),
}
