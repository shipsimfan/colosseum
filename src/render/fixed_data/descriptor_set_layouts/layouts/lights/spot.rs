use crate::render::{
    DescriptorSetBinding, DescriptorSetLayoutInfo, GpuRenderable, GpuSpotLightMatrix,
};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the spot light shadow map descriptor set layout
pub(in crate::render) struct SpotLightDsl;

impl DescriptorSetLayoutInfo for SpotLightDsl {
    const NAME: &'static str = "Spot Light";

    const BINDINGS: &[DescriptorSetBinding] = &[
        DescriptorSetBinding::new_for::<GpuSpotLightMatrix, _>(
            VulkanDescriptorType::StorageBuffer,
            1,
            VulkanShaderStageFlag::Vertex,
        ),
        DescriptorSetBinding::new_for::<GpuRenderable, _>(
            VulkanDescriptorType::StorageBuffer,
            1,
            VulkanShaderStageFlag::Vertex,
        ),
    ];
}
