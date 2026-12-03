use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice, LitMaterialDsl},
};

impl LitMaterialDsl {
    /// Create a new set of [`LitMaterialDsl`] resources
    pub(in crate::render::fixed_data::descriptor_set_layouts) fn new(
        descriptor_set_layouts: &mut DescriptorSetLayouts,
        device: &GraphicsDevice,
    ) -> Result<()> {
        descriptor_set_layouts.create::<LitMaterialDsl>("Lit Material", device)
    }
}
