use crate::{
    Result,
    render::{
        Assets, FrameIndex, RenderCommandBuffer,
        frame_graph::{FrameGraphResources, FrameGraphSubmissionSystem},
    },
};
use colosseum_core::new_error;
use colosseum_ecs::{IntoSystem, System, UnsafeWorldCell, World, WorldAccess};
use std::any::TypeId;

impl System for FrameGraphSubmissionSystem {
    fn initialize(&mut self, world: &mut World) {
        self.primary_command_buffer =
            world.get_or_reserve_permanent_resource_index::<RenderCommandBuffer>();
        self.frame_index = world.get_or_reserve_permanent_resource_index::<FrameIndex>();
        self.resources = world.get_or_reserve_permanent_resource_index::<FrameGraphResources>();
        self.assets_index = world.get_or_reserve_permanent_resource_index::<Assets>();

        for node in &mut self.nodes {
            node.initialize(world);
        }
    }

    fn access(&self) -> &WorldAccess {
        &self.access
    }

    fn register_archetype(&mut self, _: usize, _: &[TypeId]) {}

    fn run(&mut self, world: UnsafeWorldCell) -> Result<()> {
        let frame_index = unsafe {
            world
                .get()
                .get_resource_at_index::<FrameIndex>(self.frame_index)
                .clone()
        };
        let primary_command_buffer = unsafe {
            &mut world
                .get_mut()
                .get_resource_at_index_mut::<RenderCommandBuffer>(self.primary_command_buffer)
                [&frame_index]
        };
        let resources = unsafe {
            world
                .get_mut()
                .get_resource_at_index_mut::<FrameGraphResources>(self.resources)
        };
        let mut assets = unsafe {
            world
                .get_mut()
                .get_resource_at_index_mut::<Assets>(self.assets_index)
        };

        // Begin the command buffer
        primary_command_buffer
            .begin(None)
            .map_err(|error| new_error!("unable to begin render command buffer - {}", error))?;

        // Insert pipeline barriers for transferred textures
        let texture_semaphore = assets.insert_texture_barriers(primary_command_buffer);

        // Submit each node
        let mut barriers = self.barriers.as_slice();
        for node in &self.nodes {
            // Add debug label
            #[cfg(debug_assertions)]
            let mut debug_label =
                primary_command_buffer.cmd_begin_debug_utils_label(node.name(), node.color());
            #[cfg(debug_assertions)]
            let primary_command_buffer = &mut *debug_label;

            // Add pipeline barriers
            node.add_pipeline_barriers(primary_command_buffer, barriers, &resources, &frame_index);

            // Submit the secondary command buffer to the primary command buffer
            node.submit(world.clone(), primary_command_buffer, &frame_index);

            barriers = &barriers[node.pipeline_barriers()..];
        }

        // Insert a final pipeline barrier to prepare for present
        for barrier in barriers {
            primary_command_buffer.cmd_pipeline_barrier2(
                0,
                &[],
                &[],
                &[barrier.barrier(&resources, &frame_index)],
            );
        }

        // End and submit the command buffer
        primary_command_buffer
            .end()
            .map_err(|error| new_error!("unable to end render command buffer - {}", error))?;

        Ok(())
    }
}

impl IntoSystem<()> for FrameGraphSubmissionSystem {
    type System = Self;

    fn into_system(self) -> Self::System {
        self
    }
}
