use crate::render::{
    DefaultTextures, UnlitMaterial, UnlitShader, public_data::materials::DescriptorSetAllocator,
};
use alexandria::{Id, SlotMap, gpu::VulkanPipelineLayout};
use std::sync::Arc;

mod create;
mod get;
mod new;
mod remove;
mod update_textures;

/// The items related to unlit materials
pub(in crate::render::public_data::materials) struct UnlitMaterials {
    /// The set of unlit materials that have been loaded
    materials: SlotMap<UnlitMaterial>,

    /// The descriptor set allocator for materials
    descriptor_sets: DescriptorSetAllocator,

    /// The ID of the default unlit material
    default_material: Id<UnlitMaterial>,

    /// The default unlit shader for unlit materials
    default_shader: Arc<UnlitShader>,

    /// The pipeline layout for unlit materials
    pipeline_layout: VulkanPipelineLayout,

    /// The set of default textures
    default_textures: Arc<DefaultTextures>,
}
