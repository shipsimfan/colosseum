use crate::{
    Window,
    render::{UI_SIZE, public_data::ui::layout_engine::LayoutEngine},
};
use colosseum_ecs::{Res, ResMut};

impl LayoutEngine {
    /// The system to update the layout engine
    pub fn system(mut self: ResMut<Self>, window: Res<Window>) {
        let window_size = window.size();

        let x_scale = window_size.x as f32 / UI_SIZE.x as f32;
        let y_scale = window_size.y as f32 / UI_SIZE.y as f32;
    }
}
