use crate::{
    Result,
    render::{UnlitMaterial, public_data::materials::UnlitMaterials},
};
use alexandria::Id;

impl UnlitMaterials {
    /// Remove an unlit material from the collection
    pub fn remove(&mut self, material: Id<UnlitMaterial>) -> Result<()> {
        if let Some(material) = self.materials.remove(material) {
            let (descriptor_sets, descriptor_pool_index) = material.unwrap();
            self.descriptor_sets
                .free(descriptor_pool_index, descriptor_sets)?;
        }

        Ok(())
    }
}
