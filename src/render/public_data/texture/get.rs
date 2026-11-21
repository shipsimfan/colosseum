use crate::render::{GpuAllocatedMemory, Texture};

impl Texture {
    /// Get the device memory containing the image
    pub(in crate::render) fn memory(self) -> GpuAllocatedMemory {
        self.memory
    }
}
