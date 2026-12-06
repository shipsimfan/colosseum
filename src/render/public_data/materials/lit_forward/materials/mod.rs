use crate::render::{
    DefaultTextures, LitForwardMaterial, LitForwardShader,
    public_data::materials::DescriptorSetAllocator,
};
use alexandria::{Id, SlotMap, gpu::VulkanPipelineLayout};
use std::sync::Arc;

mod create;
mod get;
mod new;
mod remove;
mod update_textures;

/// The items related to lit materials using forward rendering
pub(in crate::render::public_data::materials) struct LitForwardMaterials {
    /// The set of lit forward materials that have been loaded
    materials: SlotMap<LitForwardMaterial>,

    /// The descriptor set allocator for materials
    descriptor_sets: DescriptorSetAllocator,

    /// The pipeline layout for lit materials in the forward render pass
    pipeline_layout: VulkanPipelineLayout,

    /// The ID of the default lit forward material
    default_material: Id<LitForwardMaterial>,

    /// The default lit forward shader for lit forward materials
    default_shader: Arc<LitForwardShader>,

    /// The set of default textures
    default_textures: Arc<DefaultTextures>,
}
