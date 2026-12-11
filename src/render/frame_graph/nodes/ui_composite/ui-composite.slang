struct VertexOutput {
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
};

[[vk::binding(0, 0)]]
Sampler2D input;

[shader("fragment")]
float4 frag_main(VertexOutput vertex) : SV_Target {
    return input.Sample(vertex.uv);
}