use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gender { Male, Female }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GearMode { SurfaceWetsuit, DivingGear }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stance { Stand, Walk, Run, Crouch, Jump, Swim }

pub const BONE_COUNT: usize = 22;
pub const B_ROOT: usize = 0;
pub const B_PELVIS: usize = 1;
pub const B_SPINE1: usize = 2;
pub const B_SPINE2: usize = 3;
pub const B_NECK: usize = 4;
pub const B_HEAD: usize = 5;
pub const B_L_CLAV: usize = 6;
pub const B_L_UARM: usize = 7;
pub const B_L_FARM: usize = 8;
pub const B_L_HAND: usize = 9;
pub const B_R_CLAV: usize = 10;
pub const B_R_UARM: usize = 11;
pub const B_R_FARM: usize = 12;
pub const B_R_HAND: usize = 13;
pub const B_L_THIGH: usize = 14;
pub const B_L_CALF: usize = 15;
pub const B_L_FOOT: usize = 16;
pub const B_R_THIGH: usize = 17;
pub const B_R_CALF: usize = 18;
pub const B_R_FOOT: usize = 19;
pub const B_L_FIN: usize = 20;
pub const B_R_FIN: usize = 21;

/// Swatch UV coordinates inside the 256x256 procedural atlas (4x4 grid of 64x64 tiles)
#[derive(Clone, Copy)]
pub enum Swatch {
    Neoprene = 0,     // #181c22 with subtle hex micro-grain
    NeopreneDark = 1, // #101318 stitched seam / zipper
    AccentTeal = 2,   // #1fa2b8 Male tactical trim
    AccentOrange = 3, // #e86a24 Female / safety trim
    SkinMale = 4,     // Warm natural tone
    SkinFemale = 5,   // Warm natural tone
    HairMale = 6,     // Textured dark hair
    HairFemale = 7,   // Textured chestnut hair
    BootRubber = 8,   // Matte dark rubber & fins
    TankMetal = 9,    // Scuba tank brushed yellow-gold / aluminum
    BrassValve = 10,  // Brass/chrome valve & dive computer bezel
    VisorGlass = 11,  // Translucent cyan tinted glass
    LeadWeight = 12,  // Matte grey lead weight blocks
    FaceMale = 13,    // Stylized male eyes, brows, nose & mouth shading
    FaceFemale = 14,  // Stylized female arched brows, eyes, cheeks & lips
}

fn swatch_uv(sw: Swatch, u_local: f32, v_local: f32) -> Vec2 {
    let idx = sw as usize;
    let col = (idx % 4) as f32 * 0.25;
    let row = (idx / 4) as f32 * 0.25;
    vec2(col + 0.03 + u_local.clamp(0.0, 1.0) * 0.19, row + 0.03 + v_local.clamp(0.0, 1.0) * 0.19)
}


fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}
fn build_character_atlas() -> Texture2D {
    let mut img = Image::gen_image_color(256, 256, BLACK);
    for idx in 0..15 {
        let tx = (idx % 4) * 64;
        let ty = (idx / 4) * 64;
        for y in 0..64 {
            for x in 0..64 {
                let fx = x as f32 / 63.0;
                let fy = y as f32 / 63.0;
                let weave = ((((x / 2) ^ (y / 2)) & 1) as f32 - 0.5) * 0.045;
                let stitch = if (x == 6 || x == 57) && (y % 4 < 2) { 0.14 } else { 0.0 };
                let cyl_highlight = (1.0 - ((fx - 0.35).abs() * 2.2).clamp(0.0, 1.0)).powf(2.0);
                let visor_glint = (1.0 - (((fx + fy) * 0.5 - 0.38).abs() * 5.5).clamp(0.0, 1.0)).powf(2.0);
                let grad = (fy - 0.5) * 0.07;
                let c = match idx {
                    0 => Color::new(0.095 + weave, 0.112 + weave, 0.135 + weave, 1.0),
                    1 => Color::new(0.062 + weave * 0.6 + stitch * 0.4, 0.075 + weave * 0.6 + stitch * 0.5, 0.095 + weave * 0.6 + stitch * 0.6, 1.0),
                    2 => Color::new(0.11 + grad + stitch, 0.64 + grad + stitch, 0.74 + grad + stitch, 1.0),
                    3 => Color::new(0.92 + grad, 0.42 + grad + stitch * 0.5, 0.14 + grad, 1.0),
                    4 => Color::new(0.78 + grad, 0.61 + grad, 0.50 + grad, 1.0),
                    5 => Color::new(0.84 + grad, 0.69 + grad, 0.59 + grad, 1.0),
                    6 => Color::new(0.11 + weave, 0.095 + weave, 0.085 + weave, 1.0),
                    7 => Color::new(0.30 + weave, 0.18 + weave, 0.12 + weave, 1.0),
                    8 => Color::new(0.085 + weave * 0.5, 0.095 + weave * 0.5, 0.115 + weave * 0.5, 1.0),
                    9 => Color::new(0.76 + cyl_highlight * 0.24, 0.60 + cyl_highlight * 0.22, 0.15 + cyl_highlight * 0.12, 1.0),
                    10 => Color::new(0.70 + cyl_highlight * 0.28, 0.73 + cyl_highlight * 0.26, 0.78 + cyl_highlight * 0.22, 1.0),
                    11 => Color::new(0.26 + visor_glint * 0.55, 0.70 + visor_glint * 0.28, 0.88 + visor_glint * 0.12, 0.88),
                    12 => Color::new(0.32 + weave, 0.35 + weave, 0.39 + weave, 1.0),
                    13 | 14 => {
                        let is_f = idx == 14;
                        let mut col = if is_f { Color::new(0.85, 0.70, 0.60, 1.0) } else { Color::new(0.79, 0.62, 0.51, 1.0) };
                        // Soft skin ambient occlusion (eye sockets, under-nose shadow, chin crease, cheek warmth)
                        let socket_ao = (1.0 - (((fx - 0.5).abs() - 0.17).abs() * 6.5 + (fy - 0.48).abs() * 7.5).clamp(0.0, 1.0)).powf(1.6);
                        let under_nose = (1.0 - ((fx - 0.5).abs() * 11.0 + (fy - 0.65).abs() * 14.0).clamp(0.0, 1.0)).powf(1.5);
                        let chin_ao = (1.0 - ((fx - 0.5).abs() * 6.0 + (fy - 0.84).abs() * 11.0).clamp(0.0, 1.0)).powf(1.5);
                        let cheek = 1.0 - (((fx - 0.5).abs() - 0.25).abs() * 5.0 + (fy - 0.58).abs() * 4.5).clamp(0.0, 1.0);
                        let ao = socket_ao * 0.11 + under_nose * 0.12 + chin_ao * 0.08;
                        col.r = (col.r - ao + cheek * if is_f { 0.07 } else { 0.03 }).clamp(0.0, 1.0);
                        col.g = (col.g - ao * 1.15 - cheek * 0.015).clamp(0.0, 1.0);
                        col.b = (col.b - ao * 1.25 - cheek * 0.015).clamp(0.0, 1.0);

                        // Natural curved eyebrows (at ~43% down full head height)
                        let bx = (fx - 0.5).abs();
                        let by = if is_f { 0.425 + (bx - 0.16).abs() * 0.16 } else { 0.440 + (bx - 0.15).max(0.0) * 0.06 };
                        if bx > 0.075 && bx < 0.275 && (fy - by).abs() < (if is_f { 0.012 } else { 0.018 }) {
                            let brow_c = if is_f { Color::new(0.28, 0.17, 0.11, 1.0) } else { Color::new(0.14, 0.11, 0.09, 1.0) };
                            col = lerp_color(col, brow_c, 0.82);
                        }

                        // Expressive almond eyes at ~50% full head height (sclera + upper lash + iris + catchlight)
                        let edx = (fx - 0.5).abs() - 0.172;
                        let edy = fy - 0.500;
                        let eye_d = (edx * 1.05).hypot(edy * 2.1);
                        if eye_d < 0.056 {
                            col = Color::new(0.93, 0.94, 0.96, 1.0);
                            if eye_d < 0.034 {
                                col = if is_f { Color::new(0.16, 0.28, 0.34, 1.0) } else { Color::new(0.14, 0.18, 0.22, 1.0) };
                            }
                            if eye_d < 0.016 { col = Color::new(0.06, 0.07, 0.09, 1.0); }
                            if (edx + 0.010).hypot(edy + 0.010) < 0.010 { col = WHITE; }
                            if edy < -0.014 { col = lerp_color(col, Color::new(0.10, 0.09, 0.11, 1.0), 0.78); } // Upper lash line
                        }

                        // Soft natural lips at ~73% full head height
                        let lx = (fx - 0.5).abs();
                        let ly = fy - 0.735;
                        let lip_w = if is_f { 0.088 } else { 0.098 };
                        let lip_h = if is_f { 0.022 } else { 0.017 };
                        if lx < lip_w && ly.abs() < lip_h {
                            let t = 1.0 - (lx / lip_w).powf(2.0);
                            if ly.abs() < lip_h * t {
                                let lip_c = if is_f { Color::new(0.68, 0.38, 0.38, 1.0) } else { Color::new(0.58, 0.39, 0.35, 1.0) };
                                let crease = if ly.abs() < 0.003 { 0.72 } else { 1.0 };
                                col = lerp_color(col, Color::new(lip_c.r * crease, lip_c.g * crease, lip_c.b * crease, 1.0), 0.78);
                            }
                        }
                        col
                    }                    _ => BLACK,
                };
                img.set_pixel((tx + x) as u32, (ty + y) as u32, c);
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

#[derive(Clone, Copy)]
struct SkinnedVert {
    bind_pos: Vec3,
    bind_norm: Vec3,
    uv: Vec2,
    b0: u8,
    w0: f32,
    b1: u8,
    w1: f32,
    is_dive_only: bool,
    is_surface_only: bool,
}

struct RigMesh {
    verts: Vec<SkinnedVert>,
    indices: Vec<u16>,
}

impl RigMesh {
    fn new() -> Self { Self { verts: Vec::new(), indices: Vec::new() } }

    fn add_loft(&mut self, rings: &[(Vec3, f32, f32, u8, f32, u8, f32, Swatch)], segs: usize, dive_only: bool, surf_only: bool) {
        let base_idx = self.verts.len() as u16;
        let ring_count = rings.len();
        for (ri, &(center, rx, rz, b0, w0, b1, w1, sw)) in rings.iter().enumerate() {
            let v_t = ri as f32 / (ring_count.max(2) - 1) as f32;
            for s in 0..segs {
                let u_t = s as f32 / segs as f32;
                let ang = u_t * std::f32::consts::TAU;
                self.verts.push(SkinnedVert {
                    bind_pos: center + vec3(ang.cos() * rx, 0.0, ang.sin() * rz),
                    bind_norm: Vec3::ZERO,
                    uv: swatch_uv(sw, u_t, v_t),
                    b0, w0, b1, w1,
                    is_dive_only: dive_only,
                    is_surface_only: surf_only,
                });
            }
        }
        let s_u16 = segs as u16;
        for r in 0..(ring_count as u16 - 1) {
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                let (i00, i10) = (base_idx + r * s_u16 + s, base_idx + r * s_u16 + sn);
                let (i01, i11) = (base_idx + (r + 1) * s_u16 + s, base_idx + (r + 1) * s_u16 + sn);
                self.indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
            }
        }
        for tri in self.indices[self.indices.len() - (ring_count - 1) * segs * 6..].chunks(3) {
            let &[i0, i1, i2] = tri else { continue };
            let (a, b, c) = (self.verts[i0 as usize].bind_pos, self.verts[i1 as usize].bind_pos, self.verts[i2 as usize].bind_pos);
            let n = (b - a).cross(c - a);
            for &idx in tri { self.verts[idx as usize].bind_norm += n; }
        }
        for v in &mut self.verts[base_idx as usize..] { v.bind_norm = v.bind_norm.normalize_or_zero(); }
    }

    fn add_horizontal_foot(&mut self, stations: &[(f32, f32, f32, f32, u8, f32, u8, f32, Swatch)], cx: f32, segs: usize, dive_only: bool, surf_only: bool) {
        let base_idx = self.verts.len() as u16;
        let count = stations.len();
        for (ri, &(z, y_bot, y_top, rx, b0, w0, b1, w1, sw)) in stations.iter().enumerate() {
            let v_t = ri as f32 / (count.max(2) - 1) as f32;
            let (cy, ry) = ((y_bot + y_top) * 0.5, (y_top - y_bot) * 0.5);
            for s in 0..segs {
                let u_t = s as f32 / segs as f32;
                let ang = u_t * std::f32::consts::TAU;
                let sy = if ang.sin() < 0.0 { y_bot } else { cy + ang.sin() * ry };
                self.verts.push(SkinnedVert {
                    bind_pos: vec3(cx + ang.cos() * rx, sy, z),
                    bind_norm: Vec3::ZERO,
                    uv: swatch_uv(sw, u_t, v_t),
                    b0, w0, b1, w1,
                    is_dive_only: dive_only,
                    is_surface_only: surf_only,
                });
            }
        }
        let s_u16 = segs as u16;
        for r in 0..(count as u16 - 1) {
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                let (i00, i10) = (base_idx + r * s_u16 + s, base_idx + r * s_u16 + sn);
                let (i01, i11) = (base_idx + (r + 1) * s_u16 + s, base_idx + (r + 1) * s_u16 + sn);
                self.indices.extend_from_slice(&[i00, i11, i10, i00, i01, i11]);
            }
        }
        for tri in self.indices[self.indices.len() - (count - 1) * segs * 6..].chunks(3) {
            let &[i0, i1, i2] = tri else { continue };
            let (a, b, c) = (self.verts[i0 as usize].bind_pos, self.verts[i1 as usize].bind_pos, self.verts[i2 as usize].bind_pos);
            let n = (b - a).cross(c - a);
            for &idx in tri { self.verts[idx as usize].bind_norm += n; }
        }
        for v in &mut self.verts[base_idx as usize..] { v.bind_norm = v.bind_norm.normalize_or_zero(); }
    }

    /// Continuous 28-segment anatomical head (eyes at 50% height, natural jaw/nose/neck) + 3D hair volume
    fn add_sculpted_head(&mut self, is_male: bool, neck_r: f32, head_rx: f32, head_rz: f32) {
        let base_idx = self.verts.len() as u16;
        let skin = if is_male { Swatch::SkinMale } else { Swatch::SkinFemale };
        let face = if is_male { Swatch::FaceMale } else { Swatch::FaceFemale };
        let hair = if is_male { Swatch::HairMale } else { Swatch::HairFemale };
        let segs = 28;

        // Balanced human proportions: crown at y=1.765, chin at y=1.545 (total head height = 0.220m, eyes at y=1.655 = 50%!)
        // (y, rx_scale, rz_scale, z_off, b0, w0, b1, w1, sw, brow, socket, nose, cheek, jaw_chin)
        let rows: [(f32, f32, f32, f32, u8, f32, u8, f32, Swatch, f32, f32, f32, f32, f32); 11] = [
            (1.495, (neck_r * 1.12) / head_rx, (neck_r * 1.10) / head_rz, -0.004, B_NECK as u8, 0.70, B_SPINE2 as u8, 0.30, skin, 0.0, 0.0, 0.0, 0.0, 0.0),
            (1.530, neck_r / head_rx, neck_r / head_rz, 0.000, B_NECK as u8, 0.90, B_HEAD as u8, 0.10, skin, 0.0, 0.0, 0.0, 0.0, 0.0),
            (1.550, 0.62, 0.74, 0.012, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, face, 0.0, 0.0, 0.0, 0.0, 1.0),   // Chin & lower jaw
            (1.578, 0.84, 0.90, 0.015, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, face, 0.0, 0.0, 0.05, 0.25, 0.75),// Mouth & jawline
            (1.608, 0.93, 0.95, 0.013, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, face, 0.0, 0.0, 0.85, 0.65, 0.20),// Nose base & lower cheek
            (1.632, 0.97, 0.97, 0.011, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, face, 0.0, 0.35, 1.00, 1.00, 0.0),// Nose bridge & cheekbones
            (1.656, 0.99, 0.98, 0.009, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, face, 0.25, 1.00, 0.55, 0.45, 0.0),// Eyes (50% head height!)
            (1.682, 1.00, 1.00, 0.010, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, face, 1.00, 0.15, 0.20, 0.0, 0.0),// Brow ridge
            (1.714, 0.97, 0.99, 0.004, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, skin, 0.20, 0.0, 0.0, 0.0, 0.0), // Forehead
            (1.746, 0.84, 0.88, -0.004, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, hair, 0.0, 0.0, 0.0, 0.0, 0.0),// Upper cranium
            (1.768, 0.36, 0.40, -0.008, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, hair, 0.0, 0.0, 0.0, 0.0, 0.0),// Crown
        ];

        for (ri, &(y, rxs, rzs, zoff, b0, w0, b1, w1, sw, brow, socket, nose, cheek, jaw)) in rows.iter().enumerate() {
            let v_t = ri as f32 / (rows.len() - 1) as f32;
            for s in 0..segs {
                let u_t = s as f32 / segs as f32;
                let ang = u_t * std::f32::consts::TAU;
                let (cx, cz) = (ang.cos(), ang.sin());
                let front = cz.max(0.0);
                let nose_prof = (1.0 - (cx.abs() * 4.8).clamp(0.0, 1.0)).powf(2.0) * front;
                let eye_prof = (1.0 - ((cx.abs() - 0.36).abs() * 5.2).clamp(0.0, 1.0)).powf(2.0) * front;
                let cheek_prof = (1.0 - ((cx.abs() - 0.62).abs() * 3.8).clamp(0.0, 1.0)).powf(2.0) * front;

                let mut px = cx * head_rx * rxs;
                let mut pz = cz * head_rz * rzs + zoff;

                pz += brow * front * (if is_male { 0.011 } else { 0.005 });
                pz -= socket * eye_prof * (if is_male { 0.011 } else { 0.008 });
                pz += nose * nose_prof * (if is_male { 0.018 } else { 0.013 });
                px += cx.signum() * cheek * cheek_prof * (if is_male { 0.005 } else { 0.004 });
                pz += jaw * nose_prof * (if is_male { 0.009 } else { 0.006 });
                if !is_male && jaw > 0.3 { px *= 0.88; }

                // Map front hemisphere smoothly onto FaceMale/FaceFemale UV tile (y: 1.545..1.765 -> fv: 1.0..0.0)
                let (use_sw, u_uv, v_uv) = if front > 0.12 && (sw as usize == face as usize) {
                    let fu = 0.5 + cx * 0.48;
                    let fv = 1.0 - ((y - 1.545) / 0.220).clamp(0.04, 0.96);
                    (face, fu, fv)
                } else {
                    (if sw as usize == face as usize { skin } else { sw }, u_t, v_t)
                };

                self.verts.push(SkinnedVert {
                    bind_pos: vec3(px, y, pz),
                    bind_norm: Vec3::ZERO,
                    uv: swatch_uv(use_sw, u_uv, v_uv),
                    b0, w0, b1, w1,
                    is_dive_only: false,
                    is_surface_only: false,
                });
            }
        }

        let s_u16 = segs as u16;
        for r in 0..(rows.len() as u16 - 1) {
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                let (i00, i10) = (base_idx + r * s_u16 + s, base_idx + r * s_u16 + sn);
                let (i01, i11) = (base_idx + (r + 1) * s_u16 + s, base_idx + (r + 1) * s_u16 + sn);
                self.indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
            }
        }
        for tri in self.indices[self.indices.len() - (rows.len() - 1) * segs * 6..].chunks(3) {
            let &[i0, i1, i2] = tri else { continue };
            let (a, b, c) = (self.verts[i0 as usize].bind_pos, self.verts[i1 as usize].bind_pos, self.verts[i2 as usize].bind_pos);
            let n = (b - a).cross(c - a);
            for &idx in tri { self.verts[idx as usize].bind_norm += n; }
        }
        for v in &mut self.verts[base_idx as usize..] { v.bind_norm = v.bind_norm.normalize_or_zero(); }

        // 3D Sculpted Hair Volume Shell (frames temples, forehead fringe, nape & diver's bun without tank clipping!)
        let hair_base = self.verts.len() as u16;
        let h_rows: [(f32, f32, f32, f32); 6] = [
            (1.615, 0.94, 0.96, -0.008), // Nape & sideburns
            (1.665, 1.03, 1.03, -0.004), // Temples & sides
            (1.705, 1.05, 1.05,  0.006), // Swept fringe / hairline
            (1.742, 1.02, 1.04,  0.002), // Upper hair volume
            (1.768, 0.84, 0.88, -0.005), // Top volume
            (1.784, 0.35, 0.38, -0.008), // Crown peak
        ];
        for (ri, &(y, rxs, rzs, zoff)) in h_rows.iter().enumerate() {
            let v_t = ri as f32 / (h_rows.len() - 1) as f32;
            for s in 0..segs {
                let u_t = s as f32 / segs as f32;
                let ang = u_t * std::f32::consts::TAU;
                let (cx, cz) = (ang.cos(), ang.sin());
                // Carve open face window in front (+Z) while keeping swept bangs/fringe at top
                let mut rad_scale = 1.0;
                if cz > 0.15 && y < 1.715 {
                    let sideburn = if cx.abs() > 0.78 && y > 1.635 { 0.98 } else { 0.86 };
                    rad_scale = sideburn;
                } else if cz > 0.25 && y >= 1.715 {
                    // Textured swept fringe / bangs
                    rad_scale = 1.02 + (cx * 5.0).sin() * 0.025;
                }
                let px = cx * head_rx * rxs * rad_scale;
                let pz = cz * head_rz * rzs * rad_scale + zoff;
                self.verts.push(SkinnedVert {
                    bind_pos: vec3(px, y, pz),
                    bind_norm: Vec3::ZERO,
                    uv: swatch_uv(hair, u_t, v_t),
                    b0: B_HEAD as u8, w0: 1.0, b1: B_HEAD as u8, w1: 0.0,
                    is_dive_only: false,
                    is_surface_only: true,
                });
            }
        }
        for r in 0..(h_rows.len() as u16 - 1) {
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                let (i00, i10) = (hair_base + r * s_u16 + s, hair_base + r * s_u16 + sn);
                let (i01, i11) = (hair_base + (r + 1) * s_u16 + s, hair_base + (r + 1) * s_u16 + sn);
                self.indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
            }
        }
        for tri in self.indices[self.indices.len() - (h_rows.len() - 1) * segs * 6..].chunks(3) {
            let &[i0, i1, i2] = tri else { continue };
            let (a, b, c) = (self.verts[i0 as usize].bind_pos, self.verts[i1 as usize].bind_pos, self.verts[i2 as usize].bind_pos);
            let n = (b - a).cross(c - a);
            for &idx in tri { self.verts[idx as usize].bind_norm += n; }
        }
        for v in &mut self.verts[hair_base as usize..] { v.bind_norm = v.bind_norm.normalize_or_zero(); }
    }
    fn add_hard_box(&mut self, center: Vec3, half: Vec3, bone: u8, sw: Swatch, dive_only: bool) {
        let corners = [
            vec3(-half.x, -half.y, -half.z), vec3(half.x, -half.y, -half.z),
            vec3(half.x, half.y, -half.z), vec3(-half.x, half.y, -half.z),
            vec3(-half.x, -half.y, half.z), vec3(half.x, -half.y, half.z),
            vec3(half.x, half.y, half.z), vec3(-half.x, half.y, half.z),
        ];
        let faces = [
            ([0, 1, 2, 3], -Vec3::Z), ([5, 4, 7, 6], Vec3::Z),
            ([4, 0, 3, 7], -Vec3::X), ([1, 5, 6, 2], Vec3::X),
            ([3, 2, 6, 7], Vec3::Y), ([4, 5, 1, 0], -Vec3::Y),
        ];
        let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for (idx, n) in faces {
            let base = self.verts.len() as u16;
            for (k, &ci) in idx.iter().enumerate() {
                self.verts.push(SkinnedVert {
                    bind_pos: center + corners[ci],
                    bind_norm: n,
                    uv: swatch_uv(sw, uvs[k].0, uvs[k].1),
                    b0: bone, w0: 1.0, b1: bone, w1: 0.0,
                    is_dive_only: dive_only,
                    is_surface_only: false,
                });
            }
            self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}
fn build_character_mesh(gender: Gender) -> RigMesh {
    let mut m = RigMesh::new();
    let is_male = gender == Gender::Male;
    let skin = if is_male { Swatch::SkinMale } else { Swatch::SkinFemale };
    let hair = if is_male { Swatch::HairMale } else { Swatch::HairFemale };
    let accent = if is_male { Swatch::AccentTeal } else { Swatch::AccentOrange };

    let (rx_pelv, rx_waist, rx_chest) = if is_male { (0.158, 0.142, 0.198) } else { (0.168, 0.114, 0.156) };
    let (rz_pelv, rz_waist, rz_chest) = if is_male { (0.112, 0.102, 0.132) } else { (0.116, 0.088, 0.116) };
    let neck_r = if is_male { 0.056 } else { 0.044 };
    let head_rx = if is_male { 0.094 } else { 0.086 };
    let head_rz = if is_male { 0.108 } else { 0.100 };

    let torso_rings = [
        (vec3(0.0, 0.90, 0.0), rx_pelv * 0.85, rz_pelv * 0.85, B_PELVIS as u8, 1.0, B_PELVIS as u8, 0.0, Swatch::Neoprene),
        (vec3(0.0, 0.98, 0.0), rx_pelv, rz_pelv, B_PELVIS as u8, 0.85, B_SPINE1 as u8, 0.15, Swatch::Neoprene),
        (vec3(0.0, 1.12, 0.0), rx_waist, rz_waist, B_SPINE1 as u8, 0.80, B_SPINE2 as u8, 0.20, Swatch::NeopreneDark),
        (vec3(0.0, 1.28, 0.0), rx_chest * 0.94, rz_chest * 0.94, B_SPINE2 as u8, 0.90, B_SPINE1 as u8, 0.10, Swatch::Neoprene),
        (vec3(0.0, 1.40, 0.0), rx_chest, rz_chest, B_SPINE2 as u8, 1.0, B_SPINE2 as u8, 0.0, accent),
        (vec3(0.0, 1.46, 0.0), rx_chest * 0.65, rz_chest * 0.65, B_SPINE2 as u8, 0.70, B_NECK as u8, 0.30, Swatch::Neoprene),
        (vec3(0.0, 1.51, 0.0), neck_r * 1.08, neck_r * 1.08, B_NECK as u8, 0.85, B_HEAD as u8, 0.15, Swatch::NeopreneDark),
    ];
    m.add_loft(&torso_rings, 18, false, false);
    m.add_sculpted_head(is_male, neck_r, head_rx, head_rz);    m.add_hard_box(vec3(0.0, 1.24, rz_chest * 0.94), vec3(0.010, 0.21, 0.008), B_SPINE2 as u8, Swatch::NeopreneDark, false);

    if !is_male {
        let bun_rings = [
            (vec3(0.0, 1.64, -0.102), 0.026, 0.020, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, hair),
            (vec3(0.0, 1.675, -0.122), 0.042, 0.034, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, hair),
            (vec3(0.0, 1.71, -0.105), 0.022, 0.018, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, hair),
        ];
        m.add_loft(&bun_rings, 12, false, true);
    }

    let sh_x = rx_chest + 0.02;
    let arm_r = if is_male { 0.052 } else { 0.041 };
    for (side, clav, uarm, farm, hand) in [
        (-1.0_f32, B_L_CLAV as u8, B_L_UARM as u8, B_L_FARM as u8, B_L_HAND as u8),
        (1.0_f32, B_R_CLAV as u8, B_R_UARM as u8, B_R_FARM as u8, B_R_HAND as u8),
    ] {
        let sx = side * sh_x;
        let arm_rings = [
            (vec3(sx * 0.72, 1.41, 0.0), arm_r * 1.15, arm_r * 1.15, clav, 0.85, B_SPINE2 as u8, 0.15, Swatch::Neoprene),
            (vec3(sx, 1.39, 0.0), arm_r * 1.08, arm_r * 1.08, uarm, 0.85, clav, 0.15, Swatch::Neoprene),
            (vec3(sx + side * 0.02, 1.26, 0.0), arm_r * 0.94, arm_r * 0.94, uarm, 1.0, uarm, 0.0, accent),
            (vec3(sx + side * 0.03, 1.14, 0.0), arm_r * 0.84, arm_r * 0.84, uarm, 0.55, farm, 0.45, skin),
            (vec3(sx + side * 0.03, 1.01, 0.0), arm_r * 0.76, arm_r * 0.76, farm, 1.0, farm, 0.0, skin),
            (vec3(sx + side * 0.03, 0.91, 0.0), arm_r * 0.62, arm_r * 0.62, farm, 0.60, hand, 0.40, skin),
            (vec3(sx + side * 0.03, 0.83, 0.01), arm_r * 0.68, arm_r * 0.42, hand, 1.0, hand, 0.0, skin),
            (vec3(sx + side * 0.03, 0.78, 0.01), arm_r * 0.35, arm_r * 0.25, hand, 1.0, hand, 0.0, skin),
        ];
        m.add_loft(&arm_rings, 14, false, false);
    }
    let wx = -(sh_x + 0.03);
    m.add_hard_box(vec3(wx, 0.95, 0.0), vec3(arm_r * 0.74, 0.018, arm_r * 0.74), B_L_FARM as u8, Swatch::BootRubber, false);
    m.add_hard_box(vec3(wx - arm_r * 0.68, 0.95, 0.0), vec3(0.008, 0.022, 0.018), B_L_FARM as u8, Swatch::VisorGlass, false);
    let hip_x = rx_pelv * 0.56;
    let leg_r = if is_male { 0.082 } else { 0.074 };
    for (side, thigh, calf, foot, fin_bone) in [
        (-1.0_f32, B_L_THIGH as u8, B_L_CALF as u8, B_L_FOOT as u8, B_L_FIN as u8),
        (1.0_f32, B_R_THIGH as u8, B_R_CALF as u8, B_R_FOOT as u8, B_R_FIN as u8),
    ] {
        let hx = side * hip_x;
        let leg_rings = [
            (vec3(hx, 0.95, 0.0), leg_r * 1.06, leg_r * 1.06, thigh, 0.80, B_PELVIS as u8, 0.20, Swatch::Neoprene),
            (vec3(hx, 0.74, 0.0), leg_r * 0.88, leg_r * 0.88, thigh, 1.0, thigh, 0.0, Swatch::NeopreneDark),
            (vec3(hx, 0.54, 0.01), leg_r * 0.74, leg_r * 0.74, thigh, 0.55, calf, 0.45, Swatch::Neoprene),
            (vec3(hx, 0.34, -0.01), leg_r * 0.76, leg_r * 0.78, calf, 1.0, calf, 0.0, Swatch::Neoprene),
            (vec3(hx, 0.16, 0.0), leg_r * 0.62, leg_r * 0.62, calf, 0.85, foot, 0.15, Swatch::BootRubber),
            (vec3(hx, 0.06, 0.0), leg_r * 0.64, leg_r * 0.64, foot, 1.0, foot, 0.0, Swatch::BootRubber),
        ];
        m.add_loft(&leg_rings, 14, false, false);

        let boot_stations = [
            (-0.046, 0.004, 0.032, 0.024, foot, 1.0, foot, 0.0, Swatch::BootRubber),
            (-0.030, 0.000, 0.072, 0.044, foot, 0.9, calf, 0.1, Swatch::BootRubber),
            ( 0.005, 0.000, 0.078, 0.048, foot, 0.85, calf, 0.15, Swatch::BootRubber),
            ( 0.065, 0.000, 0.056, 0.054, foot, 1.0, foot, 0.0, Swatch::BootRubber),
            ( 0.125, 0.000, 0.042, 0.056, foot, 1.0, foot, 0.0, Swatch::BootRubber),
            ( 0.168, 0.003, 0.034, 0.044, foot, 1.0, foot, 0.0, accent),
            ( 0.186, 0.008, 0.024, 0.022, foot, 1.0, foot, 0.0, Swatch::BootRubber),
        ];
        m.add_horizontal_foot(&boot_stations, hx, 14, false, true);

        let fin_stations = [
            (-0.042, 0.004, 0.036, 0.024, foot, 1.0, foot, 0.0, Swatch::BootRubber),
            ( 0.005, 0.000, 0.074, 0.046, foot, 1.0, foot, 0.0, Swatch::BootRubber),
            ( 0.110, 0.000, 0.040, 0.054, foot, 0.85, fin_bone, 0.15, Swatch::BootRubber),
            ( 0.210, 0.002, 0.020, 0.068, foot, 0.45, fin_bone, 0.55, Swatch::BootRubber),
            ( 0.340, 0.002, 0.015, 0.088, fin_bone, 0.85, foot, 0.15, accent),
            ( 0.460, 0.003, 0.011, 0.080, fin_bone, 1.0, fin_bone, 0.0, Swatch::BootRubber),
        ];
        m.add_horizontal_foot(&fin_stations, hx, 14, true, false);
    }

    let tank_z = -(rz_chest + 0.075);
    let tank_rings = [
        (vec3(0.0, 1.04, tank_z), 0.072, 0.072, B_SPINE2 as u8, 1.0, B_SPINE2 as u8, 0.0, Swatch::TankMetal),
        (vec3(0.0, 1.38, tank_z), 0.072, 0.072, B_SPINE2 as u8, 1.0, B_SPINE2 as u8, 0.0, Swatch::TankMetal),
        (vec3(0.0, 1.44, tank_z), 0.026, 0.026, B_SPINE2 as u8, 1.0, B_SPINE2 as u8, 0.0, Swatch::BrassValve),
    ];
    m.add_loft(&tank_rings, 14, true, false);

    m.add_hard_box(vec3(0.0, 1.24, -(rz_chest + 0.015)), vec3(rx_chest * 0.72, 0.16, 0.022), B_SPINE2 as u8, Swatch::BootRubber, true);
    for side in [-1.0_f32, 1.0_f32] {
        let strap_x = side * (rx_chest * 0.54);
        m.add_hard_box(vec3(strap_x, 1.38, 0.0), vec3(0.024, 0.06, rz_chest + 0.02), B_SPINE2 as u8, Swatch::BootRubber, true);
        m.add_hard_box(vec3(strap_x, 1.22, rz_chest + 0.014), vec3(0.022, 0.14, 0.014), B_SPINE2 as u8, Swatch::BootRubber, true);
    }
    m.add_hard_box(vec3(0.0, 1.25, rz_chest + 0.022), vec3(rx_chest * 0.52, 0.018, 0.012), B_SPINE2 as u8, Swatch::BrassValve, true);

    // Smoothly curved regulator hose looping from tank valve (B_SPINE2) over right shoulder to mouth (B_HEAD)
    let hose_rings = [
        (vec3(0.04, 1.44, tank_z), 0.010, 0.010, B_SPINE2 as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
        (vec3(rx_chest * 0.72, 1.47, 0.01), 0.010, 0.010, B_SPINE2 as u8, 0.75, B_HEAD as u8, 0.25, Swatch::BootRubber),
        (vec3(rx_chest * 0.56, 1.48, rz_chest + 0.04), 0.010, 0.010, B_SPINE2 as u8, 0.45, B_HEAD as u8, 0.55, Swatch::BootRubber),
        (vec3(0.06, 1.55, head_rz + 0.035), 0.010, 0.010, B_SPINE2 as u8, 0.20, B_HEAD as u8, 0.80, Swatch::BootRubber),
        (vec3(0.018, 1.582, head_rz + 0.028), 0.010, 0.010, B_HEAD as u8, 1.0, B_SPINE2 as u8, 0.0, Swatch::BootRubber),
    ];
    m.add_loft(&hose_rings, 10, true, false);

    m.add_hard_box(vec3(0.0, 0.96, 0.0), vec3(rx_pelv + 0.012, 0.026, rz_pelv + 0.012), B_PELVIS as u8, Swatch::BootRubber, true);
    for (wx, wz) in [(-rx_pelv * 0.65, rz_pelv + 0.016), (rx_pelv * 0.65, rz_pelv + 0.016), (-rx_pelv - 0.014, 0.0), (rx_pelv + 0.014, 0.0)] {
        m.add_hard_box(vec3(wx, 0.96, wz), vec3(0.026, 0.032, 0.018), B_PELVIS as u8, Swatch::LeadWeight, true);
    }

    // Contoured Dive Mask Skirt + Curved Visor Lens hugging cheekbones & brow (zero blocky rectangles!)
    let mask_skirt = [
        (vec3(0.0, 1.622, head_rz * 0.78), head_rx * 0.72, head_rz * 0.44, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
        (vec3(0.0, 1.656, head_rz * 0.84), head_rx * 0.80, head_rz * 0.48, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
        (vec3(0.0, 1.682, head_rz * 0.80), head_rx * 0.74, head_rz * 0.44, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
    ];
    m.add_loft(&mask_skirt, 16, true, false);
    let mask_visor = [
        (vec3(0.0, 1.630, head_rz * 0.84), head_rx * 0.65, head_rz * 0.42, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::VisorGlass),
        (vec3(0.0, 1.656, head_rz * 0.88), head_rx * 0.72, head_rz * 0.45, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::VisorGlass),
        (vec3(0.0, 1.676, head_rz * 0.85), head_rx * 0.66, head_rz * 0.42, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::VisorGlass),
    ];
    m.add_loft(&mask_visor, 16, true, false);
    // Silicone head strap wrapping around cranium
    let strap_rings = [
        (vec3(0.0, 1.652, 0.002), head_rx * 1.02, head_rz * 1.02, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
        (vec3(0.0, 1.668, 0.002), head_rx * 1.02, head_rz * 1.02, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
    ];
    m.add_loft(&strap_rings, 20, true, false);

    // Compact Rounded Second-Stage Regulator fitted snugly against the lips
    let reg_stations = [
        (head_rz * 0.92, 1.568, 1.594, 0.018, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
        (head_rz + 0.016, 1.564, 1.598, 0.025, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
        (head_rz + 0.032, 1.568, 1.594, 0.022, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BrassValve),
        (head_rz + 0.038, 1.574, 1.588, 0.012, B_HEAD as u8, 1.0, B_HEAD as u8, 0.0, Swatch::BootRubber),
    ];
    m.add_horizontal_foot(&reg_stations, 0.0, 14, true, false);

    m
}
pub struct CharacterRig {
    pub gender: Gender,
    pub gear: GearMode,
    pub stance: Stance,
    mesh: RigMesh,
    texture: Texture2D,
    bind_pos: [Vec3; BONE_COUNT],
    parent: [usize; BONE_COUNT],
    cur_rot: [Quat; BONE_COUNT],
    cur_offset: [Vec3; BONE_COUNT],
    gait_phase: f32,
    breath_phase: f32,
}

impl CharacterRig {
    pub fn new(gender: Gender) -> Self {
        let mut parent = [B_ROOT; BONE_COUNT];
        parent[B_PELVIS] = B_ROOT; parent[B_SPINE1] = B_PELVIS; parent[B_SPINE2] = B_SPINE1;
        parent[B_NECK] = B_SPINE2; parent[B_HEAD] = B_NECK;
        parent[B_L_CLAV] = B_SPINE2; parent[B_L_UARM] = B_L_CLAV; parent[B_L_FARM] = B_L_UARM; parent[B_L_HAND] = B_L_FARM;
        parent[B_R_CLAV] = B_SPINE2; parent[B_R_UARM] = B_R_CLAV; parent[B_R_FARM] = B_R_UARM; parent[B_R_HAND] = B_R_FARM;
        parent[B_L_THIGH] = B_PELVIS; parent[B_L_CALF] = B_L_THIGH; parent[B_L_FOOT] = B_L_CALF; parent[B_L_FIN] = B_L_FOOT;
        parent[B_R_THIGH] = B_PELVIS; parent[B_R_CALF] = B_R_THIGH; parent[B_R_FOOT] = B_R_CALF; parent[B_R_FIN] = B_R_FOOT;

        let mut s = Self {
            gender,
            gear: GearMode::SurfaceWetsuit,
            stance: Stance::Stand,
            mesh: build_character_mesh(gender),
            texture: build_character_atlas(),
            bind_pos: [Vec3::ZERO; BONE_COUNT],
            parent,
            cur_rot: [Quat::IDENTITY; BONE_COUNT],
            cur_offset: [Vec3::ZERO; BONE_COUNT],
            gait_phase: 0.0,
            breath_phase: 0.0,
        };
        s.rebuild_bind_joints();
        s
    }

    fn rebuild_bind_joints(&mut self) {
        let is_male = self.gender == Gender::Male;
        let sh_x = if is_male { 0.218 } else { 0.176 };
        let hip_x = if is_male { 0.088 } else { 0.094 };
        let mut b = [Vec3::ZERO; BONE_COUNT];
        b[B_PELVIS] = vec3(0.0, 0.96, 0.0); b[B_SPINE1] = vec3(0.0, 1.12, 0.0); b[B_SPINE2] = vec3(0.0, 1.32, 0.0);
        b[B_NECK] = vec3(0.0, 1.49, 0.0); b[B_HEAD] = vec3(0.0, 1.56, 0.0);
        b[B_L_CLAV] = vec3(-sh_x * 0.72, 1.41, 0.0); b[B_L_UARM] = vec3(-sh_x, 1.39, 0.0); b[B_L_FARM] = vec3(-sh_x - 0.03, 1.14, 0.0); b[B_L_HAND] = vec3(-sh_x - 0.03, 0.91, 0.0);
        b[B_R_CLAV] = vec3(sh_x * 0.72, 1.41, 0.0);  b[B_R_UARM] = vec3(sh_x, 1.39, 0.0);  b[B_R_FARM] = vec3(sh_x + 0.03, 1.14, 0.0);  b[B_R_HAND] = vec3(sh_x + 0.03, 0.91, 0.0);
        b[B_L_THIGH] = vec3(-hip_x, 0.95, 0.0); b[B_L_CALF] = vec3(-hip_x, 0.54, 0.01); b[B_L_FOOT] = vec3(-hip_x, 0.06, 0.0); b[B_L_FIN] = vec3(-hip_x, 0.02, 0.18);
        b[B_R_THIGH] = vec3(hip_x, 0.95, 0.0);  b[B_R_CALF] = vec3(hip_x, 0.54, 0.01);  b[B_R_FOOT] = vec3(hip_x, 0.06, 0.0);  b[B_R_FIN] = vec3(hip_x, 0.02, 0.18);
        self.bind_pos = b;
    }

    pub fn set_gender(&mut self, gender: Gender) {
        if self.gender != gender {
            self.gender = gender;
            self.mesh = build_character_mesh(gender);
            self.rebuild_bind_joints();
        }
    }

    pub fn set_gear(&mut self, gear: GearMode) { self.gear = gear; }

    pub fn update(&mut self, vel: Vec3, is_crouching: bool, grounded: bool, swim_mode: bool, dt: f32) {
        let speed = vec2(vel.x, vel.z).length();
        self.stance = if swim_mode { Stance::Swim }
            else if !grounded { Stance::Jump }
            else if is_crouching { Stance::Crouch }
            else if speed > 4.4 { Stance::Run }
            else if speed > 0.25 { Stance::Walk }
            else { Stance::Stand };

        self.breath_phase += dt * 2.0;
        let gait_rate = match self.stance {
            Stance::Run => speed * 1.95, Stance::Walk => speed * 2.35,
            Stance::Crouch => speed * 2.75 + 0.15, Stance::Swim => 3.4 + speed * 0.85, _ => 0.0,
        };
        self.gait_phase += gait_rate * dt;

        let mut target_rot = [Quat::IDENTITY; BONE_COUNT];
        let mut target_off = [Vec3::ZERO; BONE_COUNT];

        match self.stance {
            Stance::Stand => {
                let br = self.breath_phase.sin();
                let shift = (self.breath_phase * 0.42).sin();
                target_off[B_PELVIS] = vec3(shift * 0.018, -0.006 + br * 0.004, 0.0);
                target_rot[B_PELVIS] = Quat::from_rotation_z(shift * 0.032);
                target_rot[B_SPINE1] = Quat::from_rotation_x(0.018 + br * 0.024) * Quat::from_rotation_z(-shift * 0.025);
                target_rot[B_SPINE2] = Quat::from_rotation_x(-0.018 - br * 0.026);
                target_rot[B_NECK] = Quat::from_rotation_y((self.breath_phase * 0.30).sin() * 0.05);
                target_rot[B_HEAD] = Quat::from_rotation_y((self.breath_phase * 0.30 - 0.35).sin() * 0.06);
                target_rot[B_L_UARM] = Quat::from_rotation_z(-0.075 - br * 0.025);
                target_rot[B_R_UARM] = Quat::from_rotation_z(0.075 + br * 0.025);
                target_rot[B_L_FARM] = Quat::from_rotation_x(-0.18 - (self.breath_phase - 0.4).sin() * 0.03);
                target_rot[B_R_FARM] = Quat::from_rotation_x(-0.18 - (self.breath_phase - 0.4).sin() * 0.03);
                target_rot[B_L_HAND] = Quat::from_rotation_z(-0.06 + (self.breath_phase - 0.7).sin() * 0.04);
                target_rot[B_R_HAND] = Quat::from_rotation_z(0.06 - (self.breath_phase - 0.7).sin() * 0.04);
                target_rot[B_L_THIGH] = Quat::from_rotation_x(-0.03) * Quat::from_rotation_z(-shift * 0.025);
                target_rot[B_R_THIGH] = Quat::from_rotation_x(-0.03) * Quat::from_rotation_z(-shift * 0.025);
                target_rot[B_L_CALF] = Quat::from_rotation_x(0.06);
                target_rot[B_R_CALF] = Quat::from_rotation_x(0.06);
            }
            Stance::Walk | Stance::Run => {
                let is_run = self.stance == Stance::Run;
                let amp = if is_run { 0.80 } else { 0.45 };
                let p = self.gait_phase;
                let bob = (p * 2.0).cos() * if is_run { 0.036 } else { 0.017 };
                target_off[B_PELVIS] = vec3(0.0, bob - 0.012, 0.0);
                target_rot[B_PELVIS] = Quat::from_rotation_y(-p.sin() * 0.11) * Quat::from_rotation_z(p.sin() * 0.042);
                target_rot[B_SPINE1] = Quat::from_rotation_x(if is_run { 0.15 } else { 0.05 }) * Quat::from_rotation_y(p.sin() * 0.08);
                target_rot[B_SPINE2] = Quat::from_rotation_y(p.sin() * 0.14);
                target_rot[B_HEAD] = Quat::from_rotation_y(-(p - 0.35).sin() * 0.10) * Quat::from_rotation_x(if is_run { -0.08 } else { -0.02 });

                for (side, thigh, calf, foot, fin, uarm, farm, hand, ph) in [
                    (-1.0_f32, B_L_THIGH, B_L_CALF, B_L_FOOT, B_L_FIN, B_L_UARM, B_L_FARM, B_L_HAND, p),
                    (1.0_f32, B_R_THIGH, B_R_CALF, B_R_FOOT, B_R_FIN, B_R_UARM, B_R_FARM, B_R_HAND, p + std::f32::consts::PI),
                ] {
                    let thigh_fwd = -ph.cos() * amp;
                    let swing_w = ph.sin().max(0.0);
                    let knee_bend = (swing_w.powf(1.2) * if is_run { 1.46 } else { 0.90 } + (-ph.sin()).max(0.0) * 0.12 + 0.05).max(0.0);
                    let (t_pitch, c_pitch) = (-thigh_fwd, knee_bend);
                    let ankle_roll = if ph.sin() < 0.0 { -(t_pitch + c_pitch) } else { -(t_pitch + c_pitch) * 0.65 - (ph - 1.8).sin().max(0.0) * 0.25 };
                    target_rot[thigh] = Quat::from_rotation_x(t_pitch);
                    target_rot[calf] = Quat::from_rotation_x(c_pitch);
                    target_rot[foot] = Quat::from_rotation_x(ankle_roll);
                    target_rot[fin] = Quat::from_rotation_x(-swing_w * 0.20);

                    let arm_fwd = ph.cos() * (amp * 0.76);
                    let arm_lag = (ph - 0.35).cos() * (amp * 0.55);
                    let elbow_bend = if is_run { 1.12 + arm_lag.max(0.0) * 0.36 } else { 0.30 + arm_lag.max(0.0) * 0.30 };
                    target_rot[uarm] = Quat::from_rotation_x(-arm_fwd) * Quat::from_rotation_z(side * 0.07);
                    target_rot[farm] = Quat::from_rotation_x(-elbow_bend);
                    target_rot[hand] = Quat::from_rotation_x(-(ph - 0.55).cos() * 0.12);
                }
            }
            Stance::Crouch => {
                let p = self.gait_phase;
                target_off[B_PELVIS] = vec3(0.0, -0.31, -0.04);
                target_rot[B_SPINE1] = Quat::from_rotation_x(0.24);
                target_rot[B_SPINE2] = Quat::from_rotation_x(0.18);
                target_rot[B_HEAD] = Quat::from_rotation_x(-0.34) * Quat::from_rotation_y(-(p - 0.35).sin() * 0.06);
                for (side, thigh, calf, foot, uarm, farm, ph) in [
                    (-1.0_f32, B_L_THIGH, B_L_CALF, B_L_FOOT, B_L_UARM, B_L_FARM, p),
                    (1.0_f32, B_R_THIGH, B_R_CALF, B_R_FOOT, B_R_UARM, B_R_FARM, p + std::f32::consts::PI),
                ] {
                    let step = -ph.cos() * 0.28;
                    let lift = ph.sin().max(0.0) * 0.24;
                    let (t_pitch, c_pitch) = (-0.72 - step - lift, (1.32 + step * 0.45 + lift * 0.8).max(0.0));
                    target_rot[thigh] = Quat::from_rotation_x(t_pitch);
                    target_rot[calf] = Quat::from_rotation_x(c_pitch);
                    target_rot[foot] = Quat::from_rotation_x(-(t_pitch + c_pitch));
                    target_rot[uarm] = Quat::from_rotation_x(-0.22 + (ph - 0.3).cos() * 0.35) * Quat::from_rotation_z(side * 0.14);
                    target_rot[farm] = Quat::from_rotation_x(-0.85);
                }
            }
            Stance::Jump => {
                target_rot[B_SPINE1] = Quat::from_rotation_x(0.12);
                target_rot[B_L_THIGH] = Quat::from_rotation_x(-0.62); target_rot[B_L_CALF] = Quat::from_rotation_x(1.05); target_rot[B_L_FOOT] = Quat::from_rotation_x(-0.25);
                target_rot[B_R_THIGH] = Quat::from_rotation_x(-0.24); target_rot[B_R_CALF] = Quat::from_rotation_x(0.62); target_rot[B_R_FOOT] = Quat::from_rotation_x(-0.20);
                target_rot[B_L_UARM] = Quat::from_rotation_x(-0.48) * Quat::from_rotation_z(-0.24);
                target_rot[B_R_UARM] = Quat::from_rotation_x(-0.48) * Quat::from_rotation_z(0.24);
                target_rot[B_L_FARM] = Quat::from_rotation_x(-0.72); target_rot[B_R_FARM] = Quat::from_rotation_x(-0.72);
            }
            Stance::Swim => {
                let p = self.gait_phase;
                target_off[B_PELVIS] = vec3(0.0, 0.14 + p.sin() * 0.045, 0.0);
                target_rot[B_PELVIS] = Quat::from_rotation_x(1.36 + p.sin() * 0.07);
                target_rot[B_SPINE1] = Quat::from_rotation_x(-0.10 + (p - 0.45).sin() * 0.09);
                target_rot[B_SPINE2] = Quat::from_rotation_x(-0.12 + (p - 0.90).sin() * 0.09);
                target_rot[B_HEAD] = Quat::from_rotation_x(-0.76 - (p - 1.2).sin() * 0.05);
                for (side, thigh, calf, foot, fin, uarm, farm, hand, ph) in [
                    (-1.0_f32, B_L_THIGH, B_L_CALF, B_L_FOOT, B_L_FIN, B_L_UARM, B_L_FARM, B_L_HAND, p),
                    (1.0_f32, B_R_THIGH, B_R_CALF, B_R_FOOT, B_R_FIN, B_R_UARM, B_R_FARM, B_R_HAND, p + std::f32::consts::PI),
                ] {
                    target_rot[thigh] = Quat::from_rotation_x(-(ph - 0.6).sin() * 0.34);
                    target_rot[calf] = Quat::from_rotation_x((0.22 + (ph - 1.25).sin() * 0.22).max(0.0));
                    target_rot[foot] = Quat::from_rotation_x(0.46 + (ph - 1.9).sin() * 0.32);
                    target_rot[fin] = Quat::from_rotation_x((ph - 2.55).sin() * 0.46);
                    target_rot[uarm] = Quat::from_rotation_x(-0.42 - ph.cos() * 0.42) * Quat::from_rotation_z(side * (0.48 + ph.sin() * 0.26));
                    target_rot[farm] = Quat::from_rotation_x((-0.52 - (ph - 0.4).sin() * 0.24).min(-0.08));
                    target_rot[hand] = Quat::from_rotation_y(side * (ph - 0.7).cos() * 0.25);
                }
            }
        }

        let blend = 1.0 - (-10.5 * dt).exp();
        for i in 0..BONE_COUNT {
            self.cur_rot[i] = self.cur_rot[i].slerp(target_rot[i], blend);
            self.cur_offset[i] = self.cur_offset[i].lerp(target_off[i], blend);
        }
    }
    pub fn draw(&self, world_pos: Vec3, facing_yaw: f32) {
        let mut world_mat = [Mat4::IDENTITY; BONE_COUNT];
        world_mat[B_ROOT] = Mat4::from_translation(world_pos) * Mat4::from_rotation_y(facing_yaw);

        for i in 1..BONE_COUNT {
            let p = self.parent[i];
            let local_pivot = self.bind_pos[i] - self.bind_pos[p] + self.cur_offset[i];
            world_mat[i] = world_mat[p] * (Mat4::from_translation(local_pivot) * Mat4::from_quat(self.cur_rot[i]));
        }

        let mut skin_mat = [Mat4::IDENTITY; BONE_COUNT];
        for i in 0..BONE_COUNT {
            skin_mat[i] = world_mat[i] * Mat4::from_translation(-self.bind_pos[i]);
        }

        let is_dive = self.gear == GearMode::DivingGear;
        let key_dir = vec3(0.55, 0.78, 0.42).normalize();
        let fill_dir = vec3(-0.65, 0.25, -0.35).normalize();
        let rim_dir = vec3(-0.20, 0.45, -0.88).normalize();

        let mut min_y = f32::MAX;
        let mut vertices = Vec::with_capacity(self.mesh.verts.len());
        for v in &self.mesh.verts {
            let m0 = skin_mat[v.b0 as usize];
            let m1 = skin_mat[v.b1 as usize];
            let pos = m0.transform_point3(v.bind_pos) * v.w0 + m1.transform_point3(v.bind_pos) * v.w1;
            let norm = (m0.transform_vector3(v.bind_norm) * v.w0 + m1.transform_vector3(v.bind_norm) * v.w1).normalize_or_zero();

            if ((!v.is_dive_only || is_dive) && (!v.is_surface_only || !is_dive)) && pos.y < min_y {
                min_y = pos.y;
            }

            let key = norm.dot(key_dir).max(0.0) * 0.72;
            let fill = norm.dot(fill_dir).max(0.0) * 0.28;
            let rim = norm.dot(rim_dir).max(0.0).powf(2.0) * 0.35;
            let shade = (0.36 + key + fill + rim).min(1.25);

            vertices.push(Vertex {
                position: pos,
                uv: v.uv,
                color: Color::new(shade, shade, shade, 1.0).into(),
                normal: vec4(norm.x, norm.y, norm.z, 0.0),
            });
        }

        if self.stance != Stance::Swim && min_y < world_pos.y {
            let lift = world_pos.y - min_y;
            for v in &mut vertices { v.position.y += lift; }
        }

        let mut batch_verts = Vec::with_capacity(1800);
        let mut batch_indices = Vec::with_capacity(3000);
        let mut remap = vec![u16::MAX; vertices.len()];

        for tri in self.mesh.indices.chunks(3) {
            let &[i0, _i1, _i2] = tri else { continue };
            let v0 = &self.mesh.verts[i0 as usize];
            if (v0.is_dive_only && !is_dive) || (v0.is_surface_only && is_dive) { continue; }

            if batch_indices.len() + 3 > 3000 {
                draw_mesh(&Mesh {
                    vertices: std::mem::take(&mut batch_verts),
                    indices: std::mem::take(&mut batch_indices),
                    texture: Some(self.texture.clone()),
                });
                remap.fill(u16::MAX);
            }

            for &idx in tri {
                let u = idx as usize;
                if remap[u] == u16::MAX {
                    remap[u] = batch_verts.len() as u16;
                    batch_verts.push(vertices[u].clone());
                }
                batch_indices.push(remap[u]);
            }
        }

        if !batch_indices.is_empty() {
            draw_mesh(&Mesh {
                vertices: batch_verts,
                indices: batch_indices,
                texture: Some(self.texture.clone()),
            });
        }
    }
}







