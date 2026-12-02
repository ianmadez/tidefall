use macroquad::prelude::*;

pub struct SeaScooterState {
    pub owned: bool,
    pub in_world: bool,
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub light_on: bool,
    pub prop_angle: f32,
}

impl SeaScooterState {
    pub fn new() -> Self {
        Self {
            owned: false,
            in_world: false,
            pos: vec3(-26.8, 8.1, -36.5),
            vel: Vec3::ZERO,
            yaw: 0.0,
            light_on: false,
            prop_angle: 0.0,
        }
    }

    pub fn update_world(&mut self, dt: f32, time: f32, water_y: f32, floor_y: f32) {
        if !self.in_world { return; }
        let dt = dt.min(0.05);
        if self.pos.y < water_y - 0.15 {
            self.vel.y = self.vel.y.lerp(-0.18, (dt * 4.0).min(1.0));
            self.vel.x *= (1.0 - dt * 2.5).max(0.0);
            self.vel.z *= (1.0 - dt * 2.5).max(0.0);
            self.pos.x += (time * 1.3).sin() * 0.04 * dt;
        } else {
            self.vel.y -= 14.0 * dt;
        }
        self.pos += self.vel * dt;
        if self.pos.y < floor_y + 0.24 {
            self.pos.y = floor_y + 0.24;
            self.vel = Vec3::ZERO;
        }
    }
}

pub struct SeaScooterMesh {
    body_mesh: Mesh,
    impeller_mesh: Mesh,
}

fn push_quad(v: &mut Vec<Vertex>, idx: &mut Vec<u16>, pts: [Vec3; 4], n: Vec3, col: Color) {
    let b = v.len() as u16;
    for p in pts {
        v.push(Vertex {
            position: p,
            uv: Vec2::ZERO,
            color: col.into(),
            normal: vec4(n.x, n.y, n.z, 0.0),
        });
    }
    let c = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    if c.dot(n) >= 0.0 {
        idx.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    } else {
        idx.extend_from_slice(&[b, b + 2, b + 1, b, b + 3, b + 2]);
    }
}

fn push_box(v: &mut Vec<Vertex>, idx: &mut Vec<u16>, a: Vec3, b: Vec3, col: Color) {
    let f: [([Vec3; 4], Vec3); 6] = [
        ([vec3(a.x,b.y,a.z), vec3(a.x,b.y,b.z), vec3(b.x,b.y,b.z), vec3(b.x,b.y,a.z)], Vec3::Y),
        ([vec3(a.x,a.y,b.z), vec3(a.x,a.y,a.z), vec3(b.x,a.y,a.z), vec3(b.x,a.y,b.z)], Vec3::NEG_Y),
        ([vec3(a.x,a.y,b.z), vec3(b.x,a.y,b.z), vec3(b.x,b.y,b.z), vec3(a.x,b.y,b.z)], Vec3::Z),
        ([vec3(b.x,a.y,a.z), vec3(a.x,a.y,a.z), vec3(a.x,b.y,a.z), vec3(b.x,b.y,a.z)], Vec3::NEG_Z),
        ([vec3(b.x,a.y,b.z), vec3(b.x,a.y,a.z), vec3(b.x,b.y,a.z), vec3(b.x,b.y,b.z)], Vec3::X),
        ([vec3(a.x,a.y,a.z), vec3(a.x,a.y,b.z), vec3(a.x,b.y,b.z), vec3(a.x,b.y,a.z)], Vec3::NEG_X),
    ];
    for (pts, n) in f { push_quad(v, idx, pts, n, col); }
}

impl SeaScooterMesh {
    pub fn new() -> Self {
        let (mut v, mut idx) = (Vec::new(), Vec::new());
        let yellow = Color::new(0.96, 0.76, 0.10, 1.0);
        let black = Color::new(0.11, 0.13, 0.16, 1.0);
        let dark_gray = Color::new(0.22, 0.25, 0.29, 1.0);
        let lens = Color::new(0.86, 0.98, 1.0, 1.0);

        let rings: [(f32, f32, f32, Color); 6] = [
            (-0.56, 0.04, 0.04, black),
            (-0.44, 0.13, 0.12, black),
            (-0.24, 0.18, 0.16, yellow),
            ( 0.02, 0.19, 0.17, yellow),
            ( 0.24, 0.16, 0.15, black),
            ( 0.36, 0.13, 0.13, dark_gray),
        ];
        let segs = 12usize;
        let ds = std::f32::consts::TAU / segs as f32;
        for w in 0..(rings.len() - 1) {
            let (z0, rx0, ry0, col) = rings[w];
            let (z1, rx1, ry1, _) = rings[w + 1];
            for s in 0..segs {
                let a0 = s as f32 * ds;
                let a1 = (s + 1) as f32 * ds;
                let p00 = vec3(a0.cos() * rx0, a0.sin() * ry0, z0);
                let p10 = vec3(a1.cos() * rx0, a1.sin() * ry0, z0);
                let p11 = vec3(a1.cos() * rx1, a1.sin() * ry1, z1);
                let p01 = vec3(a0.cos() * rx1, a0.sin() * ry1, z1);
                let n = vec3(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.0).normalize();
                push_quad(&mut v, &mut idx, [p00, p10, p11, p01], n, col);
            }
        }
        push_box(&mut v, &mut idx, vec3(-0.04, -0.04, -0.58), vec3(0.04, 0.04, -0.54), black);
        push_box(&mut v, &mut idx, vec3(-0.11, -0.17, -0.46), vec3(0.11, -0.12, -0.05), black);
        push_box(&mut v, &mut idx, vec3(-0.055, -0.17, -0.49), vec3(0.055, -0.10, -0.36), black);
        push_box(&mut v, &mut idx, vec3(-0.042, -0.155, -0.50), vec3(0.042, -0.115, -0.48), lens);

        for sx in [-1.0_f32, 1.0_f32] {
            push_box(&mut v, &mut idx, vec3(sx * 0.14, 0.08, 0.12), vec3(sx * 0.28, 0.13, 0.24), black);
            push_box(&mut v, &mut idx, vec3(sx * 0.26, 0.07, 0.16), vec3(sx * 0.31, 0.13, 0.34), black);
            push_box(&mut v, &mut idx, vec3(sx * 0.24, 0.05, 0.18), vec3(sx * 0.27, 0.08, 0.25), yellow);
        }
        for s in 0..12usize {
            let a0 = s as f32 * ds;
            let a1 = (s + 1) as f32 * ds;
            let r = 0.145_f32;
            let p0 = vec3(a0.cos() * r, a0.sin() * r, 0.34);
            let p1 = vec3(a1.cos() * r, a1.sin() * r, 0.34);
            let p2 = vec3(a1.cos() * r, a1.sin() * r, 0.49);
            let p3 = vec3(a0.cos() * r, a0.sin() * r, 0.49);
            let n = vec3(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin(), 0.0).normalize();
            push_quad(&mut v, &mut idx, [p0, p1, p2, p3], n, black);
        }
        let body_mesh = Mesh { vertices: v, indices: idx, texture: None };

        let (mut iv, mut iidx) = (Vec::new(), Vec::new());
        push_box(&mut iv, &mut iidx, vec3(-0.11, -0.015, -0.01), vec3(0.11, 0.015, 0.01), yellow);
        push_box(&mut iv, &mut iidx, vec3(-0.015, -0.11, -0.01), vec3(0.015, 0.11, 0.01), yellow);
        let impeller_mesh = Mesh { vertices: iv, indices: iidx, texture: None };

        Self { body_mesh, impeller_mesh }
    }

    pub fn draw_model(&self, model: Mat4, prop_angle: f32) {
        unsafe {
            let gl = get_internal_gl().quad_gl;
            gl.push_model_matrix(model);
        }
        draw_mesh(&self.body_mesh);
        let p_mat = model * Mat4::from_translation(vec3(0.0, 0.0, 0.42))
            * Mat4::from_rotation_z(prop_angle);
        unsafe {
            let gl = get_internal_gl().quad_gl;
            gl.pop_model_matrix();
            gl.push_model_matrix(p_mat);
        }
        draw_mesh(&self.impeller_mesh);
        unsafe {
            let gl = get_internal_gl().quad_gl;
            gl.pop_model_matrix();
        }
    }

    pub fn draw_world_scooter(&self, st: &SeaScooterState) {
        if !st.in_world { return; }
        let m = Mat4::from_translation(st.pos) * Mat4::from_rotation_y(st.yaw);
        self.draw_model(m, st.prop_angle);
    }

    pub fn draw_held_viewmodel(&self, time: f32, thrusting: bool, _prop_angle: f32) {
        let bx = (time * 3.2).cos() * if thrusting { 0.006 } else { 0.002 };
        let by = (time * 6.4).sin() * if thrusting { 0.005 } else { 0.002 };
        let c = vec3(bx, -0.35 + by, -0.88);
        let yellow = Color::new(0.96, 0.76, 0.10, 1.0);
        let dark = Color::new(0.11, 0.13, 0.16, 1.0);
        let lens = Color::new(0.86, 0.98, 1.0, 1.0);

        draw_sphere(c + vec3(0.0, 0.0, -0.02), 0.115, None, yellow);
        draw_sphere(c + vec3(0.0, -0.01, -0.11), 0.095, None, yellow);
        draw_sphere(c + vec3(0.0, -0.02, -0.19), 0.068, None, dark);
        draw_cube(c + vec3(0.0, -0.095, -0.06), vec3(0.14, 0.04, 0.22), None, dark);

        for sx in [-1.0_f32, 1.0_f32] {
            draw_cube(c + vec3(sx * 0.13, 0.03, 0.05), vec3(0.13, 0.032, 0.045), None, dark);
            draw_cube(c + vec3(sx * 0.19, 0.02, 0.10), vec3(0.036, 0.036, 0.11), None, yellow);
        }

        draw_cube(c + vec3(0.0, -0.11, -0.11), vec3(0.065, 0.045, 0.09), None, dark);
        draw_sphere(c + vec3(0.0, -0.11, -0.16), 0.024, None, lens);
    }
}

#[derive(Clone, Copy)]
pub struct ScooterUpgrades {
    pub speed_tier: u8,
    pub light_tier: u8,
    pub muffler_tier: u8,
    pub suit_tier: u8,
}

impl ScooterUpgrades {
    pub fn new() -> Self {
        Self { speed_tier: 1, light_tier: 1, muffler_tier: 1, suit_tier: 1 }
    }
    pub fn speed_mult(&self) -> f32 {
        match self.speed_tier { 1 => 1.75, 2 => 2.35, _ => 3.05 }
    }
    pub fn light_boost(&self) -> f32 {
        match self.light_tier { 1 => 5.5, 2 => 8.0, _ => 11.5 }
    }
    pub fn noise_mult(&self) -> f32 {
        match self.muffler_tier { 1 => 1.0, 2 => 0.55, _ => 0.22 }
    }
    pub fn max_depth(&self) -> f32 {
        match self.suit_tier { 1 => -60.0, 2 => -160.0, _ => -320.0 }
    }
}

