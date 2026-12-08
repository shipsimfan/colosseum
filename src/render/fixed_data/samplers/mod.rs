use alexandria::gpu::VulkanSampler;
use std::sync::Arc;

mod get;
mod new;

/// The fixed samplers used in the rendering pipeline
pub(in crate::render) struct Samplers {
    /// A nearest-neighbor sampler without anisotropic filtering
    nearest: VulkanSampler,

    /// A linear sampler with anisotropic filtering
    linear_aniso: VulkanSampler,

    /// A linear sampler without anisotropic filtering
    linear: Arc<VulkanSampler>,

    /// A percentage-closer filtering (PCF) sampler
    pcf: Arc<VulkanSampler>,
}
