use crate::render::Samplers;
use alexandria::gpu::VulkanSampler;
use std::sync::Arc;

impl Samplers {
    /// Get the nearest-neighbor sampler without anisotropic filtering
    pub fn nearest(&self) -> &VulkanSampler {
        &self.nearest
    }

    /// Get the linear sampler with anisotropic filtering
    pub fn linear_aniso(&self) -> &VulkanSampler {
        &self.linear_aniso
    }

    /// Get the linear sampler without anisotropic filtering
    pub fn linear(&self) -> &Arc<VulkanSampler> {
        &self.linear
    }

    /// Get the percentage-closer filtering (PCF) sampler
    pub fn pcf(&self) -> &Arc<VulkanSampler> {
        &self.pcf
    }
}
