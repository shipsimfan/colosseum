use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the unlit material descriptor set layout
pub(in crate::render) struct UnlitMaterialDsl;

impl DescriptorSetLayoutInfo for UnlitMaterialDsl {
    const NAME: &'static str = "Unlit Material";

    const BINDINGS: &[DescriptorSetBinding] = &[DescriptorSetBinding::new(
        VulkanDescriptorType::CombinedImageSampler,
        1,
        VulkanShaderStageFlag::Fragment,
    )];
}
