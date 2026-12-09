use crate::{
    Result,
    render::{
        AcquireImageSemaphore, Assets, CopyCompleteSemaphore, DrawFence, FrameIndex,
        RenderCommandBuffer, RenderCompleteSemaphore, RenderQueue,
        frame_graph::{FrameGraphResources, FrameGraphSubmissionSystem},
    },
};
use alexandria::gpu::{
    VulkanCommandBufferSubmitInfo, VulkanPipelineStageFlag, VulkanSemaphoreSubmitInfo,
    VulkanSubmitInfo,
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
        self.assets = world.get_or_reserve_permanent_resource_index::<Assets>();
        self.render_queue = world.get_or_reserve_permanent_resource_index::<RenderQueue>();
        self.copy_complete_semaphore =
            world.get_or_reserve_permanent_resource_index::<CopyCompleteSemaphore>();
        self.acquire_image_semaphore =
            world.get_or_reserve_permanent_resource_index::<AcquireImageSemaphore>();
        self.render_complete_semaphore =
            world.get_or_reserve_permanent_resource_index::<RenderCompleteSemaphore>();
        self.draw_fence = world.get_or_reserve_permanent_resource_index::<DrawFence>();

        for node in &mut self.nodes {
            node.initialize(world);
        }
    }

    fn access(&self) -> &WorldAccess {
        &self.access
    }

    fn register_archetype(&mut self, _: usize, _: &[TypeId]) {}

    fn run(&mut self, world: UnsafeWorldCell) -> Result<()> {
        // Get resources from the world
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
                .get_resource_at_index_mut::<Assets>(self.assets)
        };
        let mut render_queue = unsafe {
            world
                .get_mut()
                .get_resource_at_index_mut::<RenderQueue>(self.render_queue)
        };
        let copy_complete_semaphore = unsafe {
            world
                .get()
                .get_resource_at_index::<CopyCompleteSemaphore>(self.copy_complete_semaphore)
        };
        let acquire_image_semaphore = unsafe {
            world
                .get()
                .get_resource_at_index::<AcquireImageSemaphore>(self.acquire_image_semaphore)
        };
        let render_complete_semaphore = unsafe {
            world
                .get()
                .get_resource_at_index::<RenderCompleteSemaphore>(self.render_complete_semaphore)
        };
        let mut draw_fence = unsafe {
            world
                .get_mut()
                .get_resource_at_index_mut::<DrawFence>(self.draw_fence)
        };

        // Begin the command buffer
        primary_command_buffer
            .begin(None)
            .map_err(|error| new_error!("unable to begin render command buffer - {}", error))?;

        // Insert pipeline barriers for transferred textures
        let [texture_semaphore, mip_map_semaphore] =
            assets.insert_texture_barriers(primary_command_buffer);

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

        // End the command buffer
        primary_command_buffer
            .end()
            .map_err(|error| new_error!("unable to end render command buffer - {}", error))?;

        // Submit the command buffer
        let (copy_complete_semaphore, copy_timeline_value) = &copy_complete_semaphore[&frame_index];

        let acquire_image_semaphore = VulkanSemaphoreSubmitInfo::new(
            &acquire_image_semaphore[&frame_index],
            0,
            VulkanPipelineStageFlag::ColorAttachmentOutput,
            0,
            None,
        );

        let copy_complete_semaphore = VulkanSemaphoreSubmitInfo::new(
            copy_complete_semaphore,
            *copy_timeline_value,
            VulkanPipelineStageFlag::VertexShader,
            0,
            None,
        );

        let texture_semaphore = texture_semaphore.map(|(texture_semaphore, texture_value)| {
            VulkanSemaphoreSubmitInfo::new(
                texture_semaphore,
                texture_value,
                VulkanPipelineStageFlag::FragmentShader,
                0,
                None,
            )
        });

        let mip_map_semaphore = mip_map_semaphore.map(|(mip_map_semaphore, mip_map_value)| {
            VulkanSemaphoreSubmitInfo::new(
                mip_map_semaphore,
                mip_map_value,
                VulkanPipelineStageFlag::FragmentShader,
                0,
                None,
            )
        });

        let wait_semaphores = match (texture_semaphore, mip_map_semaphore) {
            (Some(texture_semaphore), Some(mip_map_semaphore)) => WaitSemaphores::Four([
                acquire_image_semaphore,
                copy_complete_semaphore,
                texture_semaphore,
                mip_map_semaphore,
            ]),
            (None, Some(mip_map_semaphore)) => WaitSemaphores::Three([
                acquire_image_semaphore,
                copy_complete_semaphore,
                mip_map_semaphore,
            ]),
            (Some(texture_semaphore), None) => WaitSemaphores::Three([
                acquire_image_semaphore,
                copy_complete_semaphore,
                texture_semaphore,
            ]),
            (None, None) => WaitSemaphores::Two([acquire_image_semaphore, copy_complete_semaphore]),
        };

        render_queue
            .submit(
                &[VulkanSubmitInfo::new(
                    0,
                    match &wait_semaphores {
                        WaitSemaphores::Two(semaphores) => semaphores,
                        WaitSemaphores::Three(semaphores) => semaphores,
                        WaitSemaphores::Four(semaphores) => semaphores,
                    },
                    &[VulkanCommandBufferSubmitInfo::new(
                        primary_command_buffer,
                        0,
                    )],
                    &[VulkanSemaphoreSubmitInfo::new(
                        &render_complete_semaphore[&frame_index],
                        0,
                        VulkanPipelineStageFlag::ColorAttachmentOutput,
                        0,
                        None,
                    )],
                )],
                Some(&mut draw_fence.get_mut(&frame_index)),
            )
            .map_err(|error| {
                new_error!(
                    "unable to submit render command buffer to queue - {}",
                    error
                )
            })?;

        Ok(())
    }
}

impl IntoSystem<()> for FrameGraphSubmissionSystem {
    type System = Self;

    fn into_system(self) -> Self::System {
        self
    }
}

enum WaitSemaphores<'a> {
    Two([VulkanSemaphoreSubmitInfo<'a>; 2]),
    Three([VulkanSemaphoreSubmitInfo<'a>; 3]),
    Four([VulkanSemaphoreSubmitInfo<'a>; 4]),
}
