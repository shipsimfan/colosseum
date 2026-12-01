use crate::render::frame_graph::{
    FrameGraphPipelineBarrier, FrameGraphSubmissionSystem, SubmissionNode,
};
use colosseum_ecs::WorldAccess;

impl FrameGraphSubmissionSystem {
    /// Create a new instance of the [`FrameGraphSubmissionSystem`]
    pub fn new(
        nodes: Vec<SubmissionNode>,
        barriers: Vec<FrameGraphPipelineBarrier>,
    ) -> FrameGraphSubmissionSystem {
        FrameGraphSubmissionSystem {
            nodes,
            barriers,
            primary_command_buffer: 0,
            frame_index: 0,
            resources: 0,
            assets: 0,
            render_queue: 0,
            copy_complete_semaphore: 0,
            acquire_image_semaphore: 0,
            render_complete_semaphore: 0,
            draw_fence: 0,
            access: WorldAccess::Exclusive,
        }
    }
}
