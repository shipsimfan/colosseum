use std::sync::Arc;

mod binding;
mod info;
mod layout;
mod layouts;

mod create;
mod get;
mod iter;
mod new;

pub(in crate::render) use binding::*;
pub(in crate::render) use info::*;
pub(in crate::render) use layout::*;
pub(in crate::render) use layouts::*;

/// A wrapper around a Vulkan descriptor set layout
pub(in crate::render) struct DescriptorSetLayouts {
    /// The descriptor set layouts that have been created
    layouts: Vec<Arc<DescriptorSetLayout>>,
}
