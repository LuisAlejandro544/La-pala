#version 450
// Fragment shader 2D con mezcla alfa para texturas SVG 2 rasterizadas por resvg

layout(set = 0, binding = 0) uniform sampler2D uSvgTex;

layout(location = 0) in vec2 inUV;
layout(location = 1) in vec4 inTint;
layout(location = 0) out vec4 outColor;

void main() {
    vec4 sampleCol = texture(uSvgTex, inUV);
    outColor = sampleCol * inTint;
}
