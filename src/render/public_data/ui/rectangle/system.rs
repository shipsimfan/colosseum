use crate::{
    Window,
    render::{FrameIndex, GpuUiRectangle, HostDataBuffer, UiElement, UiRectangle},
};
use colosseum_ecs::{Query, Res, ResMut};

impl UiRectangle {
    /// The system to calculate the layout for [`UiRectangle`]s and copy them to the GPU
    pub(in crate::render) fn system(
        frame_index: Res<FrameIndex>,
        mut buffer: ResMut<HostDataBuffer<GpuUiRectangle>>,
        rectangles: Query<(&UiElement, &UiRectangle)>,
        window: Res<Window>,
    ) {
    }
}
