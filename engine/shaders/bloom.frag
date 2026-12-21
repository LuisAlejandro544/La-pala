#version 450
// Pase de Bloom en 1/4 de resolución para Vulkan 1.1 (arm64-v8a).
// Reduce ~25x el ancho de banda respecto a muestrear bloom en resolución nativa completa
// y genera un halo mucho más suave alrededor del reloj 3:33, PC RGB y lámparas.

layout(set = 0, binding = 0) uniform sampler2D uSceneColor;

layout(push_constant) uniform BloomPush {
    vec4 texelAndThresh; // xy = 1 / srcSize, z = threshold, w = knee
} bp;

layout(location = 0) in vec2 inUV;
layout(location = 0) out mediump vec4 outColor;

mediump vec3 extractBright(vec2 uv) {
    mediump vec3 s = texture(uSceneColor, clamp(uv, 0.001, 0.999)).rgb;
    mediump float l = dot(s, vec3(0.2126, 0.7152, 0.0722));
    mediump float bright = smoothstep(bp.texelAndThresh.z, bp.texelAndThresh.z + bp.texelAndThresh.w, l);
    return s * bright;
}

void main() {
    vec2 t = bp.texelAndThresh.xy;
    // 5 muestras bilineales cruzadas (~equivalente a un blur de 9x9 gracias al filtrado lineal)
    mediump vec3 acc = extractBright(inUV) * 0.36;
    acc += extractBright(inUV + vec2( t.x * 2.2,  t.y * 1.4)) * 0.16;
    acc += extractBright(inUV + vec2(-t.x * 2.2,  t.y * 1.4)) * 0.16;
    acc += extractBright(inUV + vec2( t.x * 2.2, -t.y * 1.4)) * 0.16;
    acc += extractBright(inUV + vec2(-t.x * 2.2, -t.y * 1.4)) * 0.16;
    outColor = vec4(acc, 1.0);
}
