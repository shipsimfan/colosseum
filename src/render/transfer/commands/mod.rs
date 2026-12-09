use crate::render::{Mesh, Texture};
use colosseum_core::SingleValueSender;
use mosaic::Image4;

/// Transfer something to the GPU
pub(in crate::render::transfer) enum GpuTransferCommand {
    /// Transfer a mesh to the GPU
    Mesh {
        /// The mesh to be transferred
        mesh: Mesh,

        /// The sender for the completion state
        sender: SingleValueSender<Mesh>,
    },

    /// Transfer a texture to the GPU
    Texture {
        /// The image to be transferred
        image: Image4,

        /// The texture which is the destination of the transfer
        texture: Texture,

        /// Will mip-maps be generated for this texture?
        generate_mipmaps: bool,

        /// The sender for the completion state
        sender: SingleValueSender<(Texture, u64)>,
    },
}
