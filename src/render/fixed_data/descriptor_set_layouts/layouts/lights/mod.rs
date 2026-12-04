use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice},
};

mod all;
mod directional;
mod point;
mod spot;

pub(in crate::render) use all::*;
pub(in crate::render) use directional::*;
pub(in crate::render) use point::*;
pub(in crate::render) use spot::*;

/// Create all light descriptor set layouts
pub(in crate::render::fixed_data::descriptor_set_layouts) fn create(
    layouts: &mut DescriptorSetLayouts,
    device: &GraphicsDevice,
) -> Result<()> {
    layouts.create::<LightsDsl>(device)?;
    layouts.create::<DirectionalLightDsl>(device)?;
    layouts.create::<PointLightDsl>(device)?;
    layouts.create::<SpotLightDsl>(device)?;

    Ok(())
}
