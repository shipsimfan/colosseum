use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice},
};

mod lit;
mod unlit;

pub(in crate::render) use lit::*;
pub(in crate::render) use unlit::*;

/// Create all material descriptor set layouts
pub(in crate::render::fixed_data::descriptor_set_layouts) fn create(
    layouts: &mut DescriptorSetLayouts,
    device: &GraphicsDevice,
) -> Result<()> {
    layouts.create::<UnlitMaterialDsl>(device)?;
    layouts.create::<LitMaterialDsl>(device)?;

    Ok(())
}
