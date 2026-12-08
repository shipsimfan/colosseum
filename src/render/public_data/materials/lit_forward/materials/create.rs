use crate::{
    Result,
    render::{
        GraphicsDevice, LitForwardMaterial, LitForwardShader, Sampler, ShaderCode, Texture,
        public_data::materials::LitForwardMaterials,
    },
};
use alexandria::{
    Id,
    math::{Color3f, Linear},
};
use std::sync::Arc;

impl LitForwardMaterials {
    /// Create a new lit forward material
    pub fn create(
        &mut self,
        name: &str,
        color: Color3f<Linear>,
        specular_strength: f32,
        shininess: f32,
        shader: Arc<LitForwardShader>,
        albedo: Option<Id<Texture>>,
        albedo_sampler: Sampler,
        device: &GraphicsDevice,
    ) -> Result<Id<LitForwardMaterial>> {
        Ok(self.materials.insert(LitForwardMaterial::new(
            name,
            color,
            specular_strength,
            shininess,
            shader,
            albedo.unwrap_or(self.default_textures.albedo()),
            albedo_sampler,
            &mut self.descriptor_sets,
            device,
        )?))
    }

    /// Create a new lit forward shader
    pub fn create_shader<const N: usize>(
        &mut self,
        code: &ShaderCode<N>,
        device: &GraphicsDevice,
    ) -> Result<Arc<LitForwardShader>> {
        LitForwardShader::new(code, &self.pipeline_layout, device)
    }
}
