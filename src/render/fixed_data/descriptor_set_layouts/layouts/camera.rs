use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo, GpuCamera};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the camera descriptor set layout
pub(in crate::render) struct CameraDsl;

impl DescriptorSetLayoutInfo for CameraDsl {
    const NAME: &'static str = "Camera";

    const BINDINGS: &[DescriptorSetBinding] = &[DescriptorSetBinding::new_for::<GpuCamera, _>(
        VulkanDescriptorType::UniformBuffer,
        1,
        VulkanShaderStageFlag::Vertex | VulkanShaderStageFlag::Fragment,
    )];
}
