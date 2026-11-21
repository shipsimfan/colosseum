use crate::{ReadImageFile, Result};
use mosaic::Image;

impl ReadImageFile {
    /// Get the result of the read operation
    ///
    /// # Panics
    /// Panics if the read operation has not completed yet. Use [`ReadTextureFile::is_complete`] to
    /// check if the operation has completed before calling this method
    pub fn result(self) -> Result<Image> {
        self.result.take()
    }
}
