use crate::render::{Assets, LoadingTexture};
use std::path::PathBuf;

impl Assets {
    /// Load a texture into the assets
    ///
    /// The texture cannot be used in rendering until the [`LoadingTexture`] has completed
    pub fn load_texture<P: Into<PathBuf>>(
        &self,
        path: P,
        generate_mipmaps: bool,
    ) -> LoadingTexture {
        let path = path.into();

        let name = match path.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => format!("unnamed_texture"),
        };

        let op = self.file_io.read_image_file(path);

        LoadingTexture::new_reading(op, name, generate_mipmaps)
    }
}
