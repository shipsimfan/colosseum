use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo, GpuRenderable};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the renderable descriptor set layout
pub(in crate::render) struct RenderableDsl;

impl DescriptorSetLayoutInfo for RenderableDsl {
    const NAME: &'static str = "Renderable";

    const BINDINGS: &[DescriptorSetBinding] = &[DescriptorSetBinding::new_for::<GpuRenderable, _>(
        VulkanDescriptorType::StorageBuffer,
        1,
        VulkanShaderStageFlag::Vertex | VulkanShaderStageFlag::Fragment,
    )];
}
