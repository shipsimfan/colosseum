use crate::render::Texture;
use alexandria::Id;

mod get;
mod new;

/// The collection of default textures used by materials
pub struct DefaultTextures {
    /// The default albedo texture (a single white pixel)
    albedo: Id<Texture>,
}
