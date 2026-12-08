use crate::render::Samplers;
use alexandria::gpu::VulkanSampler;

/// The types of samplers available for materials
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sampler {
    /// A nearest-neighbor sampler without anisotropic filtering
    Nearest,

    /// A linear sampler with anisotropic filtering
    #[default]
    Linear,
}

impl Sampler {
    /// Returns the Vulkan sampler associated with this sampler type
    pub(in crate::render::public_data::materials) fn vulkan_sampler<'a>(
        &self,
        samplers: &'a Samplers,
    ) -> &'a VulkanSampler {
        match self {
            Sampler::Nearest => samplers.nearest(),
            Sampler::Linear => samplers.linear_aniso(),
        }
    }
}
