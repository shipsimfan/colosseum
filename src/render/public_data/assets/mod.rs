use crate::{
    FileIo,
    render::{GpuTransferQueue, GraphicsDevice, Mesh, Texture},
};
use alexandria::{Id, SlotMap, gpu::VulkanSemaphore};
use std::sync::Arc;

mod allocator;

mod complete_mesh;
mod complete_texture;
mod create_mesh;
mod create_texture;
mod generate_mip_maps;
mod get;
mod insert_texture;
mod insert_texture_barriers;
mod load_mesh;
mod load_texture;
mod new;
mod remove_mesh;
mod remove_texture;

pub(in crate::render) use allocator::*;

/// The assets that have been loaded into the game
pub struct Assets {
    /// The device for creating objects and allocating memory
    device: Arc<GraphicsDevice>,

    /// The queue for transfering GPU assets
    gpu_transfer_queue: GpuTransferQueue,

    /// The thread for reading files
    file_io: FileIo,

    /// The allocator for meshes
    mesh_allocator: GpuAllocator,

    /// The set of meshes that have been loaded
    meshes: SlotMap<Mesh>,

    /// The allocator for textures
    texture_allocator: GpuAllocator,

    /// The set of textures that have been loaded
    textures: SlotMap<Texture>,

    /// The set of textures that need acquire pipeline barriers
    transferred_textures: Vec<(Id<Texture>, u64)>,

    /// The textures that need mip-maps generated
    mip_map_textures: Vec<(Id<Texture>, u64, u64)>,

    /// The semaphore for synchronizing mip-map generation
    mip_map_semaphore: Arc<VulkanSemaphore>,

    /// The value of the mip-map semaphore
    mip_map_semaphore_value: u64,

    /// The last mip-map semaphore value that was waited on
    waited_mip_maps: u64,

    /// The maximum value of the mip-map semaphore that has completed
    completed_mip_maps: u64,
}
