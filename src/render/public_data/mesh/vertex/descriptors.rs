use crate::render::Vertex;
use alexandria::gpu::{
    VulkanFormat, VulkanVertexInputAttributeDescription, VulkanVertexInputBindingDescription,
    VulkanVertexInputRate,
};

impl Vertex {
    /// The binding descriptors for this vertex
    pub(in crate::render) const BINDING_DESCRIPTORS: [VulkanVertexInputBindingDescription; 1] =
        [VulkanVertexInputBindingDescription::new(
            0,
            std::mem::size_of::<Vertex>() as u32,
            VulkanVertexInputRate::Vertex,
        )];

    /// The attribute descriptors for only the position of this vertex is needed
    pub(in crate::render) const POSITION_ONLY_ATTRIBUTE_DESCRIPTORS:
        [VulkanVertexInputAttributeDescription; 1] = [VulkanVertexInputAttributeDescription::new(
        0,
        0,
        VulkanFormat::R32G32B32Sfloat,
        std::mem::offset_of!(Vertex, position) as u32,
    )];

    /// The attribute descriptors for this vertex when used in unlit shaders
    pub(in crate::render) const UNLIT_ATTRIBUTE_DESCRIPTORS:
        [VulkanVertexInputAttributeDescription; 3] = [
        VulkanVertexInputAttributeDescription::new(
            0,
            0,
            VulkanFormat::R32G32B32Sfloat,
            std::mem::offset_of!(Vertex, position) as u32,
        ),
        VulkanVertexInputAttributeDescription::new(
            1,
            0,
            VulkanFormat::R8G8B8Unorm,
            std::mem::offset_of!(Vertex, color) as u32,
        ),
        VulkanVertexInputAttributeDescription::new(
            2,
            0,
            VulkanFormat::R32G32Sfloat,
            std::mem::offset_of!(Vertex, uv) as u32,
        ),
    ];

    /// The attribute descriptors for this vertex when used in lit shaders
    pub(in crate::render) const LIT_ATTRIBUTE_DESCRIPTORS: [VulkanVertexInputAttributeDescription;
        4] = [
        VulkanVertexInputAttributeDescription::new(
            0,
            0,
            VulkanFormat::R32G32B32Sfloat,
            std::mem::offset_of!(Vertex, position) as u32,
        ),
        VulkanVertexInputAttributeDescription::new(
            1,
            0,
            VulkanFormat::R8G8B8Unorm,
            std::mem::offset_of!(Vertex, color) as u32,
        ),
        VulkanVertexInputAttributeDescription::new(
            2,
            0,
            VulkanFormat::R32G32Sfloat,
            std::mem::offset_of!(Vertex, uv) as u32,
        ),
        VulkanVertexInputAttributeDescription::new(
            3,
            0,
            VulkanFormat::R32G32B32Sfloat,
            std::mem::offset_of!(Vertex, normal) as u32,
        ),
    ];
}
