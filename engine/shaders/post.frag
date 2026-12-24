#version 450
// Pase final HDR -> ACES Filmic -> sRGB para Vulkan 1.1 (arm64-v8a).
// - Suma Bloom gaussiano HDR precalculado en 1/4 res ANTES del tone mapping ACES Filmic.
// - Usa Specialization Constants Vulkan 1.1 por calidad gráfica (PATATA..MAX).
// - Filtro predeterminado "Terror 3:33" FIJO (split-toning frío/ámbar + contraste cinematográfico).
// - Dithering anti-banding en salida de 8 bits para pantallas AMOLED.
// Push constants: 64 bytes (<= 128 B garantizados por Vulkan 1.1).

layout(constant_id = 0) const bool  SPEC_USE_SHARPEN  = true;
layout(constant_id = 1) const bool  SPEC_USE_BLOOM    = true;
layout(constant_id = 2) const bool  SPEC_USE_GRAIN    = true;
layout(constant_id = 3) const float SPEC_SHARP_AMOUNT = 0.26;

layout(set = 0, binding = 0) uniform sampler2D uSceneColor;
layout(set = 1, binding = 0) uniform sampler2D uBloomColor;

layout(push_constant) uniform PostPush {
    vec4 params0;    // x = timeSec, y = scareFlash, z = qualityLevel (0..4), w = aspect
    vec4 flags;      // x = vhs, y = bloom, z = nightVision, w = cinematic
    vec4 screenSize; // x = 1/w, y = 1/h, z = w, w = h
    vec4 preRot;     // x = cos(angle), y = sin(angle), z = unused, w = unused
} pp;

layout(location = 0) in vec2 inUV;
layout(location = 0) out mediump vec4 outColor;

// Curva ACES Filmic (Narkowicz 2015) aplicada ahora sobre señal HDR lineal real (+ bloom).
vec3 acesFilm(vec3 x) {
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

mediump float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

// Ruido de gradiente entrelazado (Jiménez) para dithering temporal/espacial ultra limpio.
mediump float interleavedGradientNoise(vec2 pixel) {
    return fract(52.9829189 * fract(dot(pixel, vec2(0.06711056, 0.00583715))));
}

void main() {
    float t = pp.params0.x;
    mediump float scare = clamp(pp.params0.y, 0.0, 1.0);
    vec2 texel = pp.screenSize.xy;
    bool useVhs = pp.flags.x > 0.5;
    bool useBloom = SPEC_USE_BLOOM && (pp.flags.y > 0.5);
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

    vec3 col;
    if (useVhs) {
        float ca = 0.0028 + scare * 0.0045;
        col.r = texture(uSceneColor, clamp(uv + vec2(ca, 0.0), 0.0, 1.0)).r;
        col.g = texture(uSceneColor, uv).g;
        col.b = texture(uSceneColor, clamp(uv - vec2(ca, 0.0), 0.0, 1.0)).b;
    } else {
        col = texture(uSceneColor, uv).rgb;
    }

    // Nitidez adaptativa (unsharp mask) en espacio lineal HDR
    if (SPEC_USE_SHARPEN || useCine) {
        vec3 n = texture(uSceneColor, clamp(uv + vec2(0.0, -texel.y), 0.0, 1.0)).rgb;
        vec3 s = texture(uSceneColor, clamp(uv + vec2(0.0,  texel.y), 0.0, 1.0)).rgb;
        vec3 e = texture(uSceneColor, clamp(uv + vec2( texel.x, 0.0), 0.0, 1.0)).rgb;
        vec3 w = texture(uSceneColor, clamp(uv + vec2(-texel.x, 0.0), 0.0, 1.0)).rgb;
        vec3 blur = (n + s + e + w) * 0.25;
        float sharpAmt = useCine ? 0.42 : SPEC_SHARP_AMOUNT;
        col = max(col + (col - blur) * sharpAmt, vec3(0.0));
    }

    // Suma del Bloom gaussiano HDR en espacio lineal ANTES de ACES Filmic
    if (useBloom) {
        col += texture(uBloomColor, uv).rgb * 0.48;
    }

    // Tone mapping cinematográfico ACES Filmic (HDR -> [0..1] lineal)
    col = acesFilm(col);

    // === FILTRO PREDETERMINADO "TERROR 3:33" (SIEMPRE ACTIVO — SPLIT-TONING FÍLMICO) ===
    mediump float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    mediump vec3 shadowTint = vec3(0.84, 0.91, 1.10); // Sombras frías de madrugada
    mediump vec3 highlightTint = vec3(1.06, 0.99, 0.92); // Luces cálidas (bombillas/linterna)
    mediump vec3 terrorTint = mix(shadowTint, highlightTint, smoothstep(0.10, 0.68, luma));
    col = mix(vec3(luma), col, 0.90) * terrorTint;
    col = clamp(col, 0.0, 1.0);
    col = mix(col, col * col * (3.0 - 2.0 * col), 0.24);

    // Viñeta nocturna con respiración tensa muy sutil
    mediump vec2 centered = uv * 2.0 - 1.0;
    mediump float breath = 0.025 * sin(t * 1.55);
    mediump vec2 vc = centered * vec2(0.86, 1.04);
    mediump float vig = 1.0 - smoothstep(0.46 - breath, 1.52, dot(vc, vc));
    col *= mix(0.28, 1.0, vig);

    // Grano sutil de película oscura (eliminado por Specialization Constant en Patata/Bajos)
    if (SPEC_USE_GRAIN) {
        mediump float baseGrain = (hash12(uv * pp.screenSize.zw + fract(t * 13.7)) - 0.5) * 0.018;
        col = max(col + baseGrain, vec3(0.0));
    }

    // === FILTROS EXTRA OPCIONALES ===
    if (useNv) {
        mediump float nl = dot(col, vec3(0.25, 0.65, 0.10));
        mediump float boosted = clamp(sqrt(nl * 2.8 + 0.015), 0.0, 1.0);
        mediump float nvGrain = (hash12(uv * 540.0 + fract(t * 31.3)) - 0.5) * 0.10;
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

    // Codificación sRGB + dithering anti-banding en salida 8-bit
    mediump vec3 lin = clamp(col, 0.0, 1.0);
    mediump vec3 srgb = pow(lin, vec3(0.454545));
    mediump float dither = (interleavedGradientNoise(gl_FragCoord.xy) - 0.5) * (1.0 / 255.0);
    outColor = vec4(clamp(srgb + dither, 0.0, 1.0), 1.0);
}
