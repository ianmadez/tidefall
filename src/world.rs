use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub enum ArchSwatch {
    BasaltRock = 0,
    WeatheredStone = 1,
    TimberPlank = 2,
    PaintedMasonry = 3,
    CopperRoof = 4,
    DarkBrick = 5,
    IronRail = 6,
}

fn arch_uv(sw: ArchSwatch, u: f32, v: f32) -> Vec2 {
    let idx = sw as usize;
    let cx = (idx % 4) as f32 * 0.25;
    let cy = (idx / 4) as f32 * 0.50;
    let lu = 0.015 + (u.fract().abs()) * 0.22;
    let lv = 0.02 + (v.fract().abs()) * 0.46;
    vec2(cx + lu, cy + lv)
}

fn build_arch_atlas() -> Texture2D {
    let mut img = Image::gen_image_color(256, 256, BLACK);
    for idx in 0..8u32 {
        let tx = (idx % 4) * 64;
        let ty = (idx / 4) * 128;
        for y in 0..128u32 {
            for x in 0..64u32 {
                let fx = x as f32 / 63.0;
                let fy = y as f32 / 127.0;
                let hash = (((x.wrapping_mul(73856093)) ^ (y.wrapping_mul(19349663)) ^ (idx.wrapping_mul(83492791))) & 63) as f32 / 63.0;
                let c = match idx {
                    0 => {
                        let vein = ((fx * 14.0 + fy * 9.0).sin() * 0.5 + 0.5) * 0.06;
                        Color::new((0.11 + vein + hash * 0.05).clamp(0.0, 1.0), (0.12 + vein + hash * 0.05).clamp(0.0, 1.0), (0.14 + vein + hash * 0.06).clamp(0.0, 1.0), 1.0)
                    }
                    1 => {
                        let off = if (y / 16) % 2 == 0 { 0 } else { 16 };
                        let m = if (y % 16 == 0) || ((x + off) % 32 == 0) { -0.10 } else { 0.0 };
                        Color::new((0.28 + hash * 0.06 + m).clamp(0.0, 1.0), (0.29 + hash * 0.06 + m).clamp(0.0, 1.0), (0.31 + hash * 0.06 + m).clamp(0.0, 1.0), 1.0)
                    }
                    2 => {
                        let p = if y % 16 == 0 { -0.12 } else { 0.0 };
                        let g = ((fx * 38.0 + hash * 2.0).sin()) * 0.025;
                        Color::new((0.32 + g + hash * 0.05 + p).clamp(0.0, 1.0), (0.23 + g + hash * 0.04 + p).clamp(0.0, 1.0), (0.16 + g + hash * 0.03 + p).clamp(0.0, 1.0), 1.0)
                    }
                    3 => {
                        let s = ((fx * 22.0).sin() * 0.5 + 0.5) * (1.0 - fy * 0.35) * 0.09;
                        let seam = if y % 24 == 0 { -0.04 } else { 0.0 };
                        Color::new((0.68 - s + hash * 0.05 + seam).clamp(0.0, 1.0), (0.70 - s + hash * 0.05 + seam).clamp(0.0, 1.0), (0.72 - s * 0.8 + hash * 0.05 + seam).clamp(0.0, 1.0), 1.0)
                    }
                    4 => Color::new((0.16 + hash * 0.05).clamp(0.0, 1.0), (0.32 + hash * 0.07).clamp(0.0, 1.0), (0.28 + hash * 0.06).clamp(0.0, 1.0), 1.0),
                    5 => {
                        let off = if (y / 12) % 2 == 0 { 0 } else { 12 };
                        let m = if (y % 12 == 0) || ((x + off) % 24 == 0) { -0.07 } else { 0.0 };
                        Color::new((0.26 + hash * 0.05 + m).clamp(0.0, 1.0), (0.17 + hash * 0.04 + m).clamp(0.0, 1.0), (0.15 + hash * 0.03 + m).clamp(0.0, 1.0), 1.0)
                    }
                    6 => Color::new((0.09 + hash * 0.03).clamp(0.0, 1.0), (0.10 + hash * 0.03).clamp(0.0, 1.0), (0.12 + hash * 0.03).clamp(0.0, 1.0), 1.0),
                    _ => Color::new(0.72, 0.86, 0.94, 0.34),
                };
                img.set_pixel(tx + x, ty + y, c);
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

#[derive(Clone, Copy)]
pub struct ColliderBox {
    pub min: Vec3,
    pub max: Vec3,
}

impl ColliderBox {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self { min: min.min(max), max: min.max(max) }
    }
}

struct WorldBuilder {
    verts: Vec<Vertex>,
    indices: Vec<u16>,
    chunks: Vec<Mesh>,
    tex: Texture2D,
    pub colliders: Vec<ColliderBox>,
}

impl WorldBuilder {
    fn new(tex: Texture2D) -> Self {
        Self { verts: Vec::new(), indices: Vec::new(), chunks: Vec::new(), tex, colliders: Vec::new() }
    }

    fn flush_if_needed(&mut self) {
        if self.indices.len() >= 2700 {
            self.chunks.push(Mesh { vertices: std::mem::take(&mut self.verts), indices: std::mem::take(&mut self.indices), texture: Some(self.tex.clone()) });
        }
    }

    fn finish(mut self) -> (Vec<Mesh>, Vec<ColliderBox>) {
        if !self.indices.is_empty() {
            self.chunks.push(Mesh { vertices: self.verts, indices: self.indices, texture: Some(self.tex) });
        }
        (self.chunks, self.colliders)
    }

    fn add_box(&mut self, min: Vec3, max: Vec3, sw: ArchSwatch, solid: bool) {
        let (a, b) = (min.min(max), min.max(max));
        if (b.x - a.x) < 0.002 || (b.y - a.y) < 0.002 || (b.z - a.z) < 0.002 { return; }
        if solid { self.colliders.push(ColliderBox::new(a, b)); }
        self.flush_if_needed();
        let (dx, dy, dz) = (((b.x - a.x) * 0.35).max(0.25), ((b.y - a.y) * 0.35).max(0.25), ((b.z - a.z) * 0.35).max(0.25));
        let faces: [([Vec3; 4], Vec3, f32, f32); 6] = [
            ([vec3(a.x, b.y, a.z), vec3(a.x, b.y, b.z), vec3(b.x, b.y, b.z), vec3(b.x, b.y, a.z)], Vec3::Y, dx, dz),
            ([vec3(a.x, a.y, b.z), vec3(a.x, a.y, a.z), vec3(b.x, a.y, a.z), vec3(b.x, a.y, b.z)], Vec3::NEG_Y, dx, dz),
            ([vec3(a.x, a.y, b.z), vec3(b.x, a.y, b.z), vec3(b.x, b.y, b.z), vec3(a.x, b.y, b.z)], Vec3::Z, dx, dy),
            ([vec3(b.x, a.y, a.z), vec3(a.x, a.y, a.z), vec3(a.x, b.y, a.z), vec3(b.x, b.y, a.z)], Vec3::NEG_Z, dx, dy),
            ([vec3(b.x, a.y, b.z), vec3(b.x, a.y, a.z), vec3(b.x, b.y, a.z), vec3(b.x, b.y, b.z)], Vec3::X, dz, dy),
            ([vec3(a.x, a.y, a.z), vec3(a.x, a.y, b.z), vec3(a.x, b.y, b.z), vec3(a.x, b.y, a.z)], Vec3::NEG_X, dz, dy),
        ];
        for (pts, n, su, sv) in faces {
            let base = self.verts.len() as u16;
            let uvs = [arch_uv(sw, 0.0, sv), arch_uv(sw, su, sv), arch_uv(sw, su, 0.0), arch_uv(sw, 0.0, 0.0)];
            for k in 0..4 {
                self.verts.push(Vertex { position: pts[k], uv: uvs[k], color: WHITE.into(), normal: vec4(n.x, n.y, n.z, 0.0) });
            }
            let cross = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
            if cross.dot(n) >= 0.0 {
                self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            } else {
                self.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
            }
        }
    }

    fn add_wedge(&mut self, c: Vec3, r_in: f32, r_out: f32, a0: f32, a1: f32, y0: f32, y1: f32, sw: ArchSwatch, solid: bool) {
        self.flush_if_needed();
        let (d0, d1) = (vec3(a0.cos(), 0.0, a0.sin()), vec3(a1.cos(), 0.0, a1.sin()));
        let (p_in0, p_out0, p_out1, p_in1) = (vec3(c.x, 0.0, c.z) + d0 * r_in, vec3(c.x, 0.0, c.z) + d0 * r_out, vec3(c.x, 0.0, c.z) + d1 * r_out, vec3(c.x, 0.0, c.z) + d1 * r_in);
        if solid {
            let mut bmin = vec3(f32::MAX, y0, f32::MAX);
            let mut bmax = vec3(f32::MIN, y1, f32::MIN);
            for p in [p_in0, p_out0, p_out1, p_in1] {
                bmin.x = bmin.x.min(p.x); bmin.z = bmin.z.min(p.z);
                bmax.x = bmax.x.max(p.x); bmax.z = bmax.z.max(p.z);
            }
            let s = 0.04;
            if bmax.x - bmin.x > 0.16 && bmax.z - bmin.z > 0.16 {
                self.colliders.push(ColliderBox::new(vec3(bmin.x + s, y0, bmin.z + s), vec3(bmax.x - s, y1, bmax.z - s)));
            }
        }
        let mid_a = (a0 + a1) * 0.5;
        let n_out = vec3(mid_a.cos(), 0.0, mid_a.sin());
        let quads: [([Vec3; 4], Vec3); 6] = [
            ([p_in0 + Vec3::Y * y1, p_in1 + Vec3::Y * y1, p_out1 + Vec3::Y * y1, p_out0 + Vec3::Y * y1], Vec3::Y),
            ([p_in0 + Vec3::Y * y0, p_out0 + Vec3::Y * y0, p_out1 + Vec3::Y * y0, p_in1 + Vec3::Y * y0], Vec3::NEG_Y),
            ([p_out0 + Vec3::Y * y0, p_out1 + Vec3::Y * y0, p_out1 + Vec3::Y * y1, p_out0 + Vec3::Y * y1], n_out),
            ([p_in1 + Vec3::Y * y0, p_in0 + Vec3::Y * y0, p_in0 + Vec3::Y * y1, p_in1 + Vec3::Y * y1], -n_out),
            ([p_in0 + Vec3::Y * y0, p_out0 + Vec3::Y * y0, p_out0 + Vec3::Y * y1, p_in0 + Vec3::Y * y1], vec3(a0.sin(), 0.0, -a0.cos())),
            ([p_out1 + Vec3::Y * y0, p_in1 + Vec3::Y * y0, p_in1 + Vec3::Y * y1, p_out1 + Vec3::Y * y1], vec3(-a1.sin(), 0.0, a1.cos())),
        ];
        for (pts, n) in quads {
            let base = self.verts.len() as u16;
            let uvs = [arch_uv(sw, 0.0, 0.8), arch_uv(sw, 0.8, 0.8), arch_uv(sw, 0.8, 0.0), arch_uv(sw, 0.0, 0.0)];
            for k in 0..4 {
                self.verts.push(Vertex { position: pts[k], uv: uvs[k], color: WHITE.into(), normal: vec4(n.x, n.y, n.z, 0.0) });
            }
            let cross = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
            if cross.dot(n) >= 0.0 {
                self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            } else {
                self.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
            }
        }
    }

    fn add_flat_tri(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, col: Color) {
        self.flush_if_needed();
        let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        let n = if n.y < 0.0 { -n } else { n };
        let base = self.verts.len() as u16;
        let uv = arch_uv(ArchSwatch::BasaltRock, 0.5, 0.5);
        for p in [p0, p1, p2] {
            self.verts.push(Vertex { position: p, uv, color: col.into(), normal: vec4(n.x, n.y, n.z, 0.0) });
        }
        self.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }

    fn add_faceted_boulder(&mut self, c: Vec3, rx: f32, ry: f32, rz: f32, col: Color) {
        self.colliders.push(ColliderBox::new(c - vec3(rx * 0.72, ry * 0.5, rz * 0.72), c + vec3(rx * 0.72, ry * 0.78, rz * 0.72)));
        let top = c + vec3(rx * 0.12, ry, -rz * 0.08);
        let bot = c - vec3(0.0, ry * 0.55, 0.0);
        let ring = [
            c + vec3(rx, ry * 0.10, 0.0),
            c + vec3(rx * 0.25, ry * 0.22, rz * 0.95),
            c + vec3(-rx * 0.88, ry * 0.05, rz * 0.45),
            c + vec3(-rx * 0.75, ry * 0.18, -rz * 0.72),
            c + vec3(rx * 0.35, -ry * 0.05, -rz * 0.92),
        ];
        for i in 0..5 {
            let j = (i + 1) % 5;
            self.add_flat_tri(top, ring[i], ring[j], col);
            self.add_flat_tri(bot, ring[j], ring[i], Color::new(col.r * 0.78, col.g * 0.78, col.b * 0.82, 1.0));
        }
    }

    fn add_coastal_pine(&mut self, base: Vec3, h: f32, lean: Vec2, sway: f32) {
        // Multi-segment tapered 3D trunk
        let segs = 6usize;
        let trunk_h = h * 0.46;
        let trunk_col = Color::new(0.14, 0.10, 0.08, 1.0);
        for s in 0..segs {
            let a0 = (s as f32 / segs as f32) * std::f32::consts::TAU;
            let a1 = ((s + 1) as f32 / segs as f32) * std::f32::consts::TAU;
            let b0 = base + vec3(a0.cos() * 0.22, -0.35, a0.sin() * 0.22);
            let b1 = base + vec3(a1.cos() * 0.22, -0.35, a1.sin() * 0.22);
            let t_off = vec3(lean.x * 0.45 + sway * 0.18, trunk_h, lean.y * 0.45 + sway * 0.12);
            let t0 = base + t_off + vec3(a0.cos() * 0.10, 0.0, a0.sin() * 0.10);
            let t1 = base + t_off + vec3(a1.cos() * 0.10, 0.0, a1.sin() * 0.10);
            self.add_flat_tri(b0, b1, t1, trunk_col);
            self.add_flat_tri(b0, t1, t0, trunk_col);
        }
        self.colliders.push(ColliderBox::new(base - vec3(0.22, 0.3, 0.22), base + vec3(0.22, trunk_h, 0.22)));

        // 5 layered, slightly drooping 8-sided conical needle tiers
        let foliage_cols = [
            Color::new(0.06, 0.13, 0.09, 1.0),
            Color::new(0.08, 0.15, 0.11, 1.0),
            Color::new(0.09, 0.17, 0.12, 1.0),
            Color::new(0.11, 0.19, 0.14, 1.0),
            Color::new(0.13, 0.22, 0.16, 1.0),
        ];
        let f_sides = 8usize;
        for tier in 0..5usize {
            let t = tier as f32;
            let y_rim = base.y + h * (0.24 + t * 0.155);
            let y_tip = y_rim + h * 0.25;
            let rad = h * (0.31 - t * 0.048);
            let off = vec3(lean.x * (0.28 + t * 0.18) + sway * (0.2 + t * 0.16), 0.0, lean.y * (0.28 + t * 0.18) + sway * (0.14 + t * 0.12));
            let apex = vec3(base.x, y_tip, base.z) + off;
            let col = foliage_cols[tier];
            for s in 0..f_sides {
                let a0 = (s as f32 / f_sides as f32) * std::f32::consts::TAU + t * 0.28;
                let a1 = ((s + 1) as f32 / f_sides as f32) * std::f32::consts::TAU + t * 0.28;
                let droop0 = if s % 2 == 0 { -0.14 } else { 0.05 };
                let droop1 = if (s + 1) % 2 == 0 { -0.14 } else { 0.05 };
                let p0 = vec3(base.x + a0.cos() * rad, y_rim + droop0, base.z + a0.sin() * rad) + off * 0.72;
                let p1 = vec3(base.x + a1.cos() * rad, y_rim + droop1, base.z + a1.sin() * rad) + off * 0.72;
                self.add_flat_tri(apex, p0, p1, col);
            }
        }
    }
}

pub const LH_X: f32 = -22.0;
pub const LH_Z: f32 = -34.0;
pub const LH_BASE_Y: f32 = 7.5;

pub fn path_center_x(z: f32) -> f32 {
    let t = ((z - (-26.5)) / (24.0 - (-26.5))).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    let base_x = LH_X + smooth * (12.0 - LH_X);
    base_x + (t * std::f32::consts::PI * 2.0).sin() * 4.5 * (t * (1.0 - t) * 4.0)
}

pub fn terrain_height(x: f32, z: f32) -> f32 {
    let d_tower = vec2(x - LH_X, z - LH_Z).length();
    if d_tower <= 8.8 { return 6.7; }

    if z >= 23.0 && z <= 60.0 && (x - 12.0).abs() <= 4.4 {
        let t = ((60.0 - z) / 37.0).clamp(0.0, 1.0);
        return (-12.0 + t * 13.6).min(1.80);
    }

    let px = path_center_x(z);
    if z >= -27.5 && z <= 24.5 && (x - px).abs() <= 3.0 {
        let t = ((24.0 - z) / 50.5).clamp(0.0, 1.0);
        let smooth_t = t * t * (3.0 - 2.0 * t);
        return 2.95 + smooth_t * (7.25 - 2.95);
    }

    let pier_shelf = if z > 20.0 && z < 62.0 && (x - 12.0).abs() < 16.0 {
        let t = ((62.0 - z) / 42.0).clamp(0.0, 1.0);
        -14.0 + t * 15.6
    } else {
        -99.0
    };

    let r = vec2((x + 4.0) * 0.72, (z + 4.0) * 0.84).length();
    let cove_t = ((15.0 - vec2((x - 12.0) * 0.75, z - 23.5).length()) / 15.0).clamp(0.0, 1.0);
    let relief = (x * 0.048 + (z * 0.036).sin() * 1.9).sin() * 2.4
               + (z * 0.055 - (x * 0.028).cos() * 1.6).cos() * 2.1
               + (x * 0.18).sin() * (z * 0.21).cos() * 0.55;

    let raw = if r <= 48.0 {
        let north_bluff = ((-z + 10.0) / 55.0).clamp(0.0, 1.0);
        let edge_t = ((48.0 - r) / (22.0 - north_bluff * 8.0)).clamp(0.0, 1.0);
        let smooth_e = edge_t * edge_t * (3.0 - 2.0 * edge_t);
        let plateau = 5.4 + north_bluff * 2.4 + relief * (0.35 + north_bluff * 0.35);
        let h = -2.5 + smooth_e * (plateau + 2.5);
        h * (1.0 - cove_t * 0.78) + 1.45 * (cove_t * 0.78)
    } else if r <= 76.0 {
        let t = (r - 48.0) / 28.0;
        -2.5 - t * 13.5 + relief * 0.45
    } else if r <= 128.0 {
        let t = (r - 76.0) / 52.0;
        let cliff = t * t * (3.0 - 2.0 * t);
        -16.0 - cliff * 284.0 + relief * 2.2
    } else {
        -300.0 + relief * 3.2
    };

    raw.max(pier_shelf).clamp(-305.0, 9.2)
}

pub struct RigWorld {
    chunks: Vec<Mesh>,
    pub colliders: Vec<ColliderBox>,
    indoor_zones: Vec<ColliderBox>,
}

impl RigWorld {
    pub fn new() -> Self {
        let tex = build_arch_atlas();
        let mut b = WorldBuilder::new(tex);
        let mut indoor_zones = Vec::new();
        let lh_c = vec3(LH_X, 0.0, LH_Z);

        // Adaptive grid: 6m detail near island/trench + wide outer abyssal floor out to +-1800m (zero map edge!)
        let mut coords = Vec::new();
        let mut cur = -1800.0_f32;
        while cur < 1800.0 {
            let step = if cur.abs() < 95.0 { 7.5 } else if cur.abs() < 280.0 { 16.0 } else { 90.0 };
            let nxt = (cur + step).min(1800.0);
            coords.push((cur, nxt));
            cur = nxt;
        }
        for &(z0, z1) in &coords {
            for &(x0, x1) in &coords {
                let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);

                let p00 = vec3(x0, terrain_height(x0, z0), z0);
                let p10 = vec3(x1, terrain_height(x1, z0), z0);
                let p11 = vec3(x1, terrain_height(x1, z1), z1);
                let p01 = vec3(x0, terrain_height(x0, z1), z1);
                let h_avg = (p00.y + p10.y + p11.y + p01.y) * 0.25;

                let is_path = cz >= -27.0 && cz <= 24.5 && (cx - path_center_x(cz)).abs() <= 2.3;
                let col = if h_avg > 1.8 {
                    if is_path { Color::new(0.18, 0.17, 0.16, 1.0) }
                    else if h_avg > 6.2 { Color::new(0.16, 0.17, 0.19, 1.0) }
                    else { Color::new(0.10, 0.13, 0.10, 1.0) }
                } else if h_avg > -1.2 {
                    Color::new(0.16, 0.15, 0.13, 1.0)
                } else if h_avg > -18.0 {
                    Color::new(0.06, 0.11, 0.13, 1.0)
                } else if h_avg > -65.0 {
                    Color::new(0.025, 0.045, 0.065, 1.0)
                } else {
                    Color::new(0.024, 0.042, 0.058, 1.0)
                };

                b.flush_if_needed();
                let uv = arch_uv(ArchSwatch::BasaltRock, 0.5, 0.5);
                let base_v = b.verts.len() as u16;
                for p in [p00, p01, p11, p10] {
                    let nx = terrain_height(p.x - 1.5, p.z) - terrain_height(p.x + 1.5, p.z);
                    let nz = terrain_height(p.x, p.z - 1.5) - terrain_height(p.x, p.z + 1.5);
                    let n = vec3(nx, 3.0, nz).normalize();
                    b.verts.push(Vertex { position: p, uv, color: col.into(), normal: vec4(n.x, n.y, n.z, 0.0) });
                }
                b.indices.extend_from_slice(&[base_v, base_v + 1, base_v + 2, base_v, base_v + 2, base_v + 3]);
            }
        }

        for st in 0..34usize {
            let t0 = st as f32 / 34.0;
            let t1 = (st + 1) as f32 / 34.0;
            let z_a = 24.0 - t0 * 50.5;
            let z_b = 24.0 - t1 * 50.5;
            let zm = (z_a + z_b) * 0.5;
            let xm = path_center_x(zm);
            let ym = 3.20 + t1 * (LH_BASE_Y - 3.20);
            b.add_box(vec3(xm - 2.1, ym - 0.65, z_b.min(z_a)), vec3(xm + 2.1, ym, z_b.max(z_a)), ArchSwatch::WeatheredStone, true);
        }

        b.add_box(vec3(10.0, 2.90, 24.0), vec3(14.0, 3.2, 58.0), ArchSwatch::TimberPlank, true);
        for pz in [25.0_f32, 30.5, 36.0, 41.5, 47.0, 52.5, 57.5] {
            b.add_box(vec3(10.15, -18.0, pz - 0.24), vec3(10.55, 4.05, pz + 0.24), ArchSwatch::TimberPlank, true);
            b.add_box(vec3(13.45, -18.0, pz - 0.24), vec3(13.85, 4.05, pz + 0.24), ArchSwatch::TimberPlank, true);
            b.add_box(vec3(10.35, 1.5, pz - 0.14), vec3(13.65, 1.75, pz + 0.14), ArchSwatch::TimberPlank, false);
        }
        b.add_box(vec3(10.06, 4.16, 24.3), vec3(10.14, 4.24, 57.7), ArchSwatch::IronRail, true);
        b.add_box(vec3(13.86, 4.16, 24.3), vec3(13.94, 4.24, 57.7), ArchSwatch::IronRail, true);
        b.add_box(vec3(10.7, 1.15, 58.0), vec3(13.3, 1.35, 59.4), ArchSwatch::TimberPlank, true);
        b.add_box(vec3(10.9, -1.5, 59.2), vec3(11.05, 3.2, 59.35), ArchSwatch::IronRail, false);
        b.add_box(vec3(12.95, -1.5, 59.2), vec3(13.10, 3.2, 59.35), ArchSwatch::IronRail, false);

        let boulders = [
            (vec3(-34.0, 7.2, -38.0), 2.8, 2.2, 2.5),
            (vec3(-10.0, 7.0, -40.0), 3.1, 2.4, 2.6),
            (vec3(-38.0, 6.4, -12.0), 2.6, 1.9, 2.8),
            (vec3( 18.0, 5.8, -18.0), 3.2, 2.5, 2.7),
            (vec3( 28.0, 5.2,   4.0), 2.5, 1.8, 2.3),
            (vec3(-18.0, 4.8,  14.0), 2.4, 1.7, 2.1),
            (vec3(  2.0, 3.4,  21.0), 2.1, 1.5, 1.9),
            (vec3( 22.0, 3.3,  20.0), 2.3, 1.6, 2.0),
            (vec3(-22.0, 7.4, -46.0), 3.4, 2.7, 2.8),
        ];
        for (bp, rx, ry, rz) in boulders {
            b.add_faceted_boulder(bp, rx, ry, rz, Color::new(0.13, 0.14, 0.16, 1.0));
        }

        let pines = [
            (vec3(-33.0, 6.8, -24.0), 6.2, vec2(0.85, 0.35)),
            (vec3(-28.0, 6.1,  -8.0), 5.6, vec2(0.80, 0.40)),
            (vec3( -6.0, 6.4, -22.0), 6.8, vec2(0.90, 0.30)),
            (vec3( 14.0, 5.8, -12.0), 6.1, vec2(0.85, 0.45)),
            (vec3( 22.0, 5.3,   2.0), 5.9, vec2(0.75, 0.30)),
            (vec3(-14.0, 5.2,   6.0), 5.4, vec2(0.82, 0.35)),
            (vec3(  4.0, 4.4,  12.0), 5.1, vec2(0.78, 0.32)),
            (vec3(-32.0, 5.0,  10.0), 5.7, vec2(0.88, 0.38)),
            (vec3( 26.0, 4.2,  14.0), 5.3, vec2(0.80, 0.42)),
        ];
        for (pp, h, lean) in pines {
            let on_path = pp.z >= -32.0 && pp.z <= 28.0 && (pp.x - path_center_x(pp.z)).abs() < 6.0;
            let on_pier = pp.z >= 20.0 && pp.z <= 62.0 && (pp.x - 12.0).abs() < 6.0;
            let near_lh = vec2(pp.x - LH_X, pp.z - LH_Z).length() < 11.5;
            if !on_path && !on_pier && !near_lh {
                let gy = terrain_height(pp.x, pp.z);
                b.add_coastal_pine(vec3(pp.x, gy, pp.z), h, lean, 0.35);
            }
        }

        let n_sides = 16usize;
        let d_ang = std::f32::consts::TAU / n_sides as f32;
        for s in 0..n_sides {
            b.add_wedge(lh_c, 0.02, 7.85, s as f32 * d_ang, (s + 1) as f32 * d_ang, 6.7, LH_BASE_Y, ArchSwatch::WeatheredStone, true);
        }

        let tower_tiers: [(f32, f32, f32, ArchSwatch); 6] = [
            (7.5,  14.3, 7.65, ArchSwatch::WeatheredStone),
            (14.3, 21.1, 7.15, ArchSwatch::PaintedMasonry),
            (21.1, 27.9, 6.65, ArchSwatch::PaintedMasonry),
            (27.9, 34.7, 6.15, ArchSwatch::PaintedMasonry),
            (34.7, 41.5, 5.65, ArchSwatch::PaintedMasonry),
            (41.5, 48.3, 5.15, ArchSwatch::PaintedMasonry),
        ];
        let thick = 0.85_f32;
        for (tier_idx, &(y0, y1, r_out, sw)) in tower_tiers.iter().enumerate() {
            let r_in = r_out - thick;
            indoor_zones.push(ColliderBox::new(vec3(LH_X - r_in - 0.3, y0 - 0.1, LH_Z - r_in - 0.3), vec3(LH_X + r_in + 0.3, y1 + 0.2, LH_Z + r_in + 0.3)));
            for s in 0..n_sides {
                let a0 = s as f32 * d_ang;
                let a1 = (s + 1) as f32 * d_ang;
                if tier_idx == 0 && (s == 3 || s == 4) {
                    b.add_wedge(lh_c, r_in, r_out + 0.18, a0, a1, 11.1, y1, ArchSwatch::WeatheredStone, true);
                    continue;
                }
                if tier_idx == 5 && s == 4 {
                    b.add_wedge(lh_c, r_in, r_out, a0, a1, 44.9, y1, sw, true);
                    continue;
                }
                if tier_idx >= 1 && (s == 0 || s == 4 || s == 8 || s == 12) {
                    b.add_wedge(lh_c, r_in, r_out, a0, a1, y0, y0 + 1.6, sw, true);
                    b.add_wedge(lh_c, r_in, r_out, a0, a1, y0 + 4.4, y1, sw, true);
                    let amid = (a0 + a1) * 0.5;
                    b.add_wedge(lh_c, r_in + 0.30, r_in + 0.44, amid - 0.025, amid + 0.025, y0 + 1.6, y0 + 4.4, ArchSwatch::IronRail, false);
                    b.add_wedge(lh_c, r_in + 0.30, r_in + 0.44, a0 + 0.03, a1 - 0.03, y0 + 2.95, y0 + 3.05, ArchSwatch::IronRail, false);
                } else {
                    b.add_wedge(lh_c, r_in, r_out, a0, a1, y0, y1, sw, true);
                }
            }
        }

        for s in 0..n_sides {
            let a0 = s as f32 * d_ang;
            let a1 = (s + 1) as f32 * d_ang;
            b.add_wedge(lh_c, 0.05, 0.85, a0, a1, 7.5, 48.6, ArchSwatch::DarkBrick, true);
        }
        let floor_levels: [(f32, f32); 6] = [(14.3, 6.32), (21.1, 5.82), (27.9, 5.32), (34.7, 4.82), (41.5, 4.32), (48.3, 4.20)];
        for &(fy, r_floor) in &floor_levels {
            for s in 0..n_sides {
                let a0 = s as f32 * d_ang;
                let a1 = (s + 1) as f32 * d_ang;
                if s >= 5 && s <= 7 {
                    b.add_wedge(lh_c, 0.85, r_floor, a0, a1, fy - 0.24, fy, ArchSwatch::TimberPlank, true);
                } else if r_floor > 3.55 {
                    b.add_wedge(lh_c, 3.45, r_floor, a0, a1, fy - 0.24, fy, ArchSwatch::TimberPlank, true);
                }
            }
        }
        for story in 0..6usize {
            let y_base = 7.5 + story as f32 * 6.8;
            let r_outer_tread = (3.10 - story as f32 * 0.06).max(2.70);
            let steps_per_story = 32usize;
            let dy = 6.8 / steps_per_story as f32;
            let ang_start = 6.0 * d_ang;
            let da = (15.0 * d_ang) / steps_per_story as f32;
            for st in 0..steps_per_story {
                let a0 = ang_start + st as f32 * da;
                let a1 = a0 + da * 1.28;
                let top = y_base + (st + 1) as f32 * dy;
                let bot = (top - dy - 0.16).max(y_base);
                b.add_wedge(lh_c, 0.86, r_outer_tread, a0, a1, bot, top, ArchSwatch::TimberPlank, true);
            }
        }

        let (wa0, wa1) = (9.0 * d_ang, 11.2 * d_ang);
        b.add_wedge(lh_c, 5.95, 6.26, wa0, wa1, 14.3, 16.75, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 5.35, 6.26, wa0, wa0 + 0.04, 14.3, 16.75, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.35, 6.26, wa1 - 0.04, wa1, 14.3, 16.75, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.35, 6.26, wa0, wa1, 16.65, 16.75, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.65, 5.95, wa0 + 0.12, wa0 + 0.44, 14.70, 16.35, ArchSwatch::BasaltRock, false);
        b.add_wedge(lh_c, 5.68, 5.96, wa1 - 0.42, wa1 - 0.14, 15.15, 16.15, ArchSwatch::CopperRoof, false);

        let (sa0, sa1) = (12.5 * d_ang, 14.6 * d_ang);
        b.add_wedge(lh_c, 6.12, 6.26, sa0, sa1, 14.3, 16.3, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 5.42, 6.24, sa0, sa1, 15.30, 15.40, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.55, 5.98, sa0 + 0.14, sa0 + 0.48, 15.40, 15.64, ArchSwatch::CopperRoof, false);

        // 5B. LEVEL 2 (y = 21.1): MARITIME LIGHTHOUSE KITCHEN & GALLEY (>= 2.2m clear walkway around stairs)
        let l2_y = 21.1_f32;
        // Curved Galley Countertop, Recessed Stainless Sink, Brass Faucet & Stacked Plates (sectors 9.2 .. 11.6)
        let (ga0, ga1) = (9.2 * d_ang, 11.6 * d_ang);
        b.add_wedge(lh_c, 5.05, 5.76, ga0, ga1, l2_y, l2_y + 0.88, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.98, 5.78, ga0, ga1, l2_y + 0.88, l2_y + 0.94, ArchSwatch::BasaltRock, true);
        let g_mid = (ga0 + ga1) * 0.5;
        // Recessed stainless sink basin + brass faucet spout
        b.add_wedge(lh_c, 5.14, 5.58, g_mid - 0.16, g_mid + 0.16, l2_y + 0.92, l2_y + 0.955, ArchSwatch::IronRail, false);
        b.add_wedge(lh_c, 5.58, 5.66, g_mid - 0.02, g_mid + 0.02, l2_y + 0.94, l2_y + 1.24, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 5.36, 5.62, g_mid - 0.02, g_mid + 0.02, l2_y + 1.20, l2_y + 1.25, ArchSwatch::CopperRoof, false);
        // Stacked ceramic plates & mugs on counter
        b.add_wedge(lh_c, 5.16, 5.44, ga0 + 0.08, ga0 + 0.24, l2_y + 0.94, l2_y + 1.06, ArchSwatch::PaintedMasonry, false);
        b.add_wedge(lh_c, 5.20, 5.34, ga1 - 0.22, ga1 - 0.12, l2_y + 0.94, l2_y + 1.05, ArchSwatch::PaintedMasonry, false);

        // Cast-Iron Marine Stove, Copper Kettle, Iron Skillet & Tapered Exhaust Hood (sectors 13.0 .. 14.6)
        let (st0, st1) = (13.0 * d_ang, 14.6 * d_ang);
        let st_mid = (st0 + st1) * 0.5;
        b.add_wedge(lh_c, 4.96, 5.76, st0, st1, l2_y, l2_y + 0.92, ArchSwatch::IronRail, true);
        // Burner grates & brass knobs
        b.add_wedge(lh_c, 5.04, 5.56, st0 + 0.06, st_mid - 0.04, l2_y + 0.92, l2_y + 0.96, ArchSwatch::BasaltRock, false);
        b.add_wedge(lh_c, 5.04, 5.56, st_mid + 0.04, st1 - 0.06, l2_y + 0.92, l2_y + 0.96, ArchSwatch::BasaltRock, false);
        b.add_wedge(lh_c, 4.91, 4.97, st0 + 0.08, st1 - 0.08, l2_y + 0.76, l2_y + 0.82, ArchSwatch::CopperRoof, false);
        // Copper kettle & cast-iron skillet on burners
        b.add_wedge(lh_c, 5.16, 5.44, st0 + 0.10, st_mid - 0.08, l2_y + 0.96, l2_y + 1.14, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 5.14, 5.46, st_mid + 0.08, st1 - 0.10, l2_y + 0.96, l2_y + 1.02, ArchSwatch::IronRail, false);
        // Tapered sheet-metal exhaust hood ducted into outer wall
        b.add_wedge(lh_c, 4.92, 5.78, st0 - 0.04, st1 + 0.04, l2_y + 2.05, l2_y + 2.38, ArchSwatch::IronRail, false);
        b.add_wedge(lh_c, 5.32, 5.78, st0 + 0.12, st1 - 0.12, l2_y + 2.38, l2_y + 3.05, ArchSwatch::IronRail, false);

        // Wall-Mounted Spice/Ration Shelves & Tall Vintage Marine Icebox (sectors 1.2 .. 3.2)
        let (sh0, sh1) = (1.2 * d_ang, 2.2 * d_ang);
        b.add_wedge(lh_c, 5.34, 5.78, sh0, sh1, l2_y + 1.38, l2_y + 1.45, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.34, 5.78, sh0, sh1, l2_y + 1.88, l2_y + 1.95, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.44, 5.66, sh0 + 0.05, sh0 + 0.16, l2_y + 1.45, l2_y + 1.64, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 5.44, 5.66, sh1 - 0.16, sh1 - 0.05, l2_y + 1.95, l2_y + 2.14, ArchSwatch::PaintedMasonry, false);
        // Tall vintage wooden/steel marine icebox cabinet
        let (ib0, ib1) = (2.4 * d_ang, 3.3 * d_ang);
        b.add_wedge(lh_c, 5.02, 5.76, ib0, ib1, l2_y, l2_y + 1.88, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.98, 5.04, ib0 + 0.04, ib1 - 0.04, l2_y + 0.96, l2_y + 1.80, ArchSwatch::IronRail, false);

        // Rustic Wooden Mess Table, Two Benches, Oil Lantern & Tin Rations on Wide Side (sectors 5.3 .. 7.3)
        let (tb0, tb1) = (5.65 * d_ang, 6.95 * d_ang);
        let tb_mid = (tb0 + tb1) * 0.5;
        b.add_wedge(lh_c, 4.10, 4.88, tb0, tb1, l2_y + 0.72, l2_y + 0.80, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.22, 4.76, tb0 + 0.05, tb0 + 0.12, l2_y, l2_y + 0.72, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.22, 4.76, tb1 - 0.12, tb1 - 0.05, l2_y, l2_y + 0.72, ArchSwatch::TimberPlank, true);
        // Two wooden benches flanking the mess table
        b.add_wedge(lh_c, 3.66, 3.96, tb0 + 0.06, tb1 - 0.06, l2_y + 0.42, l2_y + 0.48, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 5.02, 5.32, tb0 + 0.06, tb1 - 0.06, l2_y + 0.42, l2_y + 0.48, ArchSwatch::TimberPlank, true);
        // Tabletop oil lantern, thermos & tin rations
        b.add_wedge(lh_c, 4.40, 4.58, tb_mid - 0.06, tb_mid + 0.06, l2_y + 0.80, l2_y + 1.06, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 4.30, 4.44, tb0 + 0.16, tb0 + 0.26, l2_y + 0.80, l2_y + 0.98, ArchSwatch::IronRail, false);
        b.add_wedge(lh_c, 4.52, 4.68, tb1 - 0.28, tb1 - 0.16, l2_y + 0.80, l2_y + 0.88, ArchSwatch::PaintedMasonry, false);

        // 5C. LEVEL 3 (y = 27.9): LIGHTHOUSE LIVING QUARTERS (r_wall = 5.30m, >= 2.2m clear ring around stairs)
        let l3_y = 27.9_f32;
        // 4 Built-In Crew Bunk Beds (2 Double-Decker Timber Bunks between window bays: sectors 9.2..11.2 & 12.8..14.8)
        for &(ba0, ba1) in &[(9.2 * d_ang, 11.2 * d_ang), (12.8 * d_ang, 14.8 * d_ang)] {
            // Corner timber posts & solid lower frame collider
            b.add_wedge(lh_c, 4.42, 5.26, ba0, ba0 + 0.07, l3_y, l3_y + 2.25, ArchSwatch::TimberPlank, true);
            b.add_wedge(lh_c, 4.42, 5.26, ba1 - 0.07, ba1, l3_y, l3_y + 2.25, ArchSwatch::TimberPlank, true);
            // Lower bunk mattress, rumpled wool blanket & pillow
            b.add_wedge(lh_c, 4.44, 5.26, ba0, ba1, l3_y + 0.36, l3_y + 0.46, ArchSwatch::TimberPlank, true);
            b.add_wedge(lh_c, 4.48, 5.22, ba0 + 0.07, ba1 - 0.07, l3_y + 0.46, l3_y + 0.58, ArchSwatch::BasaltRock, false);
            b.add_wedge(lh_c, 4.54, 5.14, ba0 + 0.09, ba0 + 0.34, l3_y + 0.58, l3_y + 0.68, ArchSwatch::PaintedMasonry, false);
            // Upper bunk platform, safety guardrail, wool blanket & pillow
            b.add_wedge(lh_c, 4.44, 5.26, ba0, ba1, l3_y + 1.38, l3_y + 1.48, ArchSwatch::TimberPlank, false);
            b.add_wedge(lh_c, 4.48, 5.22, ba0 + 0.07, ba1 - 0.07, l3_y + 1.48, l3_y + 1.60, ArchSwatch::BasaltRock, false);
            b.add_wedge(lh_c, 4.54, 5.14, ba0 + 0.09, ba0 + 0.34, l3_y + 1.60, l3_y + 1.70, ArchSwatch::PaintedMasonry, false);
            b.add_wedge(lh_c, 4.42, 4.48, ba0 + 0.25, ba1 - 0.06, l3_y + 1.60, l3_y + 1.78, ArchSwatch::TimberPlank, false);
        }

        // Brass-Clasped Crew Footlockers at foot of bunks (sectors 8.4..9.0 & 15.0..15.6)
        for &(fa0, fa1) in &[(8.4 * d_ang, 9.0 * d_ang), (15.0 * d_ang, 15.6 * d_ang)] {
            b.add_wedge(lh_c, 4.56, 5.22, fa0, fa1, l3_y, l3_y + 0.48, ArchSwatch::TimberPlank, true);
            b.add_wedge(lh_c, 4.53, 4.58, fa0 + 0.08, fa0 + 0.14, l3_y + 0.24, l3_y + 0.38, ArchSwatch::CopperRoof, false);
            b.add_wedge(lh_c, 4.53, 4.58, fa1 - 0.14, fa1 - 0.08, l3_y + 0.24, l3_y + 0.38, ArchSwatch::CopperRoof, false);
        }

        // Two Tall Louvered Crew Wardrobes hugging curved wall (sectors 1.0..1.9 & 2.1..3.0)
        for &(wa0, wa1) in &[(1.0 * d_ang, 1.9 * d_ang), (2.1 * d_ang, 3.0 * d_ang)] {
            b.add_wedge(lh_c, 4.56, 5.26, wa0, wa1, l3_y, l3_y + 2.15, ArchSwatch::TimberPlank, true);
            let w_mid = (wa0 + wa1) * 0.5;
            b.add_wedge(lh_c, 4.52, 4.57, w_mid - 0.02, w_mid + 0.02, l3_y + 0.10, l3_y + 2.05, ArchSwatch::IronRail, false);
            b.add_wedge(lh_c, 4.50, 4.55, w_mid - 0.07, w_mid - 0.04, l3_y + 0.98, l3_y + 1.14, ArchSwatch::CopperRoof, false);
            b.add_wedge(lh_c, 4.50, 4.55, w_mid + 0.04, w_mid + 0.07, l3_y + 0.98, l3_y + 1.14, ArchSwatch::CopperRoof, false);
        }

        // Keeper's Writing Desk, Chair, Open Journal, Brass Inkwell & Desk Storm Lantern by Window (sectors 5.5..6.8)
        let (da0, da1) = (5.55 * d_ang, 6.75 * d_ang);
        let d_mid = (da0 + da1) * 0.5;
        b.add_wedge(lh_c, 4.46, 5.24, da0, da1, l3_y + 0.72, l3_y + 0.79, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.50, 5.20, da0 + 0.02, da0 + 0.10, l3_y, l3_y + 0.72, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.50, 5.20, da1 - 0.10, da1 - 0.02, l3_y, l3_y + 0.72, ArchSwatch::TimberPlank, true);
        // Wooden desk chair
        b.add_wedge(lh_c, 3.92, 4.34, d_mid - 0.16, d_mid + 0.16, l3_y + 0.42, l3_y + 0.48, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 3.92, 3.98, d_mid - 0.16, d_mid + 0.16, l3_y + 0.48, l3_y + 0.96, ArchSwatch::TimberPlank, false);
        // Open keeper's journal, brass inkwell & low-glow desk storm lantern
        b.add_wedge(lh_c, 4.66, 4.94, d_mid - 0.14, d_mid + 0.12, l3_y + 0.79, l3_y + 0.82, ArchSwatch::PaintedMasonry, false);
        b.add_wedge(lh_c, 4.86, 4.96, d_mid + 0.18, d_mid + 0.26, l3_y + 0.79, l3_y + 0.86, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 4.76, 4.94, da0 + 0.10, da0 + 0.22, l3_y + 0.79, l3_y + 1.04, ArchSwatch::CopperRoof, false);

        // Woven Floor Rug, Coat Hooks with Oilskin Raincoats & Framed Nautical Chart Plaques
        b.add_wedge(lh_c, 3.55, 4.35, 5.2 * d_ang, 7.3 * d_ang, l3_y + 0.004, l3_y + 0.018, ArchSwatch::BasaltRock, false);
        let (hk0, hk1) = (3.2 * d_ang, 3.8 * d_ang);
        b.add_wedge(lh_c, 5.20, 5.28, hk0, hk1, l3_y + 1.65, l3_y + 1.75, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 5.10, 5.22, hk0 + 0.04, hk0 + 0.18, l3_y + 0.72, l3_y + 1.65, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 5.10, 5.22, hk1 - 0.18, hk1 - 0.04, l3_y + 0.78, l3_y + 1.65, ArchSwatch::IronRail, false);
        // Framed nautical chart plaque on curved stone wall
        b.add_wedge(lh_c, 5.22, 5.28, 7.2 * d_ang, 7.8 * d_ang, l3_y + 1.35, l3_y + 2.05, ArchSwatch::PaintedMasonry, false);

        // 5D. LEVEL 4 (y = 34.7): WATCH ROOM / SERVICE ROOM (r_wall = 4.80m, >= 2.2m clear walkway)
        let l4_y = 34.7_f32;
        // Keeper's Watch Desk & Logbook Station facing window bay (sectors 5.5 .. 6.8)
        let (wd0, wd1) = (5.55 * d_ang, 6.75 * d_ang);
        let wd_mid = (wd0 + wd1) * 0.5;
        b.add_wedge(lh_c, 4.02, 4.76, wd0, wd1, l4_y + 0.74, l4_y + 0.81, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.06, 4.72, wd0 + 0.02, wd0 + 0.10, l4_y, l4_y + 0.74, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.06, 4.72, wd1 - 0.10, wd1 - 0.02, l4_y, l4_y + 0.74, ArchSwatch::IronRail, true);
        // Open leather logbook & warm brass storm lantern on watch desk
        b.add_wedge(lh_c, 4.18, 4.46, wd_mid - 0.14, wd_mid + 0.14, l4_y + 0.81, l4_y + 0.85, ArchSwatch::PaintedMasonry, false);
        b.add_wedge(lh_c, 4.24, 4.42, wd0 + 0.10, wd0 + 0.22, l4_y + 0.81, l4_y + 1.08, ArchSwatch::CopperRoof, false);
        // Brass telescope on tripod stand beside watch desk (sector 7.05)
        let (tp0, tp1) = (6.95 * d_ang, 7.25 * d_ang);
        let tp_mid = (tp0 + tp1) * 0.5;
        b.add_wedge(lh_c, 4.18, 4.26, tp_mid - 0.03, tp_mid + 0.03, l4_y, l4_y + 1.28, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 3.85, 4.58, tp_mid - 0.04, tp_mid + 0.04, l4_y + 1.28, l4_y + 1.38, ArchSwatch::CopperRoof, false);
        // Wall-mounted marine barometer & clock gauges
        b.add_wedge(lh_c, 4.70, 4.78, 5.15 * d_ang, 5.45 * d_ang, l4_y + 1.55, l4_y + 1.85, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 4.70, 4.78, 7.35 * d_ang, 7.65 * d_ang, l4_y + 1.55, l4_y + 1.85, ArchSwatch::CopperRoof, false);

        // Spare Optical & Fuel Storage Racks (sectors 9.2 .. 11.4): spare Fresnel prisms, bulbs in crates & fuel canisters
        let (rk0, rk1) = (9.2 * d_ang, 11.4 * d_ang);
        let rk_mid = (rk0 + rk1) * 0.5;
        b.add_wedge(lh_c, 4.12, 4.76, rk0, rk0 + 0.06, l4_y, l4_y + 2.10, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.12, 4.76, rk1 - 0.06, rk1, l4_y, l4_y + 2.10, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.14, 4.76, rk0, rk1, l4_y + 0.65, l4_y + 0.72, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.14, 4.76, rk0, rk1, l4_y + 1.35, l4_y + 1.42, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 4.14, 4.76, rk0, rk1, l4_y + 2.02, l4_y + 2.10, ArchSwatch::TimberPlank, false);
        // Padded wooden crate with spare glass lantern bulbs + curved Fresnel prism spares
        b.add_wedge(lh_c, 4.22, 4.66, rk0 + 0.12, rk_mid - 0.08, l4_y + 0.72, l4_y + 1.06, ArchSwatch::TimberPlank, false);
        b.add_wedge(lh_c, 4.30, 4.56, rk0 + 0.22, rk_mid - 0.18, l4_y + 1.06, l4_y + 1.26, ArchSwatch::PaintedMasonry, false);
        b.add_wedge(lh_c, 4.24, 4.64, rk_mid + 0.08, rk1 - 0.12, l4_y + 1.42, l4_y + 1.78, ArchSwatch::PaintedMasonry, false);
        // Brass oil cans & red/copper kerosene fuel canisters on lower shelf
        b.add_wedge(lh_c, 4.24, 4.60, rk0 + 0.14, rk0 + 0.44, l4_y + 0.02, l4_y + 0.48, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 4.24, 4.60, rk1 - 0.46, rk1 - 0.14, l4_y + 0.02, l4_y + 0.48, ArchSwatch::CopperRoof, false);

        // Compact Iron-Topped Maintenance Workbench & Wooden Stool (sectors 13.0 .. 14.5)
        let (wb0, wb1) = (13.0 * d_ang, 14.5 * d_ang);
        let wb_mid = (wb0 + wb1) * 0.5;
        b.add_wedge(lh_c, 4.06, 4.76, wb0, wb1, l4_y + 0.78, l4_y + 0.85, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.12, 4.72, wb0 + 0.04, wb0 + 0.12, l4_y, l4_y + 0.78, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 4.12, 4.72, wb1 - 0.12, wb1 - 0.04, l4_y, l4_y + 0.78, ArchSwatch::TimberPlank, true);
        // Wrenches, cleaning rags & wooden stool
        b.add_wedge(lh_c, 4.22, 4.52, wb0 + 0.12, wb0 + 0.34, l4_y + 0.85, l4_y + 0.88, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 4.26, 4.48, wb1 - 0.34, wb1 - 0.14, l4_y + 0.85, l4_y + 0.90, ArchSwatch::PaintedMasonry, false);
        b.add_wedge(lh_c, 3.62, 3.92, wb_mid - 0.14, wb_mid + 0.14, l4_y + 0.44, l4_y + 0.50, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 3.70, 3.84, wb_mid - 0.08, wb_mid + 0.08, l4_y, l4_y + 0.44, ArchSwatch::IronRail, false);

        // 5E. LEVEL 5 (y = 41.5): FREE / MULTI-PURPOSE SQUAD STAGING ROOM (r_wall = 4.30m, open center, Widow's Walk door clear)
        let l5_y = 41.5_f32;
        // Two Folding Wooden Utility Tables hugging outer curved wall (sectors 9.2..10.8 & 13.2..14.8)
        for &(ft0, ft1) in &[(9.2 * d_ang, 10.8 * d_ang), (13.2 * d_ang, 14.8 * d_ang)] {
            b.add_wedge(lh_c, 3.68, 4.26, ft0, ft1, l5_y + 0.72, l5_y + 0.78, ArchSwatch::TimberPlank, true);
            b.add_wedge(lh_c, 3.74, 4.22, ft0 + 0.04, ft0 + 0.10, l5_y, l5_y + 0.72, ArchSwatch::IronRail, true);
            b.add_wedge(lh_c, 3.74, 4.22, ft1 - 0.10, ft1 - 0.04, l5_y, l5_y + 0.72, ArchSwatch::IronRail, true);
        }
        // Modular Steel Pegboard & Wall Shelving above utility table (sectors 9.3..10.7)
        b.add_wedge(lh_c, 4.20, 4.27, 9.3 * d_ang, 10.7 * d_ang, l5_y + 1.15, l5_y + 1.85, ArchSwatch::IronRail, false);
        b.add_wedge(lh_c, 3.96, 4.26, 9.3 * d_ang, 10.7 * d_ang, l5_y + 1.92, l5_y + 1.98, ArchSwatch::TimberPlank, false);
        // Stacked Empty Wooden Supply Crates in perimeter corner (sectors 11.2..12.1)
        let (cr0, cr1) = (11.2 * d_ang, 12.1 * d_ang);
        b.add_wedge(lh_c, 3.72, 4.26, cr0, cr1, l5_y, l5_y + 0.54, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 3.78, 4.24, cr0 + 0.06, cr1 - 0.08, l5_y + 0.54, l5_y + 1.04, ArchSwatch::TimberPlank, true);
        // Wall-Mounted Chalkboard / Island Tactical Map Frame (sectors 13.4..14.6)
        b.add_wedge(lh_c, 4.20, 4.27, 13.4 * d_ang, 14.6 * d_ang, l5_y + 1.10, l5_y + 1.95, ArchSwatch::BasaltRock, false);
        b.add_wedge(lh_c, 4.18, 4.26, 13.4 * d_ang, 14.6 * d_ang, l5_y + 1.06, l5_y + 1.12, ArchSwatch::TimberPlank, false);

        // 5F. GROUND FLOOR (y = 7.5): 4 HEAVY MARITIME STORAGE CHESTS & SUBMARINE FABRICATION GANTRY
        let gf_y = LH_BASE_Y;
        // 4 Heavy Maritime Storage Chests (1.3m x 0.7m x 0.7m with brass latches & corner brackets) in wall bays
        for &(ca0, ca1) in &[
            (1.15 * d_ang, 1.85 * d_ang),
            (2.05 * d_ang, 2.75 * d_ang),
            (13.10 * d_ang, 13.80 * d_ang),
            (14.00 * d_ang, 14.70 * d_ang),
        ] {
            b.add_wedge(lh_c, 5.95, 6.72, ca0, ca1, gf_y, gf_y + 0.72, ArchSwatch::TimberPlank, true);
            // Iron corner brackets & brass front latch
            b.add_wedge(lh_c, 5.92, 6.74, ca0, ca0 + 0.04, gf_y, gf_y + 0.74, ArchSwatch::IronRail, false);
            b.add_wedge(lh_c, 5.92, 6.74, ca1 - 0.04, ca1, gf_y, gf_y + 0.74, ArchSwatch::IronRail, false);
            let cm = (ca0 + ca1) * 0.5;
            b.add_wedge(lh_c, 5.90, 5.96, cm - 0.04, cm + 0.04, gf_y + 0.42, gf_y + 0.62, ArchSwatch::CopperRoof, false);
        }

        // Stacked Wooden Salvage Crates, Coiled Mooring Ropes & Wall Depth-Gauge Board (sectors 0.1..1.0 & 14.9..15.8)
        b.add_wedge(lh_c, 5.90, 6.74, 0.15 * d_ang, 0.95 * d_ang, gf_y, gf_y + 0.62, ArchSwatch::TimberPlank, true);
        b.add_wedge(lh_c, 6.02, 6.70, 0.25 * d_ang, 0.85 * d_ang, gf_y + 0.62, gf_y + 1.18, ArchSwatch::TimberPlank, true);
        // Coiled mooring ropes & wall-mounted diving bell / depth gauge board
        b.add_wedge(lh_c, 5.88, 6.46, 15.05 * d_ang, 15.55 * d_ang, gf_y, gf_y + 0.34, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 6.68, 6.76, 15.0 * d_ang, 15.8 * d_ang, gf_y + 1.25, gf_y + 2.15, ArchSwatch::PaintedMasonry, false);
        b.add_wedge(lh_c, 6.64, 6.70, 15.15 * d_ang, 15.35 * d_ang, gf_y + 1.55, gf_y + 1.85, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 6.64, 6.70, 15.45 * d_ang, 15.65 * d_ang, gf_y + 1.55, gf_y + 1.85, ArchSwatch::CopperRoof, false);

        // Steel Dry-Dock Fabrication Cradle, Overhead Chain Hoist Frame & Yellow Deep-Sea Sub Hull (wide bay: sectors 8.6..11.4)
        let (ga0, ga1) = (8.8 * d_ang, 11.2 * d_ang);
        let gm = (ga0 + ga1) * 0.5;
        // Steel dry-dock cradle rails & overhead hoist gantry uprights
        b.add_wedge(lh_c, 4.75, 6.45, ga0 + 0.12, ga0 + 0.22, gf_y, gf_y + 0.58, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.75, 6.45, ga1 - 0.22, ga1 - 0.12, gf_y, gf_y + 0.58, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.65, 4.82, ga0 + 0.06, ga0 + 0.16, gf_y, gf_y + 2.85, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.65, 4.82, ga1 - 0.16, ga1 - 0.06, gf_y, gf_y + 2.85, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.65, 6.55, ga0 + 0.06, ga1 - 0.06, gf_y + 2.75, gf_y + 2.90, ArchSwatch::IronRail, false);
        // Empty Steel Dry-Dock Cradle Crossbeams & Glowing Submarine Fabrication Terminal Console
        b.add_wedge(lh_c, 4.85, 6.35, ga0 + 0.10, ga1 - 0.10, gf_y + 0.36, gf_y + 0.48, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.35, 4.72, gm - 0.28, gm + 0.28, gf_y, gf_y + 1.05, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 4.38, 4.68, gm - 0.22, gm + 0.22, gf_y + 1.05, gf_y + 1.24, ArchSwatch::CopperRoof, false);
        let (ub0, ub1) = (11.35 * d_ang, 12.10 * d_ang);
        b.add_wedge(lh_c, 5.05, 5.80, ub0, ub1, gf_y, gf_y + 1.12, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 5.00, 5.42, ub0 + 0.06, ub1 - 0.06, gf_y + 1.12, gf_y + 1.36, ArchSwatch::CopperRoof, false);

        // Reinforced Pressure-Hull Upgrade Station beside Ground Floor Gantry (sector 11.7)
        let (ug0, ug1) = (11.45 * d_ang, 12.15 * d_ang);
        b.add_wedge(lh_c, 5.10, 5.85, ug0, ug1, gf_y, gf_y + 1.18, ArchSwatch::IronRail, true);
        b.add_wedge(lh_c, 5.05, 5.45, ug0 + 0.06, ug1 - 0.06, gf_y + 1.18, gf_y + 1.42, ArchSwatch::CopperRoof, false);
        b.add_wedge(lh_c, 5.45, 5.82, ug0 + 0.08, ug1 - 0.08, gf_y + 1.18, gf_y + 1.88, ArchSwatch::BasaltRock, false);

        for s in 0..n_sides {
            let a0 = s as f32 * d_ang;
            let a1 = (s + 1) as f32 * d_ang;
            b.add_wedge(lh_c, 4.30, 6.45, a0, a1, 40.75, 41.5, ArchSwatch::WeatheredStone, true);
            b.add_wedge(lh_c, 6.30, 6.42, a0, a1, 42.55, 42.68, ArchSwatch::IronRail, true);
            b.add_wedge(lh_c, 6.32, 6.40, a0, a0 + 0.04, 41.5, 42.6, ArchSwatch::IronRail, false);
        }
        indoor_zones.push(ColliderBox::new(vec3(LH_X - 4.2, 48.2, LH_Z - 4.2), vec3(LH_X + 4.2, 52.8, LH_Z + 4.2)));
        for s in 0..n_sides {
            let a0 = s as f32 * d_ang;
            let a1 = (s + 1) as f32 * d_ang;
            b.add_wedge(lh_c, 3.80, 4.35, a0, a1, 48.3, 49.25, ArchSwatch::IronRail, true);
            b.add_wedge(lh_c, 3.92, 4.16, a0, a0 + 0.06, 49.25, 52.4, ArchSwatch::IronRail, true);
            let amid = (a0 + a1) * 0.5;
            let gx = LH_X + amid.cos() * 4.02;
            let gz = LH_Z + amid.sin() * 4.02;
            b.colliders.push(ColliderBox::new(vec3(gx - 0.55, 48.3, gz - 0.55), vec3(gx + 0.55, 52.4, gz + 0.55)));
        }
        for &(y0, y1, r0, r1) in &[(52.4_f32, 53.0_f32, 4.85_f32, 4.45_f32), (53.0, 54.4, 4.45, 3.10), (54.4, 55.8, 3.10, 1.55), (55.8, 56.9, 1.55, 0.30)] {
            for s in 0..n_sides {
                let a0 = s as f32 * d_ang;
                let a1 = (s + 1) as f32 * d_ang;
                b.add_wedge(lh_c, 0.05, (r0 + r1) * 0.5, a0, a1, y0, y1, ArchSwatch::CopperRoof, false);
            }
        }
        b.add_box(vec3(LH_X - 0.09, 56.9, LH_Z - 0.09), vec3(LH_X + 0.09, 58.8, LH_Z + 0.09), ArchSwatch::IronRail, false);

        let (chunks, colliders) = b.finish();
        Self { chunks, colliders, indoor_zones }
    }

    pub fn draw_lantern_glass_and_fresnel(&self, time: f32) {
        gl_use_default_material();
        let mut verts = Vec::new();
        let mut indices = Vec::new();
        let n_sides = 16usize;
        let d_ang = std::f32::consts::TAU / n_sides as f32;

        let ped_col = Color::new(0.12, 0.14, 0.17, 1.0);
        let gear_col = Color::new(0.24, 0.21, 0.16, 1.0);
        for &(py0, py1, pr, col) in &[
            (48.30_f32, 48.65_f32, 0.78_f32, ped_col),
            (48.65_f32, 49.75_f32, 0.44_f32, ped_col),
            (49.75_f32, 50.12_f32, 0.58_f32, gear_col),
        ] {
            for s in 0..16usize {
                let pa0 = (s as f32 / 16.0) * std::f32::consts::TAU;
                let pa1 = ((s + 1) as f32 / 16.0) * std::f32::consts::TAU;
                let q = [
                    vec3(LH_X + pa0.cos() * pr, py0, LH_Z + pa0.sin() * pr),
                    vec3(LH_X + pa1.cos() * pr, py0, LH_Z + pa1.sin() * pr),
                    vec3(LH_X + pa1.cos() * pr, py1, LH_Z + pa1.sin() * pr),
                    vec3(LH_X + pa0.cos() * pr, py1, LH_Z + pa0.sin() * pr),
                ];
                let pb = verts.len() as u16;
                for p in q { verts.push(Vertex { position: p, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) }); }
                indices.extend_from_slice(&[pb, pb + 1, pb + 2, pb, pb + 2, pb + 3]);
            }
        }

        let warm_win = Color::new(1.0, 0.745, 0.42, 0.48);
        let tier_dims: [(f32, f32); 5] = [(14.3, 6.72), (21.1, 6.22), (27.9, 5.72), (34.7, 5.22), (41.5, 4.72)];
        for &(y0, r_w) in &tier_dims {
            for s in [0usize, 4, 8, 12] {
                let a0 = s as f32 * d_ang + 0.05;
                let a1 = (s + 1) as f32 * d_ang - 0.05;
                let p0 = vec3(LH_X + a0.cos() * r_w, y0 + 1.6, LH_Z + a0.sin() * r_w);
                let p1 = vec3(LH_X + a1.cos() * r_w, y0 + 1.6, LH_Z + a1.sin() * r_w);
                let p2 = vec3(LH_X + a1.cos() * r_w, y0 + 3.95, LH_Z + a1.sin() * r_w);
                let p3 = vec3(LH_X + a0.cos() * r_w, y0 + 3.95, LH_Z + a0.sin() * r_w);
                let base = verts.len() as u16;
                for p in [p0, p1, p2, p3] {
                    verts.push(Vertex { position: p, uv: Vec2::ZERO, color: warm_win.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                }
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }

        let glass_col = Color::new(0.95, 0.98, 1.0, 0.42);
        let r_g = 4.02_f32;
        for s in 0..n_sides {
            let a0 = s as f32 * d_ang + 0.06;
            let a1 = (s + 1) as f32 * d_ang;
            let p0 = vec3(LH_X + a0.cos() * r_g, 49.25, LH_Z + a0.sin() * r_g);
            let p1 = vec3(LH_X + a1.cos() * r_g, 49.25, LH_Z + a1.sin() * r_g);
            let p2 = vec3(LH_X + a1.cos() * r_g, 52.40, LH_Z + a1.sin() * r_g);
            let p3 = vec3(LH_X + a0.cos() * r_g, 52.40, LH_Z + a0.sin() * r_g);
            let base = verts.len() as u16;
            for p in [p0, p1, p2, p3] {
                verts.push(Vertex { position: p, uv: Vec2::ZERO, color: glass_col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
            }
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }

        let ang = time * 0.45;
        let cy = 50.55_f32;
        let brass = Color::new(0.68, 0.52, 0.22, 0.96);
        let glass_prism = Color::new(0.88, 0.95, 1.0, 0.42);
        let bullseye_col = Color::new(1.0, 0.99, 0.94, 0.98);

        for &(ry, rh) in &[(cy - 0.55, 0.08), (cy + 0.47, 0.08)] {
            for s in 0..16usize {
                let sa0 = ang + (s as f32 / 16.0) * std::f32::consts::TAU;
                let sa1 = ang + ((s + 1) as f32 / 16.0) * std::f32::consts::TAU;
                let r_b = 0.56_f32;
                let q = [
                    vec3(LH_X + sa0.cos() * r_b, ry, LH_Z + sa0.sin() * r_b),
                    vec3(LH_X + sa1.cos() * r_b, ry, LH_Z + sa1.sin() * r_b),
                    vec3(LH_X + sa1.cos() * r_b, ry + rh, LH_Z + sa1.sin() * r_b),
                    vec3(LH_X + sa0.cos() * r_b, ry + rh, LH_Z + sa0.sin() * r_b),
                ];
                let b_idx = verts.len() as u16;
                for p in q { verts.push(Vertex { position: p, uv: Vec2::ZERO, color: brass.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) }); }
                indices.extend_from_slice(&[b_idx, b_idx + 1, b_idx + 2, b_idx, b_idx + 2, b_idx + 3]);
            }
        }

        for tier in 0..5usize {
            let y0 = cy - 0.47 + tier as f32 * 0.188;
            let y1 = y0 + 0.175;
            let r_tier = 0.54 - ((tier as f32 - 2.0).abs() * 0.025);
            for s in 0..16usize {
                let sa0 = ang + (s as f32 / 16.0) * std::f32::consts::TAU;
                let sa1 = ang + ((s + 1) as f32 / 16.0) * std::f32::consts::TAU;
                let is_lens = (s == 0 || s == 1) && (tier >= 1 && tier <= 3);
                let col = if is_lens { bullseye_col } else { glass_prism };
                let q = [
                    vec3(LH_X + sa0.cos() * r_tier, y0, LH_Z + sa0.sin() * r_tier),
                    vec3(LH_X + sa1.cos() * r_tier, y0, LH_Z + sa1.sin() * r_tier),
                    vec3(LH_X + sa1.cos() * r_tier, y1, LH_Z + sa1.sin() * r_tier),
                    vec3(LH_X + sa0.cos() * r_tier, y1, LH_Z + sa0.sin() * r_tier),
                ];
                let b_idx = verts.len() as u16;
                for p in q { verts.push(Vertex { position: p, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) }); }
                indices.extend_from_slice(&[b_idx, b_idx + 1, b_idx + 2, b_idx, b_idx + 2, b_idx + 3]);
            }
        }

        for s in 0..12usize {
            let sa0 = (s as f32 / 12.0) * std::f32::consts::TAU;
            let sa1 = ((s + 1) as f32 / 12.0) * std::f32::consts::TAU;
            let r_c = 0.42_f32;
            let q = [
                vec3(LH_X + sa0.cos() * r_c, cy - 0.32, LH_Z + sa0.sin() * r_c),
                vec3(LH_X + sa1.cos() * r_c, cy - 0.32, LH_Z + sa1.sin() * r_c),
                vec3(LH_X + sa1.cos() * r_c, cy + 0.32, LH_Z + sa1.sin() * r_c),
                vec3(LH_X + sa0.cos() * r_c, cy + 0.32, LH_Z + sa0.sin() * r_c),
            ];
            let cb = verts.len() as u16;
            for p in q { verts.push(Vertex { position: p, uv: Vec2::ZERO, color: WHITE.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) }); }
            indices.extend_from_slice(&[cb, cb + 1, cb + 2, cb, cb + 2, cb + 3]);
        }

        draw_mesh(&Mesh { vertices: verts, indices, texture: None });
    }

    pub fn is_indoors(&self, pt: Vec3) -> bool {
        self.indoor_zones.iter().any(|z| {
            pt.x >= z.min.x && pt.x <= z.max.x
                && pt.y >= z.min.y && pt.y <= z.max.y
                && pt.z >= z.min.z && pt.z <= z.max.z
        })
    }

    pub fn draw(&self) {
        for chunk in &self.chunks {
            draw_mesh(chunk);
        }
    }

    pub fn resolve_walk(&self, pos: &mut Vec3, vel: &mut Vec3, radius: f32, height: f32) -> bool {
        let step_limit = 0.45_f32;
        for c in &self.colliders {
            if pos.y + height <= c.min.y + 0.02 || pos.y >= c.max.y - 0.02 { continue; }
            let step_up = c.max.y - pos.y;
            if step_up > 0.0 && step_up <= step_limit && vel.y <= 0.5 {
                let cx = pos.x.clamp(c.min.x, c.max.x);
                let cz = pos.z.clamp(c.min.z, c.max.z);
                if vec2(pos.x - cx, pos.z - cz).length_squared() < radius * radius {
                    pos.y = c.max.y;
                    if vel.y < 0.0 { vel.y = 0.0; }
                    continue;
                }
            }
            let cx = pos.x.clamp(c.min.x, c.max.x);
            let cz = pos.z.clamp(c.min.z, c.max.z);
            let dx = pos.x - cx;
            let dz = pos.z - cz;
            let dist_sq = dx * dx + dz * dz;
            if dist_sq < radius * radius {
                let dist = dist_sq.sqrt();
                if dist > 0.0001 {
                    let push = (radius - dist) / dist;
                    pos.x += dx * push;
                    pos.z += dz * push;
                } else {
                    pos.x += radius;
                }
            }
        }
        let mut grounded = false;
        for c in &self.colliders {
            let cx = pos.x.clamp(c.min.x, c.max.x);
            let cz = pos.z.clamp(c.min.z, c.max.z);
            if vec2(pos.x - cx, pos.z - cz).length_squared() >= (radius * 0.85).powi(2) { continue; }
            if vel.y <= 0.0 && pos.y >= c.max.y - 0.35 && pos.y <= c.max.y + 0.06 {
                pos.y = c.max.y;
                vel.y = 0.0;
                grounded = true;
            }
            if vel.y > 0.0 && pos.y + height >= c.min.y && pos.y < c.min.y {
                pos.y = c.min.y - height;
                vel.y = 0.0;
            }
        }
        grounded
    }

    pub fn resolve_swim(&self, pos: &mut Vec3, radius: f32) {
        for c in &self.colliders {
            let closest = pos.clamp(c.min, c.max);
            let diff = *pos - closest;
            let dist_sq = diff.length_squared();
            if dist_sq < radius * radius {
                let dist = dist_sq.sqrt();
                if dist > 0.0001 { *pos += (diff / dist) * (radius - dist); }
                else { pos.y = c.max.y + radius; }
            }
        }
    }
}
















