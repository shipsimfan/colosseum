mod read_full_file;
mod read_image_file;
mod read_mesh_file;
mod write_full_file;

mod execute;
mod from;

pub use read_full_file::*;
pub use write_full_file::*;

pub(crate) use read_image_file::*;
pub(crate) use read_mesh_file::*;

/// Operations that the file I/O thread can perform
pub(in crate::file_io) enum FileIoOperation {
    /// Read the entire contents of a file into memory
    ReadFullFile(ReadFullFileOp),

    /// Write the entire contents of a file from memory, creating the file if it doesn't exist or
    /// overwriting it if it does
    WriteFullFile(WriteFullFileOp),

    /// Read a mesh file into memory
    ReadMeshFile(ReadMeshFileOp),

    /// Read an image file into memory
    ReadImageFile(ReadImageFileOp),
}
