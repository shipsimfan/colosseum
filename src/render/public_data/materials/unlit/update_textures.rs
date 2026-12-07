use crate::render::{Assets, GraphicsDevice, Samplers, UnlitMaterial};
use alexandria::gpu::{
    VulkanDescriptorImageInfo, VulkanDescriptorType, VulkanImageLayout, VulkanWriteDescriptorSet,
};

impl UnlitMaterial {
    /// Updates the textures for the unlit materials
    pub(in crate::render::public_data::materials::unlit) fn update_textures(
        &mut self,
        samplers: &Samplers,
        assets: &Assets,
        frame_index: usize,
        device: &GraphicsDevice,
    ) {
        if self.descriptor_set_textures[frame_index] != self.albedo {
            device.update_descriptor_sets(
                &[VulkanWriteDescriptorSet::new(
                    &self.descriptor_sets[frame_index],
                    0,
                    0,
                    VulkanDescriptorType::CombinedImageSampler,
                    &[VulkanDescriptorImageInfo::new(
                        samplers.linear_aniso(),
                        assets.texture(self.albedo).image_view(),
                        VulkanImageLayout::ShaderReadOnlyOptimal,
                    )],
                    &[],
                )],
                &[],
            );

            self.descriptor_set_textures[frame_index] = self.albedo;
        }
    }
}
