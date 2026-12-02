use macroquad::prelude::*;

const HORROR_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec2 uv;
varying lowp vec4 v_color;
varying highp vec3 v_world_pos;
varying highp vec3 v_world_norm;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    vec4 world_p = Model * vec4(position, 1.0);
    gl_Position = Projection * world_p;
    uv = texcoord;
    v_color = color0 / 255.0;
    v_world_pos = world_p.xyz;
    v_world_norm = normalize(mat3(Model) * normal.xyz);
}
"#;

const HORROR_FRAG: &str = r#"#version 100
precision highp float;

varying lowp vec2 uv;
varying lowp vec4 v_color;
varying highp vec3 v_world_pos;
varying highp vec3 v_world_norm;

uniform sampler2D Texture;
uniform sampler2D u_refl_tex;
uniform sampler2D u_puddle_tex;
uniform float u_refl_on;
uniform vec3 u_cam_pos;
uniform vec3 u_spot_pos;
uniform vec3 u_spot_dir;
uniform float u_spot_on;
uniform float u_spot_boost;
uniform vec3 u_beacon_pos;
uniform vec3 u_beacon_dir;
uniform float u_beacon_on;
uniform vec3 u_fog_color;
uniform float u_fog_density;
uniform vec3 u_ambient_color;
uniform float u_lightning;
uniform float u_time;
uniform vec3 u_player_pos;
uniform float u_player_speed;
uniform float u_wet_sheen;
uniform float u_use_tex;
uniform vec4 u_lights[12];
uniform vec3 u_light_colors[12];
uniform vec3 u_ocean_pos[4];
uniform vec3 u_ocean_dir[4];

vec3 eval_spotlight(vec3 surf_pos, vec3 surf_norm, vec3 view_dir, vec3 origin, vec3 dir, float range) {
    vec3 to_surf = surf_pos - origin;
    float dist = length(to_surf);
    if (dist < 0.05 || dist > range) return vec3(0.0);
    vec3 ray = to_surf / dist;
    float cos_ang = dot(ray, normalize(dir));
    float spill = pow(clamp((cos_ang - 0.78) / 0.22, 0.0, 1.0), 2.2) * 0.45;
    float corona = pow(clamp((cos_ang - 0.90) / 0.10, 0.0, 1.0), 1.8) * 0.65;
    float hotspot = pow(clamp((cos_ang - 0.962) / 0.038, 0.0, 1.0), 1.5) * 1.15;
    float ndotl = max(dot(surf_norm, -ray), 0.22);
    float atten = pow(clamp(1.0 - (dist / range), 0.0, 1.0), 1.3);
    float diff = (spill + corona + hotspot) * ndotl * atten;

    vec3 half_vec = normalize(-ray + view_dir);
    float spec = pow(max(dot(surf_norm, half_vec), 0.0), 28.0) * u_wet_sheen * (corona + hotspot) * atten * 0.70;
    return vec3(diff + spec);
}

vec3 eval_point_light(vec3 base, vec3 surf_pos, vec3 norm, vec4 l_pos_int, vec3 l_col) {
    float intensity = l_pos_int.w;
    if (intensity <= 0.001) return vec3(0.0);
    vec3 to_l = l_pos_int.xyz - surf_pos;
    float d = length(to_l);
    float radius = 10.5;
    if (d >= radius) return vec3(0.0);
    vec3 l_dir = to_l / max(d, 0.001);
    float ndotl = 0.35 + 0.65 * max(dot(norm, l_dir), 0.0);
    float atten = pow(1.0 - (d / radius), 2.0);
    return base * l_col * (intensity * ndotl * atten);
}

void main() {
    vec4 tex_col = mix(vec4(1.0), texture2D(Texture, uv), u_use_tex);
    vec3 base = tex_col.rgb * v_color.rgb;
    vec3 norm = normalize(v_world_norm);
    vec3 view_dir = normalize(u_cam_pos - v_world_pos);

    float moon = max(dot(norm, normalize(vec3(-0.35, 0.88, 0.30))), 0.0);
    vec3 lit = base * (u_ambient_color * (0.45 + 0.55 * moon));

    lit += eval_point_light(base, v_world_pos, norm, u_lights[0], u_light_colors[0]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[1], u_light_colors[1]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[2], u_light_colors[2]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[3], u_light_colors[3]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[4], u_light_colors[4]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[5], u_light_colors[5]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[6], u_light_colors[6]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[7], u_light_colors[7]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[8], u_light_colors[8]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[9], u_light_colors[9]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[10], u_light_colors[10]);
    lit += eval_point_light(base, v_world_pos, norm, u_lights[11], u_light_colors[11]);

    if (u_lightning > 0.001) {
        vec3 bolt_dir = normalize(vec3(0.45, 0.78, -0.42));
        float bolt_ndotl = 0.35 + 0.65 * max(dot(norm, bolt_dir), 0.0);
        vec3 bolt_half = normalize(bolt_dir + view_dir);
        float wet_glint = pow(max(dot(norm, bolt_half), 0.0), 22.0) * u_wet_sheen * 0.85;
        lit += (base * bolt_ndotl + vec3(wet_glint)) * vec3(0.75, 0.84, 1.05) * u_lightning * 1.35;
    }

    vec3 spot_p = u_spot_on * u_spot_boost * eval_spotlight(v_world_pos, norm, view_dir, u_spot_pos, u_spot_dir, 140.0);
    vec3 spot_b = u_beacon_on * eval_spotlight(v_world_pos, norm, view_dir, u_beacon_pos, u_beacon_dir, 34.0);
    vec3 ocean_beams = eval_spotlight(v_world_pos, norm, view_dir, u_ocean_pos[0], u_ocean_dir[0], 95.0)
                     + eval_spotlight(v_world_pos, norm, view_dir, u_ocean_pos[1], u_ocean_dir[1], 95.0)
                     + eval_spotlight(v_world_pos, norm, view_dir, u_ocean_pos[2], u_ocean_dir[2], 95.0)
                     + eval_spotlight(v_world_pos, norm, view_dir, u_ocean_pos[3], u_ocean_dir[3], 95.0);
    lit += base * vec3(0.76, 0.92, 1.0) * (ocean_beams * 1.45);
    lit += base * vec3(0.90, 0.97, 1.0) * (spot_p * 2.15 + spot_b * 8.0);

    // 100% Per-Pixel Wood-Plank Groove & Terrain fBM Puddles with Mirror-Flat Normals & Planar Reflections
    float is_pier = step(abs(v_world_pos.x - 12.0), 2.15) * step(23.9, v_world_pos.z) * step(v_world_pos.z, 58.1) * step(3.05, v_world_pos.y);
    float flat_island = smoothstep(0.955, 0.985, norm.y) * smoothstep(0.35, 0.85, v_world_pos.y) * step(8.8, length(v_world_pos.xz + vec2(22.0, 34.0)));
    float flat_mask = max(flat_island, is_pier * smoothstep(0.95, 0.99, norm.y));

    vec2 wp_xz = v_world_pos.xz * 0.24;
    vec2 warp = vec2(sin(wp_xz.y * 2.3 + 0.7), cos(wp_xz.x * 2.1 - 0.4)) * 0.48;
    vec2 q = wp_xz + warp;
    float fbm = sin(q.x * 1.7 + cos(q.y * 1.9)) * 0.35 + cos(q.y * 2.3 - sin(q.x * 1.5)) * 0.35 + sin((q.x + q.y) * 3.1) * 0.30;
    // On the wooden pier, water collects naturally in the dark wood-plank grooves and feathers along the grain!
    float plank_groove = smoothstep(0.36, 0.49, abs(fract(v_world_pos.x * 2.5) - 0.5)) * 0.32;
    float basin = fbm + is_pier * (plank_groove - 0.08);
    float wet_rim = smoothstep(0.10, 0.28, basin) * flat_mask;
    float puddle_mask = smoothstep(0.24, 0.38, basin) * flat_mask;
    lit *= mix(1.0, 0.42, wet_rim);

    if (puddle_mask > 0.01) {
        // Mirror-flat vec3(0,1,0) base normal perturbed ONLY by expanding raindrop ripples & footstep ripples!
        float drop_phase = fract(u_time * 1.85 + sin(dot(floor(v_world_pos.xz * 0.8), vec2(12.9898, 78.233))) * 43758.5);
        vec2 cell_c = (floor(v_world_pos.xz * 0.8) + 0.5) / 0.8;
        float d_drop = length(v_world_pos.xz - cell_c);
        float ring = sin((d_drop - drop_phase * 0.85) * 42.0) * smoothstep(0.85, 0.0, d_drop) * (1.0 - drop_phase) * 0.045;

        float p_dist = length(v_world_pos.xz - u_player_pos.xz);
        float step_ring = sin(p_dist * 22.0 - u_time * 14.0) * smoothstep(3.5, 0.15, p_dist) * step(0.2, u_player_speed) * clamp(u_player_speed / 4.0, 0.25, 1.0) * 0.085;
        vec2 grad_r = normalize(v_world_pos.xz - u_player_pos.xz + vec2(0.001)) * (ring + step_ring);
        vec3 p_norm = normalize(vec3(grad_r.x, 1.0, grad_r.y));

        float cos_t = max(dot(view_dir, p_norm), 0.0);
        float fres = (0.02 + 0.98 * pow(1.0 - cos_t, 5.0)) * puddle_mask;
        vec3 refl_col = vec3(0.07, 0.11, 0.16) + vec3(0.45, 0.56, 0.72) * u_lightning;
        if (u_refl_on > 0.5) {
            vec2 screen_uv = clamp(gl_FragCoord.xy / vec2(1280.0, 720.0) + p_norm.xz * 0.03, 0.01, 0.99);
            vec3 planar = texture2D(u_refl_tex, vec2(screen_uv.x, 1.0 - screen_uv.y)).rgb;
            refl_col = mix(refl_col, planar * 1.25, 0.78);
        }
        refl_col += vec3(0.90, 0.97, 1.0) * (spot_p + spot_b) * 0.75;
        lit = mix(lit * 0.72, refl_col, clamp(fres * 1.55, 0.0, 0.94));
    }

    float cam_dist = length(v_world_pos - u_cam_pos);
    float fog_factor = clamp(1.0 - exp(-pow(cam_dist * u_fog_density, 2.0)), 0.0, 1.0);
    vec3 sky_fog = u_fog_color + vec3(0.42, 0.48, 0.66) * u_lightning;
    lit = lit / (lit + vec3(1.0));
    vec3 final_col = mix(lit, sky_fog, fog_factor);

    gl_FragColor = vec4(final_col, tex_col.a * v_color.a);
}
"#;

const BEAM_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec4 v_color;
varying highp vec3 v_world_pos;
varying highp vec3 v_world_norm;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    vec4 world_p = Model * vec4(position, 1.0);
    gl_Position = Projection * world_p;
    v_color = color0 / 255.0;
    v_world_pos = world_p.xyz;
    v_world_norm = normalize(mat3(Model) * normal.xyz);
}
"#;

const BEAM_FRAG: &str = r#"#version 100
precision highp float;

varying lowp vec4 v_color;
varying highp vec3 v_world_pos;
varying highp vec3 v_world_norm;

uniform vec3 u_cam_pos;

void main() {
    vec3 view_dir = normalize(u_cam_pos - v_world_pos);
    float fresnel = pow(abs(dot(normalize(v_world_norm), view_dir)), 2.5);
    gl_FragColor = vec4(v_color.rgb, v_color.a * fresnel);
}
"#;

use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation};
struct ParticleMote {
    offset: Vec3,
    speed: f32,
    size: f32,
    is_bubble: bool,
}



pub struct HorrorAtmosphere {
    material: Material,
    beam_material: Material,
    motes: Vec<ParticleMote>,
    time: f32,
    next_lightning: f32,
    lightning_timer: f32,
    pub lightning_intensity: f32,
}

impl HorrorAtmosphere {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: HORROR_VERT,
                fragment: HORROR_FRAG,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_cam_pos", UniformType::Float3),
                    UniformDesc::new("u_spot_pos", UniformType::Float3),
                    UniformDesc::new("u_spot_dir", UniformType::Float3),
                    UniformDesc::new("u_spot_on", UniformType::Float1),
                    UniformDesc::new("u_spot_boost", UniformType::Float1),
                    UniformDesc::new("u_beacon_pos", UniformType::Float3),
                    UniformDesc::new("u_beacon_dir", UniformType::Float3),
                    UniformDesc::new("u_beacon_on", UniformType::Float1),
                    UniformDesc::new("u_fog_color", UniformType::Float3),
                    UniformDesc::new("u_fog_density", UniformType::Float1),
                    UniformDesc::new("u_ambient_color", UniformType::Float3),
                    UniformDesc::new("u_lightning", UniformType::Float1),
                    UniformDesc::new("u_time", UniformType::Float1),
                    UniformDesc::new("u_player_pos", UniformType::Float3),
                    UniformDesc::new("u_player_speed", UniformType::Float1),
                    UniformDesc::new("u_wet_sheen", UniformType::Float1),
                    UniformDesc::new("u_use_tex", UniformType::Float1),
                    UniformDesc::new("u_refl_on", UniformType::Float1),
                    UniformDesc::new("u_lights", UniformType::Float4).array(12),
                    UniformDesc::new("u_light_colors", UniformType::Float3).array(12),
                    UniformDesc::new("u_ocean_pos", UniformType::Float3).array(4),
                    UniformDesc::new("u_ocean_dir", UniformType::Float3).array(4),
                ],
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    cull_face: CullFace::Back,
                    ..Default::default()
                },
                textures: vec!["u_refl_tex".to_string(), "u_puddle_tex".to_string()],
            },
        )
        .expect("Failed to load horror GLSL shader");

        let mut motes = Vec::with_capacity(400);
        for i in 0..400u32 {
            let h1 = ((i.wrapping_mul(73856093)) & 1023) as f32 / 1023.0;
            let h2 = ((i.wrapping_mul(19349663)) & 1023) as f32 / 1023.0;
            let h3 = ((i.wrapping_mul(83492791)) & 1023) as f32 / 1023.0;
            let is_bubble = i % 14 == 0;
            motes.push(ParticleMote {
                offset: vec3((h1 - 0.5) * 26.0, (h2 - 0.5) * 12.0, (h3 - 0.5) * 26.0),
                speed: 0.35 + h2 * 0.65,
                size: if is_bubble { 0.018 + h3 * 0.014 } else { 0.011 + h1 * 0.010 },
                is_bubble,
            });
        }



        let beam_material = load_material(
            ShaderSource::Glsl {
                vertex: BEAM_VERT,
                fragment: BEAM_FRAG,
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("u_cam_pos", UniformType::Float3)],
                pipeline_params: PipelineParams {
                    depth_write: false,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .expect("Failed to load additive volumetric beam shader");

        Self {
            beam_material,
            material,
            motes,
            time: 0.0,
            next_lightning: 4.5,
            lightning_timer: 0.0,
            lightning_intensity: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, is_swimming: bool) {
        self.time += dt;
        if is_swimming {
            self.lightning_intensity = 0.0;
            self.lightning_timer = 0.0;
            return;
        }

        self.next_lightning -= dt;
        if self.next_lightning <= 0.0 {
            self.lightning_timer = 0.58;
            let jitter = ((self.time * 17.3).sin().abs()) * 6.0;
            self.next_lightning = 7.0 + jitter;
        }

        if self.lightning_timer > 0.0 {
            self.lightning_timer = (self.lightning_timer - dt).max(0.0);
            let t = 0.58 - self.lightning_timer;
            let p1 = if t < 0.14 { (1.0 - t / 0.14).powf(1.5) } else { 0.0 };
            let p2 = if (0.20..0.48).contains(&t) {
                let u = (t - 0.20) / 0.28;
                (u * std::f32::consts::PI).sin().powf(1.4) * 0.85
            } else {
                0.0
            };
            self.lightning_intensity = p1.max(p2);
        } else {
            self.lightning_intensity = 0.0;
        }
    }

    pub fn sky_color(&self, is_swimming: bool) -> Color {
        if is_swimming {
            Color::from_rgba(1, 6, 11, 255)
        } else {
            let l = self.lightning_intensity;
            Color::new(
                (0.024 + l * 0.44).clamp(0.0, 1.0),
                (0.042 + l * 0.49).clamp(0.0, 1.0),
                (0.068 + l * 0.68).clamp(0.0, 1.0),
                1.0,
            )
        }
    }

    pub fn begin_world_pass(
        &self,
        cam_pos: Vec3,
        spot_pos: Vec3,
        spot_dir: Vec3,
        is_swimming: bool,
        light_on: bool, spot_boost: f32,
        beacon: Option<(Vec3, Vec3)>,
        cam_indoors: bool,
        refl_tex: Option<&Texture2D>,
    ) {
        let (fog_col, fog_density, ambient, wet_sheen) = if is_swimming {
            (vec3(0.004, 0.024, 0.043), 0.095_f32, vec3(0.025, 0.055, 0.068), 0.0_f32)
        } else {
            (vec3(0.042, 0.064, 0.095), 0.038_f32, vec3(0.065, 0.088, 0.130), 0.85_f32)
        };

        if let Some(rt) = refl_tex {
            self.material.set_texture("u_refl_tex", rt.clone());
            self.material.set_uniform("u_refl_on", 1.0_f32);
        } else {
            self.material.set_uniform("u_refl_on", 0.0_f32);
        }
        let (b_pos, b_dir, b_on) = match beacon {
            Some((p, d)) => (p, d, 1.0_f32),
            None => (Vec3::ZERO, Vec3::NEG_Z, 0.0_f32),
        };

        gl_use_material(&self.material);
        self.material.set_uniform("u_cam_pos", cam_pos);
        self.material.set_uniform("u_spot_pos", spot_pos);
        self.material.set_uniform("u_spot_dir", spot_dir);
        self.material.set_uniform("u_spot_on", if light_on { 1.0_f32 } else { 0.0_f32 });
        self.material.set_uniform("u_spot_boost", spot_boost);
        self.material.set_uniform("u_beacon_pos", b_pos);
        self.material.set_uniform("u_beacon_dir", b_dir);
        self.material.set_uniform("u_beacon_on", b_on);
        self.material.set_uniform("u_fog_color", fog_col);
        self.material.set_uniform("u_fog_density", fog_density);
        self.material.set_uniform("u_ambient_color", ambient);
        let l_scale = if cam_indoors { 0.15 } else { 1.0 };
        self.material.set_uniform("u_lightning", self.lightning_intensity * l_scale);
        self.material.set_uniform("u_wet_sheen", wet_sheen);
        self.material.set_uniform("u_use_tex", 1.0_f32);
        let lantern_pulse = 0.72 + 0.18 * (self.time * 1.44).sin();
        let lights: [Vec4; 12] = [
            vec4(-32.0,  2.8,  0.0, 0.44),
            vec4(-18.0,  3.2,  0.0, 0.46),
            vec4(-8.5,   6.2,  0.0, 0.50),
            vec4(0.0,    7.6,  0.0, 0.44),
            vec4(0.0,   13.2,  0.0, 0.46),
            vec4(0.0,   19.0,  0.0, 0.42),
            vec4(0.0,   24.8,  0.0, 0.42),
            vec4(0.0,   30.6,  0.0, 0.42),
            vec4(0.0,   36.4,  0.0, 0.48),
            vec4(-22.0, 50.55,  0.0, lantern_pulse),
            vec4(-22.0, 50.55,  2.2, 0.55),
            vec4(-22.0, 50.55, -2.2, 0.55),
        ];
        let warm = vec3(1.0, 0.76, 0.44);
        let gold_beacon = vec3(1.0, 0.90, 0.62);
        let light_colors: [Vec3; 12] = [
            warm, warm, warm,
            warm, warm, warm, warm, warm, warm,
            gold_beacon, gold_beacon, gold_beacon,
        ];
        self.material.set_uniform_array("u_lights", &lights);
        self.material.set_uniform_array("u_light_colors", &light_colors);
        let b_ang = self.time * 0.45;
        let b_dir = vec3(b_ang.cos(), -0.14, b_ang.sin()).normalize();
        let ocean_pos: [Vec3; 4] = [
            vec3(-22.0, 50.55, -34.0),
            vec3(-22.0, 50.55, -34.0),
            vec3(-28.0, 2.4, 0.0),
            vec3(-10.0, 6.2, 0.0),
        ];
        let ocean_dir: [Vec3; 4] = [
            b_dir,
            -b_dir,
            vec3(-0.92, -0.38, 0.0).normalize(),
            vec3(-0.92, -0.38, 0.0).normalize(),
        ];
        self.material.set_uniform_array("u_ocean_pos", &ocean_pos);
        self.material.set_uniform_array("u_ocean_dir", &ocean_dir);
    }

    pub fn set_textured(&self, textured: bool) {
        self.material.set_uniform("u_use_tex", if textured { 1.0_f32 } else { 0.0_f32 });
    }

    pub fn end_world_pass(&self) {
        gl_use_default_material();
    }


    pub fn draw_volumetric_beam(&self, cam_pos: Vec3, origin: Vec3, dir: Vec3, is_swimming: bool, is_beacon: bool, high_power_torch: bool) {
        let fwd = dir.normalize_or_zero();
        let up_ref = if fwd.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let right = fwd.cross(up_ref).normalize();
        let up = right.cross(fwd).normalize();

        // Whisper-faint peak opacity (~0.035 in storm rain, ~0.055 underwater) with axial pow(1 - t, 2.5) fade
        let peak_alpha = if is_swimming { 0.055_f32 } else { 0.035_f32 } * if is_beacon { 1.15 } else { 0.90 };
        let max_dist = 9.0_f32;
        let ring_ts = [0.0_f32, 0.22, 0.48, 0.75, 1.0];
        let segs = 28usize;

        let mut verts = Vec::with_capacity(ring_ts.len() * segs);
        let mut indices = Vec::with_capacity((ring_ts.len() - 1) * segs * 6);

        for &t in &ring_ts {
            let z_off = (if high_power_torch { 1.15 } else { 0.22 }) + t * max_dist;
            let rad = 0.035 + t * 1.85;
            let alpha = peak_alpha * (1.0 - t).powf(2.5);
            let center = origin + fwd * z_off;
            let col = Color::new(0.84, 0.96, 1.0, alpha);
            for s in 0..segs {
                let ang = (s as f32 / segs as f32) * std::f32::consts::TAU;
                let radial = right * ang.cos() + up * ang.sin();
                verts.push(Vertex {
                    position: center + radial * rad,
                    uv: Vec2::ZERO,
                    color: col.into(),
                    normal: vec4(radial.x, radial.y, radial.z, 0.0),
                });
            }
        }

        let s16 = segs as u16;
        for r in 0..(ring_ts.len() as u16 - 1) {
            for s in 0..s16 {
                let sn = (s + 1) % s16;
                let (i00, i10) = (r * s16 + s, r * s16 + sn);
                let (i01, i11) = ((r + 1) * s16 + s, (r + 1) * s16 + sn);
                indices.extend_from_slice(&[i00, i10, i11, i00, i11, i01]);
            }
        }

        gl_use_material(&self.beam_material);
        self.beam_material.set_uniform("u_cam_pos", cam_pos);
        draw_mesh(&Mesh { vertices: verts, indices, texture: None });
        gl_use_default_material();
    }
    pub fn update_and_draw_particles<F: Fn(Vec3) -> bool>(
        &mut self,
        cam_pos: Vec3,
        spot_pos: Vec3,
        spot_dir: Vec3,
        is_swimming: bool,
        light_on: bool,
        beacon: Option<(Vec3, Vec3)>,
        is_indoors: F,
        dt: f32,
    ) {
        let box_xz = if is_swimming { 32.0_f32 } else { 26.0_f32 };
        let box_y = 12.0_f32;
        let wind = vec3(3.8, -16.5, 1.4);

        let mut verts = Vec::with_capacity(self.motes.len() * 4);
        let mut indices = Vec::with_capacity(self.motes.len() * 6);

        for (idx, m) in self.motes.iter_mut().enumerate() {
            let phase = self.time * m.speed + idx as f32 * 0.37;
            if is_swimming {
                if m.is_bubble {
                    m.offset.y += (0.85 + m.speed) * dt;
                    m.offset.x += phase.sin() * 0.18 * dt;
                } else {
                    m.offset.y -= 0.08 * m.speed * dt;
                    m.offset.x += phase.cos() * 0.12 * dt;
                    m.offset.z += phase.sin() * 0.12 * dt;
                }
            } else {
                m.offset += wind * (0.75 + m.speed * 0.45) * dt;
            }

            if m.offset.x > box_xz * 0.5 { m.offset.x -= box_xz; }
            if m.offset.x < -box_xz * 0.5 { m.offset.x += box_xz; }
            if m.offset.y > box_y * 0.5 { m.offset.y -= box_y; }
            if m.offset.y < -box_y * 0.5 { m.offset.y += box_y; }
            if m.offset.z > box_xz * 0.5 { m.offset.z -= box_xz; }
            if m.offset.z < -box_xz * 0.5 { m.offset.z += box_xz; }

            let world_p = cam_pos + m.offset;
            if !is_swimming && world_p.y < 0.02 { continue; }
            if is_swimming && world_p.y > -0.15 { continue; }

            let mut beam_hit = 0.0_f32;
            for (on, orig, dir) in [
                (light_on, spot_pos, spot_dir),
                (beacon.is_some(), beacon.map(|b| b.0).unwrap_or(Vec3::ZERO), beacon.map(|b| b.1).unwrap_or(Vec3::NEG_Z)),
            ] {
                if !on { continue; }
                let to_m = world_p - orig;
                let d = to_m.length();
                if d > 0.25 && d < 28.0 {
                    let c = (to_m / d).dot(dir);
                    let cone = ((c - 0.83) / 0.17).clamp(0.0, 1.0).powf(1.8);
                    beam_hit += cone * (1.0 - d / 28.0) * 1.35;
                }
            }

            if !is_swimming {
                let streak = wind.normalize() * (0.28 + m.speed * 0.14);
                let p_bot = world_p;
                let p_top = world_p + streak;
                if is_indoors(p_bot) || is_indoors(p_top) {
                    continue;
                }
                let alpha = (0.14 + self.lightning_intensity * 0.35 + beam_hit * 0.65).clamp(0.0, 0.85);
                let col = Color::new(0.74, 0.84, 0.94, alpha);
                let side_w = vec3(0.005, 0.0, -0.005);
                let b = verts.len() as u16;
                verts.push(Vertex { position: p_bot - side_w, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                verts.push(Vertex { position: p_bot + side_w, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                verts.push(Vertex { position: p_top + side_w, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                verts.push(Vertex { position: p_top - side_w, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            } else {
                let base_alpha = if m.is_bubble { 0.14 } else { 0.07 };
                let alpha = (base_alpha + beam_hit * 0.65).clamp(0.0, 0.85);
                if alpha < 0.015 { continue; }
                let col = if m.is_bubble {
                    Color::new(0.78, 0.95, 1.0, alpha)
                } else {
                    Color::new(0.68, 0.86, 0.90, alpha)
                };
                let r = m.size * (1.0 + beam_hit * 0.45);
                let b = verts.len() as u16;
                verts.push(Vertex { position: world_p + vec3(-r, -r, 0.0), uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                verts.push(Vertex { position: world_p + vec3(r, -r, 0.0), uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                verts.push(Vertex { position: world_p + vec3(0.0, r * 1.4, 0.0), uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                indices.extend_from_slice(&[b, b + 1, b + 2]);
            }
        }

        if !indices.is_empty() {
            for chunk in indices.chunks(3000) {
                draw_mesh(&Mesh {
                    vertices: verts.clone(),
                    indices: chunk.to_vec(),
                    texture: None,
                });
            }
        }
    }
        pub fn draw_storm_sky_and_puddles(&self, cam_pos: Vec3, player_pos: Vec3, player_speed: f32, is_swimming: bool) {
        self.material.set_uniform("u_player_pos", player_pos);
        self.material.set_uniform("u_player_speed", if is_swimming { 0.0_f32 } else { player_speed });
        self.material.set_uniform("u_time", self.time);
        let mut verts = Vec::new();
        let mut indices = Vec::new();

        // 1. Volumetric Billowing 3D Storm Cloud Canopy Overhead (y = 58m .. 80m)
        let layers = [(58.0_f32, 0.075_f32, 0.62_f32), (68.0_f32, 0.105_f32, 0.46_f32), (80.0_f32, 0.135_f32, 0.32_f32)];
        let span = 180.0_f32;
        let sub = 10usize;
        let step = (span * 2.0) / sub as f32;
        for (li, &(cy, d_base, alpha_scale)) in layers.iter().enumerate() {
            let drift_x = self.time * (1.8 + li as f32 * 0.55);
            let drift_z = self.time * (1.1 + li as f32 * 0.35);
            let base = verts.len() as u16;
            for gz in 0..=sub {
                for gx in 0..=sub {
                    let wx = cam_pos.x - span + gx as f32 * step;
                    let wz = cam_pos.z - span + gz as f32 * step;
                    let n1 = ((wx + drift_x) * 0.024).sin() * ((wz + drift_z) * 0.026).cos();
                    let n2 = ((wx * 0.055 - drift_z * 0.7).cos() + (wz * 0.051 + drift_x * 0.6).sin()) * 0.5;
                    let billow = (n1 * 0.6 + n2 * 0.4).clamp(-1.0, 1.0);
                    let wy = cy + billow * 6.5;
                    let edge_fade = (1.0 - (vec2(wx - cam_pos.x, wz - cam_pos.z).length() / span)).clamp(0.0, 1.0);
                    let silver = (billow * 0.5 + 0.5).powf(2.0);
                    let flash = self.lightning_intensity * (0.45 + 0.55 * silver);
                    let c = Color::new(
                        d_base + silver * 0.05 + flash * 0.42,
                        d_base + 0.01 + silver * 0.06 + flash * 0.48,
                        d_base + 0.025 + silver * 0.08 + flash * 0.62,
                        edge_fade * alpha_scale * (0.55 + 0.45 * silver),
                    );
                    verts.push(Vertex { position: vec3(wx, wy, wz), uv: Vec2::ZERO, color: c.into(), normal: vec4(0.0, -1.0, 0.0, 0.0) });
                }
            }
            let stride = (sub + 1) as u16;
            for gz in 0..(sub as u16) {
                for gx in 0..(sub as u16) {
                    let i0 = base + gz * stride + gx;
                    indices.extend_from_slice(&[i0, i0 + 1, i0 + stride + 1, i0, i0 + stride + 1, i0 + stride]);
                }
            }
        }

        // 2. 3D Jagged Branching Cloud-to-Ground Lightning Bolt (no full-screen white flash)
        if self.lightning_intensity > 0.06 {
            let seed = (self.time * 1.6).floor() as u32;
            let strike_x = (((seed.wrapping_mul(73856093_u32)) & 1023) as f32 / 1023.0 - 0.5) * 150.0;
            let strike_z = (((seed.wrapping_mul(19349663_u32)) & 1023) as f32 / 1023.0 - 0.5) * 150.0;
            let ground_y = crate::world::terrain_height(strike_x, strike_z).max(0.0);
            let top_p = vec3(strike_x + 12.0, 68.0, strike_z - 9.0);
            let bot_p = vec3(strike_x, ground_y, strike_z);

            let segs = 14usize;
            let mut prev = top_p;
            let bolt_col = Color::new(0.85, 0.94, 1.0, (self.lightning_intensity * 1.1).clamp(0.0, 1.0));
            for s in 1..=segs {
                let t = s as f32 / segs as f32;
                let jx = ((((seed + s as u32).wrapping_mul(83492791_u32)) & 255) as f32 / 127.5 - 1.0) * 4.2 * (1.0 - t * 0.7);
                let jz = ((((seed + s as u32).wrapping_mul(297121507_u32)) & 255) as f32 / 127.5 - 1.0) * 4.2 * (1.0 - t * 0.7);
                let cur = top_p.lerp(bot_p, t) + vec3(jx, 0.0, jz);
                let w = 0.24 * (1.0 - t * 0.45);
                let b = verts.len() as u16;
                for p in [prev - vec3(w, 0.0, 0.0), prev + vec3(w, 0.0, 0.0), cur + vec3(w, 0.0, 0.0), cur - vec3(w, 0.0, 0.0)] {
                    verts.push(Vertex { position: p, uv: Vec2::ZERO, color: bolt_col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                }
                indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);

                if s == 4 || s == 8 {
                    let fork_end = cur + vec3(if s == 4 { 7.5 } else { -6.8 }, -9.5, if s == 4 { -5.2 } else { 6.1 });
                    let fb = verts.len() as u16;
                    for p in [cur - vec3(0.11, 0.0, 0.0), cur + vec3(0.11, 0.0, 0.0), fork_end + vec3(0.05, 0.0, 0.0), fork_end - vec3(0.05, 0.0, 0.0)] {
                        verts.push(Vertex { position: p, uv: Vec2::ZERO, color: bolt_col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                    }
                    indices.extend_from_slice(&[fb, fb + 1, fb + 2, fb, fb + 2, fb + 3]);
                }
                prev = cur;
            }
        }

        if !indices.is_empty() {
            for chunk in indices.chunks(3000) {
                draw_mesh(&Mesh { vertices: verts.clone(), indices: chunk.to_vec(), texture: None });
            }
        }
    }

    pub fn puddle_depth_at(x: f32, z: f32) -> f32 {
        if vec2(x, z).length() < 7.8 { return 0.0; }
        let h = crate::world::terrain_height(x, z);
        if h < 0.45 { return 0.0; }
        let slope = (crate::world::terrain_height(x + 0.8, z) - crate::world::terrain_height(x - 0.8, z)).abs()
                  + (crate::world::terrain_height(x, z + 0.8) - crate::world::terrain_height(x, z - 0.8)).abs();
        if slope <= 0.24 { ((0.24 - slope) * 0.35).clamp(0.015, 0.08) } else { 0.0 }
    }

    pub fn draw_visor_vignette(&self, is_swimming: bool, wet_visor_timer: f32, panic: f32, time: f32) {
        let (w, h) = (screen_width(), screen_height());
        let pulse = (time * (3.5 + panic * 6.5)).sin() * 0.5 + 0.5;
        let p_amt = panic.clamp(0.0, 1.0);
        let edge = if is_swimming {
            Color::new(0.015 + p_amt * 0.22 * pulse, 0.14 * (1.0 - p_amt * 0.7), 0.19 * (1.0 - p_amt * 0.7), 0.42 + p_amt * 0.34)
        } else {
            Color::new(0.01 + p_amt * 0.24 * pulse, 0.02 * (1.0 - p_amt), 0.04 * (1.0 - p_amt), 0.34 + p_amt * 0.34)
        };
        let band = 42.0 + p_amt * (58.0 + pulse * 18.0);
        draw_rectangle(0.0, 0.0, w, band, edge);
        draw_rectangle(0.0, h - band, w, band, edge);
        draw_rectangle(0.0, band, band, h - band * 2.0, edge);
        draw_rectangle(w - band, band, band, h - band * 2.0, edge);

        if !is_swimming && wet_visor_timer > 0.01 {
            let fade = (wet_visor_timer / 3.5).clamp(0.0, 1.0);
            let drip = (3.5 - wet_visor_timer) * 34.0;
            for i in 0..26u32 {
                let h1 = ((i.wrapping_mul(73856093_u32)) & 1023) as f32 / 1023.0;
                let h2 = ((i.wrapping_mul(19349663_u32)) & 1023) as f32 / 1023.0;
                let mut dx = h1 * w;
                if dx > w * 0.22 && dx < w * 0.78 {
                    dx = if h1 < 0.5 { dx * 0.38 } else { w - (w - dx) * 0.38 };
                }
                let dy = (h2 * h * 0.85 + drip * (0.6 + h1 * 0.7)) % h;
                let r = 3.5 + (i % 5) as f32 * 2.2;
                let a = fade * (0.28 + (i % 3) as f32 * 0.08);
                draw_rectangle(dx - r * 0.35, (dy - r * 4.5).max(0.0), r * 0.7, r * 4.5, Color::new(0.68, 0.86, 0.94, a * 0.45));
                draw_circle(dx, dy, r, Color::new(0.62, 0.84, 0.92, a));
                draw_circle(dx - r * 0.28, dy - r * 0.28, r * 0.32, Color::new(0.92, 0.98, 1.0, a * 1.3));
            }
        }
    }
}



























