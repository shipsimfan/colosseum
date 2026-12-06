use crate::{
    Result,
    render::{LitForwardMaterial, public_data::materials::LitForwardMaterials},
};
use alexandria::Id;

impl LitForwardMaterials {
    /// Remove a lit forward material from the collection
    pub fn remove(&mut self, material: Id<LitForwardMaterial>) -> Result<()> {
        if let Some(material) = self.materials.remove(material) {
            let (descriptor_sets, descriptor_pool_index) = material.unwrap();
            self.descriptor_sets
                .free(descriptor_pool_index, descriptor_sets)?;
        }

        Ok(())
    }
}
