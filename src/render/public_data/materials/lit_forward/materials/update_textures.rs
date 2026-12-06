use crate::render::{
    Assets, GraphicsDevice, Samplers, public_data::materials::LitForwardMaterials,
};

impl LitForwardMaterials {
    /// Updates the textures for the lit forward materials
    pub fn update_textures(
        &mut self,
        samplers: &Samplers,
        assets: &Assets,
        frame_index: usize,
        device: &GraphicsDevice,
    ) {
        for material in &mut self.materials {
            material.update_textures(samplers, assets, frame_index, device);
        }
    }
}
