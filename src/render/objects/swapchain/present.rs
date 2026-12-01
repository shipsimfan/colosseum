use crate::{
    Result,
    render::{FrameIndex, RenderCompleteSemaphore, RenderQueue, Swapchain},
};
use colosseum_core::new_error;
use colosseum_ecs::{Res, ResMut};

impl Swapchain {
    /// Present the currently acquired swapchain image
    pub fn present(
        self: ResMut<Self>,
        frame_index: Res<FrameIndex>,
        render_complete_semaphore: Res<RenderCompleteSemaphore>,
        mut render_queue: ResMut<RenderQueue>,
    ) -> Result<()> {
        // Submit the present
        render_queue
            .present(
                Some(&render_complete_semaphore[&frame_index]),
                &self.swapchain,
                self.image_index as _,
            )
            .map_err(|error| new_error!("unable to queue a swapchain present - {}", error))
    }
}
