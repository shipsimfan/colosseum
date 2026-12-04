use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the lit material descriptor set layout
pub(in crate::render) struct LitMaterialDsl;

impl DescriptorSetLayoutInfo for LitMaterialDsl {
    const NAME: &'static str = "Lit Material";

    const BINDINGS: &[DescriptorSetBinding] = &[DescriptorSetBinding::new(
        VulkanDescriptorType::CombinedImageSampler,
        1,
        VulkanShaderStageFlag::Fragment,
    )];
}
