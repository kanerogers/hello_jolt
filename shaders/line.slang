struct Vertex {
  float4 position;
  float4 colour;
};

struct Registers {
  float4x4 ndcFromWorld;
  Vertex *vertices;
};

struct VSOut {
  float4 positionInClip : SV_Position;
  float4 colour;
}

[[vk::push_constant]]
ConstantBuffer<Registers, ScalarDataLayout> registers;

[shader("vertex")]
VSOut vs_main(uint vertexId: SV_VertexID) {
  // Pull that vertex
  Vertex vertex = registers.vertices[vertexId];

  // Spit out some stuff
  VSOut OUT;
  OUT.positionInClip = mul(registers.ndcFromWorld, vertex.position);
  OUT.colour = vertex.colour;

  return OUT;
}

[shader("fragment")]
float4 fs_main(VSOut in) : SV_Target0 { return in.colour; }
