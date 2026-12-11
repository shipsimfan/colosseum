use crate::render::frame_graph::{FrameGraphNode, UiCompositeNode};
use alexandria::math::{Color3f, Srgb};
use colosseum_ecs::{IntoSystem, System};
use std::borrow::Cow;

impl FrameGraphNode for UiCompositeNode {
    fn name(&self) -> impl Into<Cow<'static, str>> {
        "UI Composite"
    }

    fn color(&self) -> impl Into<Color3f<Srgb>> {
        (0.45, 0.95, 0.95)
    }

    fn system(&self) -> impl 'static + System {
        UiCompositeNode::system.into_system()
    }
}
