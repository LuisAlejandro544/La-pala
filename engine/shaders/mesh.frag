#version 450
// Fragment shader PBR de terror nocturno (3:33 AM) para Vulkan 1.1 (arm64-v8a).
// Soporta hasta 12 luces dinámicas (escaladas por calidad Patata..Max), linterna focal,
// niebla exponencial fría y salida lineal comprimida para el pase de post-procesado Vulkan.

layout(set = 0, binding = 0) uniform SceneLights {
    mat4 viewProj;
    vec4 camPos;
    vec4 camDir;
    vec4 fogParams;    // rgb = color de niebla nocturna, a = densidad
    vec4 renderFlags;  // x = maxLights, y = qualityLevel (0..4), z = timeSec, w = flashlightOn
    vec4 lightPos[12]; // xyz = posición, w = tipo (2.0 = linterna focal, 1.0 = puntual)
    vec4 lightCol[12]; // rgb = color, a = intensidad
} uScene;

layout(set = 1, binding = 0) uniform sampler2D uAlbedo;

layout(push_constant) uniform ObjectPush {
    mat4 model;
    vec4 baseColor;
    vec4 params; // x = metallic, y = roughness, z = emissiveStrength, w = unused
} pc;

layout(location = 0) in vec3 inWorldPos;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec2 inUV;

layout(location = 0) out vec4 outColor;

void main() {
    vec4 texel = texture(uAlbedo, inUV);
    vec3 albedo = pow(max(texel.rgb * pc.baseColor.rgb, vec3(0.0)), vec3(2.2));
    float metallic = clamp(pc.params.x, 0.0, 1.0);
    float roughness = clamp(pc.params.y, 0.08, 1.0);
    int maxLights = clamp(int(uScene.renderFlags.x + 0.5), 1, 12);
    float qLevel = uScene.renderFlags.y; // 0=Patata, 1=Bajos, 2=Medio, 3=Altos, 4=Max

    vec3 N = normalize(inNormal);
    vec3 Vvec = uScene.camPos.xyz - inWorldPos;
    float camDist = max(length(Vvec), 0.001);
    vec3 V = Vvec / camDist;
    if (dot(N, V) < 0.0) {
        N = -N;
    }

    // Ambiente nocturno de terror a las 3:33 AM (frío y tenue para que importen las luces)
    float hemi = clamp(N.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 ambient = mix(vec3(0.025, 0.028, 0.042), vec3(0.065, 0.085, 0.125), hemi) * 0.85;
    vec3 color = albedo * ambient * (1.0 - metallic * 0.65);

    float shininess = mix(128.0, 8.0, roughness * roughness);
    vec3 specTint = mix(vec3(0.045), albedo, metallic);
    vec3 camForward = normalize(uScene.camDir.xyz);

    for (int i = 0; i < 12; i++) {
        if (i >= maxLights) {
            break;
        }
        float intensity = uScene.lightCol[i].a;
        if (intensity <= 0.001) {
            continue;
        }
        vec3 Lvec = uScene.lightPos[i].xyz - inWorldPos;
        float d2 = max(dot(Lvec, Lvec), 0.01);
        // Descarta luces lejanas sin aporte visible para reducir costo en GPU móvil
        float maxD2 = intensity * 42.0;
        if (d2 > maxD2) {
            continue;
        }
        float dist = sqrt(d2);
        vec3 L = Lvec / dist;
        float ndl = max(dot(N, L), 0.0);

        // Atenuación física suave con alcance realista de casa oscura
        float atten = intensity / (1.0 + 0.16 * dist + 0.085 * d2);

        // Cono focal si es la linterna del jugador (lightPos[i].w > 1.5)
        if (uScene.lightPos[i].w > 1.5) {
            vec3 toFrag = -L;
            float cosAng = dot(toFrag, camForward);
            float cone = smoothstep(0.68, 0.94, cosAng);
            // Halo cercano sutil para no quedar ciego pegado a una pared
            float nearFill = smoothstep(1.35, 0.15, dist) * 0.35;
            atten *= (cone + nearFill);
        }

        vec3 diff = albedo * (1.0 - metallic * 0.72) * ndl;
        vec3 spec = vec3(0.0);
        if (qLevel >= 1.0) {
            vec3 H = normalize(L + V);
            float sp = pow(max(dot(N, H), 0.0), shininess) * mix(0.95, 0.16, roughness);
            spec = specTint * sp;
        }
        color += (diff + spec) * uScene.lightCol[i].rgb * atten;
    }

    // Luz de contorno sutil en calidades ALTOS y MAX para siluetas inquietantes
    if (qLevel >= 3.0) {
        float rim = pow(clamp(1.0 - max(dot(N, V), 0.0), 0.0, 1.0), 3.0);
        color += vec3(0.035, 0.055, 0.095) * rim * (0.65 + 0.35 * hemi);
    }

    // Materiales emisivos: reloj 3:33 AM, monitor gamer, RGB, TV con estática y bombillas
    color += albedo * pc.params.z * 1.45;

    // Niebla exponencial nocturna (se omite el costo en modo Patata extremo)
    float fogDensity = uScene.fogParams.a;
    if (qLevel >= 1.0 && fogDensity > 0.0001) {
        float fogAmt = 1.0 - exp(-camDist * camDist * fogDensity * fogDensity);
        fogAmt = clamp(fogAmt, 0.0, 0.88);
        color = mix(color, uScene.fogParams.rgb, fogAmt);
    }

    // Compresión suave a [0..1] lineal; la codificación sRGB ocurre una sola vez en post.frag
    color = color / (color + vec3(0.65));
    outColor = vec4(clamp(color, 0.0, 1.0), texel.a * pc.baseColor.a);
}
