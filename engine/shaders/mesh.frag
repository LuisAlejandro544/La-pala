#version 450
// Fragment shader PBR nocturno (3:33 AM) optimizado para Vulkan 1.1 + GPU móvil TBDR (arm64-v8a).
// - Texturas muestreadas en formato hardware R8G8B8A8_SRGB (0 ciclos de decodificación gamma).
// - Precisión mediump (FP16) en colores/vectores para doble throughput ALU en GPUs móviles.
// - Conteo exacto de luces activas (sin iterar slots vacíos), corte radial suave sin sqrt,
//   inversesqrt y early-out cuando ndl <= 0.001.

layout(set = 0, binding = 0) uniform SceneLights {
    mat4 viewProj;
    vec4 camPos;
    vec4 camDir;
    vec4 fogParams;    // rgb = color de niebla nocturna, a = densidad
    vec4 renderFlags;  // x = activeLightCount, y = qualityLevel (0..4), z = timeSec, w = flashlightOn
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
layout(location = 1) in mediump vec3 inNormal;
layout(location = 2) in mediump vec2 inUV;

layout(location = 0) out mediump vec4 outColor;

void main() {
    mediump vec4 texel = texture(uAlbedo, inUV);
    // Las texturas 3D se suben como R8G8B8A8_SRGB: texel.rgb ya es lineal sin usar pow(2.2).
    mediump vec3 albedo = texel.rgb * pc.baseColor.rgb;
    mediump float metallic = clamp(pc.params.x, 0.0, 1.0);
    mediump float roughness = clamp(pc.params.y, 0.08, 1.0);
    int activeLights = clamp(int(uScene.renderFlags.x + 0.5), 0, 12);
    mediump float qLevel = uScene.renderFlags.y; // 0=Patata, 1=Bajos, 2=Medio, 3=Altos, 4=Max

    mediump vec3 N = normalize(inNormal);
    vec3 Vvec = uScene.camPos.xyz - inWorldPos;
    float camDist2 = max(dot(Vvec, Vvec), 0.0001);
    float invCamDist = inversesqrt(camDist2);
    mediump vec3 V = Vvec * invCamDist;
    // Usa cara frontal correctamente orientada; corrige solo si una normal queda opuesta
    if (dot(N, V) < 0.0) {
        N = -N;
    }

    // Ambiente nocturno de terror a las 3:33 AM (frío y tenue para que importen las luces)
    mediump float hemi = clamp(N.y * 0.5 + 0.5, 0.0, 1.0);
    mediump vec3 ambient = mix(vec3(0.021, 0.024, 0.036), vec3(0.055, 0.072, 0.106), hemi);
    mediump float diffWeight = 1.0 - metallic * 0.70;
    mediump vec3 diffBase = albedo * diffWeight;
    mediump vec3 color = diffBase * ambient;

    bool doSpec = (qLevel >= 2.0);
    mediump float shininess = mix(96.0, 8.0, roughness * roughness);
    mediump float specScale = mix(0.95, 0.16, roughness);
    mediump vec3 specTint = mix(vec3(0.045), albedo, metallic);
    mediump vec3 camForward = normalize(uScene.camDir.xyz);

    for (int i = 0; i < 12; i++) {
        if (i >= activeLights) {
            break;
        }
        mediump float intensity = uScene.lightCol[i].a;
        vec3 Lvec = uScene.lightPos[i].xyz - inWorldPos;
        float d2 = max(dot(Lvec, Lvec), 0.01);
        // Corte radial realista con ventana suave (sin sqrt si la luz queda fuera de rango)
        float range2 = intensity * 15.0 + 10.0;
        if (d2 >= range2) {
            continue;
        }
        float invDist = inversesqrt(d2);
        mediump vec3 L = Lvec * invDist;
        mediump float ndl = dot(N, L);
        if (ndl <= 0.001) {
            continue;
        }

        float dist = d2 * invDist;
        mediump float win = 1.0 - d2 / range2;
        win *= win;
        mediump float atten = intensity * win / (1.0 + 0.16 * dist + 0.085 * d2);

        // Cono focal si es la linterna del jugador (lightPos[i].w > 1.5)
        if (uScene.lightPos[i].w > 1.5) {
            mediump float cosAng = dot(-L, camForward);
            mediump float cone = smoothstep(0.68, 0.94, cosAng);
            mediump float nearFill = smoothstep(1.35, 0.15, dist) * 0.35;
            atten *= (cone + nearFill);
        }

        mediump vec3 contrib = diffBase * ndl;
        if (doSpec) {
            mediump vec3 H = normalize(L + V);
            mediump float ndh = dot(N, H);
            if (ndh > 0.001) {
                mediump float sp = pow(ndh, shininess) * specScale;
                contrib += specTint * sp;
            }
        }
        color += contrib * uScene.lightCol[i].rgb * atten;
    }

    // Luz de contorno sutil en calidades ALTOS y MAX para siluetas inquietantes
    if (qLevel >= 3.0) {
        mediump float rim = 1.0 - max(dot(N, V), 0.0);
        rim = rim * rim * rim; // pow(x, 3.0) en 2 multiplicaciones
        color += vec3(0.035, 0.055, 0.095) * rim * (0.65 + 0.35 * hemi);
    }

    // Materiales emisivos: reloj 3:33 AM, monitor gamer, RGB, TV con estática y bombillas
    color += albedo * pc.params.z * 1.45;

    // Niebla exponencial nocturna (se omite en modo Patata para máximo rendimiento)
    mediump float fogDensity = uScene.fogParams.a;
    if (qLevel >= 1.0 && fogDensity > 0.0001) {
        // exp2(-x * 1.442695) es nativo en GPUs móviles
        mediump float fogAmt = 1.0 - exp2(-camDist2 * fogDensity * fogDensity * 1.442695);
        fogAmt = clamp(fogAmt, 0.0, 0.88);
        color = mix(color, uScene.fogParams.rgb, fogAmt);
    }

    // Compresión HDR suave a [0..1] lineal; la codificación sRGB ocurre una sola vez en post.frag
    color = color / (color + vec3(0.65));
    outColor = vec4(clamp(color, 0.0, 1.0), texel.a * pc.baseColor.a);
}
