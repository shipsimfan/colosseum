use crate::{
    FileIo,
    render::{GpuTransferQueue, GraphicsDevice, Mesh, Texture},
};
use alexandria::{Id, SlotMap};
use std::sync::Arc;

mod allocator;

mod complete_mesh;
mod complete_texture;
mod create_mesh;
mod create_texture;
mod get;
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
}
