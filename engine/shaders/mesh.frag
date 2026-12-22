#version 450
// Fragment shader PBR real (Cook-Torrance GGX) nocturno (3:33 AM) para Vulkan 1.1 (arm64-v8a):
// - Textura albedo en R8G8B8A8_SRGB + normal map y metallic-roughness en UNORM lineal.
// - Marco cotangente por derivadas (dFdx/dFdy) sin inflar los vértices con tangentes.
// - AO horneado por vértice (`inAO`) aplicado al ambiente, cielo y micro-reflexión.
// - Shadow Map de la linterna con filtrado suave PCF de 9 taps (compatible 100% con Vulkan 1.1).
// - Tone mapping ACES Filmic en espacio lineal antes del post-procesado.

layout(set = 0, binding = 0) uniform SceneLights {
    mat4 viewProj;
    mat4 lightViewProj;
    vec4 camPos;
    vec4 camDir;
    vec4 fogParams;    // rgb = color de niebla nocturna, a = densidad
    vec4 renderFlags;  // x = activeLightCount, y = qualityLevel (0..4), z = timeSec, w = flashlightOn
    vec4 shadowParams; // x = shadowEnabled (0/1), y = 1/shadowRes, z = biasScale, w = unused
    vec4 lightPos[12]; // xyz = posición, w = tipo (2.0 = linterna focal, 1.0 = puntual)
    vec4 lightCol[12]; // rgb = color, a = intensidad
} uScene;

layout(set = 0, binding = 1) uniform sampler2D uShadowMap;

layout(set = 1, binding = 0) uniform sampler2D uAlbedo;
layout(set = 1, binding = 1) uniform sampler2D uNormal;
layout(set = 1, binding = 2) uniform sampler2D uMetalRough;

layout(push_constant) uniform ObjectPush {
    mat4 model;
    vec4 baseColor;
    vec4 params;   // x = metallic, y = roughness, z = emissiveStrength, w = unused
    vec4 pbrFlags; // x = hasNormalMap, y = normalScale, z = hasMRMap, w = unused
} pc;

layout(location = 0) in vec3 inWorldPos;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec2 inUV;
layout(location = 3) in float inAO;
layout(location = 4) in vec4 inLightClip;

layout(location = 0) out mediump vec4 outColor;

const float PI = 3.14159265359;

// Perturbación de normales en espacio tangente usando derivadas de pantalla (seguro ante UVs planas).
vec3 perturbNormal(vec3 N, vec3 worldPos, vec2 uv, vec3 mapN, float strength) {
    vec3 dp1 = dFdx(worldPos);
    vec3 dp2 = dFdy(worldPos);
    vec2 duv1 = dFdx(uv);
    vec2 duv2 = dFdy(uv);

    vec3 dp2perp = cross(dp2, N);
    vec3 dp1perp = cross(N, dp1);
    vec3 T = dp2perp * duv1.x + dp1perp * duv2.x;
    vec3 B = dp2perp * duv1.y + dp1perp * duv2.y;

    float maxLen2 = max(dot(T, T), dot(B, B));
    if (maxLen2 < 1e-8) {
        return N;
    }
    float invmax = inversesqrt(maxLen2);
    vec3 tN = mapN * 2.0 - 1.0;
    tN.xy *= strength;
    tN = normalize(tN);
    return normalize(mat3(T * invmax, B * invmax, N) * tN);
}

// BRDF Cook-Torrance GGX compacto para GPUs móviles TBDR.
float distributionGGX(float ndh, float a2) {
    float denom = ndh * ndh * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 0.0001);
}

float geometrySmithFast(float ndv, float ndl, float r) {
    float k = (r + 1.0);
    k = (k * k) * 0.125;
    float gv = ndv / max(ndv * (1.0 - k) + k, 0.0001);
    float gl = ndl / max(ndl * (1.0 - k) + k, 0.0001);
    return gv * gl;
}

vec3 fresnelSchlick(float cosTheta, vec3 F0) {
    float f = 1.0 - clamp(cosTheta, 0.0, 1.0);
    float f2 = f * f;
    return F0 + (1.0 - F0) * (f2 * f2 * f);
}

// Filtrado suave PCF de 9 taps (kernel 3x3) compatible con cualquier GPU Vulkan 1.1.
float computeFlashlightShadow(vec4 lightClip, float ndl, float invRes, float biasScale) {
    if (lightClip.w <= 0.001) {
        return 1.0;
    }
    vec3 proj = lightClip.xyz / lightClip.w;
    vec2 uv = proj.xy * 0.5 + 0.5;
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || proj.z <= 0.0 || proj.z >= 1.0) {
        return 1.0;
    }
    float bias = max(0.0030 * (1.0 - ndl), 0.00065) * biasScale;
    float currentDepth = proj.z - bias;
    float lit = 0.0;
    float step = invRes * 1.35;
    for (int y = -1; y <= 1; y++) {
        for (int x = -1; x <= 1; x++) {
            float sampleDepth = texture(uShadowMap, clamp(uv + vec2(x, y) * step, 0.001, 0.999)).r;
            lit += (currentDepth <= sampleDepth) ? 1.0 : 0.0;
        }
    }
    return lit * (1.0 / 9.0);
}

// Curva ACES Filmic (Narkowicz 2015): negros ricos, luces altas suaves sin quemar.
vec3 acesFilm(vec3 x) {
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

void main() {
    mediump vec4 texel = texture(uAlbedo, inUV);
    vec3 albedo = texel.rgb * pc.baseColor.rgb;

    float metallic = clamp(pc.params.x, 0.0, 1.0);
    float roughness = clamp(pc.params.y, 0.08, 1.0);
    if (pc.pbrFlags.z > 0.5) {
        // Estándar glTF 2.0: canal G = roughness, canal B = metallic
        vec3 mr = texture(uMetalRough, inUV).rgb;
        roughness = clamp(mr.g, 0.08, 1.0);
        metallic = clamp(mr.b, 0.0, 1.0);
    }

    int activeLights = clamp(int(uScene.renderFlags.x + 0.5), 0, 12);
    float qLevel = uScene.renderFlags.y; // 0=Patata, 1=Bajos, 2=Medio, 3=Altos, 4=Max
    float ao = clamp(inAO, 0.25, 1.0);

    vec3 geomN = normalize(inNormal);
    vec3 Vvec = uScene.camPos.xyz - inWorldPos;
    float camDist2 = max(dot(Vvec, Vvec), 0.0001);
    float invCamDist = inversesqrt(camDist2);
    vec3 V = Vvec * invCamDist;
    if (dot(geomN, V) < 0.0) {
        geomN = -geomN;
    }

    vec3 N = geomN;
    if (qLevel >= 1.0 && pc.pbrFlags.x > 0.5) {
        vec3 mapN = texture(uNormal, inUV).rgb;
        float nScale = pc.pbrFlags.y * mix(0.65, 1.0, clamp(qLevel / 3.0, 0.0, 1.0));
        N = perturbNormal(geomN, inWorldPos, inUV, mapN, nScale);
    }

    float ndv = max(dot(N, V), 0.001);
    float alpha = roughness * roughness;
    float a2 = max(alpha * alpha, 0.0025);
    vec3 F0 = mix(vec3(0.04), albedo, metallic);

    // Iluminación ambiental hemisférica modulada por AO horneado en vértice.
    float hemi = clamp(N.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 skyEnv = mix(vec3(0.020, 0.024, 0.036), vec3(0.062, 0.082, 0.125), hemi);
    vec3 diffAmbient = albedo * (1.0 - metallic) * skyEnv * ao;
    // Reflexión ambiental especular sutil (resalta metales y charcos incluso lejos de bombillas)
    vec3 R = reflect(-V, N);
    float rHemi = clamp(R.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 envSpecColor = mix(vec3(0.025, 0.028, 0.040), vec3(0.095, 0.125, 0.190), rHemi);
    vec3 envF = fresnelSchlick(ndv, F0);
    vec3 specAmbient = envF * envSpecColor * (1.0 - roughness * 0.78) * ao * (qLevel >= 2.0 ? 1.0 : 0.35);
    vec3 color = diffAmbient + specAmbient;

    bool doGGX = (qLevel >= 2.0);
    bool doShadow = (uScene.shadowParams.x > 0.5) && (qLevel >= 2.0);
    vec3 camForward = normalize(uScene.camDir.xyz);

    for (int i = 0; i < 12; i++) {
        if (i >= activeLights) {
            break;
        }
        float intensity = uScene.lightCol[i].a;
        vec3 Lvec = uScene.lightPos[i].xyz - inWorldPos;
        float d2 = max(dot(Lvec, Lvec), 0.01);
        float range2 = intensity * 16.0 + 11.0;
        if (d2 >= range2) {
            continue;
        }
        float invDist = inversesqrt(d2);
        vec3 L = Lvec * invDist;
        float ndl = dot(N, L);
        if (ndl <= 0.001) {
            continue;
        }

        float dist = d2 * invDist;
        float win = 1.0 - d2 / range2;
        win *= win;
        float atten = intensity * win / (1.0 + 0.15 * dist + 0.082 * d2);

        // Cono focal de la linterna + sombra proyectada real PCF 3x3
        if (uScene.lightPos[i].w > 1.5) {
            float cosAng = dot(-L, camForward);
            float cone = smoothstep(0.70, 0.94, cosAng);
            float nearFill = smoothstep(1.25, 0.12, dist) * 0.28;
            float shadow = 1.0;
            if (doShadow && i == 0) {
                float gndl = max(dot(geomN, L), 0.0);
                shadow = computeFlashlightShadow(
                    inLightClip,
                    gndl,
                    uScene.shadowParams.y,
                    uScene.shadowParams.z
                );
            }
            atten *= (cone + nearFill) * shadow;
            if (atten <= 0.0005) {
                continue;
            }
        }

        vec3 radiance = uScene.lightCol[i].rgb * atten;
        vec3 brdf;
        if (doGGX) {
            vec3 H = normalize(L + V);
            float ndh = max(dot(N, H), 0.0);
            float vdh = max(dot(V, H), 0.0);
            float D = distributionGGX(ndh, a2);
            float G = geometrySmithFast(ndv, ndl, roughness);
            vec3 F = fresnelSchlick(vdh, F0);
            vec3 spec = (D * G * F) / max(4.0 * ndv * ndl, 0.001);
            vec3 kD = (vec3(1.0) - F) * (1.0 - metallic);
            brdf = (kD * albedo * (1.0 / PI) + spec);
        } else {
            brdf = albedo * (1.0 - metallic * 0.7) * (1.0 / PI);
        }
        // Atenuación suave del rebote por AO en esquinas muy cerradas sin apagar luces directas.
        float aoBounce = mix(0.62, 1.0, ao);
        color += brdf * radiance * ndl * (2.65 * aoBounce);
    }

    // Luz de contorno cinematográfica (silueta fría en ALTOS y MAX)
    if (qLevel >= 3.0) {
        float rim = 1.0 - ndv;
        rim = rim * rim * rim;
        color += vec3(0.032, 0.052, 0.092) * rim * ao * (0.60 + 0.40 * hemi);
    }

    // Materiales emisivos: reloj 3:33 AM, monitor gamer, RGB, TV estática y bombillas
    color += albedo * pc.params.z * 1.65;

    // Niebla exponencial nocturna (se omite en modo Patata para máximo rendimiento)
    float fogDensity = uScene.fogParams.a;
    if (qLevel >= 1.0 && fogDensity > 0.0001) {
        float fogAmt = 1.0 - exp2(-camDist2 * fogDensity * fogDensity * 1.442695);
        fogAmt = clamp(fogAmt, 0.0, 0.88);
        color = mix(color, uScene.fogParams.rgb, fogAmt);
    }

    // Exposición calibrada + ACES Filmic en espacio lineal (sRGB se codifica una vez en post.frag)
    outColor = vec4(acesFilm(color * 1.12), texel.a * pc.baseColor.a);
}
