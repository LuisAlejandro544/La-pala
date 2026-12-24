#version 450
// Vertex shader de pantalla completa para el pase final de post-procesado hacia el swapchain.
// Aplica pre-rotación nativa (`preRot.xy = cos, sin`) para alinear con `current_transform` en Android
// sin obligar al compositor del sistema a rotar el frame completo (ahorro de ancho de banda TBDR).
// Comparte el layout push constant de 64 bytes con post.frag (<= 128 B garantizados por Vulkan 1.1).

layout(push_constant) uniform PostPush {
    vec4 params0;    // x = timeSec, y = scareFlash, z = qualityLevel (0..4), w = aspect
    vec4 flags;      // x = vhs, y = bloom, z = nightVision, w = cinematic
    vec4 screenSize; // x = 1/w, y = 1/h, z = w, w = h
    vec4 preRot;     // x = cos(angle), y = sin(angle), z = unused, w = unused
} pp;

layout(location = 0) out vec2 outUV;

void main() {
    vec2 pos[3] = vec2[](
        vec2(-1.0, -1.0),
        vec2( 3.0, -1.0),
        vec2(-1.0,  3.0)
    );
    vec2 p = pos[gl_VertexIndex];
    outUV = p * 0.5 + 0.5;
    float c = pp.preRot.x;
    float s = pp.preRot.y;
    vec2 rp = vec2(p.x * c - p.y * s, p.x * s + p.y * c);
    gl_Position = vec4(rp, 0.0, 1.0);
}
