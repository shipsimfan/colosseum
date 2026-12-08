use crate::{
    Result,
    render::{
        LitForwardMaterial, LitForwardShader, Materials, Sampler, ShaderCode, Texture,
        UnlitMaterial, UnlitShader,
    },
};
use alexandria::{
    Id,
    math::{Color3f, Srgb},
};
use std::sync::Arc;

impl Materials {
    /// Create a new unlit material
    pub fn create_unlit<C: Into<Color3f<Srgb>>>(
        &mut self,
        name: &str,
        color: C,
        shader: Option<Arc<UnlitShader>>,
        albedo: Option<Id<Texture>>,
    ) -> Result<Id<UnlitMaterial>> {
        self.unlit.create(
            name,
            color.into().into_linear(),
            shader.unwrap_or_else(|| self.default_unlit_shader().clone()),
            albedo,
            &self.device,
        )
    }

    /// Create a new unlit shader
    pub fn create_unlit_shader<const N: usize>(
        &mut self,
        code: &ShaderCode<N>,
    ) -> Result<Arc<UnlitShader>> {
        self.unlit.create_shader(code, &self.device)
    }

    /// Create a new lit forward material
    pub fn create_lit_forward<C: Into<Color3f<Srgb>>>(
        &mut self,
        name: &str,
        color: C,
        specular_strength: f32,
        shininess: f32,
        shader: Option<Arc<LitForwardShader>>,
        albedo: Option<Id<Texture>>,
        albedo_sampler: Sampler,
    ) -> Result<Id<LitForwardMaterial>> {
        self.lit_forward.create(
            name,
            color.into().into_linear(),
            specular_strength,
            shininess,
            shader.unwrap_or_else(|| self.default_lit_forward_shader().clone()),
            albedo,
            albedo_sampler,
            &self.device,
        )
    }

    /// Create a new lit forward shader
    pub fn create_lit_forward_shader<const N: usize>(
        &mut self,
        code: &ShaderCode<N>,
    ) -> Result<Arc<LitForwardShader>> {
        self.lit_forward.create_shader(code, &self.device)
    }
}
