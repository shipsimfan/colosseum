use crate::render::GraphicsDevice;
use descriptor_set_allocator::*;
use std::sync::Arc;

mod default_textures;
mod descriptor_set_allocator;
mod id;
mod lit_forward;
mod sampler;
mod unlit;

mod create;
mod get;
mod new;
mod remove;
mod update_textures;

pub use default_textures::*;
pub use id::*;
pub use lit_forward::*;
pub use sampler::*;
pub use unlit::*;

/// The collection of materials available for rendering
pub struct Materials {
    /// The unlit materials available for rendering
    unlit: UnlitMaterials,

    /// The lit forward materials available for rendering
    lit_forward: LitForwardMaterials,

    /// The device for creating pipelines
    device: Arc<GraphicsDevice>,
}
