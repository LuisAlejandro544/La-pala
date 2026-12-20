#version 450
// Vertex shader 2D para elementos SVG 2 y paneles generados desde Lua 5.5.1 (Vulkan 1.1)

layout(location = 0) in vec2 inPos; // coordenadas normalizadas [0..1]
layout(location = 1) in vec2 inUV;

layout(push_constant) uniform UIPush {
    vec4 rect; // x, y (centro), w, h en pantalla normalizada [0..1]
    vec4 tint;
} pc;

layout(location = 0) out vec2 outUV;
layout(location = 1) out vec4 outTint;

void main() {
    vec2 local = (inPos - vec2(0.5)) * pc.rect.zw + pc.rect.xy;
    vec2 ndc = local * 2.0 - vec2(1.0);
    gl_Position = vec4(ndc, 0.0, 1.0);
    outUV = inUV;
    outTint = pc.tint;
}
