use crate::render::{
    DescriptorSetBinding, DescriptorSetLayoutInfo, GpuPointLight, GpuPointLightMatrix,
    GpuRenderable,
};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the point light shadow map descriptor set layout
pub(in crate::render) struct PointLightDsl;

impl DescriptorSetLayoutInfo for PointLightDsl {
    const NAME: &'static str = "Point Light";

    const BINDINGS: &[DescriptorSetBinding] = &[
        DescriptorSetBinding::new_for::<GpuPointLightMatrix, _>(
            VulkanDescriptorType::StorageBuffer,
            1,
            VulkanShaderStageFlag::Vertex,
        ),
        DescriptorSetBinding::new_for::<GpuRenderable, _>(
            VulkanDescriptorType::StorageBuffer,
            1,
            VulkanShaderStageFlag::Vertex,
        ),
        DescriptorSetBinding::new_for::<GpuPointLight, _>(
            VulkanDescriptorType::StorageBuffer,
            1,
            VulkanShaderStageFlag::Fragment,
        ),
    ];
}
