use crate::{
    Result,
    render::{GraphicsDevice, transfer::StagingBuffer},
};
use std::{ffi::CString, sync::Arc};

impl StagingBuffer {
    /// Create a new [`StagingBuffer`] with the specified capacity
    pub fn new(
        name: &str,
        initial_capacity: usize,
        device: &Arc<GraphicsDevice>,
    ) -> Result<StagingBuffer> {
        let memory_name = format!("{} Memory", name);
        let buffer_name = CString::new(name).unwrap();

        let (buffer, memory) =
            StagingBuffer::allocate(&buffer_name, &memory_name, &device, initial_capacity)?;

        Ok(StagingBuffer {
            buffer_name,
            memory_name,
            buffer,
            memory,
            device: device.clone(),
        })
    }
}
