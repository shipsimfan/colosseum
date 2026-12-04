use crate::{
    Result,
    render::{LitForwardMaterial, MaterialId, Materials, UnlitMaterial},
};
use alexandria::Id;

impl Materials {
    /// Remove a material from the collection
    pub fn remove_material<M: Into<MaterialId>>(&mut self, material: M) -> Result<()> {
        match material.into() {
            MaterialId::LitForward(id) => self.remove_lit_forward_material(id),
            MaterialId::Unlit(id) => self.remove_unlit_material(id),
        }
    }

    /// Remove a lit forward material from the collection
    pub fn remove_lit_forward_material(&mut self, material: Id<LitForwardMaterial>) -> Result<()> {
        self.lit_forward.remove(material)
    }

    /// Remove a lit forward material from the collection
    pub fn remove_unlit_material(&mut self, material: Id<UnlitMaterial>) -> Result<()> {
        self.unlit.remove(material)
    }
}
