use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum StalkerMode {
    Lurking,
    BlindSpotScare,
    BackLatch,
    TeaseStalk,
    Hunting,
    Dragging,
}

pub struct PuddleStalker {
    pub active: bool,
    pub pos: Vec3,
    pub yaw: f32,
    pub emergence: f32,
    pub stride_phase: f32,
    pub mode: StalkerMode,
    pub aggression: f32,
    pub drag_progress: f32,
    pub scare_cooldown: f32,
    pub latch_timer: f32,
    pub jumpscare_flash: f32,
}

impl PuddleStalker {
    pub fn new() -> Self {
        Self {
            active: true,
            pos: vec3(-6.0, 4.8, 12.0),
            yaw: 0.0,
            emergence: 0.0,
            stride_phase: 0.0,
            mode: StalkerMode::Lurking,
            aggression: 0.0,
            drag_progress: 0.0,
            scare_cooldown: 22.0,
            latch_timer: 0.0,
            jumpscare_flash: 0.0,
        }
    }















    pub fn update_ai(
        &mut self,
        dt: f32,
        time: f32,
        player_pos: Vec3,
        cam_fwd: Vec3,
        player_indoors: bool,
        player_swimming: bool,
        noise: f32,
        stamina: f32,
        sanity: f32,
    ) -> (bool, bool, bool) {
        if !self.active { return (false, false, false); }
        let dt = dt.min(0.05);
        if self.scare_cooldown > 0.0 { self.scare_cooldown = (self.scare_cooldown - dt).max(0.0); }
        if self.jumpscare_flash > 0.0 { self.jumpscare_flash = (self.jumpscare_flash - dt * 2.4).max(0.0); }

        if player_indoors || player_swimming {
            self.mode = StalkerMode::Lurking;
            self.aggression = (self.aggression - dt * 0.4).max(0.0);
            self.emergence = self.emergence.lerp(0.0, (dt * 3.0).min(1.0));
            return (false, false, false);
        }

        let flat_fwd = vec3(cam_fwd.x, 0.0, cam_fwd.z).normalize_or_zero();
        let to_stalker = vec3(self.pos.x - player_pos.x, 0.0, self.pos.z - player_pos.z);
        let dist = to_stalker.length();
        let look_dot = to_stalker.normalize_or_zero().dot(flat_fwd);

        if self.mode == StalkerMode::Dragging {
            self.emergence = self.emergence.lerp(0.32, (dt * 4.5).min(1.0));
            self.stride_phase += dt * 10.0;
            return (true, false, false);
        }

        if self.mode == StalkerMode::BackLatch {
            self.pos = player_pos - flat_fwd * 0.52;
            self.pos.y = crate::ragdoll::DiverRagdoll::floor_at(player_pos);
            self.yaw = flat_fwd.x.atan2(flat_fwd.z);
            self.emergence = 1.0;
            self.stride_phase += dt * 14.0;
            self.latch_timer -= dt;
            if self.latch_timer <= 0.0 {
                self.pos = player_pos + flat_fwd * 0.95;
                self.yaw = (-flat_fwd.x).atan2(-flat_fwd.z);
                self.jumpscare_flash = 1.0;
                self.scare_cooldown = 48.0;
                self.mode = StalkerMode::Lurking;
                return (false, false, true);
            }
            return (false, true, false);
        }

        if sanity > 60.0 {
            if self.mode == StalkerMode::BlindSpotScare {
                self.emergence = self.emergence.lerp(1.0, (dt * 7.0).min(1.0));
                let to_p = player_pos - self.pos;
                self.yaw = to_p.x.atan2(to_p.z);
                self.latch_timer += dt;
                if look_dot > 0.42 && dist < 5.2 {
                    self.jumpscare_flash = 1.0;
                    self.scare_cooldown = 52.0;
                    self.mode = StalkerMode::Lurking;
                    self.emergence = 0.0;
                    return (false, false, true);
                }
                if self.latch_timer > 4.2 {
                    self.mode = StalkerMode::BackLatch;
                    self.latch_timer = 2.8;
                    self.drag_progress = 0.0;
                    return (false, true, false);
                }
                return (false, false, false);
            }

            self.mode = StalkerMode::Lurking;
            self.emergence = self.emergence.lerp(0.0, (dt * 4.0).min(1.0));
            if self.scare_cooldown <= 0.0 && noise > 22.0 && dist > 6.0 {
                let behind = player_pos - flat_fwd * 2.75;
                let th = crate::world::terrain_height(behind.x, behind.z);
                if th > 1.4 {
                    self.pos = vec3(behind.x, th, behind.z);
                    self.yaw = flat_fwd.x.atan2(flat_fwd.z);
                    self.mode = StalkerMode::BlindSpotScare;
                    self.latch_timer = 0.0;
                    self.emergence = 0.85;
                }
            }
            return (false, false, false);
        }

        if sanity >= 25.0 {
            self.mode = StalkerMode::TeaseStalk;
            if look_dot > 0.20 && dist < 28.0 {
                self.emergence = self.emergence.lerp(0.0, (dt * 9.0).min(1.0));
            } else {
                self.emergence = self.emergence.lerp(0.82, (dt * 2.2).min(1.0));
                let side_sign = if (time * 0.35).sin() >= 0.0 { 1.0 } else { -1.0 };
                let flank = vec3(-flat_fwd.z * side_sign, 0.0, flat_fwd.x * side_sign);
                let target_p = player_pos - flat_fwd * 10.5 + flank * 9.0;
                let dir = (target_p - self.pos).normalize_or_zero();
                self.pos += dir * 3.1 * dt;
                self.pos.y = crate::ragdoll::DiverRagdoll::floor_at(self.pos);
                self.stride_phase += 6.5 * dt;
            }
            let to_p = player_pos - self.pos;
            self.yaw = to_p.x.atan2(to_p.z);
            return (false, false, false);
        }

        let stam_vuln = ((45.0 - stamina) / 45.0).clamp(0.0, 1.0);
        let sound_sig = (noise / 100.0).clamp(0.0, 1.0);
        self.aggression = (0.55 + sound_sig * 0.35 + stam_vuln * 0.25).clamp(0.0, 1.0);
        self.mode = StalkerMode::Hunting;
        self.emergence = self.emergence.lerp(1.0, (dt * 4.0).min(1.0));

        if dist > 0.05 {
            let to_p = player_pos - self.pos;
            self.yaw = to_p.x.atan2(to_p.z);
            let chase_spd = 5.4 + stam_vuln * 1.6;
            self.pos += to_p.normalize_or_zero() * chase_spd * dt;
            self.pos.y = crate::ragdoll::DiverRagdoll::floor_at(self.pos);
            self.stride_phase += chase_spd * 3.0 * dt;
        }
        if dist <= 1.80 {
            self.mode = StalkerMode::Dragging;
            self.drag_progress = 0.0;
            return (true, false, false);
        }
        (false, false, false)
    }

    fn draw_limb(a: Vec3, b: Vec3, r0: f32, r1: f32, col: Color) {
        for s in 0..=5 {
            let t = s as f32 / 5.0;
            draw_sphere(a.lerp(b, t), r0 + (r1 - r0) * t, None, col);
        }
    }

    fn head_and_eyes(&self, time: f32) -> (Vec3, Vec3, Vec3) {
        let e = self.emergence.clamp(0.0, 1.0);
        let fwd = vec3(self.yaw.sin(), 0.0, self.yaw.cos());
        let right = vec3(-self.yaw.cos(), 0.0, self.yaw.sin());
        let twitch = (time * 13.0).sin() * 0.025 * e;
        let head_h = 0.06 + e * 2.86 + (time * 2.4).sin() * 0.03 * e;
        let head = self.pos + Vec3::Y * head_h + fwd * (0.24 + e * 0.34) + right * twitch;
        (head, fwd, right)
    }

    pub fn draw(&self, time: f32) {
        if !self.active { return; }
        let e = self.emergence.clamp(0.0, 1.0);
        let (head, fwd, right) = self.head_and_eyes(time);

        // Bog-rotted flesh, exposed ribcage bone, and wet kelp/sludge tendrils
        let bog_skin = Color::new(0.032, 0.042, 0.036, 0.98);
        let rot_moss = Color::new(0.055, 0.075, 0.052, 0.96);
        let bone_pale = Color::new(0.24, 0.25, 0.21, 0.95);
        let maw_blood = Color::new(0.38, 0.04, 0.05, 0.98);

        let pelvis = self.pos + Vec3::Y * (0.04 + e * 1.48);
        let mid_spine = self.pos + Vec3::Y * (0.05 + e * 2.02) + fwd * (e * 0.16);
        let shoulders = self.pos + Vec3::Y * (0.06 + e * 2.52) + fwd * (e * 0.32);

        // 1. Hunched, gaunt spine + protruding vertebrae & exposed ribcage slats
        Self::draw_limb(pelvis, mid_spine, 0.13, 0.11, bog_skin);
        Self::draw_limb(mid_spine, shoulders, 0.12, 0.17, bog_skin);
        Self::draw_limb(shoulders, head - Vec3::Y * (0.12 * e), 0.08, 0.065, rot_moss);

        for r in 0..5usize {
            let t = r as f32 / 4.0;
            let sp = mid_spine.lerp(shoulders, t);
            draw_sphere(sp - fwd * (0.09 * e) + Vec3::Y * (0.05 * e), 0.038, None, bone_pale);
            for side in [-1.0_f32, 1.0_f32] {
                let rib_end = sp + right * (side * 0.18) + fwd * (0.09 * e) - Vec3::Y * 0.03;
                Self::draw_limb(sp, rib_end, 0.024, 0.014, bone_pale);
            }
        }

        // 2. Elongated skull, unhinged gaping jaw & dripping swamp tendrils
        draw_sphere(head, 0.145, None, bog_skin);
        draw_sphere(head + fwd * 0.06 + Vec3::Y * 0.04, 0.115, None, rot_moss);
        let jaw = head - Vec3::Y * (0.04 + e * 0.13) + fwd * (0.07 + e * 0.05);
        Self::draw_limb(head - Vec3::Y * 0.03, jaw, 0.085, 0.055, bog_skin);
        draw_sphere(head - Vec3::Y * (0.04 + e * 0.06) + fwd * 0.09, 0.065, None, maw_blood);

        // 3. Asymmetric gangly arms reaching past the knees with long hooked claws
        for side in [-1.0_f32, 1.0_f32] {
            let reach = (self.stride_phase + if side > 0.0 { 3.14 } else { 0.0 }).sin() * e;
            let sh = shoulders + right * (side * 0.24);
            let elbow = sh + right * (side * 0.14) - Vec3::Y * (0.02 + e * 0.48) + fwd * (0.08 + reach * 0.16);
            let wrist = elbow + right * (side * 0.04) - Vec3::Y * (0.02 + e * 0.56) + fwd * (0.18 + reach * 0.22);
            Self::draw_limb(sh, elbow, 0.058, 0.042, bog_skin);
            Self::draw_limb(elbow, wrist, 0.042, 0.028, rot_moss);
            for c in -1..=1 {
                let claw_tip = wrist + right * (c as f32 * 0.035) - Vec3::Y * (0.03 + e * 0.16) + fwd * 0.11;
                Self::draw_limb(wrist, claw_tip, 0.018, 0.004, bone_pale);
            }
        }

        // 4. Reverse-canted stilt legs submerged in puddle at e=0, towering at e=1
        for side in [-1.0_f32, 1.0_f32] {
            let gait = (self.stride_phase + if side < 0.0 { 3.14 } else { 0.0 }).sin() * e;
            let hip = pelvis + right * (side * 0.13);
            let knee = hip + right * (side * 0.04) - Vec3::Y * (0.02 + e * 0.52) - fwd * (0.12 - gait * 0.18);
            let foot = self.pos + right * (side * 0.16) + fwd * (gait * 0.24) + Vec3::Y * 0.02;
            Self::draw_limb(hip, knee, 0.072, 0.048, bog_skin);
            Self::draw_limb(knee, foot, 0.046, 0.032, rot_moss);
        }
    }

    // Drawn AFTER atmo.end_world_pass() so the eyes genuinely glow in total pitch darkness!
    pub fn draw_glowing_eyes(&self, time: f32) {
        if !self.active { return; }
        let e = self.emergence.clamp(0.0, 1.0);
        let (head, fwd, right) = self.head_and_eyes(time);
        let flicker = 0.88 + (time * 23.0).sin().abs() * 0.12;
        let halo_col = Color::new(1.0 * flicker, 0.62 * flicker, 0.12, 0.28 + e * 0.22);
        let core_col = Color::new(1.0, 0.94, 0.72, 1.0);

        for (sx, sy, r_core) in [(-0.052_f32, 0.025_f32, 0.022_f32), (0.055, 0.018, 0.025)] {
            let ep = head + right * sx + Vec3::Y * (sy * e + 0.02) + fwd * 0.135;
            draw_sphere(ep, r_core * 2.4, None, halo_col);
            draw_sphere(ep, r_core, None, core_col);
        }
    }
}




#[derive(Clone, Copy, PartialEq)]
pub enum LeviathanMode {
    Patrol,
    AmbushBelow,
    Investigate,
    SearchArea,
    SniffPass,
    Charge,
    Flinch,
    Cooldown,
}

pub struct AbyssalLeviathan {
    pub active: bool,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub swim_phase: f32,
    pub jaw_open: f32,
    pub fin_flare: f32,
    pub mode: LeviathanMode,
    pub aggro: f32,
    pub menace: f32,
    pub state_timer: f32,
    pub search_step: u8,
    pub light_memory: f32,
    pub seabed_habit: f32,
    pub drift_habit: f32,
    pub last_heard_pos: Vec3,
    pub last_heard_vel: Vec3,
}

impl AbyssalLeviathan {
    pub fn new() -> Self {
        Self {
            active: true,
            pos: vec3(48.0, -110.0, 115.0),
            yaw: 0.0,
            pitch: 0.0,
            swim_phase: 0.0,
            jaw_open: 0.15,
            fin_flare: 0.15,
            mode: LeviathanMode::Patrol,
            aggro: 0.0,
            menace: 0.25,
            state_timer: 0.0,
            search_step: 0,
            light_memory: 0.0,
            seabed_habit: 0.0,
            drift_habit: 0.0,
            last_heard_pos: vec3(48.0, -110.0, 115.0),
            last_heard_vel: Vec3::ZERO,
        }
    }

    fn spine_point(&self, idx: usize, time: f32) -> (Vec3, Vec3, Vec3, f32) {
        let cp = self.pitch.cos();
        let fwd = vec3(self.yaw.sin() * cp, self.pitch.sin(), self.yaw.cos() * cp).normalize();
        let right = vec3(-self.yaw.cos(), 0.0, self.yaw.sin());
        let up = right.cross(fwd).normalize();

        let t = idx as f32 / 13.0;
        let dist_back = idx as f32 * 2.15;
        let gliding = matches!(self.mode, LeviathanMode::Patrol | LeviathanMode::AmbushBelow);
        let wave_amp = (if gliding { 0.14 } else { 0.28 }) + t * 1.45;
        let wave = (self.swim_phase - idx as f32 * 0.68).sin() * wave_amp;
        let heave = (time * 1.5 - idx as f32 * 0.45).cos() * (0.06 + t * 0.22);

        let mut p = self.pos - fwd * dist_back + right * wave + up * heave; p.y = p.y.min(-15.5);
        let rad = if idx == 0 {
            0.64
        } else if idx <= 3 {
            0.76 - (idx as f32 - 1.0) * 0.05
        } else {
            (0.66 * (1.0 - (t - 0.2) * 0.90)).max(0.06)
        };
        (p, fwd, right, rad)
    }
    fn push_tri(v: &mut Vec<Vertex>, idx: &mut Vec<u16>, p: [Vec3; 3], n: Vec3, c: Color) {
        let b = v.len() as u16;
        let cb: [u8; 4] = c.into();
        for pt in p {
            v.push(Vertex { position: pt, uv: Vec2::ZERO, color: cb, normal: vec4(n.x, n.y, n.z, 0.0) });
        }
        idx.extend_from_slice(&[b, b + 1, b + 2]);
    }

    fn push_quad(v: &mut Vec<Vertex>, idx: &mut Vec<u16>, p: [Vec3; 4], n: Vec3, c: Color) {
        Self::push_tri(v, idx, [p[0], p[1], p[2]], n, c);
        Self::push_tri(v, idx, [p[0], p[2], p[3]], n, c);
    }

    pub fn draw(&self, time: f32) {
        if !self.active { return; }
        let hide = Color::new(0.018, 0.024, 0.032, 1.0);
        let belly = Color::new(0.045, 0.058, 0.070, 1.0);
        let bone = Color::new(0.76, 0.78, 0.72, 1.0);
        let fin_mem = Color::new(0.028, 0.068, 0.088, 0.86);
        let maw_red = Color::new(0.32, 0.03, 0.04, 1.0);

        let (head_p, fwd, right, _) = self.spine_point(0, time);
        let up = right.cross(fwd).normalize();
        let jaw = self.jaw_open.clamp(0.10, 1.0);
        let flare = self.fin_flare.clamp(0.10, 1.0);

        let mut v = Vec::with_capacity(1300);
        let mut idx = Vec::with_capacity(2600);

        // 1. Continuously lofted 14-ring armored serpentine spine (1 draw call!)
        let segs = 10usize;
        let mut rings: Vec<[Vec3; 10]> = Vec::with_capacity(14);
        for i in 0..14usize {
            let (p, f_i, r_i, rad) = self.spine_point(i, time);
            let u_i = r_i.cross(f_i).normalize();
            let mut ring = [Vec3::ZERO; 10];
            for s in 0..segs {
                let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
                let rx = a.cos() * rad * 0.92;
                let ry = a.sin() * rad * if a.sin() < 0.0 { 0.85 } else { 1.15 };
                ring[s] = p + r_i * rx + u_i * ry;
            }
            rings.push(ring);
        }
        for i in 0..13usize {
            let c_center = self.spine_point(i, time).0;
            for s in 0..segs {
                let sn = (s + 1) % segs;
                let c = if s >= 5 { belly } else { hide };
                let n = (rings[i][s] - c_center).normalize_or_zero();
                Self::push_quad(&mut v, &mut idx, [rings[i][s], rings[i][sn], rings[i + 1][sn], rings[i + 1][s]], n, c);
            }
            let (p, _, r_i, rad) = self.spine_point(i, time);
            let u_i = r_i.cross(fwd).normalize();
            if i >= 1 && i <= 11 {
                let sp_tip = p + u_i * (rad * 2.15) - fwd * 0.35;
                Self::push_tri(&mut v, &mut idx, [p + u_i * (rad * 0.8), p - fwd * 0.85 + u_i * (rad * 0.7), sp_tip], r_i, fin_mem);
            }
            if i == 2 || i == 6 {
                let span = (if i == 2 { 2.7 } else { 1.5 }) * (0.28 + flare * 0.72);
                let sweep = 1.75 - flare * 0.9;
                for side in [-1.0_f32, 1.0_f32] {
                    let root_f = p + r_i * (side * rad * 0.8) + fwd * 0.35;
                    let root_b = p + r_i * (side * rad * 0.7) - fwd * 0.95;
                    let tip = p + r_i * (side * span) - fwd * sweep - u_i * (0.22 * (1.0 - flare));
                    Self::push_tri(&mut v, &mut idx, [root_f, root_b, tip], u_i, fin_mem);
                }
            }
        }

        // 2. Angular Viper-Angler Skull, Hinged Lower Jaw & Needle Fangs
        let snout = head_p + fwd * 1.65 + up * 0.16;
        let jaw_hinge = head_p + fwd * 0.25 - up * 0.18;
        let jaw_tip = head_p + fwd * 1.48 - up * (0.26 + jaw * 0.70);
        for side in [-1.0_f32, 1.0_f32] {
            let cheek = head_p + right * (side * 0.68) + up * 0.12;
            let brow = head_p + right * (side * 0.44) + up * 0.48 + fwd * 0.55;
            let j_side = jaw_hinge + right * (side * 0.46) - up * (jaw * 0.18);
            Self::push_tri(&mut v, &mut idx, [cheek, brow, snout], right * side, hide);
            Self::push_tri(&mut v, &mut idx, [cheek, snout, head_p + right * (side * 0.52) - up * 0.12], right * side, hide);
            Self::push_tri(&mut v, &mut idx, [j_side, jaw_tip, jaw_hinge - up * 0.24], right * side, belly);
            Self::push_tri(&mut v, &mut idx, [head_p + fwd * 0.4, snout, jaw_tip], right * side, maw_red);

            for f in 0..4usize {
                let ft = f as f32 / 3.0;
                let ub = cheek.lerp(snout, 0.28 + ft * 0.65);
                let lb = j_side.lerp(jaw_tip, 0.25 + ft * 0.68);
                Self::push_tri(&mut v, &mut idx, [ub, ub + fwd * 0.08, ub - up * 0.26 - fwd * 0.04], right * side, bone);
                Self::push_tri(&mut v, &mut idx, [lb, lb + fwd * 0.07, lb + up * 0.24 - fwd * 0.04], right * side, bone);
            }
        }
        draw_mesh(&Mesh { vertices: v, indices: idx, texture: None });
    }

    pub fn draw_glow(&self, time: f32) {
        if !self.active { return; }
        let (head_p, fwd, right, _) = self.spine_point(0, time);
        let up = right.cross(fwd).normalize();
        let breathe = (time * 2.2).sin() * 0.5 + 0.5;
        let flicker = if (time * 17.0).sin() > 0.85 { 0.35 } else { 0.85 };

        // Dim flickering gill-slits + false equipment beacon lure (no neon eyes!)
        let gill_col = Color::new(0.32 * (0.4 + breathe * 0.6), 0.14, 0.10, 0.45);
        for g in 0..3usize {
            let gz = -0.15 - g as f32 * 0.24;
            for side in [-1.0_f32, 1.0_f32] {
                let gp = head_p + fwd * gz + right * (side * 0.56) - up * 0.06;
                draw_sphere(gp, 0.045, None, gill_col);
            }
        }
        let lure_p = head_p + fwd * 1.75 + up * (0.24 + (time * 2.6).sin() * 0.06);
        draw_sphere(lure_p, 0.18, None, Color::new(0.85 * flicker, 0.68 * flicker, 0.28, 0.16));
        draw_sphere(lure_p, 0.05, None, Color::new(0.95 * flicker, 0.82 * flicker, 0.42, 0.72));
    }










    pub fn trigger_sonar_ping(&mut self, ping_origin: Vec3) -> (f32, Vec3) {
        let to_lev = self.pos - ping_origin;
        let dist = to_lev.length();
        if self.active && dist < 72.0 {
            self.last_heard_pos = ping_origin;
            self.last_heard_vel = Vec3::ZERO;
            self.aggro = (self.aggro + 0.48).min(1.0);
            if self.mode != LeviathanMode::Charge {
                self.mode = LeviathanMode::Investigate;
            }
        }
        (dist, to_lev.normalize_or_zero())
    }

    pub fn update_ai(
        &mut self,
        dt: f32,
        time: f32,
        player_pos: Vec3,
        player_vel: Vec3,
        player_fwd: Vec3,
        player_swimming: bool,
        noise: f32,
        light_on: bool,
        prev_light_on: bool,
    ) -> (bool, f32) {
        if !self.active { return (false, 0.0); }
        let dt = dt.min(0.05);
        if self.state_timer > 0.0 { self.state_timer = (self.state_timer - dt).max(0.0); }

        let to_p = player_pos - self.pos;
        let dist = to_p.length();
        let dir_to_p = if dist > 0.05 { to_p / dist } else { Vec3::Z };
        let prox = ((45.0 - dist) / 45.0).clamp(0.0, 1.0);

        let floor_here = crate::world::terrain_height(player_pos.x, player_pos.z);
        let speed = player_vel.length();

        if player_swimming && player_pos.y < -18.0 {
            if light_on {
                self.light_memory = (self.light_memory + dt * 0.06).min(1.0);
            } else {
                self.light_memory = (self.light_memory - dt * 0.015).max(0.0);
            }
            if (player_pos.y - floor_here) < 4.5 {
                self.seabed_habit = (self.seabed_habit + dt * 0.05).min(1.0);
            } else {
                self.seabed_habit = (self.seabed_habit - dt * 0.02).max(0.0);
            }
            if speed < 0.75 && !light_on {
                self.drift_habit = (self.drift_habit + dt * 0.055).min(1.0);
            } else {
                self.drift_habit = (self.drift_habit - dt * 0.025).max(0.0);
            }
        }

        let beam_hit = light_on && (-dir_to_p).dot(player_fwd) > 0.82 && dist < 56.0;
        if beam_hit && self.light_memory < 0.65 && self.mode != LeviathanMode::Cooldown {
            self.mode = LeviathanMode::Flinch;
            self.state_timer = 2.4;
            self.aggro = (self.aggro - 0.35).max(0.1);
        }

        let dead_drifting = speed < 0.75 && !light_on;
        let hear_range = if dead_drifting { 9.0 } else { 18.0 + (noise / 100.0) * 56.0 };
        let acoustic_hit = player_swimming && player_pos.y < -16.0 && dist <= hear_range && noise > 10.0;
        let light_exposed = player_swimming && player_pos.y < -16.0 && light_on && dist < (42.0 + self.light_memory * 34.0);

        if player_swimming && player_pos.y < -22.0 {
            if dist < 32.0 {
                self.menace = (self.menace + dt * 0.06).min(1.0);
            } else {
                self.menace = (self.menace - dt * 0.04).max(0.15);
            }
        }
        if self.mode == LeviathanMode::Cooldown || self.mode == LeviathanMode::Flinch {
            self.aggro = (self.aggro - dt * 0.28).max(0.0);
            if self.state_timer <= 0.0 {
                self.mode = if self.seabed_habit > 0.55 { LeviathanMode::AmbushBelow } else { LeviathanMode::Patrol };
            }
        } else if light_exposed && (self.light_memory >= 0.45 || beam_hit) {
            self.last_heard_pos = player_pos;
            self.last_heard_vel = player_vel;
            self.aggro = (self.aggro + (0.45 + self.light_memory * 0.50) * dt).min(1.0);
            self.mode = if self.aggro >= 0.58 { LeviathanMode::Charge } else { LeviathanMode::Investigate };
        } else if acoustic_hit {
            self.last_heard_pos = player_pos;
            self.last_heard_vel = player_vel;
            let build = 0.22 + (noise / 100.0) * 0.50;
            self.aggro = (self.aggro + build * dt).min(1.0);
            self.mode = if self.aggro >= 0.72 { LeviathanMode::Charge } else { LeviathanMode::Investigate };
        } else {
            self.aggro = (self.aggro - dt * 0.24).max(0.0);
            if self.mode == LeviathanMode::Charge && self.aggro < 0.45 {
                self.mode = if self.drift_habit > 0.50 { LeviathanMode::SniffPass } else { LeviathanMode::SearchArea };
                self.search_step = 0;
                self.state_timer = 5.0;
            } else if matches!(self.mode, LeviathanMode::SearchArea | LeviathanMode::SniffPass) && self.state_timer <= 0.0 {
                self.search_step += 1;
                self.state_timer = 4.2;
                if self.search_step >= 2 {
                    self.mode = LeviathanMode::Cooldown;
                    self.state_timer = 9.0;
                    self.menace = 0.85;
                }
            } else if self.mode == LeviathanMode::Investigate && dist < 6.5 {
                self.mode = if self.drift_habit > 0.50 { LeviathanMode::SniffPass } else { LeviathanMode::SearchArea };
                self.search_step = 0;
                self.state_timer = 5.0;
            }
        }

        let target = match self.mode {
            LeviathanMode::Patrol => {
                let tether_r = if self.menace > 0.78 { 95.0 } else { 28.0 };
                let ang = time * 0.22;
                let anchor = if player_swimming && player_pos.y < -22.0 {
                    vec3(player_pos.x, (player_pos.y - 22.0).max(floor_here + 4.5), player_pos.z)
                } else {
                    vec3(20.0, -110.0, 90.0)
                };
                anchor + vec3(ang.cos() * tether_r, (time * 0.4).sin() * 8.0, (ang * 1.4).sin() * tether_r)
            }
            LeviathanMode::AmbushBelow => {
                if dist < 14.0 && (player_pos.y - self.pos.y) > 4.0 {
                    self.mode = LeviathanMode::Charge;
                    player_pos
                } else {
                    vec3(player_pos.x, (player_pos.y - 18.0).max(floor_here + 3.5), player_pos.z)
                }
            }
            LeviathanMode::Investigate => self.last_heard_pos + self.last_heard_vel * 1.25,
            LeviathanMode::SearchArea => {
                let a = self.search_step as f32 * 2.4 + time * 0.45;
                self.last_heard_pos + vec3(a.cos() * 13.0, -4.0 + (a * 1.2).sin() * 4.0, a.sin() * 13.0)
            }
            LeviathanMode::SniffPass => {
                let side_a = time * 0.85;
                self.last_heard_pos + vec3(side_a.cos() * 4.2, -1.2, side_a.sin() * 4.2)
            }
            LeviathanMode::Charge => player_pos + player_vel * 0.40,
            LeviathanMode::Flinch | LeviathanMode::Cooldown => {
                let away = (self.pos - player_pos).normalize_or_zero();
                self.pos + away * 48.0 + vec3(away.z, -0.35, -away.x) * 26.0
            }
        };

        let to_t = target - self.pos;
        let t_dist = to_t.length();
        if t_dist > 0.2 {
            let dir = to_t / t_dist;
            let desired_yaw = dir.x.atan2(dir.z);
            let desired_pitch = dir.y.clamp(-0.88, 0.88).asin();
            let turn_rate = if self.mode == LeviathanMode::Charge { 3.8 } else { 1.9 };
            let mut dy = desired_yaw - self.yaw;
            while dy > std::f32::consts::PI { dy -= std::f32::consts::TAU; }
            while dy < -std::f32::consts::PI { dy += std::f32::consts::TAU; }
            self.yaw += dy * (dt * turn_rate).min(1.0);
            self.pitch = self.pitch.lerp(desired_pitch, (dt * turn_rate).min(1.0));
        }

        let spd = match self.mode {
            LeviathanMode::Patrol | LeviathanMode::AmbushBelow => 6.4,
            LeviathanMode::SniffPass => 4.2,
            LeviathanMode::SearchArea => 7.2,
            LeviathanMode::Investigate => 10.4,
            LeviathanMode::Flinch => 14.0,
            LeviathanMode::Cooldown => 12.2,
            LeviathanMode::Charge => 16.2,
        };
        let cp2 = self.pitch.cos();
        let fwd2 = vec3(self.yaw.sin() * cp2, self.pitch.sin(), self.yaw.cos() * cp2).normalize();
        self.pos += fwd2 * spd * dt;
        let floor_min = crate::world::terrain_height(self.pos.x, self.pos.z) + 3.2;
        if self.pos.y < floor_min { self.pos.y = floor_min; }
        if self.pos.y > -16.5 { self.pos.y = -16.5; }

        self.swim_phase += spd * 0.56 * dt;
        let (target_jaw, target_flare) = match self.mode {
            LeviathanMode::Charge => (1.0, 0.95),
            LeviathanMode::Flinch => (0.80, 1.0),
            LeviathanMode::Investigate | LeviathanMode::SniffPass => (0.48, 0.55),
            _ => (0.14, 0.12),
        };
        self.jaw_open = self.jaw_open.lerp(target_jaw, (dt * 4.5).min(1.0));
        self.fin_flare = self.fin_flare.lerp(target_flare, (dt * 4.0).min(1.0));

        if self.mode == LeviathanMode::Charge && player_swimming && dist < 3.8 {
            self.mode = LeviathanMode::Cooldown;
            self.state_timer = 9.5;
            self.aggro = 0.15;
            self.menace = 0.88;
            return (true, 1.0);
        }

        (false, if player_swimming { prox } else { 0.0 })
    }

}



