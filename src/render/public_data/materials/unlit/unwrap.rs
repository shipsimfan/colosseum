use crate::render::UnlitMaterial;
use alexandria::gpu::VulkanDescriptorSet;

impl UnlitMaterial {
    /// Unwrap the descriptor set and pool index associated with this material
    pub(in crate::render::public_data::materials::unlit) fn unwrap(
        self,
    ) -> (VulkanDescriptorSet, usize) {
        (self.descriptor_set, self.descriptor_pool_index)
    }
}
