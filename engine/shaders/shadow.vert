#version 450
// Vertex shader solo-profundidad para el Shadow Map de la linterna (Vulkan 1.1).
// Renderiza únicamente geometría opaca desde la perspectiva de la linterna.

layout(location = 0) in vec3 inPos;

layout(set = 0, binding = 0) uniform SceneLights {
    mat4 viewProj;
    mat4 lightViewProj;
    vec4 camPos;
    vec4 camDir;
    vec4 fogParams;
    vec4 renderFlags;
    vec4 shadowParams;
    vec4 lightPos[12];
    vec4 lightCol[12];
} uScene;

layout(push_constant) uniform ShadowPush {
    mat4 model;
} sp;

void main() {
    gl_Position = uScene.lightViewProj * sp.model * vec4(inPos, 1.0);
}
