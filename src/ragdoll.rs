use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct VerletNode {
    pub pos: Vec3,
    pub old_pos: Vec3,
    pub radius: f32,
}

pub struct DiverRagdoll {
    pub active: bool,
    pub is_ragdoll: bool,
    pub hp: f32,
    pub peak_y: f32,
    pub nodes: [VerletNode; 12],
    pub links: [(usize, usize, f32); 13],
}

// 0:Head, 1:Chest, 2:Pelvis, 3:L_Elbow, 4:L_Hand, 5:R_Elbow, 6:R_Hand,
// 7:L_Knee, 8:L_Foot, 9:R_Knee, 10:R_Foot, 11:Tank
impl DiverRagdoll {
    pub fn inactive() -> Self {
        let z = VerletNode { pos: Vec3::ZERO, old_pos: Vec3::ZERO, radius: 0.12 };
        Self {
            active: false,
            is_ragdoll: false,
            hp: 100.0,
            peak_y: 0.0,
            nodes: [z; 12],
            links: [(0, 1, 0.34); 13],
        }
    }

    pub fn spawn_standing(feet: Vec3, yaw: f32, vel: Vec3, ragdoll_now: bool) -> Self {
        let r = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
        let f = Vec3::new(yaw.sin(), 0.0, yaw.cos());
        let off = [
            vec3(0.0, 1.66, 0.0),
            vec3(0.0, 1.34, 0.0),
            vec3(0.0, 0.96, 0.0),
            r * -0.26 + Vec3::Y * 1.18,
            r * -0.32 + Vec3::Y * 0.90,
            r *  0.26 + Vec3::Y * 1.18,
            r *  0.32 + Vec3::Y * 0.90,
            r * -0.12 + Vec3::Y * 0.52,
            r * -0.13 + Vec3::Y * 0.08,
            r *  0.12 + Vec3::Y * 0.52,
            r *  0.13 + Vec3::Y * 0.08,
            f * -0.14 + Vec3::Y * 1.32,
        ];
        let radii = [0.14, 0.17, 0.16, 0.08, 0.07, 0.08, 0.07, 0.09, 0.08, 0.09, 0.08, 0.13];
        let mut nodes = [VerletNode { pos: Vec3::ZERO, old_pos: Vec3::ZERO, radius: 0.1 }; 12];
        for i in 0..12 {
            let p = feet + off[i];
            nodes[i] = VerletNode { pos: p, old_pos: p - vel * 0.016, radius: radii[i] };
        }
        let pairs = [
            (0, 1), (1, 2), (1, 3), (3, 4), (1, 5), (5, 6),
            (2, 7), (7, 8), (2, 9), (9, 10), (1, 11), (2, 11), (3, 5),
        ];
        let mut links = [(0, 1, 0.3); 13];
        for (idx, (a, b)) in pairs.iter().enumerate() {
            links[idx] = (*a, *b, (nodes[*a].pos - nodes[*b].pos).length());
        }
        Self {
            active: true,
            is_ragdoll: ragdoll_now,
            hp: 100.0,
            peak_y: feet.y,
            nodes,
            links,
        }
    }

    pub fn trigger_ragdoll(&mut self, impulse: Vec3) {
        if self.is_ragdoll { return; }
        self.is_ragdoll = true;
        for (i, n) in self.nodes.iter_mut().enumerate() {
            let whip = if i == 0 { 1.45 } else if i >= 3 && i <= 6 { 1.25 } else { 0.85 };
            n.old_pos -= impulse * whip * 0.016;
        }
    }

    pub fn floor_at(p: Vec3) -> f32 {
        let mut g = crate::world::terrain_height(p.x, p.z);
        if (p.x - 12.0).abs() <= 2.2 && p.z >= 23.5 && p.z <= 58.5 && p.y >= 2.2 {
            g = g.max(3.2);
        }
        let d_lh = vec2(p.x + 22.0, p.z + 34.0).length();
        if d_lh < 6.8 {
            g = g.max(7.25);
            for fl in [14.0_f32, 20.8, 27.6, 34.4, 41.2] {
                if p.y >= fl - 0.55 { g = g.max(fl); }
            }
        }
        g
    }

    pub fn update(&mut self, dt: f32) {
        if !self.active { return; }
        let dt = dt.min(0.033);
        let sub_dt = dt / 4.0;

        if !self.is_ragdoll {
            // Upright standing test humanoid subject to gravity + fall damage threshold
            let feet_y = (self.nodes[8].pos.y.min(self.nodes[10].pos.y) - 0.08).max(-400.0);
            let floor_y = Self::floor_at(self.nodes[2].pos);
            let vy = (self.nodes[2].pos.y - self.nodes[2].old_pos.y) / dt.max(0.001);
            if feet_y > floor_y + 0.12 {
                if feet_y > self.peak_y { self.peak_y = feet_y; }
                for n in &mut self.nodes {
                    let v = n.pos - n.old_pos;
                    n.old_pos = n.pos;
                    n.pos += v + Vec3::Y * (-18.0 * dt * dt);
                }
            } else {
                let fall_dist = (self.peak_y - floor_y).max(0.0);
                if fall_dist > 3.8 || vy < -10.5 {
                    let dmg = ((fall_dist - 3.8).max(0.0) * 16.0).max((-vy - 10.5) * 4.5);
                    self.hp = (self.hp - dmg).max(0.0);
                    if dmg >= 32.0 || self.hp <= 0.01 {
                        self.trigger_ragdoll(vec3(1.8, -1.5, 1.4));
                        return;
                    }
                }
                let lift = floor_y - feet_y;
                for n in &mut self.nodes {
                    n.pos.y += lift;
                    n.old_pos = n.pos;
                }
                self.peak_y = floor_y;
            }
            return;
        }

        // Full 12-node Verlet ragdoll simulation
        for _ in 0..4 {
            for n in &mut self.nodes {
                let v = (n.pos - n.old_pos) * 0.992;
                n.old_pos = n.pos;
                n.pos += v + Vec3::Y * (-18.0 * sub_dt * sub_dt);
            }
            for _ in 0..3 {
                for &(a, b, rest) in &self.links {
                    let delta = self.nodes[b].pos - self.nodes[a].pos;
                    let d = delta.length().max(0.0001);
                    let diff = (d - rest) / d * 0.5;
                    self.nodes[a].pos += delta * diff;
                    self.nodes[b].pos -= delta * diff;
                }
                for n in &mut self.nodes {
                    let fl = Self::floor_at(n.pos) + n.radius;
                    if n.pos.y < fl {
                        let vx = (n.pos.x - n.old_pos.x) * 0.78;
                        let vz = (n.pos.z - n.old_pos.z) * 0.78;
                        n.pos.y = fl;
                        n.old_pos.x = n.pos.x - vx;
                        n.old_pos.z = n.pos.z - vz;
                        n.old_pos.y = n.pos.y;
                    }
                }
            }
        }
    }

    pub fn draw(&self) {
        if !self.active { return; }
        let suit = Color::new(0.11, 0.14, 0.18, 1.0);
        let trim = Color::new(0.92, 0.68, 0.12, 1.0);
        let visor = Color::new(0.24, 0.86, 0.96, 1.0);
        let segs = [
            (0, 1, 0.13, suit), (1, 2, 0.16, suit), (1, 11, 0.12, trim),
            (1, 3, 0.065, suit), (3, 4, 0.055, trim),
            (1, 5, 0.065, suit), (5, 6, 0.055, trim),
            (2, 7, 0.08, suit), (7, 8, 0.065, trim),
            (2, 9, 0.08, suit), (9, 10, 0.065, trim),
        ];
        for (a, b, r, col) in segs {
            let pa = self.nodes[a].pos;
            let pb = self.nodes[b].pos;
            for step in 0..=4 {
                let t = step as f32 / 4.0;
                draw_sphere(pa.lerp(pb, t), r, None, col);
            }
        }
        draw_sphere(self.nodes[0].pos, 0.145, None, suit);
        draw_sphere(self.nodes[0].pos + vec3(0.0, 0.02, 0.06), 0.105, None, visor);
    }
}


