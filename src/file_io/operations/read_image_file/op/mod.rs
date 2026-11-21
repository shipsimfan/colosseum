use crate::{Result, SingleValueSender};
use mosaic::Image;
use std::path::PathBuf;

mod execute;
mod new;

/// Reading an image file into memory
pub(in crate::file_io) struct ReadImageFileOp {
    /// The path of the file to read
    path: PathBuf,

    /// The place to store the result of the read
    result: SingleValueSender<Result<Image>>,
}
