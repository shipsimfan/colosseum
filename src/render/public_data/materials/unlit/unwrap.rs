use crate::render::{MAX_FRAMES_IN_FLIGHT, UnlitMaterial};
use alexandria::gpu::VulkanDescriptorSet;

impl UnlitMaterial {
    /// Unwrap the descriptor set and pool index associated with this material
    pub(in crate::render::public_data::materials::unlit) fn unwrap(
        self,
    ) -> ([VulkanDescriptorSet; MAX_FRAMES_IN_FLIGHT], usize) {
        (self.descriptor_sets, self.descriptor_pool_index)
    }
}
