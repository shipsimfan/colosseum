use crate::{Result, SingleValueReceiver};
use mosaic::Image;

mod op;

mod is_complete;
mod result;

pub(in crate::file_io) use op::*;

/// The operation for reading an image file into memory
pub(crate) struct ReadImageFile {
    /// The location where the result of the read will be stored
    result: SingleValueReceiver<Result<Image>>,
}
