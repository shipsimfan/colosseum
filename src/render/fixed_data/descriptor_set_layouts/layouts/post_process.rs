use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the post-process descriptor set layout
pub(in crate::render) struct PostProcessDsl;

impl DescriptorSetLayoutInfo for PostProcessDsl {
    const NAME: &'static str = "Post Process";

    const BINDINGS: &[DescriptorSetBinding] = &[DescriptorSetBinding::new(
        VulkanDescriptorType::CombinedImageSampler,
        1,
        VulkanShaderStageFlag::Fragment,
    )];
}
