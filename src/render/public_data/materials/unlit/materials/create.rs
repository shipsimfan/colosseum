use crate::{
    Result,
    render::{
        GraphicsDevice, ShaderCode, Texture, UnlitMaterial, UnlitShader,
        public_data::materials::UnlitMaterials,
    },
};
use alexandria::{
    Id,
    math::{Color3f, Linear},
};
use std::sync::Arc;

impl UnlitMaterials {
    /// Create a new unlit material
    pub fn create(
        &mut self,
        name: &str,
        color: Color3f<Linear>,
        shader: Arc<UnlitShader>,
        albedo: Option<Id<Texture>>,
        device: &GraphicsDevice,
    ) -> Result<Id<UnlitMaterial>> {
        Ok(self.materials.insert(UnlitMaterial::new(
            name,
            color,
            shader,
            albedo.unwrap_or(self.default_textures.albedo()),
            &mut self.descriptor_sets,
            device,
        )?))
    }

    /// Create a new unlit shader
    pub fn create_shader<const N: usize>(
        &mut self,
        code: &ShaderCode<N>,
        device: &GraphicsDevice,
    ) -> Result<Arc<UnlitShader>> {
        UnlitShader::new(code, &self.pipeline_layout, device)
    }
}
