/*
 * Rasterizador 3D por software (C11, sin dependencias externas) utilizado por
 * tools/render_preview.py para tomar capturas reales con iluminación, texturas,
 * profundidad Z y especular de los modelos generados antes de llevarlos a Vulkan 1.1.
 *
 * Lee un archivo binario de escena preparado por Python y escribe una imagen PPM.
 */

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { float x, y, z; } Vec3;
typedef struct { float x, y, z, w; } Vec4;

typedef struct {
    int w, h;
    uint8_t *rgba;
} Texture;

typedef struct {
    Vec3 color;
    float metallic;
    float roughness;
    Vec3 emissive;
    int tex_idx;
    int double_sided;
} Mat;

typedef struct {
    Vec3 p[3];
    Vec3 n[3];
    float u[3], v[3];
    int mat_idx;
} Tri;

typedef struct {
    Vec3 pos;
    Vec3 color;
    float intensity;
} Light;

static inline Vec3 v_sub(Vec3 a, Vec3 b) { return (Vec3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline Vec3 v_add(Vec3 a, Vec3 b) { return (Vec3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline Vec3 v_mul(Vec3 a, float s) { return (Vec3){a.x*s, a.y*s, a.z*s}; }
static inline float v_dot(Vec3 a, Vec3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline Vec3 v_cross(Vec3 a, Vec3 b) {
    return (Vec3){a.y*b.z - a.z*b.y, a.z*b.x - a.x*b.z, a.x*b.y - a.y*b.x};
}
static inline Vec3 v_norm(Vec3 a) {
    float l = sqrtf(v_dot(a, a));
    return l > 1e-7f ? v_mul(a, 1.0f / l) : (Vec3){0, 1, 0};
}

static inline float clampf(float x, float lo, float hi) {
    return x < lo ? lo : (x > hi ? hi : x);
}

static Vec3 sample_tex(const Texture *t, float u, float v) {
    // Repeat UV + bilinear
    u = u - floorf(u);
    v = 1.0f - (v - floorf(v));
    float fx = u * (float)(t->w - 1);
    float fy = v * (float)(t->h - 1);
    int x0 = (int)floorf(fx), y0 = (int)floorf(fy);
    int x1 = x0 + 1 < t->w ? x0 + 1 : 0;
    int y1 = y0 + 1 < t->h ? y0 + 1 : 0;
    float tx = fx - (float)x0, ty = fy - (float)y0;
    const uint8_t *p00 = &t->rgba[(y0 * t->w + x0) * 4];
    const uint8_t *p10 = &t->rgba[(y0 * t->w + x1) * 4];
    const uint8_t *p01 = &t->rgba[(y1 * t->w + x0) * 4];
    const uint8_t *p11 = &t->rgba[(y1 * t->w + x1) * 4];
    float out[3];
    for (int c = 0; c < 3; c++) {
        float top = p00[c] * (1.0f - tx) + p10[c] * tx;
        float bot = p01[c] * (1.0f - tx) + p11[c] * tx;
        float srgb = (top * (1.0f - ty) + bot * ty) / 255.0f;
        out[c] = powf(srgb, 2.2f);
    }
    return (Vec3){out[0], out[1], out[2]};
}

static Vec3 shade_fragment(
    Vec3 world_p, Vec3 N, float u, float v,
    const Mat *m, const Texture *texs, int n_tex,
    Vec3 cam_pos, const Light *lights, int n_lights,
    Vec3 sky_top, Vec3 sky_bot, float ambient_strength
) {
    Vec3 albedo = {powf(m->color.x, 2.2f), powf(m->color.y, 2.2f), powf(m->color.z, 2.2f)};
    if (m->tex_idx >= 0 && m->tex_idx < n_tex) {
        Vec3 tc = sample_tex(&texs[m->tex_idx], u, v);
        albedo.x *= tc.x; albedo.y *= tc.y; albedo.z *= tc.z;
    }

    Vec3 V = v_norm(v_sub(cam_pos, world_p));
    float ndv = v_dot(N, V);
    if (ndv < 0.0f) {
        N = v_mul(N, -1.0f);
        ndv = -ndv;
    }

    float hemi = clampf(N.y * 0.5f + 0.5f, 0.0f, 1.0f);
    Vec3 amb = {
        (sky_bot.x * (1.0f - hemi) + sky_top.x * hemi) * ambient_strength,
        (sky_bot.y * (1.0f - hemi) + sky_top.y * hemi) * ambient_strength,
        (sky_bot.z * (1.0f - hemi) + sky_top.z * hemi) * ambient_strength,
    };

    float ao = clampf(0.68f + 0.32f * clampf(world_p.y / 0.55f, 0.0f, 1.0f), 0.68f, 1.0f);
    Vec3 color = {
        albedo.x * amb.x * (1.0f - m->metallic * 0.65f) * ao,
        albedo.y * amb.y * (1.0f - m->metallic * 0.65f) * ao,
        albedo.z * amb.z * (1.0f - m->metallic * 0.65f) * ao,
    };

    float shin = 4.0f + (1.0f - m->roughness) * (1.0f - m->roughness) * 140.0f;
    float f0_base = 0.04f;
    Vec3 spec_tint = {
        f0_base * (1.0f - m->metallic) + albedo.x * m->metallic,
        f0_base * (1.0f - m->metallic) + albedo.y * m->metallic,
        f0_base * (1.0f - m->metallic) + albedo.z * m->metallic,
    };
    float spec_scale = (0.18f + 0.82f * (1.0f - m->roughness)) * (0.45f + 0.55f * m->metallic);

    for (int i = 0; i < n_lights; i++) {
        Vec3 Lvec = v_sub(lights[i].pos, world_p);
        float d2 = v_dot(Lvec, Lvec);
        float dist = sqrtf(fmaxf(d2, 1e-4f));
        Vec3 L = v_mul(Lvec, 1.0f / dist);
        float ndl = fmaxf(0.0f, v_dot(N, L));
        if (ndl <= 0.0f) continue;
        float atten = lights[i].intensity / (1.0f + 0.09f * dist + 0.032f * d2);
        Vec3 H = v_norm(v_add(L, V));
        float ndh = fmaxf(0.0f, v_dot(N, H));
        float spec = powf(ndh, shin) * spec_scale;
        Vec3 diff_tint = {
            albedo.x * (1.0f - m->metallic * 0.72f),
            albedo.y * (1.0f - m->metallic * 0.72f),
            albedo.z * (1.0f - m->metallic * 0.72f),
        };
        color.x += (diff_tint.x * ndl + spec_tint.x * spec) * lights[i].color.x * atten;
        color.y += (diff_tint.y * ndl + spec_tint.y * spec) * lights[i].color.y * atten;
        color.z += (diff_tint.z * ndl + spec_tint.z * spec) * lights[i].color.z * atten;
    }

    // Luz sutil de borde (rim) para resaltar siluetas oscuras (ej. pala negra forjada)
    float rim = powf(1.0f - clampf(ndv, 0.0f, 1.0f), 3.0f) * (0.12f + 0.25f * m->metallic);
    color.x += rim * sky_top.x;
    color.y += rim * sky_top.y;
    color.z += rim * sky_top.z;

    color.x += m->emissive.x;
    color.y += m->emissive.y;
    color.z += m->emissive.z;

    // Tone mapping Reinhard + gamma sRGB
    color.x = powf(color.x / (1.0f + color.x * 0.85f), 1.0f / 2.2f);
    color.y = powf(color.y / (1.0f + color.y * 0.85f), 1.0f / 2.2f);
    color.z = powf(color.z / (1.0f + color.z * 0.85f), 1.0f / 2.2f);
    return (Vec3){clampf(color.x, 0.0f, 1.0f), clampf(color.y, 0.0f, 1.0f), clampf(color.z, 0.0f, 1.0f)};
}

int main(int argc, char **argv) {
    if (argc < 3) {
        fprintf(stderr, "Uso: %s <scene.bin> <out.ppm>\n", argv[0]);
        return 1;
    }
    FILE *f = fopen(argv[1], "rb");
    if (!f) { perror("fopen scene"); return 1; }

    int32_t W, H;
    fread(&W, 4, 1, f);
    fread(&H, 4, 1, f);
    Vec3 cam_pos, cam_target, cam_up;
    float fov_deg, ambient;
    Vec3 bg_top, bg_bot;
    fread(&cam_pos, sizeof(Vec3), 1, f);
    fread(&cam_target, sizeof(Vec3), 1, f);
    fread(&cam_up, sizeof(Vec3), 1, f);
    fread(&fov_deg, 4, 1, f);
    fread(&ambient, 4, 1, f);
    fread(&bg_top, sizeof(Vec3), 1, f);
    fread(&bg_bot, sizeof(Vec3), 1, f);

    int32_t n_tex; fread(&n_tex, 4, 1, f);
    Texture *texs = calloc((size_t)n_tex > 0 ? n_tex : 1, sizeof(Texture));
    for (int i = 0; i < n_tex; i++) {
        fread(&texs[i].w, 4, 1, f);
        fread(&texs[i].h, 4, 1, f);
        size_t sz = (size_t)texs[i].w * (size_t)texs[i].h * 4;
        texs[i].rgba = malloc(sz);
        fread(texs[i].rgba, 1, sz, f);
    }

    int32_t n_mat; fread(&n_mat, 4, 1, f);
    Mat *mats = calloc((size_t)n_mat > 0 ? n_mat : 1, sizeof(Mat));
    fread(mats, sizeof(Mat), (size_t)n_mat, f);

    int32_t n_lights; fread(&n_lights, 4, 1, f);
    Light *lights = calloc((size_t)n_lights > 0 ? n_lights : 1, sizeof(Light));
    fread(lights, sizeof(Light), (size_t)n_lights, f);

    int32_t n_tris; fread(&n_tris, 4, 1, f);
    Tri *tris = calloc((size_t)n_tris > 0 ? n_tris : 1, sizeof(Tri));
    fread(tris, sizeof(Tri), (size_t)n_tris, f);
    fclose(f);

    uint8_t *fb = malloc((size_t)W * H * 3);
    float *zb = malloc((size_t)W * H * sizeof(float));
    for (int y = 0; y < H; y++) {
        float t = (float)y / (float)(H > 1 ? H - 1 : 1);
        float r = bg_top.x * (1.0f - t) + bg_bot.x * t;
        float g = bg_top.y * (1.0f - t) + bg_bot.y * t;
        float b = bg_top.z * (1.0f - t) + bg_bot.z * t;
        uint8_t ur = (uint8_t)(clampf(powf(r, 1.0f/2.2f), 0, 1) * 255.0f);
        uint8_t ug = (uint8_t)(clampf(powf(g, 1.0f/2.2f), 0, 1) * 255.0f);
        uint8_t ub = (uint8_t)(clampf(powf(b, 1.0f/2.2f), 0, 1) * 255.0f);
        for (int x = 0; x < W; x++) {
            int idx = y * W + x;
            fb[idx*3+0] = ur; fb[idx*3+1] = ug; fb[idx*3+2] = ub;
            zb[idx] = 1e30f;
        }
    }

    // Cámara
    Vec3 fwd = v_norm(v_sub(cam_target, cam_pos));
    Vec3 right = v_norm(v_cross(fwd, cam_up));
    Vec3 up = v_cross(right, fwd);
    float aspect = (float)W / (float)H;
    float tan_half = tanf(fov_deg * 0.5f * 3.14159265f / 180.0f);
    float z_near = 0.05f;

    typedef struct { Vec3 wp; Vec3 wn; float u, v; Vec3 cv; } ClipVert;

    for (int ti = 0; ti < n_tris; ti++) {
        const Tri *tr = &tris[ti];
        const Mat *mat = &mats[tr->mat_idx];
        ClipVert in_v[3];
        int in_cnt = 0;
        for (int k = 0; k < 3; k++) {
            Vec3 d = v_sub(tr->p[k], cam_pos);
            in_v[k].wp = tr->p[k];
            in_v[k].wn = tr->n[k];
            in_v[k].u = tr->u[k];
            in_v[k].v = tr->v[k];
            in_v[k].cv = (Vec3){v_dot(d, right), v_dot(d, up), v_dot(d, fwd)};
            if (in_v[k].cv.z >= z_near) in_cnt++;
        }
        if (in_cnt == 0) continue;

        ClipVert poly[4];
        int poly_n = 0;
        if (in_cnt == 3) {
            poly[0] = in_v[0]; poly[1] = in_v[1]; poly[2] = in_v[2];
            poly_n = 3;
        } else {
            // Clipping Sutherland-Hodgman contra plano cercano z = z_near
            for (int k = 0; k < 3; k++) {
                ClipVert a = in_v[k];
                ClipVert b = in_v[(k + 1) % 3];
                int a_in = a.cv.z >= z_near;
                int b_in = b.cv.z >= z_near;
                if (a_in && b_in) {
                    poly[poly_n++] = b;
                } else if (a_in && !b_in) {
                    float t = (z_near - a.cv.z) / (b.cv.z - a.cv.z);
                    ClipVert c;
                    c.wp = v_add(a.wp, v_mul(v_sub(b.wp, a.wp), t));
                    c.wn = v_norm(v_add(a.wn, v_mul(v_sub(b.wn, a.wn), t)));
                    c.u = a.u + (b.u - a.u) * t;
                    c.v = a.v + (b.v - a.v) * t;
                    c.cv = v_add(a.cv, v_mul(v_sub(b.cv, a.cv), t));
                    poly[poly_n++] = c;
                } else if (!a_in && b_in) {
                    float t = (z_near - a.cv.z) / (b.cv.z - a.cv.z);
                    ClipVert c;
                    c.wp = v_add(a.wp, v_mul(v_sub(b.wp, a.wp), t));
                    c.wn = v_norm(v_add(a.wn, v_mul(v_sub(b.wn, a.wn), t)));
                    c.u = a.u + (b.u - a.u) * t;
                    c.v = a.v + (b.v - a.v) * t;
                    c.cv = v_add(a.cv, v_mul(v_sub(b.cv, a.cv), t));
                    poly[poly_n++] = c;
                    poly[poly_n++] = b;
                }
            }
        }
        if (poly_n < 3) continue;

        for (int sub = 0; sub < poly_n - 2; sub++) {
            ClipVert tv[3] = {poly[0], poly[sub + 1], poly[sub + 2]};
            float sx[3], sy[3], invz[3];
            for (int k = 0; k < 3; k++) {
                float z = fmaxf(tv[k].cv.z, z_near);
                invz[k] = 1.0f / z;
                float nx = (tv[k].cv.x * invz[k]) / (tan_half * aspect);
                float ny = (tv[k].cv.y * invz[k]) / tan_half;
                sx[k] = (nx * 0.5f + 0.5f) * (float)W;
                sy[k] = (0.5f - ny * 0.5f) * (float)H;
            }

            float area = (sx[1] - sx[0]) * (sy[2] - sy[0]) - (sy[1] - sy[0]) * (sx[2] - sx[0]);
            if (fabsf(area) < 1e-4f) continue;
            if (!mat->double_sided && area > 0.0f) continue;
            float inv_area = 1.0f / area;

            int minx = (int)floorf(fminf(sx[0], fminf(sx[1], sx[2])));
            int maxx = (int)ceilf(fmaxf(sx[0], fmaxf(sx[1], sx[2])));
            int miny = (int)floorf(fminf(sy[0], fminf(sy[1], sy[2])));
            int maxy = (int)ceilf(fmaxf(sy[0], fmaxf(sy[1], sy[2])));
            if (minx < 0) minx = 0;
            if (miny < 0) miny = 0;
            if (maxx >= W) maxx = W - 1;
            if (maxy >= H) maxy = H - 1;

            for (int y = miny; y <= maxy; y++) {
                float py = (float)y + 0.5f;
                for (int x = minx; x <= maxx; x++) {
                    float px = (float)x + 0.5f;
                    float w0 = ((sx[1] - px) * (sy[2] - py) - (sy[1] - py) * (sx[2] - px)) * inv_area;
                    float w1 = ((sx[2] - px) * (sy[0] - py) - (sy[2] - py) * (sx[0] - px)) * inv_area;
                    float w2 = 1.0f - w0 - w1;
                    if (w0 < -1e-4f || w1 < -1e-4f || w2 < -1e-4f) continue;

                    float iz = w0 * invz[0] + w1 * invz[1] + w2 * invz[2];
                    if (iz <= 1e-6f) continue;
                    float z = 1.0f / iz;
                    int pidx = y * W + x;
                    if (z >= zb[pidx]) continue;
                    zb[pidx] = z;

                    float b0 = w0 * invz[0] * z;
                    float b1 = w1 * invz[1] * z;
                    float b2 = w2 * invz[2] * z;
                    Vec3 wp = {
                        tv[0].wp.x*b0 + tv[1].wp.x*b1 + tv[2].wp.x*b2,
                        tv[0].wp.y*b0 + tv[1].wp.y*b1 + tv[2].wp.y*b2,
                        tv[0].wp.z*b0 + tv[1].wp.z*b1 + tv[2].wp.z*b2,
                    };
                    Vec3 N = v_norm((Vec3){
                        tv[0].wn.x*b0 + tv[1].wn.x*b1 + tv[2].wn.x*b2,
                        tv[0].wn.y*b0 + tv[1].wn.y*b1 + tv[2].wn.y*b2,
                        tv[0].wn.z*b0 + tv[1].wn.z*b1 + tv[2].wn.z*b2,
                    });
                    float tu = tv[0].u*b0 + tv[1].u*b1 + tv[2].u*b2;
                    float tvv = tv[0].v*b0 + tv[1].v*b1 + tv[2].v*b2;
                    Vec3 col = shade_fragment(wp, N, tu, tvv, mat, texs, n_tex, cam_pos, lights, n_lights, bg_top, bg_bot, ambient);
                    fb[pidx*3+0] = (uint8_t)(col.x * 255.0f);
                    fb[pidx*3+1] = (uint8_t)(col.y * 255.0f);
                    fb[pidx*3+2] = (uint8_t)(col.z * 255.0f);
                }
            }
        }
    }

    FILE *of = fopen(argv[2], "wb");
    if (!of) { perror("fopen out"); return 1; }
    fprintf(of, "P6\n%d %d\n255\n", W, H);
    fwrite(fb, 1, (size_t)W * H * 3, of);
    fclose(of);

    free(fb); free(zb); free(tris); free(lights); free(mats);
    for (int i = 0; i < n_tex; i++) free(texs[i].rgba);
    free(texs);
    return 0;
}
