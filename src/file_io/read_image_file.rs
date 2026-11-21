use crate::{FileIo, ReadImageFile, file_io::ReadImageFileOp};
use std::path::PathBuf;

impl FileIo {
    /// Read an image file asynchronously
    pub(crate) fn read_image_file(&self, path: PathBuf) -> ReadImageFile {
        let (operation, handle) = ReadImageFileOp::new(path, false).unwrap();
        self.sender.send(Some(operation.into())).ok();
        handle
    }
}
