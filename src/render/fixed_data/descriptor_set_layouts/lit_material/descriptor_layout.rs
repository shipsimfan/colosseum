use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo, LitMaterialDsl};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

impl DescriptorSetLayoutInfo for LitMaterialDsl {
    const BINDINGS: &[DescriptorSetBinding] = &[DescriptorSetBinding::new(
        VulkanDescriptorType::CombinedImageSampler,
        1,
        VulkanShaderStageFlag::Fragment,
    )];
}
