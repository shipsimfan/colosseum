use crate::{
    Result,
    render::{Assets, LoadingTexture},
};
use mosaic::Image;

impl Assets {
    /// Create a new texture
    ///
    /// The texture cannot be used in rendering until the [`LoadingTexture`] has completed
    pub fn create_texture(&mut self, name: &str, image: Image) -> Result<LoadingTexture> {
        todo!()
    }
}
