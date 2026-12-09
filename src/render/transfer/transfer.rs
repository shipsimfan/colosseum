use crate::{
    Result,
    render::{
        GpuTransferQueue, LoadingMesh, LoadingTexture, Mesh, Texture, transfer::GpuTransferCommand,
    },
};
use colosseum_core::{new_error, single_value_channel};
use mosaic::Image4;

impl GpuTransferQueue {
    /// Transfer a mesh to the GPU
    pub(in crate::render) fn transfer_mesh(&self, mesh: Mesh) -> Result<LoadingMesh> {
        let (sender, receiver) = single_value_channel(true)?;
        let transfer = LoadingMesh::new_transfer(receiver);

        self.queue
            .send(GpuTransferCommand::Mesh { mesh, sender })
            .map_err(|_| new_error!("unable to load mesh - GPU transfer queue closed"))?;

        Ok(transfer)
    }

    /// Transfer a texture to the GPU
    pub(in crate::render) fn transfer_texture(
        &self,
        image: Image4,
        texture: Texture,
        generate_mipmaps: bool,
    ) -> Result<LoadingTexture> {
        let (sender, receiver) = single_value_channel(true)?;

        self.queue
            .send(GpuTransferCommand::Texture {
                image,
                texture,
                generate_mipmaps,
                sender,
            })
            .map_err(|_| new_error!("unable to load texture - GPU transfer queue closed"))?;

        Ok(LoadingTexture::new_transfer(receiver, generate_mipmaps))
    }
}
