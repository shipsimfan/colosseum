use crate::{
    Result,
    render::{DescriptorSetLayouts, GraphicsDevice},
};

mod camera;
mod lights;
mod materials;
mod post_process;
mod renderable;

pub(in crate::render) use camera::*;
pub(in crate::render) use lights::*;
pub(in crate::render) use materials::*;
pub(in crate::render) use post_process::*;
pub(in crate::render) use renderable::*;

/// Create all descriptor set layouts
pub(in crate::render::fixed_data::descriptor_set_layouts) fn create_all(
    layouts: &mut DescriptorSetLayouts,
    device: &GraphicsDevice,
) -> Result<()> {
    layouts.create::<PostProcessDsl>(device)?;
    layouts.create::<CameraDsl>(device)?;
    layouts.create::<RenderableDsl>(device)?;

    lights::create(layouts, device)?;
    materials::create(layouts, device)?;

    Ok(())
}
