use alexandria::{
    gpu::VulkanDescriptorSet,
    math::{Color3f, Color4f, Linear},
};
use std::sync::Arc;

mod materials;
mod shader;

mod bind;
mod new;
mod set;
mod unwrap;

pub use shader::*;

pub(in crate::render::public_data::materials) use materials::*;

/// A material that is not affected by lighting
pub struct UnlitMaterial {
    /// The color of the material
    pub color: Color3f<Linear>,

    /// The shader used by the material
    pub shader: Arc<UnlitShader>,

    /// The descriptor set associated with this material
    descriptor_set: VulkanDescriptorSet,

    /// The index of the descriptor pool this material's descriptor set belongs to
    descriptor_pool_index: usize,
}

/// Push constants for the unlit material shader
#[repr(C)]
pub(in crate::render::public_data::materials) struct UnlitMaterialPushConstants {
    /// The color of the material as a push constant
    color: Color4f<Linear>,

    /// The index of the object in the renderable array
    object_index: u32,
}
