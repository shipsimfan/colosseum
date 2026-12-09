use crate::{
    FileIo, Result,
    render::{Assets, GpuTransferQueue, GraphicsDevice, public_data::assets::GpuAllocator},
};
use alexandria::{SlotMap, gpu::VulkanSemaphoreType};
use colosseum_core::new_error;
use std::sync::Arc;

impl Assets {
    /// Create a new [`Assets`]
    pub(in crate::render::public_data) fn new(
        device: &Arc<GraphicsDevice>,
        gpu_transfer_queue: GpuTransferQueue,
        file_io: FileIo,
    ) -> Result<Assets> {
        let mut mip_map_semaphore = device
            .create_semaphore(VulkanSemaphoreType::Timeline(0))
            .map_err(|error| new_error!("unable to create mip-map semaphore - {}", error))?;

        #[cfg(debug_assertions)]
        device
            .set_object_name(&mut mip_map_semaphore, c"Mip Map Semaphore")
            .map_err(|error| new_error!("unable to name mip-map semaphore - {}", error))?;

        Ok(Assets {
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

            mip_map_textures: Vec::new(),
            mip_map_semaphore: Arc::new(mip_map_semaphore),
            mip_map_semaphore_value: 0,
            waited_mip_maps: 0,
            completed_mip_maps: 0,
        })
    }
}
