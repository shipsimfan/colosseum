use crate::{
    Result,
    render::{
        DescriptorSetLayouts, FullscreenQuadShader, GraphicsDevice, Pipeline, PostProcessDsl,
        Shader, frame_graph::UiCompositeNode,
    },
};
use alexandria::{
    gpu::{
        VulkanBlendFactor, VulkanBlendOp, VulkanColorComponentFlag, VulkanCullModeFlag,
        VulkanDynamicState, VulkanFormat, VulkanFrontFace, VulkanLogicOp,
        VulkanPipelineColorBlendAttachmentState, VulkanPipelineColorBlendStateCreateInfo,
        VulkanPipelineDynamicStateCreateInfo, VulkanPipelineInputAssemblyStateCreateInfo,
        VulkanPipelineMultisampleStateCreateInfo, VulkanPipelineRasterizationStateCreateInfo,
        VulkanPipelineShaderStageCreateInfo, VulkanPipelineVertexInputStateCreateInfo,
        VulkanPipelineViewportStateCreateInfo, VulkanPolygonMode, VulkanPrimitiveTopology,
        VulkanSampleCountFlag, VulkanShaderStageFlag, compile_shader,
    },
    math::{Color4f, Linear},
};
use colosseum_ecs::World;

compile_shader! {
    const FRAGMENT_SHADER = "ui-composite.slang",
    frag_main
}

impl UiCompositeNode {
    /// Create the resources required by the [`UiCompositeNode`]
    pub fn create_resources(world: &mut World, device: &GraphicsDevice) -> Result<()> {
        let shader = Shader::new(&FRAGMENT_SHADER, device)?;

        let fullscreen_quad = world.get_resource::<FullscreenQuadShader>();
        let descriptor_set_layouts = world.get_resource::<DescriptorSetLayouts>();
        let descriptor_set_layout = descriptor_set_layouts.get::<PostProcessDsl>();

        // Define the shader stages
        let shader_stages = [
            VulkanPipelineShaderStageCreateInfo::new(
                0,
                VulkanShaderStageFlag::Vertex,
                fullscreen_quad.get().module(),
                c"vert_main",
                None,
            ),
            VulkanPipelineShaderStageCreateInfo::new(
                0,
                VulkanShaderStageFlag::Fragment,
                shader.module(),
                FRAGMENT_SHADER.entry_points()[0],
                None,
            ),
        ];

        // Create the dynamic state (viewport)
        let dynamic_state = VulkanPipelineDynamicStateCreateInfo::new(&[
            VulkanDynamicState::Viewport,
            VulkanDynamicState::Scissor,
        ]);
        let viewport_state = VulkanPipelineViewportStateCreateInfo::new_dynamic(1, 1);

        // Setup the vertex input and input assembly states
        let vertex_input_state = VulkanPipelineVertexInputStateCreateInfo::new(&[], &[]);
        let input_assembly_state = VulkanPipelineInputAssemblyStateCreateInfo::new(
            VulkanPrimitiveTopology::TriangleFan,
            false,
        );

        // Create the rasterization state
        let rasterization_state = VulkanPipelineRasterizationStateCreateInfo::new(
            false,
            false,
            VulkanPolygonMode::Fill,
            VulkanCullModeFlag::Back,
            VulkanFrontFace::CounterClockwise,
            false,
            0.0,
            0.0,
            0.0,
            1.0,
        );

        // Create the multisample state
        let multisample_state = VulkanPipelineMultisampleStateCreateInfo::new(
            VulkanSampleCountFlag::_1,
            false,
            0.0,
            None,
            false,
            false,
        );

        // Create the color blend state
        let color_blend_attachment = [VulkanPipelineColorBlendAttachmentState::new(
            true,
            VulkanBlendFactor::SrcAlpha,
            VulkanBlendFactor::OneMinusSrcAlpha,
            VulkanBlendOp::Add,
            VulkanBlendFactor::One,
            VulkanBlendFactor::Zero,
            VulkanBlendOp::Add,
            VulkanColorComponentFlag::R
                | VulkanColorComponentFlag::G
                | VulkanColorComponentFlag::B
                | VulkanColorComponentFlag::A,
        )];
        let color_blend_state = VulkanPipelineColorBlendStateCreateInfo::new(
            0,
            false,
            VulkanLogicOp::Copy,
            &color_blend_attachment,
            Color4f::<Linear>::CLEAR,
        );

        let pipeline = Pipeline::<UiCompositeNode>::new(
            "UI Composite Pipeline",
            &[descriptor_set_layout.handle()],
            &[],
            &[device.swapchain_format()],
            VulkanFormat::Undefined,
            &shader_stages,
            &vertex_input_state,
            &input_assembly_state,
            &viewport_state,
            &rasterization_state,
            &multisample_state,
            None,
            &color_blend_state,
            &dynamic_state,
            device,
        )?;

        world.insert_permanent_resource(pipeline);

        Ok(())
    }
}
