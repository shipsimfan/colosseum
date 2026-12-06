use crate::render::{DefaultTextures, Texture};
use alexandria::Id;

impl DefaultTextures {
    /// Get the default albedo texture
    pub fn albedo(&self) -> Id<Texture> {
        self.albedo
    }
}
