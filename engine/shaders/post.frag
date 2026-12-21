#version 450
// Pase final de post-procesado optimizado para Vulkan 1.1 (arm64-v8a).
// - Bloom leído desde textura prefiltrada en 1/4 de resolución (1 sola lectura en vez de 8).
// - Filtro predeterminado "Terror 3:33" FIJO (siempre activo, no se puede apagar).
// - Filtros extra opcionales: VHS/estática, Bloom, Visión nocturna y Contraste cine/nitidez.
// Push constants: 48 bytes (<= 128 B garantizados por Vulkan 1.1).

layout(set = 0, binding = 0) uniform sampler2D uSceneColor;
layout(set = 1, binding = 0) uniform sampler2D uBloomColor;

layout(push_constant) uniform PostPush {
    vec4 params0;    // x = timeSec, y = scareFlash, z = qualityLevel (0..4), w = aspect
    vec4 flags;      // x = vhs, y = bloom, z = nightVision, w = cinematic
    vec4 screenSize; // x = 1/w, y = 1/h, z = w, w = h
} pp;

layout(location = 0) in vec2 inUV;
layout(location = 0) out mediump vec4 outColor;

mediump float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    float t = pp.params0.x;
    mediump float scare = clamp(pp.params0.y, 0.0, 1.0);
    mediump float qLevel = pp.params0.z;
    vec2 texel = pp.screenSize.xy;
    bool useVhs = pp.flags.x > 0.5;
    bool useBloom = pp.flags.y > 0.5;
    bool useNv = pp.flags.z > 0.5;
    bool useCine = pp.flags.w > 0.5;

    vec2 uv = inUV;

    // Distorsión horizontal sutil de cinta VHS
    if (useVhs) {
        float wobble = sin(uv.y * 92.0 + t * 11.0) * 0.0018;
        float tearBand = smoothstep(0.92, 1.0, sin(uv.y * 6.5 - t * 2.4));
        uv.x += wobble + tearBand * 0.011 * (hash12(vec2(floor(t * 24.0), floor(uv.y * 40.0))) - 0.5);
        uv = clamp(uv, 0.001, 0.999);
    }

    mediump vec3 col;
    if (useVhs) {
        float ca = 0.0028 + scare * 0.0045;
        col.r = texture(uSceneColor, clamp(uv + vec2(ca, 0.0), 0.0, 1.0)).r;
        col.g = texture(uSceneColor, uv).g;
        col.b = texture(uSceneColor, clamp(uv - vec2(ca, 0.0), 0.0, 1.0)).b;
    } else {
        col = texture(uSceneColor, uv).rgb;
    }

    // Nitidez (unsharp mask) solo en modo Contraste cine o calidad MAX
    if (useCine || qLevel >= 3.9) {
        mediump vec3 n = texture(uSceneColor, clamp(uv + vec2(0.0, -texel.y), 0.0, 1.0)).rgb;
        mediump vec3 s = texture(uSceneColor, clamp(uv + vec2(0.0,  texel.y), 0.0, 1.0)).rgb;
        mediump vec3 e = texture(uSceneColor, clamp(uv + vec2( texel.x, 0.0), 0.0, 1.0)).rgb;
        mediump vec3 w = texture(uSceneColor, clamp(uv + vec2(-texel.x, 0.0), 0.0, 1.0)).rgb;
        mediump vec3 blur = (n + s + e + w) * 0.25;
        mediump float sharpAmt = useCine ? 0.55 : 0.22;
        col = max(col + (col - blur) * sharpAmt, vec3(0.0));
    }

    // Bloom precalculado en 1/4 de resolución: 1 sola muestra bilineal (muy rápido incluso en MAX)
    if (useBloom && qLevel >= 1.0) {
        col += texture(uBloomColor, uv).rgb * 1.15;
    }

    // === FILTRO PREDETERMINADO "TERROR 3:33" (SIEMPRE ACTIVO — NO DESACTIVABLE) ===
    mediump float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    mediump vec3 terrorTint = mix(vec3(0.84, 0.90, 1.06), vec3(1.04, 0.98, 0.93), smoothstep(0.08, 0.65, luma));
    col = mix(vec3(luma), col, 0.86) * terrorTint;
    col = clamp(col, 0.0, 1.0);
    // Contraste cinematográfico suave sin pow()
    col = mix(col, col * col, 0.08);

    // Viñeta nocturna con respiración tensa muy sutil
    mediump vec2 centered = uv * 2.0 - 1.0;
    mediump float breath = 0.03 * sin(t * 1.6);
    mediump vec2 vc = centered * vec2(0.86, 1.04);
    mediump float vig = 1.0 - smoothstep(0.45 - breath, 1.48, dot(vc, vc));
    col *= mix(0.26, 1.0, vig);

    // Grano sutil de película oscura (solo en MEDIO..MAX para que PATATA/BAJOS vuelen)
    if (qLevel >= 2.0) {
        mediump float baseGrain = (hash12(uv * pp.screenSize.zw + fract(t * 13.7)) - 0.5) * 0.022;
        col = max(col + baseGrain, vec3(0.0));
    }

    // === FILTROS EXTRA OPCIONALES ===
    if (useNv) {
        mediump float nl = dot(col, vec3(0.25, 0.65, 0.10));
        mediump float boosted = clamp(sqrt(nl * 2.8 + 0.015), 0.0, 1.0);
        mediump float nvGrain = (hash12(uv * 540.0 + fract(t * 31.3)) - 0.5) * 0.11;
        mediump float scan = 0.92 + 0.08 * sin(uv.y * pp.screenSize.w * 1.2);
        mediump vec3 green = vec3(0.14, 1.05, 0.24) * clamp(boosted + nvGrain, 0.0, 1.0) * scan;
        mediump float mask = 1.0 - smoothstep(0.75, 1.22, dot(centered, centered));
        col = mix(col * 0.08, green, mask);
    }

    if (useVhs) {
        mediump float scan = 0.87 + 0.13 * sin(uv.y * pp.screenSize.w * 1.55);
        mediump float vhsNoise = (hash12(uv * pp.screenSize.zw * 0.5 + fract(t * 47.0)) - 0.5) * 0.075;
        col = col * scan + vhsNoise;
        col = mix(vec3(dot(col, vec3(0.3, 0.59, 0.11))), col, 0.88);
    }

    if (useCine) {
        mediump vec3 c = clamp(col, 0.0, 1.0);
        col = c * c * (3.0 - 2.0 * c);
        mediump float bar = smoothstep(0.042, 0.052, uv.y) * smoothstep(0.042, 0.052, 1.0 - uv.y);
        col *= mix(0.04, 1.0, bar);
    }

    // Flash carmesí de jumpscare al descubrir LA PALA
    if (scare > 0.001) {
        mediump float edge = clamp(length(centered) * 0.85, 0.0, 1.0);
        col = mix(col, vec3(0.92, 0.06, 0.05), scare * (0.28 + 0.42 * edge));
    }

    // Codificación gamma sRGB rápida (swapchain UNORM) sin pow(1/2.2) por canal
    mediump vec3 lin = clamp(col, 0.0, 1.0);
    outColor = vec4(pow(lin, vec3(0.454545)), 1.0);
}
