#version 450
// Vertex shader 2D para elementos SVG 2 y paneles generados desde Lua 5.5.1 (Vulkan 1.1).
// Incluye pre-rotación nativa (`preRot.xy = cos, sin`) para alinear con `current_transform` en Android.
// Push constants: 48 bytes (<= 128 B garantizados por Vulkan 1.1).

layout(location = 0) in vec2 inPos; // coordenadas normalizadas [0..1]
layout(location = 1) in vec2 inUV;

layout(push_constant) uniform UIPush {
    vec4 rect;   // x, y (centro), w, h en pantalla normalizada [0..1]
    vec4 tint;
    vec4 preRot; // x = cos(angle), y = sin(angle), z = unused, w = unused
} pc;

layout(location = 0) out vec2 outUV;
layout(location = 1) out vec4 outTint;

void main() {
    vec2 local = (inPos - vec2(0.5)) * pc.rect.zw + pc.rect.xy;
    vec2 ndc = local * 2.0 - vec2(1.0);
    float c = pc.preRot.x;
    float s = pc.preRot.y;
    vec2 rndc = vec2(ndc.x * c - ndc.y * s, ndc.x * s + ndc.y * c);
    gl_Position = vec4(rndc, 0.0, 1.0);
    outUV = inUV;
    outTint = pc.tint;
}
