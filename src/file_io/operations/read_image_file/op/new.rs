use crate::{
    Result,
    file_io::{ReadImageFile, ReadImageFileOp},
    single_value_channel,
};
use std::path::PathBuf;

impl ReadImageFileOp {
    /// Create a new [`ReadImageFileOp`] and its corresponding [`ReadImageFile`] handle
    pub fn new(path: PathBuf, notify: bool) -> Result<(ReadImageFileOp, ReadImageFile)> {
        let (result_sender, result_receiver) = single_value_channel(notify)?;

        Ok((
            ReadImageFileOp {
                result: result_sender,
                path,
            },
            ReadImageFile {
                result: result_receiver,
            },
        ))
    }
}
