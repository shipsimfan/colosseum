use crate::{
    FileIo,
    render::{Assets, GpuTransferQueue, GraphicsDevice, public_data::assets::GpuAllocator},
};
use alexandria::SlotMap;
use std::sync::Arc;

impl Assets {
    /// Create a new [`Assets`]
    pub(in crate::render::public_data) fn new(
        device: &Arc<GraphicsDevice>,
        gpu_transfer_queue: GpuTransferQueue,
        file_io: FileIo,
    ) -> Assets {
        Assets {
            device: device.clone(),
            gpu_transfer_queue,
            file_io,
            mesh_allocator: GpuAllocator::new(
                "Mesh Allocator",
                16 * 1024 * 1024, // 16 MB
                256,              // 256 B
                4 * 1024 * 1024,  // 4 MB
                device,
            ),
            meshes: SlotMap::new(),
            texture_allocator: GpuAllocator::new(
                "Texture Allocator",
                256 * 1024 * 1024, // 256 MB
                64 * 1024,         // 64 KB
                64 * 1024 * 1024,  // 64 MB
                device,
            ),
            textures: SlotMap::new(),
            transferred_textures: Vec::new(),
        }
    }
}
