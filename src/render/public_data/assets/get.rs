use crate::render::{Assets, Mesh, Texture};
use alexandria::Id;

impl Assets {
    /// Try to get a reference to a mesh by its ID
    pub fn try_get_mesh(&self, id: Id<Mesh>) -> Option<&Mesh> {
        self.meshes.get(id)
    }

    /// Get a reference to a mesh by its ID
    pub fn mesh(&self, id: Id<Mesh>) -> &Mesh {
        &self.meshes[id]
    }

    /// Try to get a reference to a texture by its ID
    pub fn try_get_texture(&self, id: Id<Texture>) -> Option<&Texture> {
        self.textures.get(id)
    }

    /// Get a reference to a texture by its ID
    pub fn texture(&self, id: Id<Texture>) -> &Texture {
        &self.textures[id]
    }
}
