use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice, UnlitMaterialDsl},
};

impl UnlitMaterialDsl {
    /// Create a new set of [`UnlitMaterialDsl`] resources
    pub(in crate::render::fixed_data::descriptor_set_layouts) fn new(
        descriptor_set_layouts: &mut DescriptorSetLayouts,
        device: &GraphicsDevice,
    ) -> Result<()> {
        descriptor_set_layouts.create::<UnlitMaterialDsl>("Unlit Material", device)
    }
}
