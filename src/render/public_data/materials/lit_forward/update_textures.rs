use crate::render::{
    Assets, GraphicsDevice, LitForwardMaterial, Samplers,
    public_data::materials::lit_forward::LitForwardTextureState,
};
use alexandria::gpu::{
    VulkanDescriptorImageInfo, VulkanDescriptorType, VulkanImageLayout, VulkanWriteDescriptorSet,
};

impl LitForwardMaterial {
    /// Updates the textures for the lit forward materials
    pub(in crate::render::public_data::materials::lit_forward) fn update_textures(
        &mut self,
        samplers: &Samplers,
        assets: &Assets,
        frame_index: usize,
        device: &GraphicsDevice,
    ) {
        let texture_state = LitForwardTextureState {
            albedo: self.albedo,
            albedo_sampler: self.albedo_sampler,
        };

        if self.descriptor_set_textures[frame_index] != texture_state {
            device.update_descriptor_sets(
                &[VulkanWriteDescriptorSet::new(
                    &self.descriptor_sets[frame_index],
                    0,
                    0,
                    VulkanDescriptorType::CombinedImageSampler,
                    &[VulkanDescriptorImageInfo::new(
                        self.albedo_sampler.vulkan_sampler(samplers),
                        assets.texture(self.albedo).image_view(),
                        VulkanImageLayout::ShaderReadOnlyOptimal,
                    )],
                    &[],
                )],
                &[],
            );

            self.descriptor_set_textures[frame_index] = texture_state;
        }
    }
}
