use crate::render::{Assets, FrameIndex, Materials, Samplers};
use colosseum_ecs::{Res, ResMut};

impl Materials {
    /// The system to update the bound textures in material descriptor sets
    pub(in crate::render) fn update_textures(
        mut self: ResMut<Materials>,
        samplers: Res<Samplers>,
        assets: Res<Assets>,
        frame_index: Res<FrameIndex>,
    ) {
        let frame_index = **frame_index;
        let this = self.as_mut();

        this.unlit
            .update_textures(&samplers, &assets, frame_index, &this.device);
        this.lit_forward
            .update_textures(&samplers, &assets, frame_index, &this.device);
    }
}
