#version 450
// Fragment shader PBR ligero optimizado para GPUs móviles Android 64 bits (Vulkan 1.1)

layout(set = 0, binding = 0) uniform SceneLights {
    mat4 viewProj;
    vec4 camPos;
    vec4 lightPos[4];
    vec4 lightCol[4]; // rgb = color, a = intensidad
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
    vec3 albedo = pow(texel.rgb * pc.baseColor.rgb, vec3(2.2));
    float metallic = clamp(pc.params.x, 0.0, 1.0);
    float roughness = clamp(pc.params.y, 0.08, 1.0);

    vec3 N = normalize(inNormal);
    vec3 V = normalize(uScene.camPos.xyz - inWorldPos);
    if (dot(N, V) < 0.0) {
        N = -N;
    }

    // Iluminación hemisférica cálida de hogar
    float hemi = clamp(N.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 ambient = mix(vec3(0.28, 0.24, 0.21), vec3(0.62, 0.68, 0.78), hemi) * 0.52;
    vec3 color = albedo * ambient * (1.0 - metallic * 0.65);

    float shininess = mix(128.0, 6.0, roughness * roughness);
    vec3 specTint = mix(vec3(0.04), albedo, metallic);

    for (int i = 0; i < 4; i++) {
        vec3 Lvec = uScene.lightPos[i].xyz - inWorldPos;
        float d2 = max(dot(Lvec, Lvec), 0.01);
        float dist = sqrt(d2);
        vec3 L = Lvec / dist;
        float ndl = max(dot(N, L), 0.0);
        float atten = uScene.lightCol[i].a / (1.0 + 0.11 * dist + 0.04 * d2);
        vec3 H = normalize(L + V);
        float spec = pow(max(dot(N, H), 0.0), shininess) * mix(0.85, 0.15, roughness);
        vec3 diff = albedo * (1.0 - metallic * 0.72) * ndl;
        color += (diff + specTint * spec) * uScene.lightCol[i].rgb * atten;
    }

    // Emisivo (bombillas y ventanas) + tone mapping + sRGB
    color += albedo * pc.params.z;
    color = color / (color + vec3(0.85));
    color = pow(clamp(color, 0.0, 1.0), vec3(1.0 / 2.2));
    outColor = vec4(color, texel.a * pc.baseColor.a);
}
