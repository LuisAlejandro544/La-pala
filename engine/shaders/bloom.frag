#version 450
// Pase de Bloom gaussiano separable en 1/4 de resolución para Vulkan 1.1 (arm64-v8a).
// - Modo 0 (dir.z < 0.5): extrae luces altas y aplica desenfoque gaussiano horizontal.
// - Modo 1 (dir.z >= 0.5): aplica desenfoque gaussiano vertical sobre el buffer intermedio.
// Push constants: 32 bytes (<= 128 B garantizados).

layout(set = 0, binding = 0) uniform sampler2D uSource;

layout(push_constant) uniform BloomPush {
    vec4 texelAndThresh; // xy = 1 / srcSize, z = threshold, w = knee
    vec4 dirAndMode;     // xy = dirección (1,0) o (0,1), z = modo (0=extract+H, 1=V), w = unused
} bp;

layout(location = 0) in vec2 inUV;
layout(location = 0) out mediump vec4 outColor;

mediump vec3 sampleSrc(vec2 uv, bool extract) {
    mediump vec3 s = texture(uSource, clamp(uv, 0.001, 0.999)).rgb;
    if (!extract) {
        return s;
    }
    mediump float l = dot(s, vec3(0.2126, 0.7152, 0.0722));
    mediump float bright = smoothstep(
        bp.texelAndThresh.z,
        bp.texelAndThresh.z + bp.texelAndThresh.w,
        l
    );
    return s * bright;
}

void main() {
    bool extract = (bp.dirAndMode.z < 0.5);
    vec2 step = bp.texelAndThresh.xy * bp.dirAndMode.xy;

    // 5 lecturas bilineales simétricas equivalentes a un kernel gaussiano 9-tap ultra-suave
    mediump vec3 acc = sampleSrc(inUV, extract) * 0.227027;
    acc += sampleSrc(inUV + step * 1.384615, extract) * 0.316216;
    acc += sampleSrc(inUV - step * 1.384615, extract) * 0.316216;
    acc += sampleSrc(inUV + step * 3.230769, extract) * 0.070270;
    acc += sampleSrc(inUV - step * 3.230769, extract) * 0.070270;
    outColor = vec4(acc, 1.0);
}
