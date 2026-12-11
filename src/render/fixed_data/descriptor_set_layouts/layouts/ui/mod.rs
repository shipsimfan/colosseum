use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice},
};

mod rectangle;

pub(in crate::render) use rectangle::*;

/// Create all UI descriptor set layouts
pub(in crate::render::fixed_data::descriptor_set_layouts) fn create(
    layouts: &mut DescriptorSetLayouts,
    device: &GraphicsDevice,
) -> Result<()> {
    layouts.create::<UiRectangleDsl>(device)
}
