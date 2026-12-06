use crate::render::{LitForwardMaterial, MAX_FRAMES_IN_FLIGHT};
use alexandria::gpu::VulkanDescriptorSet;

impl LitForwardMaterial {
    /// Unwrap the descriptor set and pool index associated with this material
    pub(in crate::render::public_data::materials::lit_forward) fn unwrap(
        self,
    ) -> ([VulkanDescriptorSet; MAX_FRAMES_IN_FLIGHT], usize) {
        (self.descriptor_sets, self.descriptor_pool_index)
    }
}
