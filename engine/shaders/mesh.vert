#version 450
// Vertex shader 3D para mallas .glb (casa de 2 pisos, puertas, caja y pala).
// Objetivo estricto Vulkan 1.1 — push constants en 96 bytes (<= 128 B garantizados).

layout(location = 0) in vec3 inPos;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec2 inUV;

layout(set = 0, binding = 0) uniform SceneLights {
    mat4 viewProj;
    vec4 camPos;
    vec4 camDir;
    vec4 fogParams;    // rgb = color de niebla nocturna, a = densidad
    vec4 renderFlags;  // x = maxLights, y = qualityLevel (0..4), z = timeSec, w = flashlightOn
    vec4 lightPos[12]; // xyz = posición, w = tipo (2.0 = linterna direccional, 1.0 = puntual)
    vec4 lightCol[12]; // rgb = color, a = intensidad
} uScene;

layout(push_constant) uniform ObjectPush {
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
    gl_Position = uScene.viewProj * wp;
}
