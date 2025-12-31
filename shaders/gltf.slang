struct Material {
  float4 baseColourFactor;
  float3 emissiveColourFactor;
  uint baseColourTextureID;
  uint normalTextureID;
  uint metallicRoughnessTextureID;
  uint aoTextureID;
};

struct Vertex {
  float3 position;
  float3 normal;
  float2 uv;
};

struct Registers {
  float4x4 ndcFromWorld;
  Vertex *vertices;
  Ptr<Material> material;
};

struct VSOut {
  float4 positionInClip : SV_Position;
  float2 uv : TEXCOORD0;
}

[[vk::push_constant]]
ConstantBuffer<Registers, ScalarDataLayout> registers;

[[vk::binding(0, 0)]]
Sampler2D textures[];

static const uint NO_TEXTURE = 4294967295;

[shader("vertex")]
VSOut vs_main(uint vertexId: SV_VertexID) {
  // Pull that vertex
  Vertex vertex = registers.vertices[vertexId];

  VSOut OUT;
  OUT.positionInClip =
      mul(registers.ndcFromWorld, float4(vertex.position, 1.0));
  OUT.uv = vertex.uv;

  return OUT;
}

[shader("fragment")]
float4 fs_main(VSOut in) : SV_Target0 {
  Material material = *registers.material;
  float4 baseColour = material.baseColourFactor;

  if (material.baseColourTextureID != NO_TEXTURE) {
    baseColour *= textures[material.baseColourTextureID].SampleLevel(in.uv, 0);
  }

  return baseColour;
}
