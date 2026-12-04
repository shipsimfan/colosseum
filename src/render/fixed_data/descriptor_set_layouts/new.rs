use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice, fixed_data::descriptor_set_layouts::layouts},
};

impl DescriptorSetLayouts {
    /// Create a new set of [`DescriptorSetLayouts`]
    pub fn new(device: &GraphicsDevice) -> Result<DescriptorSetLayouts> {
        let mut layouts = DescriptorSetLayouts {
            layouts: Vec::new(),
        };

        layouts::create_all(&mut layouts, device)?;

        Ok(layouts)
    }
}
