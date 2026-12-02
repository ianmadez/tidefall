use crate::character::{GearMode, Gender};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HeldItem {
    EmptyHands,
    UnderwaterScanner,
    HarpoonSpeargun,
}

impl HeldItem {

    }
pub const HAND_BONES: usize = 17;
pub const HB_FOREARM: usize = 0;
pub const HB_WRIST: usize = 1;
pub const HB_THUMB: usize = 2;
pub const HB_INDEX: usize = 5;
pub const HB_MIDDLE: usize = 8;
pub const HB_RING: usize = 11;
pub const HB_PINKY: usize = 14;

#[derive(Clone, Copy)]
enum VmSwatch {
    Neoprene = 0,
    AccentTeal = 1,
    AccentOrange = 2,
    SkinMale = 3,
    SkinFemale = 4,
    DiveGlove = 5,
    Nail = 6,
    Gunmetal = 7,
    Brass = 8,
    LensGlow = 9,
    ScannerScreen = 10,
    SafetyYellow = 11,
}

fn vm_uv(sw: VmSwatch, u: f32, v: f32) -> Vec2 {
    let idx = sw as usize;
    let cx = (idx % 4) as f32 * 0.25;
    let cy = (idx / 4) as f32 * 0.25;
    vec2(cx + 0.03 + u.clamp(0.0, 1.0) * 0.19, cy + 0.03 + v.clamp(0.0, 1.0) * 0.19)
}


fn build_viewmodel_atlas() -> Texture2D {
    let mut img = Image::gen_image_color(256, 256, BLACK);
    for idx in 0..12 {
        let tx = (idx % 4) * 64;
        let ty = (idx / 4) * 64;
        for y in 0..64 {
            for x in 0..64 {
                let fx = x as f32 / 63.0;
                let fy = y as f32 / 63.0;
                let weave = ((((x / 2) ^ (y / 2)) & 1) as f32 - 0.5) * 0.05;
                let grad = (fy - 0.5) * 0.08;
                let crease_ao = ((1.0 - ((fy - 0.45).abs() * 14.0).clamp(0.0, 1.0))
                    + (1.0 - ((fy - 0.75).abs() * 14.0).clamp(0.0, 1.0))) * 0.065;
                let knuckle_hi = (1.0 - ((fy - 0.14).abs() * 10.0).clamp(0.0, 1.0)) * 0.04;
                let grid = if x % 8 == 0 || y % 8 == 0 { 0.14 } else { 0.0 };
                let c = match idx {
                    0 => Color::new(0.095 + weave, 0.112 + weave, 0.135 + weave, 1.0),
                    1 => Color::new(0.11 + grad, 0.64 + grad, 0.74 + grad, 1.0),
                    2 => Color::new(0.92 + grad, 0.42 + grad, 0.14 + grad, 1.0),
                    3 => Color::new((0.79 + grad - crease_ao + knuckle_hi).clamp(0.0, 1.0), (0.62 + grad - crease_ao * 1.1).clamp(0.0, 1.0), (0.51 + grad - crease_ao * 1.1).clamp(0.0, 1.0), 1.0),
                    4 => Color::new((0.85 + grad - crease_ao + knuckle_hi).clamp(0.0, 1.0), (0.70 + grad - crease_ao * 1.1).clamp(0.0, 1.0), (0.60 + grad - crease_ao * 1.1).clamp(0.0, 1.0), 1.0),
                    5 => Color::new(0.12 + weave * 1.3 - crease_ao * 0.5, 0.14 + weave * 1.3 - crease_ao * 0.5, 0.17 + weave * 1.3 - crease_ao * 0.5, 1.0),
                    6 => Color::new(0.83 + grad * 0.4, 0.68 + grad * 0.4, 0.60 + grad * 0.4, 1.0),
                    7 => Color::new(0.20 + grad, 0.23 + grad, 0.27 + grad, 1.0),
                    8 => Color::new(0.76 + grad, 0.64 + grad, 0.28 + grad, 1.0),
                    9 => Color::new(0.85 + fx * 0.15, 0.96, 1.0, 1.0),
                    10 => Color::new(0.06 + grid * 0.3, 0.42 + grid + fy * 0.25, 0.48 + grid, 1.0),
                    _ => Color::new(0.88 + grad, 0.70 + grad, 0.16 + grad, 1.0),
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
struct HandVert {
    bind_pos: Vec3,
    bind_norm: Vec3,
    uv: Vec2,
    b0: u8,
    w0: f32,
    b1: u8,
    w1: f32,
}

struct HandMesh {
    verts: Vec<HandVert>,
    indices: Vec<u16>,
}

impl HandMesh {
    fn new() -> Self { Self { verts: Vec::new(), indices: Vec::new() } }

    fn add_limb_loft(&mut self, stations: &[(Vec3, f32, f32, u8, f32, u8, f32, VmSwatch)], segs: usize, nail_tip: Option<VmSwatch>) {
        let base_idx = self.verts.len() as u16;
        let count = stations.len();
        for (ri, &(center, rx, ry, b0, w0, b1, w1, sw)) in stations.iter().enumerate() {
            let v_t = ri as f32 / (count.max(2) - 1) as f32;
            for s in 0..segs {
                let u_t = s as f32 / segs as f32;
                let ang = u_t * std::f32::consts::TAU;
                let use_sw = if ri >= count.saturating_sub(2) && ang.sin() > 0.35 {
                    nail_tip.unwrap_or(sw)
                } else {
                    sw
                };
                self.verts.push(HandVert {
                    bind_pos: center + vec3(ang.cos() * rx, ang.sin() * ry, 0.0),
                    bind_norm: Vec3::ZERO,
                    uv: vm_uv(use_sw, u_t, v_t),
                    b0, w0, b1, w1,
                });
            }
        }
        let s_u16 = segs as u16;
        for r in 0..(count as u16 - 1) {
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                let (i00, i10) = (base_idx + r * s_u16 + s, base_idx + r * s_u16 + sn);
                let (i01, i11) = (base_idx + (r + 1) * s_u16 + s, base_idx + (r + 1) * s_u16 + sn);
                self.indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
            }
        }
        if let Some(&(end_c, _rx, _ry, b0, w0, b1, w1, sw)) = stations.last() {
            let tip_idx = self.verts.len() as u16;
            self.verts.push(HandVert {
                bind_pos: end_c + vec3(0.0, 0.0, 0.002),
                bind_norm: Vec3::Z,
                uv: vm_uv(sw, 0.5, 1.0),
                b0, w0, b1, w1,
            });
            let last_ring = base_idx + (count as u16 - 1) * s_u16;
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                self.indices.extend_from_slice(&[last_ring + s, last_ring + sn, tip_idx]);
            }
        }
        if let Some(&(start_c, _rx, _ry, b0, w0, b1, w1, sw)) = stations.first() {
            let back_idx = self.verts.len() as u16;
            self.verts.push(HandVert {
                bind_pos: start_c - vec3(0.0, 0.0, 0.002),
                bind_norm: Vec3::NEG_Z,
                uv: vm_uv(sw, 0.5, 0.0),
                b0, w0, b1, w1,
            });
            for s in 0..s_u16 {
                let sn = (s + 1) % s_u16;
                self.indices.extend_from_slice(&[base_idx + sn, base_idx + s, back_idx]);
            }
        }
        let added = ((count - 1) * segs * 2 + segs * 2) * 3;
        for tri in self.indices[self.indices.len() - added..].chunks(3) {
            let &[i0, i1, i2] = tri else { continue };
            let (a, b, c) = (self.verts[i0 as usize].bind_pos, self.verts[i1 as usize].bind_pos, self.verts[i2 as usize].bind_pos);
            let n = (b - a).cross(c - a);
            for &idx in tri { self.verts[idx as usize].bind_norm += n; }
        }
        for v in &mut self.verts[base_idx as usize..] { v.bind_norm = v.bind_norm.normalize_or_zero(); }
    }

    fn add_prop_box(&mut self, center: Vec3, half: Vec3, sw: VmSwatch) {
        let corners = [
            vec3(-half.x, -half.y, -half.z), vec3(half.x, -half.y, -half.z),
            vec3(half.x, half.y, -half.z), vec3(-half.x, half.y, -half.z),
            vec3(-half.x, -half.y, half.z), vec3(half.x, -half.y, half.z),
            vec3(half.x, half.y, half.z), vec3(-half.x, half.y, half.z),
        ];
        let faces: [([usize; 4], Vec3); 6] = [
            ([0, 1, 2, 3], -Vec3::Z), ([5, 4, 7, 6], Vec3::Z),
            ([4, 0, 3, 7], -Vec3::X), ([1, 5, 6, 2], Vec3::X),
            ([3, 2, 6, 7], Vec3::Y), ([4, 5, 1, 0], -Vec3::Y),
        ];
        let uvs = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        for (idx, n) in faces {
            let base = self.verts.len() as u16;
            for (k, &ci) in idx.iter().enumerate() {
                self.verts.push(HandVert {
                    bind_pos: center + corners[ci],
                    bind_norm: n,
                    uv: vm_uv(sw, uvs[k].0, uvs[k].1),
                    b0: HB_WRIST as u8, w0: 1.0, b1: HB_WRIST as u8, w1: 0.0,
                });
            }
            self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

fn build_hand_mesh(side: f32, gender: Gender, gear: GearMode) -> (HandMesh, [Vec3; HAND_BONES]) {
    let mut m = HandMesh::new();
    let mut joints = [Vec3::ZERO; HAND_BONES];
    let is_male = gender == Gender::Male;
    let is_dive = gear == GearMode::DivingGear;

    let hand_sw = if is_dive { VmSwatch::DiveGlove } else if is_male { VmSwatch::SkinMale } else { VmSwatch::SkinFemale };
    let cuff_sw = if is_male { VmSwatch::AccentTeal } else { VmSwatch::AccentOrange };
    let nail_sw = if is_dive { None } else { Some(VmSwatch::Nail) };
    let s = if is_male { 1.0 } else { 0.89 };

    joints[HB_FOREARM] = vec3(0.0, 0.0, -0.35);
    joints[HB_WRIST] = vec3(0.0, 0.0, 0.0);

    let r_arm = 0.044 * s;
    let r_wrist = 0.029 * s;
    let arm_stations = [
        (vec3(0.0, -0.010, -0.36), r_arm * 1.24, r_arm * 1.18, HB_FOREARM as u8, 1.0, HB_FOREARM as u8, 0.0, VmSwatch::Neoprene),
        (vec3(0.0, -0.004, -0.18), r_arm * 1.10, r_arm * 1.04, HB_FOREARM as u8, 0.95, HB_WRIST as u8, 0.05, VmSwatch::Neoprene),
        (vec3(0.0,  0.000, -0.075), r_arm * 0.95, r_arm * 0.90, HB_FOREARM as u8, 0.75, HB_WRIST as u8, 0.25, cuff_sw),
        (vec3(0.0,  0.000, -0.018), r_wrist, r_wrist * 0.78, HB_WRIST as u8, 0.90, HB_FOREARM as u8, 0.10, hand_sw),
        (vec3(0.0,  0.003,  0.036 * s), r_wrist * 1.30, r_wrist * 0.56, HB_WRIST as u8, 1.0, HB_WRIST as u8, 0.0, hand_sw),
        (vec3(0.0,  0.004,  0.078 * s), r_wrist * 1.34, r_wrist * 0.48, HB_WRIST as u8, 1.0, HB_WRIST as u8, 0.0, hand_sw),
    ];
    m.add_limb_loft(&arm_stations, 18, None);

    if side < 0.0 {
        m.add_prop_box(vec3(side * r_arm * 0.86, 0.014 * s, -0.040 * s), vec3(0.008 * s, 0.017 * s, 0.020 * s), VmSwatch::Gunmetal);
        m.add_prop_box(vec3(side * r_arm * 0.94, 0.014 * s, -0.040 * s), vec3(0.002 * s, 0.013 * s, 0.016 * s), VmSwatch::ScannerScreen);
    }

    let finger_specs: [(usize, f32, f32, f32, f32); 4] = [
        (HB_INDEX,  -side * 0.0255 * s,  0.001 * s, 0.078 * s, 0.0088 * s),
        (HB_MIDDLE, -side * 0.0085 * s,  0.003 * s, 0.086 * s, 0.0092 * s),
        (HB_RING,    side * 0.0085 * s,  0.001 * s, 0.080 * s, 0.0086 * s),
        (HB_PINKY,   side * 0.0245 * s, -0.002 * s, 0.065 * s, 0.0074 * s),
    ];

    for (base_b, fx, fy, total_len, rad) in finger_specs {
        let (l1, l2, l3) = (total_len * 0.45, total_len * 0.32, total_len * 0.23);
        let z0 = 0.076 * s;
        let (z1, z2, z3) = (z0 + l1, z0 + l1 + l2, z0 + total_len);
        joints[base_b] = vec3(fx, fy, z0);
        joints[base_b + 1] = vec3(fx, fy, z1);
        joints[base_b + 2] = vec3(fx, fy, z2);

        let (b0, b1, b2) = (base_b as u8, (base_b + 1) as u8, (base_b + 2) as u8);
        let f_stations = [
            (vec3(fx, fy + 0.001, z0 - 0.006), rad * 1.16, rad * 1.10, HB_WRIST as u8, 0.45, b0, 0.55, hand_sw),
            (vec3(fx, fy, z0 + l1 * 0.5), rad * 0.98, rad * 0.92, b0, 1.0, b0, 0.0, hand_sw),
            (vec3(fx, fy, z1), rad * 0.90, rad * 0.84, b0, 0.50, b1, 0.50, hand_sw),
            (vec3(fx, fy, z1 + l2 * 0.5), rad * 0.84, rad * 0.78, b1, 1.0, b1, 0.0, hand_sw),
            (vec3(fx, fy, z2), rad * 0.76, rad * 0.70, b1, 0.50, b2, 0.50, hand_sw),
            (vec3(fx, fy, z2 + l3 * 0.65), rad * 0.70, rad * 0.58, b2, 1.0, b2, 0.0, hand_sw),
            (vec3(fx, fy, z3), rad * 0.28, rad * 0.24, b2, 1.0, b2, 0.0, hand_sw),
        ];
        m.add_limb_loft(&f_stations, 12, nail_sw);
    }

    let tx = -side * 0.034 * s;
    let ty = -0.009 * s;
    let tz0 = 0.026 * s;
    let tl = 0.062 * s;
    let tr = 0.0102 * s;
    joints[HB_THUMB] = vec3(tx, ty, tz0);
    joints[HB_THUMB + 1] = vec3(tx - side * 0.008 * s, ty - 0.004 * s, tz0 + tl * 0.48);
    joints[HB_THUMB + 2] = vec3(tx - side * 0.011 * s, ty - 0.005 * s, tz0 + tl * 0.84);

    let (tb0, tb1, tb2) = (HB_THUMB as u8, (HB_THUMB + 1) as u8, (HB_THUMB + 2) as u8);
    let thumb_stations = [
        (vec3(tx * 0.62, ty * 0.48, tz0 - 0.012), tr * 1.55, tr * 1.35, HB_WRIST as u8, 0.65, tb0, 0.35, hand_sw),
        (joints[HB_THUMB], tr * 1.16, tr * 1.08, tb0, 1.0, tb0, 0.0, hand_sw),
        (joints[HB_THUMB + 1], tr * 0.96, tr * 0.90, tb0, 0.50, tb1, 0.50, hand_sw),
        (joints[HB_THUMB + 2], tr * 0.84, tr * 0.76, tb1, 0.50, tb2, 0.50, hand_sw),
        (joints[HB_THUMB + 2] + vec3(-side * 0.003, -0.002, tl * 0.32), tr * 0.34, tr * 0.30, tb2, 1.0, tb2, 0.0, hand_sw),
    ];
    m.add_limb_loft(&thumb_stations, 12, nail_sw);

    (m, joints)
}

fn build_item_mesh(item: HeldItem) -> HandMesh {
    let mut m = HandMesh::new();
    let w = HB_WRIST as u8;
    match item {
        HeldItem::EmptyHands => {}
        HeldItem::UnderwaterScanner => {
            let grip = [
                (vec3(0.0, -0.068, 0.0), 0.016, 0.018, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
                (vec3(0.0,  0.036, 0.0), 0.017, 0.019, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
            ];
            m.add_limb_loft(&grip, 14, None);
            let head = [
                (vec3(0.0, 0.046, 0.005), 0.044, 0.016, w, 1.0, w, 0.0, VmSwatch::SafetyYellow),
                (vec3(0.0, 0.088, 0.038), 0.056, 0.018, w, 1.0, w, 0.0, VmSwatch::SafetyYellow),
                (vec3(0.0, 0.118, 0.065), 0.042, 0.014, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
            ];
            m.add_limb_loft(&head, 12, None);
            m.add_prop_box(vec3(0.0, 0.096, 0.024), vec3(0.042, 0.026, 0.004), VmSwatch::ScannerScreen);
        }
        HeldItem::HarpoonSpeargun => {
            let grip = [
                (vec3(0.0, -0.068, -0.014), 0.016, 0.019, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
                (vec3(0.0,  0.000,  0.000), 0.016, 0.019, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
                (vec3(0.0,  0.052,  0.012), 0.018, 0.021, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
            ];
            m.add_limb_loft(&grip, 14, None);
            m.add_prop_box(vec3(0.0, 0.026, 0.036), vec3(0.004, 0.016, 0.015), VmSwatch::Gunmetal);
            m.add_prop_box(vec3(0.0, 0.032, 0.026), vec3(0.003, 0.009, 0.004), VmSwatch::Brass);

            let barrel = [
                (vec3(0.0, 0.072, -0.045), 0.019, 0.021, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
                (vec3(0.0, 0.074,  0.025), 0.021, 0.023, w, 1.0, w, 0.0, VmSwatch::AccentOrange),
                (vec3(0.0, 0.074,  0.300), 0.018, 0.019, w, 1.0, w, 0.0, VmSwatch::AccentOrange),
                (vec3(0.0, 0.074,  0.380), 0.015, 0.016, w, 1.0, w, 0.0, VmSwatch::Gunmetal),
                (vec3(0.0, 0.076,  0.415), 0.021, 0.019, w, 1.0, w, 0.0, VmSwatch::Brass),
            ];
            m.add_limb_loft(&barrel, 8, None);

            for side in [-1.0_f32, 1.0_f32] {
                let band = [
                    (vec3(side * 0.020, 0.076, 0.160), 0.0045, 0.0045, w, 1.0, w, 0.0, VmSwatch::DiveGlove),
                    (vec3(side * 0.020, 0.076, 0.405), 0.0045, 0.0045, w, 1.0, w, 0.0, VmSwatch::DiveGlove),
                ];
                m.add_limb_loft(&band, 8, None);
            }

            let spear = [
                (vec3(0.0, 0.096, 0.025), 0.0042, 0.0042, w, 1.0, w, 0.0, VmSwatch::Brass),
                (vec3(0.0, 0.096, 0.495), 0.0042, 0.0042, w, 1.0, w, 0.0, VmSwatch::Brass),
                (vec3(0.0, 0.096, 0.508), 0.0105, 0.0050, w, 1.0, w, 0.0, VmSwatch::Brass),
                (vec3(0.0, 0.096, 0.555), 0.0012, 0.0012, w, 1.0, w, 0.0, VmSwatch::LensGlow),
            ];
            m.add_limb_loft(&spear, 8, None);
        }
    }
    m
}
pub struct FirstPersonViewmodel {
    pub item: HeldItem,
    pub gender: Gender,
    pub gear: GearMode,
    texture: Texture2D,
    left_mesh: HandMesh,
    left_joints: [Vec3; HAND_BONES],
    right_mesh: HandMesh,
    right_joints: [Vec3; HAND_BONES],
    item_mesh: HandMesh,
    sway_offset: Vec3,
    sway_rot: Vec2,
    equip_t: f32,
    bob_phase: f32,
}


impl FirstPersonViewmodel {
    pub fn new(gender: Gender, gear: GearMode) -> Self {
        let (left_mesh, left_joints) = build_hand_mesh(-1.0, gender, gear);
        let (right_mesh, right_joints) = build_hand_mesh(1.0, gender, gear);
        Self {
            item: HeldItem::EmptyHands,
            gender,
            gear,
            texture: build_viewmodel_atlas(),
            left_mesh,
            left_joints,
            right_mesh,
            right_joints,
            item_mesh: build_item_mesh(HeldItem::EmptyHands),
            sway_offset: Vec3::ZERO,
            sway_rot: Vec2::ZERO,
            equip_t: 1.0,
            bob_phase: 0.0,
        }
    }

    pub fn set_appearance(&mut self, gender: Gender, gear: GearMode) {
        if self.gender != gender || self.gear != gear {
            self.gender = gender;
            self.gear = gear;
            let (lm, lj) = build_hand_mesh(-1.0, gender, gear);
            let (rm, rj) = build_hand_mesh(1.0, gender, gear);
            self.left_mesh = lm; self.left_joints = lj;
            self.right_mesh = rm; self.right_joints = rj;
        }
    }

    pub fn set_item(&mut self, item: HeldItem) {
        if self.item != item {
            self.item = item;
            self.item_mesh = build_item_mesh(item);
            self.equip_t = 0.0;
        }
    }

    pub fn update(&mut self, mouse_delta: Vec2, speed: f32, is_swimming: bool, dt: f32) {
        let damp = 1.0 - (-10.5 * dt).exp();
        let target_sway_rot = vec2((-mouse_delta.x * 0.18).clamp(-0.08, 0.08), (mouse_delta.y * 0.18).clamp(-0.07, 0.07));
        self.sway_rot = self.sway_rot.lerp(target_sway_rot, damp);
        self.sway_offset = self.sway_offset.lerp(vec3(-self.sway_rot.x * 0.09, -self.sway_rot.y * 0.08, 0.0), damp);
        self.equip_t = (self.equip_t + dt * 4.2).min(1.0);
        let rate = if is_swimming { 3.2 } else if speed > 0.2 { 2.2 * speed } else { 1.6 };
        self.bob_phase += rate * dt;
    }

    fn compute_hand_bones(side: f32, item: HeldItem, phase: f32, is_swim: bool) -> [Quat; HAND_BONES] {
        let mut rot = [Quat::IDENTITY; HAND_BONES];
        let holding_right = side > 0.0 && item != HeldItem::EmptyHands;
        let supporting_left = side < 0.0 && item == HeldItem::HarpoonSpeargun;
        let left_sculling = is_swim && side < 0.0 && item == HeldItem::UnderwaterScanner;
        let inward = -side;

        for (f_idx, base) in [HB_INDEX, HB_MIDDLE, HB_RING, HB_PINKY].iter().enumerate() {
            let (mcp, pip, dip) = if holding_right {
                if item == HeldItem::HarpoonSpeargun && f_idx == 0 {
                    (0.40, 0.36, 0.20)
                } else {
                    let wrap = 0.90 + f_idx as f32 * 0.04;
                    (wrap, wrap * 1.12, wrap * 0.85)
                }
            } else if supporting_left {
                let cradle = 0.52 + f_idx as f32 * 0.04;
                (cradle, cradle * 1.05, cradle * 0.70)
            } else if is_swim || left_sculling {
                let p = phase * 0.9;
                let cup = (-p.cos()).max(0.0) * 0.24;
                let base_c = 0.20 + f_idx as f32 * 0.04 + cup;
                (base_c * 0.85, base_c * 1.05, base_c * 0.75)
            } else {
                let wave = (phase - f_idx as f32 * 0.25).sin() * 0.025;
                let deg = (42.0 + f_idx as f32 * 11.0).to_radians() + wave;
                (deg * 1.05, deg * 1.35, deg * 1.00)
            };
            rot[*base] = Quat::from_rotation_x(-mcp);
            rot[*base + 1] = Quat::from_rotation_x(-pip);
            rot[*base + 2] = Quat::from_rotation_x(-dip);
        }

        if holding_right {
            rot[HB_THUMB] = Quat::from_rotation_x(-0.56) * Quat::from_rotation_z(-inward * 0.68);
            rot[HB_THUMB + 1] = Quat::from_rotation_x(-0.48);
            rot[HB_THUMB + 2] = Quat::from_rotation_x(-0.40);
        } else if supporting_left {
            rot[HB_THUMB] = Quat::from_rotation_x(-0.30) * Quat::from_rotation_z(-inward * 0.42);
            rot[HB_THUMB + 1] = Quat::from_rotation_x(-0.26);
            rot[HB_THUMB + 2] = Quat::from_rotation_x(-0.18);
        } else {
            rot[HB_THUMB] = Quat::from_rotation_x(-0.24) * Quat::from_rotation_z(-inward * 0.36);
            rot[HB_THUMB + 1] = Quat::from_rotation_x(-0.22);
            rot[HB_THUMB + 2] = Quat::from_rotation_x(-0.18);
        }
        rot
    }

    pub fn draw_scooter_hands(&self, time: f32, is_thrusting: bool) {
        let vib = if is_thrusting { (time * 48.0).sin() * 0.002 } else { 0.0 };
        let bx = (time * 3.2).cos() * if is_thrusting { 0.006 } else { 0.002 };
        let by = (time * 6.4).sin() * if is_thrusting { 0.005 } else { 0.002 } + vib;

        for (side, mesh, joints) in [
            (-1.0_f32, &self.left_mesh, &self.left_joints),
            ( 1.0_f32, &self.right_mesh, &self.right_joints),
        ] {
            let wrist_anchor = vec3(side * 0.19 + bx, -0.32 + by, -0.74) + self.sway_offset;
            let arm_orient = Quat::from_rotation_y(std::f32::consts::PI + side * 0.22 + self.sway_rot.x)
                * Quat::from_rotation_x(0.10 + self.sway_rot.y)
                * Quat::from_rotation_z(-side * 0.55);
            let root_xf = Mat4::from_translation(wrist_anchor) * Mat4::from_quat(arm_orient);

            let mut bone_rots = [Quat::IDENTITY; HAND_BONES];
            for (f_idx, base) in [HB_INDEX, HB_MIDDLE, HB_RING, HB_PINKY].iter().enumerate() {
                let curl = 1.05 + f_idx as f32 * 0.04;
                bone_rots[*base] = Quat::from_rotation_x(curl);
                bone_rots[*base + 1] = Quat::from_rotation_x(curl * 1.15);
                bone_rots[*base + 2] = Quat::from_rotation_x(curl * 0.85);
            }
            bone_rots[HB_THUMB] = Quat::from_rotation_z(-side * 0.45) * Quat::from_rotation_x(0.65);
            bone_rots[HB_THUMB + 1] = Quat::from_rotation_x(0.55);
            bone_rots[HB_THUMB + 2] = Quat::from_rotation_x(0.45);

            let mut world_mat = [Mat4::IDENTITY; HAND_BONES];
            world_mat[HB_FOREARM] = root_xf * Mat4::from_translation(joints[HB_FOREARM]);
            for i in 1..HAND_BONES {
                let p = if i == HB_WRIST { HB_FOREARM }
                    else if i == HB_THUMB || i == HB_INDEX || i == HB_MIDDLE
                        || i == HB_RING || i == HB_PINKY { HB_WRIST }
                    else { i - 1 };
                let pivot = joints[i] - joints[p];
                world_mat[i] = world_mat[p]
                    * Mat4::from_translation(pivot)
                    * Mat4::from_quat(bone_rots[i]);
            }
            let mut skin_mat = [Mat4::IDENTITY; HAND_BONES];
            for i in 0..HAND_BONES {
                skin_mat[i] = world_mat[i] * Mat4::from_translation(-joints[i]);
            }
            draw_hand_batched(mesh, &skin_mat, &self.texture);
        }
    }

    pub fn draw(&self, speed: f32, is_swimming: bool) {
        let ease = 1.0 - (1.0 - self.equip_t).powf(3.0);
        let equip_drop = (1.0 - ease) * -0.18;
        let move_t = (speed / 6.5).clamp(0.0, 1.0);
        let bob_amp = 0.004 + move_t * 0.015;

        for (side, mesh, joints) in [
            (-1.0_f32, &self.left_mesh, &self.left_joints),
            (1.0_f32, &self.right_mesh, &self.right_joints),
        ] {
            let holding_right = side > 0.0 && self.item != HeldItem::EmptyHands;
            let supporting_left = side < 0.0 && self.item == HeldItem::HarpoonSpeargun;
            let left_sculling = is_swimming && side < 0.0 && self.item == HeldItem::UnderwaterScanner;
            let unused_left = !is_swimming && side < 0.0 && self.item == HeldItem::UnderwaterScanner;
            let phase_side = self.bob_phase + if side < 0.0 { 0.0 } else { std::f32::consts::PI };

            let p = self.bob_phase * 0.90;
            let reach_fwd = p.cos();
            let sweep_out = p.sin().max(0.0);

            let swing = if is_swimming && !holding_right && !supporting_left {
                vec3(
                    side * (-0.08 + sweep_out * 0.21),
                    0.04 + reach_fwd * 0.03 - sweep_out * 0.035,
                    -0.06 - reach_fwd * 0.095,
                )
            } else if is_swimming && (holding_right || supporting_left) {
                vec3(
                    (p * 0.8).sin() * 0.016,
                    (p * 1.1).cos() * 0.018 + equip_drop,
                    (p * 0.7).sin() * 0.014,
                )
            } else if holding_right || supporting_left {
                vec3(self.bob_phase.cos() * bob_amp * 0.45, (self.bob_phase * 2.0).sin().abs() * bob_amp * 0.55 + equip_drop, 0.0)
            } else {
                vec3(
                    self.bob_phase.cos() * bob_amp * 0.55,
                    (self.bob_phase * 2.0).sin().abs() * bob_amp * 0.7,
                    -phase_side.sin() * move_t * 0.045,
                )
            };

            let base_anchor = if self.item == HeldItem::HarpoonSpeargun && side > 0.0 {
                vec3(0.16, -0.18, -0.36)
            } else if supporting_left {
                vec3(0.03, -0.19, -0.56)
            } else if holding_right {
                vec3(0.20, -0.110, -0.45)
            } else if left_sculling {
                vec3(-0.22, -0.175, -0.46)
            } else if unused_left {
                vec3(-0.26, -0.32, -0.36)
            } else {
                vec3(side * 0.24, -0.180, -0.48)
            };
            let wrist_anchor = base_anchor + self.sway_offset + swing;

            let arm_orient = if holding_right {
                let swim_drift = if is_swimming { (p * 0.8).sin() * 0.04 } else { 0.0 };
                Quat::from_rotation_y(std::f32::consts::PI + 0.05 + self.sway_rot.x + swim_drift)
                    * Quat::from_rotation_x(0.08 + self.sway_rot.y + swim_drift * 0.6)
                    * Quat::from_rotation_z(-1.12 + swim_drift)
            } else if supporting_left {
                let swim_drift = if is_swimming { (p * 0.8).sin() * 0.04 } else { 0.0 };
                Quat::from_rotation_y(std::f32::consts::PI - 0.34 + self.sway_rot.x + swim_drift)
                    * Quat::from_rotation_x(-0.10 + self.sway_rot.y)
                    * Quat::from_rotation_z(2.38)
            } else if is_swimming {
                let palm_roll = -side * (0.65 - sweep_out * 1.15);
                let arm_yaw = std::f32::consts::PI + side * (0.34 - sweep_out * 0.68) + self.sway_rot.x;
                Quat::from_rotation_y(arm_yaw)
                    * Quat::from_rotation_x(-0.08 + reach_fwd * 0.14 + self.sway_rot.y)
                    * Quat::from_rotation_z(palm_roll)
            } else {
                Quat::from_rotation_y(std::f32::consts::PI + side * 0.38 + self.sway_rot.x)
                    * Quat::from_rotation_x(0.02 + self.sway_rot.y - phase_side.sin() * move_t * 0.12)
                    * Quat::from_rotation_z(-side * 0.86)
            };

            let root_xf = Mat4::from_translation(wrist_anchor) * Mat4::from_quat(arm_orient);
            let bone_rots = Self::compute_hand_bones(side, self.item, self.bob_phase, is_swimming);

            let mut world_mat = [Mat4::IDENTITY; HAND_BONES];
            world_mat[HB_FOREARM] = root_xf * Mat4::from_translation(joints[HB_FOREARM]);
            for i in 1..HAND_BONES {
                let p = if i == HB_WRIST { HB_FOREARM }
                    else if i == HB_THUMB || i == HB_INDEX || i == HB_MIDDLE || i == HB_RING || i == HB_PINKY { HB_WRIST }
                    else { i - 1 };
                let pivot = joints[i] - joints[p];
                world_mat[i] = world_mat[p] * Mat4::from_translation(pivot) * Mat4::from_quat(bone_rots[i]);
            }

            let mut skin_mat = [Mat4::IDENTITY; HAND_BONES];
            for i in 0..HAND_BONES {
                skin_mat[i] = world_mat[i] * Mat4::from_translation(-joints[i]);
            }

            draw_hand_batched(mesh, &skin_mat, &self.texture);

            if holding_right {
                let grip_offset = Mat4::from_translation(vec3(0.0, -0.022, 0.048)) * Mat4::from_rotation_z(0.14);
                let prop_mat = [world_mat[HB_WRIST] * grip_offset; HAND_BONES];
                draw_hand_batched(&self.item_mesh, &prop_mat, &self.texture);
            }
        }
    }
}

fn draw_hand_batched(mesh: &HandMesh, skin_mat: &[Mat4; HAND_BONES], texture: &Texture2D) {
    if mesh.indices.is_empty() { return; }
    let key_dir = vec3(0.45, 0.80, -0.35).normalize();
    let rim_dir = vec3(-0.30, 0.40, 0.85).normalize();

    let mut verts = Vec::with_capacity(mesh.verts.len());
    for v in &mesh.verts {
        let m0 = skin_mat[v.b0 as usize];
        let m1 = skin_mat[v.b1 as usize];
        let pos = m0.transform_point3(v.bind_pos) * v.w0 + m1.transform_point3(v.bind_pos) * v.w1;
        let norm = (m0.transform_vector3(v.bind_norm) * v.w0 + m1.transform_vector3(v.bind_norm) * v.w1).normalize_or_zero();
        let shade = (0.42 + norm.dot(key_dir).max(0.0) * 0.65 + norm.dot(rim_dir).max(0.0).powf(2.0) * 0.30).min(1.25);
        verts.push(Vertex {
            position: pos,
            uv: v.uv,
            color: Color::new(shade, shade, shade, 1.0).into(),
            normal: vec4(norm.x, norm.y, norm.z, 0.0),
        });
    }

    for chunk in mesh.indices.chunks(3000) {
        draw_mesh(&Mesh {
            vertices: verts.clone(),
            indices: chunk.to_vec(),
            texture: Some(texture.clone()),
        });
    }
}





















