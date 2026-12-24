"""
Librería modular de geometría 3D y exportación glTF 2.0 (.glb) / Wavefront (.obj/.mtl).
Diseñada específicamente para el pipeline sin dependencias externas en Python 3.11+
de "La pala".

Convenciones:
- Sistema de coordenadas derecho, eje Y hacia arriba (+Y up).
- Unidades en metros (1.0 = 1 metro real).
- Caras con orden antihorario (CCW) vistas desde afuera.
"""

from __future__ import annotations

import json
import math
import os
import struct
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Tuple

Vec3 = Tuple[float, float, float]
Vec2 = Tuple[float, float]


# ---------------------------------------------------------------------------
# Utilidades vectoriales y matriciales
# ---------------------------------------------------------------------------

def v_add(a: Vec3, b: Vec3) -> Vec3:
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def v_sub(a: Vec3, b: Vec3) -> Vec3:
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def v_scale(a: Vec3, s: float) -> Vec3:
    return (a[0] * s, a[1] * s, a[2] * s)


def v_dot(a: Vec3, b: Vec3) -> float:
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def v_cross(a: Vec3, b: Vec3) -> Vec3:
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def v_len(a: Vec3) -> float:
    return math.sqrt(a[0] * a[0] + a[1] * a[1] + a[2] * a[2])


def v_norm(a: Vec3) -> Vec3:
    l = v_len(a)
    if l < 1e-8:
        return (0.0, 1.0, 0.0)
    return (a[0] / l, a[1] / l, a[2] / l)


def rot_x(p: Vec3, angle: float) -> Vec3:
    c, s = math.cos(angle), math.sin(angle)
    return (p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c)


def rot_y(p: Vec3, angle: float) -> Vec3:
    c, s = math.cos(angle), math.sin(angle)
    return (p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c)


def rot_z(p: Vec3, angle: float) -> Vec3:
    c, s = math.cos(angle), math.sin(angle)
    return (p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2])


def xform_point(
    p: Vec3,
    pos: Vec3 = (0.0, 0.0, 0.0),
    rx: float = 0.0,
    ry: float = 0.0,
    rz: float = 0.0,
    scale: Vec3 = (1.0, 1.0, 1.0),
) -> Vec3:
    q = (p[0] * scale[0], p[1] * scale[1], p[2] * scale[2])
    if rx:
        q = rot_x(q, rx)
    if ry:
        q = rot_y(q, ry)
    if rz:
        q = rot_z(q, rz)
    return v_add(q, pos)


# ---------------------------------------------------------------------------
# Estructuras de material y malla
# ---------------------------------------------------------------------------

@dataclass
class Material:
    name: str
    base_color: Tuple[float, float, float, float] = (0.8, 0.8, 0.8, 1.0)
    metallic: float = 0.0
    roughness: float = 0.8
    texture_path: Optional[str] = None
    normal_path: Optional[str] = None
    mr_path: Optional[str] = None
    double_sided: bool = False
    emissive: Tuple[float, float, float] = (0.0, 0.0, 0.0)


@dataclass
class SubMesh:
    material: str
    positions: List[Vec3] = field(default_factory=list)
    normals: List[Vec3] = field(default_factory=list)
    uvs: List[Vec2] = field(default_factory=list)
    aos: List[float] = field(default_factory=list)
    indices: List[int] = field(default_factory=list)

    def add_vertex(self, p: Vec3, n: Vec3, uv: Vec2, ao: float = 1.0) -> int:
        idx = len(self.positions)
        self.positions.append(p)
        self.normals.append(v_norm(n))
        self.uvs.append(uv)
        self.aos.append(ao)
        return idx

    def add_tri(self, i0: int, i1: int, i2: int) -> None:
        self.indices.extend((i0, i1, i2))

    def add_flat_quad(
        self,
        p0: Vec3,
        p1: Vec3,
        p2: Vec3,
        p3: Vec3,
        uv0: Vec2 = (0.0, 0.0),
        uv1: Vec2 = (1.0, 0.0),
        uv2: Vec2 = (1.0, 1.0),
        uv3: Vec2 = (0.0, 1.0),
        normal_override: Optional[Vec3] = None,
    ) -> None:
        n = normal_override if normal_override is not None else v_norm(v_cross(v_sub(p1, p0), v_sub(p2, p0)))
        a = self.add_vertex(p0, n, uv0)
        b = self.add_vertex(p1, n, uv1)
        c = self.add_vertex(p2, n, uv2)
        d = self.add_vertex(p3, n, uv3)
        self.add_tri(a, b, c)
        self.add_tri(a, c, d)

    def add_smooth_quad(
        self,
        p0: Vec3,
        p1: Vec3,
        p2: Vec3,
        p3: Vec3,
        n0: Vec3,
        n1: Vec3,
        n2: Vec3,
        n3: Vec3,
        uv0: Vec2,
        uv1: Vec2,
        uv2: Vec2,
        uv3: Vec2,
    ) -> None:
        a = self.add_vertex(p0, n0, uv0)
        b = self.add_vertex(p1, n1, uv1)
        c = self.add_vertex(p2, n2, uv2)
        d = self.add_vertex(p3, n3, uv3)
        self.add_tri(a, b, c)
        self.add_tri(a, c, d)

    def add_flat_tri(
        self,
        p0: Vec3,
        p1: Vec3,
        p2: Vec3,
        uv0: Vec2 = (0.0, 0.0),
        uv1: Vec2 = (1.0, 0.0),
        uv2: Vec2 = (0.5, 1.0),
    ) -> None:
        n = v_norm(v_cross(v_sub(p1, p0), v_sub(p2, p0)))
        a = self.add_vertex(p0, n, uv0)
        b = self.add_vertex(p1, n, uv1)
        c = self.add_vertex(p2, n, uv2)
        self.add_tri(a, b, c)

    def recompute_smooth_normals(self) -> None:
        acc = [[0.0, 0.0, 0.0] for _ in range(len(self.positions))]
        for k in range(0, len(self.indices), 3):
            i0, i1, i2 = self.indices[k], self.indices[k + 1], self.indices[k + 2]
            p0, p1, p2 = self.positions[i0], self.positions[i1], self.positions[i2]
            n = v_cross(v_sub(p1, p0), v_sub(p2, p0))
            for idx in (i0, i1, i2):
                acc[idx][0] += n[0]
                acc[idx][1] += n[1]
                acc[idx][2] += n[2]
        self.normals = [v_norm((a[0], a[1], a[2])) for a in acc]

    def transform(
        self,
        pos: Vec3 = (0.0, 0.0, 0.0),
        rx: float = 0.0,
        ry: float = 0.0,
        rz: float = 0.0,
        scale: Vec3 = (1.0, 1.0, 1.0),
    ) -> None:
        self.positions = [xform_point(p, pos, rx, ry, rz, scale) for p in self.positions]
        inv_sx = 1.0 / scale[0] if abs(scale[0]) > 1e-8 else 1.0
        inv_sy = 1.0 / scale[1] if abs(scale[1]) > 1e-8 else 1.0
        inv_sz = 1.0 / scale[2] if abs(scale[2]) > 1e-8 else 1.0
        new_n = []
        for n in self.normals:
            q = (n[0] * inv_sx, n[1] * inv_sy, n[2] * inv_sz)
            if rx:
                q = rot_x(q, rx)
            if ry:
                q = rot_y(q, ry)
            if rz:
                q = rot_z(q, rz)
            new_n.append(v_norm(q))
        self.normals = new_n


class SceneModel:
    """Contenedor de múltiples submallas con materiales PBR compartidos."""

    def __init__(self, name: str) -> None:
        self.name = name
        self.materials: Dict[str, Material] = {}
        self.submeshes: Dict[str, SubMesh] = {}

    def ensure_material(self, mat: Material) -> Material:
        self.materials[mat.name] = mat
        if mat.name not in self.submeshes:
            self.submeshes[mat.name] = SubMesh(material=mat.name)
        return mat

    def mesh(self, mat_name: str) -> SubMesh:
        if mat_name not in self.submeshes:
            raise KeyError(f"Material no registrado: {mat_name}")
        return self.submeshes[mat_name]

    def merge(
        self,
        other: "SceneModel",
        pos: Vec3 = (0.0, 0.0, 0.0),
        rx: float = 0.0,
        ry: float = 0.0,
        rz: float = 0.0,
        scale: Vec3 = (1.0, 1.0, 1.0),
    ) -> None:
        """Fusiona otro modelo aplicando una transformación espacial."""
        for mname, mat in other.materials.items():
            if mname not in self.materials:
                self.ensure_material(mat)
        for mname, sm in other.submeshes.items():
            if not sm.indices:
                continue
            dst = self.mesh(mname)
            base = len(dst.positions)
            src_aos = sm.aos if len(sm.aos) == len(sm.positions) else [1.0] * len(sm.positions)
            for p, n, uv, ao in zip(sm.positions, sm.normals, sm.uvs, src_aos):
                tp = xform_point(p, pos, rx, ry, rz, scale)
                inv = (
                    n[0] / (scale[0] if abs(scale[0]) > 1e-8 else 1.0),
                    n[1] / (scale[1] if abs(scale[1]) > 1e-8 else 1.0),
                    n[2] / (scale[2] if abs(scale[2]) > 1e-8 else 1.0),
                )
                tn = inv
                if rx:
                    tn = rot_x(tn, rx)
                if ry:
                    tn = rot_y(tn, ry)
                if rz:
                    tn = rot_z(tn, rz)
                dst.positions.append(tp)
                dst.normals.append(v_norm(tn))
                dst.uvs.append(uv)
                dst.aos.append(ao)
            for idx in sm.indices:
                dst.indices.append(base + idx)

    def bounds(self) -> Tuple[Vec3, Vec3]:
        xs, ys, zs = [], [], []
        for sm in self.submeshes.values():
            for p in sm.positions:
                xs.append(p[0])
                ys.append(p[1])
                zs.append(p[2])
        if not xs:
            return ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0))
        return ((min(xs), min(ys), min(zs)), (max(xs), max(ys), max(zs)))

    def stats(self) -> Dict[str, int]:
        verts = sum(len(sm.positions) for sm in self.submeshes.values())
        tris = sum(len(sm.indices) // 3 for sm in self.submeshes.values())
        return {"vertices": verts, "triangles": tris, "materials": len(self.submeshes)}

    # -----------------------------------------------------------------------
    # Constructores de primitivas
    # -----------------------------------------------------------------------

    def add_box(
        self,
        mat_name: str,
        center: Vec3,
        size: Vec3,
        uv_scale: float = 1.0,
        uv_per_face: bool = False,
        rx: float = 0.0,
        ry: float = 0.0,
        rz: float = 0.0,
        skip_faces: Optional[set] = None,
        face_materials: Optional[Dict[str, str]] = None,
    ) -> None:
        """Agrega una caja con UVs en metros (o 0..1 por cara si uv_per_face=True)."""
        hx, hy, hz = size[0] * 0.5, size[1] * 0.5, size[2] * 0.5
        skip = skip_faces or set()
        fmap = face_materials or {}

        faces = [
            # name, p0, p1, p2, p3, u_len, v_len
            ("front",  (-hx, -hy,  hz), ( hx, -hy,  hz), ( hx,  hy,  hz), (-hx,  hy,  hz), size[0], size[1]),
            ("back",   ( hx, -hy, -hz), (-hx, -hy, -hz), (-hx,  hy, -hz), ( hx,  hy, -hz), size[0], size[1]),
            ("right",  ( hx, -hy,  hz), ( hx, -hy, -hz), ( hx,  hy, -hz), ( hx,  hy,  hz), size[2], size[1]),
            ("left",   (-hx, -hy, -hz), (-hx, -hy,  hz), (-hx,  hy,  hz), (-hx,  hy, -hz), size[2], size[1]),
            ("top",    (-hx,  hy,  hz), ( hx,  hy,  hz), ( hx,  hy, -hz), (-hx,  hy, -hz), size[0], size[2]),
            ("bottom", (-hx, -hy, -hz), ( hx, -hy, -hz), ( hx, -hy,  hz), (-hx, -hy,  hz), size[0], size[2]),
        ]
        for fname, p0, p1, p2, p3, ulen, vlen in faces:
            if fname in skip:
                continue
            target_mat = fmap.get(fname, mat_name)
            sm = self.mesh(target_mat)
            u_max = 1.0 if uv_per_face else max(0.01, ulen * uv_scale)
            v_max = 1.0 if uv_per_face else max(0.01, vlen * uv_scale)
            tp0 = xform_point(p0, center, rx, ry, rz)
            tp1 = xform_point(p1, center, rx, ry, rz)
            tp2 = xform_point(p2, center, rx, ry, rz)
            tp3 = xform_point(p3, center, rx, ry, rz)
            sm.add_flat_quad(
                tp0, tp1, tp2, tp3,
                (0.0, 0.0), (u_max, 0.0), (u_max, v_max), (0.0, v_max),
            )

    def add_cylinder(
        self,
        mat_name: str,
        p0: Vec3,
        p1: Vec3,
        r0: float,
        r1: float,
        segments: int = 20,
        cap_start: bool = True,
        cap_end: bool = True,
        uv_repeat_u: float = 1.0,
        uv_repeat_v: float = 1.0,
    ) -> None:
        """Cilindro o tronco de cono orientado arbitrariamente entre p0 y p1."""
        sm = self.mesh(mat_name)
        axis = v_sub(p1, p0)
        length = v_len(axis)
        if length < 1e-6:
            return
        z_dir = v_scale(axis, 1.0 / length)
        ref = (0.0, 1.0, 0.0) if abs(z_dir[1]) < 0.9 else (1.0, 0.0, 0.0)
        x_dir = v_norm(v_cross(ref, z_dir))
        y_dir = v_norm(v_cross(z_dir, x_dir))

        slope = (r0 - r1) / length
        ring0: List[int] = []
        ring1: List[int] = []

        for i in range(segments + 1):
            t = i / segments
            ang = t * math.tau
            ca, sa = math.cos(ang), math.sin(ang)
            radial = v_add(v_scale(x_dir, ca), v_scale(y_dir, sa))
            n = v_norm(v_add(radial, v_scale(z_dir, slope)))
            pt0 = v_add(p0, v_scale(radial, r0))
            pt1 = v_add(p1, v_scale(radial, r1))
            ring0.append(sm.add_vertex(pt0, n, (t * uv_repeat_u, 0.0)))
            ring1.append(sm.add_vertex(pt1, n, (t * uv_repeat_u, uv_repeat_v)))

        for i in range(segments):
            a, b = ring0[i], ring0[i + 1]
            c, d = ring1[i + 1], ring1[i]
            sm.add_tri(a, b, c)
            sm.add_tri(a, c, d)

        if cap_start and r0 > 1e-6:
            c_idx = sm.add_vertex(p0, v_scale(z_dir, -1.0), (0.5, 0.5))
            rim = []
            for i in range(segments + 1):
                ang = (i / segments) * math.tau
                radial = v_add(v_scale(x_dir, math.cos(ang)), v_scale(y_dir, math.sin(ang)))
                pt = v_add(p0, v_scale(radial, r0))
                rim.append(sm.add_vertex(pt, v_scale(z_dir, -1.0), (0.5 + 0.5 * math.cos(ang), 0.5 + 0.5 * math.sin(ang))))
            for i in range(segments):
                sm.add_tri(c_idx, rim[i + 1], rim[i])

        if cap_end and r1 > 1e-6:
            c_idx = sm.add_vertex(p1, z_dir, (0.5, 0.5))
            rim = []
            for i in range(segments + 1):
                ang = (i / segments) * math.tau
                radial = v_add(v_scale(x_dir, math.cos(ang)), v_scale(y_dir, math.sin(ang)))
                pt = v_add(p1, v_scale(radial, r1))
                rim.append(sm.add_vertex(pt, z_dir, (0.5 + 0.5 * math.cos(ang), 0.5 + 0.5 * math.sin(ang))))
            for i in range(segments):
                sm.add_tri(c_idx, rim[i], rim[i + 1])

    def add_sphere(
        self,
        mat_name: str,
        center: Vec3,
        radii: Vec3,
        rings: int = 10,
        segments: int = 14,
    ) -> None:
        """Elipsoide suave para remaches, bombillas, perillas, fruta, etc."""
        sm = self.mesh(mat_name)
        grid = []
        for r in range(rings + 1):
            v = r / rings
            phi = v * math.pi
            sp, cp = math.sin(phi), math.cos(phi)
            row = []
            for s in range(segments + 1):
                u = s / segments
                theta = u * math.tau
                st, ct = math.sin(theta), math.cos(theta)
                nx, ny, nz = sp * ct, cp, sp * st
                pt = (
                    center[0] + nx * radii[0],
                    center[1] + ny * radii[1],
                    center[2] + nz * radii[2],
                )
                n = v_norm((nx / max(radii[0], 1e-5), ny / max(radii[1], 1e-5), nz / max(radii[2], 1e-5)))
                row.append(sm.add_vertex(pt, n, (u, v)))
            grid.append(row)
        for r in range(rings):
            for s in range(segments):
                a = grid[r][s]
                b = grid[r + 1][s]
                c = grid[r + 1][s + 1]
                d = grid[r][s + 1]
                sm.add_tri(a, c, b)
                sm.add_tri(a, d, c)

    def add_swept_tube(
        self,
        mat_name: str,
        points: List[Vec3],
        radii: List[Tuple[float, float]],
        segments: int = 14,
        closed: bool = False,
        cap_ends: bool = True,
    ) -> None:
        """Barre una sección elíptica a lo largo de una curva 3D."""
        sm = self.mesh(mat_name)
        npts = len(points)
        if npts < 2:
            return
        tangents: List[Vec3] = []
        for i in range(npts):
            if i == 0:
                t = v_sub(points[1], points[0])
            elif i == npts - 1:
                t = v_sub(points[-1], points[-2])
            else:
                t = v_sub(points[i + 1], points[i - 1])
            tangents.append(v_norm(t))

        ref = (0.0, 0.0, 1.0)
        if abs(v_dot(tangents[0], ref)) > 0.9:
            ref = (1.0, 0.0, 0.0)
        normal = v_norm(v_cross(tangents[0], ref))
        binormal = v_norm(v_cross(tangents[0], normal))

        rings = []
        for i in range(npts):
            t = tangents[i]
            if i > 0:
                # Parallel transport para evitar giros bruscos
                proj = v_dot(normal, t)
                cand = v_sub(normal, v_scale(t, proj))
                if v_len(cand) > 1e-5:
                    normal = v_norm(cand)
                binormal = v_norm(v_cross(t, normal))
            rx, ry = radii[i]
            ring = []
            v_coord = i / max(1, npts - 1)
            for s in range(segments + 1):
                u_coord = s / segments
                ang = u_coord * math.tau
                ca, sa = math.cos(ang), math.sin(ang)
                offset = v_add(v_scale(normal, ca * rx), v_scale(binormal, sa * ry))
                pt = v_add(points[i], offset)
                n_vec = v_norm(v_add(v_scale(normal, ca / max(rx, 1e-5)), v_scale(binormal, sa / max(ry, 1e-5))))
                ring.append(sm.add_vertex(pt, n_vec, (u_coord, v_coord)))
            rings.append(ring)

        count = npts if closed else npts - 1
        for i in range(count):
            r0 = rings[i]
            r1 = rings[(i + 1) % npts]
            for s in range(segments):
                sm.add_tri(r0[s], r0[s + 1], r1[s + 1])
                sm.add_tri(r0[s], r1[s + 1], r1[s])

        if cap_ends and not closed:
            c0 = sm.add_vertex(points[0], v_scale(tangents[0], -1.0), (0.5, 0.5))
            for s in range(segments):
                sm.add_tri(c0, rings[0][s + 1], rings[0][s])
            c1 = sm.add_vertex(points[-1], tangents[-1], (0.5, 0.5))
            for s in range(segments):
                sm.add_tri(c1, rings[-1][s], rings[-1][s + 1])

    # -----------------------------------------------------------------------
    # Exportadores (.obj + .mtl y .glb glTF 2.0 binario)
    # -----------------------------------------------------------------------

    def export_obj(self, out_dir: str, basename: str) -> str:
        """Exporta el modelo en formato Wavefront OBJ + MTL."""
        os.makedirs(out_dir, exist_ok=True)
        obj_path = os.path.join(out_dir, f"{basename}.obj")
        mtl_path = os.path.join(out_dir, f"{basename}.mtl")
        mtl_name = f"{basename}.mtl"

        with open(mtl_path, "w", encoding="utf-8") as mf:
            mf.write(f"# Materiales generados para {self.name}\n\n")
            for mname, mat in self.materials.items():
                r, g, b, a = mat.base_color
                mf.write(f"newmtl {mname}\n")
                mf.write(f"Kd {r:.4f} {g:.4f} {b:.4f}\n")
                spec = 0.05 + mat.metallic * 0.7 + (1.0 - mat.roughness) * 0.2
                mf.write(f"Ks {spec:.4f} {spec:.4f} {spec:.4f}\n")
                mf.write(f"Ns {max(4.0, (1.0 - mat.roughness) * 180.0):.1f}\n")
                mf.write(f"d {a:.4f}\n")
                if mat.texture_path:
                    rel = os.path.relpath(mat.texture_path, out_dir).replace("\\", "/")
                    mf.write(f"map_Kd {rel}\n")
                mf.write("\n")

        with open(obj_path, "w", encoding="utf-8") as of:
            of.write(f"# Modelo 3D: {self.name}\n")
            of.write(f"mtllib {mtl_name}\n\n")
            v_off = 1
            for mname, sm in self.submeshes.items():
                if not sm.indices:
                    continue
                of.write(f"o {self.name}_{mname}\n")
                of.write(f"usemtl {mname}\n")
                for p in sm.positions:
                    of.write(f"v {p[0]:.5f} {p[1]:.5f} {p[2]:.5f}\n")
                for uv in sm.uvs:
                    of.write(f"vt {uv[0]:.5f} {uv[1]:.5f}\n")
                for n in sm.normals:
                    of.write(f"vn {n[0]:.5f} {n[1]:.5f} {n[2]:.5f}\n")
                for k in range(0, len(sm.indices), 3):
                    a = v_off + sm.indices[k]
                    b = v_off + sm.indices[k + 1]
                    c = v_off + sm.indices[k + 2]
                    of.write(f"f {a}/{a}/{a} {b}/{b}/{b} {c}/{c}/{c}\n")
                v_off += len(sm.positions)
                of.write("\n")
        return obj_path

    def export_glb(self, out_dir: str, basename: str) -> str:
        """
        Exporta el modelo en formato glTF 2.0 binario (.glb) con texturas PNG
        embebidas directamente para carga directa en Rust con el crate `gltf`.
        """
        os.makedirs(out_dir, exist_ok=True)
        glb_path = os.path.join(out_dir, f"{basename}.glb")

        bin_data = bytearray()
        buffer_views: List[dict] = []
        accessors: List[dict] = []
        images: List[dict] = []
        textures: List[dict] = []
        samplers: List[dict] = [{"magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 10497}]
        materials_json: List[dict] = []
        primitives: List[dict] = []

        def align4() -> None:
            rem = len(bin_data) % 4
            if rem:
                bin_data.extend(b"\x00" * (4 - rem))

        def push_bytes(raw: bytes, target: Optional[int] = None) -> int:
            align4()
            offset = len(bin_data)
            bin_data.extend(raw)
            bv = {"buffer": 0, "byteOffset": offset, "byteLength": len(raw)}
            if target is not None:
                bv["target"] = target
            buffer_views.append(bv)
            return len(buffer_views) - 1

        tex_cache: Dict[str, int] = {}
        mat_names = [m for m, sm in self.submeshes.items() if sm.indices]

        def embed_png(path: str) -> int:
            if path not in tex_cache:
                with open(path, "rb") as tf:
                    png_bytes = tf.read()
                bv_idx = push_bytes(png_bytes)
                img_idx = len(images)
                stem = os.path.splitext(os.path.basename(path))[0]
                images.append({"name": stem, "bufferView": bv_idx, "mimeType": "image/png"})
                tex_idx = len(textures)
                textures.append({"sampler": 0, "source": img_idx})
                tex_cache[path] = tex_idx
            return tex_cache[path]

        for mname in mat_names:
            mat = self.materials[mname]
            pbr: dict = {
                "baseColorFactor": list(mat.base_color),
                "metallicFactor": float(mat.metallic),
                "roughnessFactor": float(mat.roughness),
            }
            if mat.texture_path and os.path.exists(mat.texture_path):
                pbr["baseColorTexture"] = {"index": embed_png(mat.texture_path)}
            if mat.mr_path and os.path.exists(mat.mr_path):
                pbr["metallicRoughnessTexture"] = {"index": embed_png(mat.mr_path)}

            mdef: dict = {"name": mname, "pbrMetallicRoughness": pbr}
            if mat.normal_path and os.path.exists(mat.normal_path):
                mdef["normalTexture"] = {"index": embed_png(mat.normal_path), "scale": 1.0}
            if mat.double_sided:
                mdef["doubleSided"] = True
            if mat.base_color[3] < 0.99:
                mdef["alphaMode"] = "BLEND"
            if any(c > 0.0 for c in mat.emissive):
                mdef["emissiveFactor"] = list(mat.emissive)
            mat_idx = len(materials_json)
            materials_json.append(mdef)

            sm = self.submeshes[mname]
            # POSITIONS
            pos_buf = bytearray()
            pmin = [float("inf")] * 3
            pmax = [float("-inf")] * 3
            for p in sm.positions:
                pos_buf.extend(struct.pack("<fff", p[0], p[1], p[2]))
                for c in range(3):
                    pmin[c] = min(pmin[c], p[c])
                    pmax[c] = max(pmax[c], p[c])
            bv_pos = push_bytes(bytes(pos_buf), 34962)
            acc_pos = len(accessors)
            accessors.append({
                "bufferView": bv_pos,
                "componentType": 5126,  # FLOAT
                "count": len(sm.positions),
                "type": "VEC3",
                "min": pmin,
                "max": pmax,
            })

            # NORMALS
            norm_buf = bytearray()
            for n in sm.normals:
                norm_buf.extend(struct.pack("<fff", n[0], n[1], n[2]))
            bv_norm = push_bytes(bytes(norm_buf), 34962)
            acc_norm = len(accessors)
            accessors.append({
                "bufferView": bv_norm,
                "componentType": 5126,
                "count": len(sm.normals),
                "type": "VEC3",
            })

            # UVS (glTF v=0 arriba, invertimos desde v=0 abajo)
            uv_buf = bytearray()
            for u, v in sm.uvs:
                uv_buf.extend(struct.pack("<ff", u, 1.0 - v))
            bv_uv = push_bytes(bytes(uv_buf), 34962)
            acc_uv = len(accessors)
            accessors.append({
                "bufferView": bv_uv,
                "componentType": 5126,
                "count": len(sm.uvs),
                "type": "VEC2",
            })

            # COLOR_0 (AO horneado en RGB lineal, A=1.0)
            src_aos = sm.aos if len(sm.aos) == len(sm.positions) else [1.0] * len(sm.positions)
            col_buf = bytearray()
            for ao in src_aos:
                v = max(0.0, min(1.0, float(ao)))
                col_buf.extend(struct.pack("<ffff", v, v, v, 1.0))
            bv_col = push_bytes(bytes(col_buf), 34962)
            acc_col = len(accessors)
            accessors.append({
                "bufferView": bv_col,
                "componentType": 5126,
                "count": len(sm.positions),
                "type": "VEC4",
            })

            # INDICES (UINT32)
            idx_buf = struct.pack(f"<{len(sm.indices)}I", *sm.indices)
            bv_idx = push_bytes(idx_buf, 34963)
            acc_idx = len(accessors)
            accessors.append({
                "bufferView": bv_idx,
                "componentType": 5125,  # UNSIGNED_INT
                "count": len(sm.indices),
                "type": "SCALAR",
            })

            primitives.append({
                "attributes": {
                    "POSITION": acc_pos,
                    "NORMAL": acc_norm,
                    "TEXCOORD_0": acc_uv,
                    "COLOR_0": acc_col,
                },
                "indices": acc_idx,
                "material": mat_idx,
            })

        align4()
        gltf = {
            "asset": {"version": "2.0", "generator": "La pala Python 3D Pipeline"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"name": self.name, "mesh": 0}],
            "meshes": [{"name": self.name, "primitives": primitives}],
            "materials": materials_json,
            "accessors": accessors,
            "bufferViews": buffer_views,
            "buffers": [{"byteLength": len(bin_data)}],
        }
        if textures:
            gltf["samplers"] = samplers
            gltf["images"] = images
            gltf["textures"] = textures

        json_bytes = json.dumps(gltf, separators=(",", ":")).encode("utf-8")
        jrem = len(json_bytes) % 4
        if jrem:
            json_bytes += b" " * (4 - jrem)

        total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_data)
        with open(glb_path, "wb") as gf:
            gf.write(struct.pack("<III", 0x46546C67, 2, total_len))
            gf.write(struct.pack("<II", len(json_bytes), 0x4E4F534A))
            gf.write(json_bytes)
            gf.write(struct.pack("<II", len(bin_data), 0x004E4942))
            gf.write(bin_data)
        return glb_path
