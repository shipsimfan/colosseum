use crate::render::{DescriptorSetBinding, DescriptorSetLayoutInfo, GpuUiRectangle};
use alexandria::gpu::{VulkanDescriptorType, VulkanShaderStageFlag};

/// A marker for the UI rectangle descriptor set layout
pub(in crate::render) struct UiRectangleDsl;

impl DescriptorSetLayoutInfo for UiRectangleDsl {
    const NAME: &'static str = "UI Rectangle";

    const BINDINGS: &[DescriptorSetBinding] =
        &[DescriptorSetBinding::new_for::<GpuUiRectangle, _>(
            VulkanDescriptorType::StorageBuffer,
            1,
            VulkanShaderStageFlag::Vertex,
        )];
}
