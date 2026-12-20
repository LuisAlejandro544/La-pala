#version 450
// Vertex shader PBR para mallas 3D (.glb) — objetivo estricto Vulkan 1.1

layout(location = 0) in vec3 inPos;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec2 inUV;

layout(push_constant) uniform ObjectPush {
    mat4 mvp;
    mat4 model;
    vec4 baseColor;
    vec4 params; // x = metallic, y = roughness, z = emissiveStrength, w = unused
} pc;

layout(location = 0) out vec3 outWorldPos;
layout(location = 1) out vec3 outNormal;
layout(location = 2) out vec2 outUV;

void main() {
    vec4 wp = pc.model * vec4(inPos, 1.0);
    outWorldPos = wp.xyz;
    outNormal = normalize(mat3(pc.model) * inNormal);
    outUV = inUV;
    gl_Position = pc.mvp * vec4(inPos, 1.0);
}
