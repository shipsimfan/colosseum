use crate::ReadImageFile;

impl ReadImageFile {
    /// Has the read completed?
    pub fn is_complete(&self) -> bool {
        self.result.is_available()
    }
}
