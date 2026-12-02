use macroquad::prelude::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation};

const OCEAN_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying highp vec3 v_world_pos;

uniform mat4 Model;
uniform mat4 Projection;
uniform float u_time;

vec3 gerstner_disp(vec2 xz, vec2 dir, float steep, float wl, float spd, float t) {
    float k = 6.2831853 / wl;
    float c = sqrt(9.8 / k) * spd;
    vec2 d = normalize(dir);
    float f = k * (dot(d, xz) - c * t);
    float a = steep / k;
    return vec3(d.x * (a * cos(f)), a * sin(f), d.y * (a * cos(f)));
}

void main() {
    vec3 p = position;
    float damp = clamp(length(p.xz) / 14.0, 0.25, 1.0);
    float pier_dx = max(abs(p.x - 12.0) - 2.4, 0.0);
    float pier_dz = max(max(23.0 - p.z, p.z - 59.0), 0.0);
    float pier_mask = smoothstep(0.0, 4.5, length(vec2(pier_dx, pier_dz)));
    damp *= pier_mask;

    vec3 g = vec3(0.0);
    g += gerstner_disp(p.xz, vec2( 0.9205,  0.3907), 0.13, 27.1, 1.11, u_time);
    g += gerstner_disp(p.xz, vec2( 0.7547, -0.6561), 0.10, 16.9, 1.23, u_time);
    g += gerstner_disp(p.xz, vec2( 0.3907,  0.9205), 0.08, 10.3, 1.34, u_time);
    g += gerstner_disp(p.xz, vec2( 0.9563, -0.2924), 0.05,  6.1, 1.45, u_time);
    g += gerstner_disp(p.xz, vec2(-0.3256,  0.9455), 0.035, 3.7, 1.58, u_time);

    p += g * damp;
    vec4 wp = Model * vec4(p, 1.0);
    gl_Position = Projection * wp;
    v_world_pos = wp.xyz;
}
"#;

const OCEAN_FRAG: &str = r#"#version 100
precision highp float;

varying highp vec3 v_world_pos;

uniform vec3 u_cam_pos;
uniform vec3 u_spot_pos;
uniform vec3 u_spot_dir;
uniform float u_spot_on;
uniform float u_time;
uniform float u_lightning;
uniform vec3 u_fog_color;
uniform float u_fog_density;
uniform vec3 u_sub_pos;
uniform float u_sub_yaw;
uniform float u_sub_active;

vec2 wave_slope(vec2 xz, vec2 dir, float steep, float wl, float spd, float t) {
    float k = 6.2831853 / wl;
    float c = sqrt(9.8 / k) * spd;
    vec2 d = normalize(dir);
    float f = k * (dot(d, xz) - c * t);
    return d * (steep * cos(f));
}

void main() {
    if (u_sub_active > 0.5 && u_sub_pos.y > -3.2) {
        vec2 rel = v_world_pos.xz - u_sub_pos.xz;
        float cy = cos(u_sub_yaw);
        float sy = sin(u_sub_yaw);
        float lx = rel.x * cy - rel.y * sy;
        float lz = rel.x * sy + rel.y * cy;
        if (abs(lx) < 3.45 && lz > -12.4 && lz < 12.6) {
            discard;
        }
    }
    vec3 to_cam = u_cam_pos - v_world_pos;
    float dist = length(to_cam);
    vec3 view_dir = to_cam / max(dist, 0.001);

    vec2 grad = vec2(0.0);
    grad += wave_slope(v_world_pos.xz, vec2( 0.9205,  0.3907), 0.13, 27.1, 1.11, u_time);
    grad += wave_slope(v_world_pos.xz, vec2( 0.7547, -0.6561), 0.10, 16.9, 1.23, u_time);
    grad += wave_slope(v_world_pos.xz, vec2( 0.3907,  0.9205), 0.08, 10.3, 1.34, u_time);
    grad += wave_slope(v_world_pos.xz, vec2( 0.9563, -0.2924), 0.055, 6.1, 1.45, u_time);
    grad += wave_slope(v_world_pos.xz, vec2(-0.3256,  0.9455), 0.045, 3.7, 1.58, u_time);
    grad += wave_slope(v_world_pos.xz, vec2(-0.8480, -0.5299), 0.035, 2.2, 1.72, u_time);

    vec3 detail_normal = normalize(vec3(-grad.x, 1.0, -grad.y));
    vec3 norm = normalize(mix(detail_normal, vec3(0.0, 1.0, 0.0), clamp(dist / 320.0, 0.0, 0.92)));

    float d_isl = length((v_world_pos.xz - vec2(-4.0, -4.0)) * vec2(0.72, 0.84));
    float d_pier = max(abs(v_world_pos.x - 12.0) - 2.1, abs(v_world_pos.z - 41.0) - 17.5);
    float fbm_break = clamp(sin(v_world_pos.x * 1.9 + cos(v_world_pos.z * 2.3)) * 0.5 + cos(v_world_pos.z * 1.7 - sin(v_world_pos.x * 2.1)) * 0.5, 0.0, 1.0);
    float pier_churn = smoothstep(1.6, 0.0, d_pier) * fbm_break * 0.28;
    float shore_foam = smoothstep(1.8, 0.0, abs(d_isl - 22.8)) * fbm_break * 0.26;
    float chop_foam = smoothstep(0.55, 0.95, v_world_pos.y) * fbm_break * 0.22 * (1.0 - clamp(dist / 70.0, 0.0, 1.0));
    float foam = clamp(shore_foam + pier_churn + chop_foam, 0.0, 0.22);

    bool underwater = u_cam_pos.y < v_world_pos.y;
    vec3 col;
    float alpha;

    if (!underwater) {
        vec3 deep_water = vec3(0.014, 0.048, 0.072);
        vec3 sss_teal = vec3(0.032, 0.145, 0.175) * (0.45 + 0.55 * u_lightning);
        float crest = clamp((v_world_pos.y + 0.35) * 0.85, 0.0, 1.0);
        vec3 base_water = mix(deep_water, sss_teal, crest * 0.65);
        float cos_v = max(dot(view_dir, norm), 0.0);
        float fresnel = 0.04 + 0.96 * pow(1.0 - cos_v, 4.0);
        vec3 storm_sky = vec3(0.075, 0.118, 0.165) + vec3(0.38, 0.46, 0.62) * u_lightning;
        col = mix(base_water, storm_sky, fresnel * 0.88);

        vec3 moon_h = normalize(normalize(vec3(-0.35, 0.82, 0.45)) + view_dir);
        float moon_spec = pow(max(dot(norm, moon_h), 0.0), 48.0) * 0.30;
        vec3 bolt_h = normalize(normalize(vec3(0.45, 0.74, -0.48)) + view_dir);
        float bolt_spec = pow(max(dot(norm, bolt_h), 0.0), 36.0) * u_lightning * 0.85;
        float spot_spec = 0.0;
        if (u_spot_on > 0.5) {
            vec3 to_w = v_world_pos - u_spot_pos;
            float sd = length(to_w);
            if (sd > 0.3 && sd < 65.0) {
                vec3 s_ray = to_w / sd;
                float cone = pow(clamp((dot(s_ray, normalize(u_spot_dir)) - 0.80) / 0.20, 0.0, 1.0), 2.0);
                spot_spec = pow(max(dot(norm, normalize(-s_ray + view_dir)), 0.0), 36.0) * cone * (1.0 - sd / 65.0) * 0.85;
            }
        }
        col += vec3(0.55, 0.72, 0.86) * moon_spec + vec3(0.75, 0.86, 1.0) * bolt_spec + vec3(0.92, 0.98, 1.0) * spot_spec;
        vec3 foam_col = vec3(0.22, 0.28, 0.34) + vec3(0.28, 0.36, 0.46) * u_lightning;
        col = mix(col, foam_col, foam);
        alpha = 0.97;
    } else {
        float cos_theta = dot(view_dir, -norm);
        float snell = smoothstep(0.60, 0.74, cos_theta);
        float shimmer = clamp(0.5 + (grad.x + grad.y) * 1.4, 0.15, 1.0);
        vec3 moon_sky = vec3(0.16, 0.34, 0.44) * shimmer * (1.0 + u_lightning * 0.9);
        vec2 b_dir = vec2(cos(u_time * 0.45), sin(u_time * 0.45));
        float along = dot(v_world_pos.xz, b_dir);
        float perp = abs(v_world_pos.x * (-b_dir.y) + v_world_pos.z * b_dir.x);
        float beam_sweep = smoothstep(4.0, 18.0, abs(along)) * smoothstep(18.0 + abs(along) * 0.25, 0.0, perp);
        float tower_warm = smoothstep(38.0, 6.0, length(v_world_pos.xz));
        vec3 beacon_refr = vec3(1.0, 0.90, 0.62) * (beam_sweep * 1.15 + tower_warm * 0.35) * shimmer;
        vec3 refracted_sky = moon_sky + beacon_refr;
        vec3 tir_abyss = vec3(0.008, 0.031, 0.051);
        col = mix(tir_abyss, refracted_sky, snell);
        alpha = 0.93;
    }

    float fog = clamp(1.0 - exp(-pow(dist * u_fog_density, 2.0)), 0.0, 1.0);
    col = mix(col, u_fog_color, fog);
    col = clamp((col * (2.51 * col + 0.03)) / (col * (2.43 * col + 0.59) + 0.14), 0.0, 1.0);
    col = pow(col, vec3(1.0 / 2.2));
    gl_FragColor = vec4(col, alpha);
}
"#;
const SHAFT_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
varying lowp vec4 v_color;
varying highp vec3 v_world_pos;
varying highp vec3 v_world_norm;
varying lowp float v_v;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    vec4 wp = Model * vec4(position, 1.0);
    gl_Position = Projection * wp;
    v_color = color0 / 255.0;
    v_world_pos = wp.xyz;
    v_world_norm = normalize(mat3(Model) * normal.xyz);
    v_v = texcoord.y;
}
"#;

const SHAFT_FRAG: &str = r#"#version 100
precision highp float;
varying lowp vec4 v_color;
varying highp vec3 v_world_pos;
varying highp vec3 v_world_norm;
varying lowp float v_v;
uniform vec3 u_cam_pos;
uniform float u_depth_vis;
void main() {
    vec3 view_dir = normalize(u_cam_pos - v_world_pos);
    float fresnel = pow(abs(dot(normalize(v_world_norm), view_dir)), 2.6);
    float top_fade = smoothstep(0.0, 0.12, v_v);
    float bot_fade = pow(clamp(1.0 - v_v, 0.0, 1.0), 1.8);
    gl_FragColor = vec4(v_color.rgb, v_color.a * fresnel * top_fade * bot_fade * u_depth_vis);
}
"#;

pub fn gerstner_wave(x: f32, z: f32, time: f32) -> (Vec3, Vec3) {
    let damp = (vec2(x, z).length() / 14.0).clamp(0.25, 1.0);
    let octaves: [(Vec2, f32, f32, f32); 5] = [
        (vec2( 0.9205,  0.3907), 0.13, 27.1, 1.11),
        (vec2( 0.7547, -0.6561), 0.10, 16.9, 1.23),
        (vec2( 0.3907,  0.9205), 0.08, 10.3, 1.34),
        (vec2(-0.3907,  0.9205), 0.05,  6.1, 1.45),
        (vec2(-0.9272, -0.3746), 0.035, 3.7, 1.58),
    ];
    let mut disp = Vec3::ZERO;
    let mut tangent = vec3(1.0, 0.0, 0.0);
    let mut binormal = vec3(0.0, 0.0, 1.0);
    for (dir, steep, wl, spd) in octaves {
        let k = std::f32::consts::TAU / wl;
        let c = (9.8 / k).sqrt() * spd;
        let d = dir.normalize();
        let f = k * (d.dot(vec2(x, z)) - c * time);
        let a = steep / k;
        disp += vec3(d.x * a * f.cos(), a * f.sin(), d.y * a * f.cos());
        tangent += vec3(-d.x * d.x * steep * f.sin(), d.x * steep * f.cos(), -d.x * d.y * steep * f.sin());
        binormal += vec3(-d.x * d.y * steep * f.sin(), d.y * steep * f.cos(), -d.y * d.y * steep * f.sin());
    }
    let norm = Vec3::Y.lerp(binormal.cross(tangent).normalize_or_zero(), damp).normalize();
    let pier_dx = ((x - 12.0).abs() - 2.4).max(0.0);
    let pier_dz = (23.0 - z).max(z - 59.0).max(0.0);
    let pier_mask = (vec2(pier_dx, pier_dz).length() / 4.5).clamp(0.0, 1.0);
    let damp = (vec2(x, z).length() / 14.0).clamp(0.25, 1.0) * (0.14 + 0.86 * pier_mask);
    let pier_damp = if (x - 12.0).abs() < 4.5 && z > 22.0 && z < 59.5 { 0.0 } else { 1.0 };
    (disp * (damp * pier_damp), norm)
}

pub fn wave_height(x: f32, z: f32, time: f32) -> f32 {
    gerstner_wave(x, z, time).0.y
}

#[derive(Clone, Copy, PartialEq)]
enum Species {
    BlueTang,
    Clownfish,
    Angelfish,
    Barracuda,
    MantaRay,
    SeaTurtle,
    ReefShark,
    Anglerfish,
}

struct BoidFish {
    species: Species,
    pos: Vec3,
    vel: Vec3,
    home: Vec3,
    phase: f32,
    scale: f32,
}

struct MarineCreature {
    species: Species,
    center: Vec3,
    radius: f32,
    speed: f32,
    phase: f32,
    scale: f32,
    heading_offset: f32,
}

struct JellyAgent {
    base_pos: Vec3,
    phase: f32,
    scale: f32,
    color: Color,
}

struct VentPlume {
    pos: Vec3,
    phase: f32,
}

pub struct OreNode {
    pub pos: Vec3,
    pub collected: bool,
    pub is_rare: bool,
}

struct FloatingProp {
    anchor: Vec2,
    half_len: f32,
    half_wid: f32,
    is_buoy: bool,
}

struct WakeRing {
    pos: Vec3,
    age: f32,
    max_age: f32,
}

pub struct OceanWorld {
    ocean_mat: Material,
    shaft_mat: Material,
    surface_chunks: Vec<Mesh>,
    seabed_chunks: Vec<Mesh>,
    shaft_mesh: Mesh,
    boids: Vec<BoidFish>,
    creatures: Vec<MarineCreature>,
    jellies: Vec<JellyAgent>,
    vents: Vec<VentPlume>,
    pub ores: Vec<OreNode>,
    floaters: Vec<FloatingProp>,
    wakes: Vec<WakeRing>,
    wake_timer: f32,
    time: f32,
}

fn push_quad(verts: &mut Vec<Vertex>, indices: &mut Vec<u16>, pts: [Vec3; 4], n: Vec3, col: Color) {
    let base = verts.len() as u16;
    for p in pts {
        verts.push(Vertex { position: p, uv: Vec2::ZERO, color: col.into(), normal: vec4(n.x, n.y, n.z, 0.0) });
    }
    let cross = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
    if cross.dot(n) >= 0.0 {
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
}

fn terrain_normal(x: f32, z: f32) -> Vec3 {
    let e = 0.65_f32;
    let hl = crate::world::terrain_height(x - e, z);
    let hr = crate::world::terrain_height(x + e, z);
    let hd = crate::world::terrain_height(x, z - e);
    let hu = crate::world::terrain_height(x, z + e);
    vec3(hl - hr, 2.0 * e, hd - hu).normalize_or_zero()
}

fn push_volumetric_fish(
    verts: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    pos: Vec3,
    fwd: Vec3,
    right: Vec3,
    s: f32,
    len_m: f32,
    wid_m: f32,
    hgt_m: f32,
    wig: f32,
    wing_y: f32,
    body_col: Color,
    fin_col: Color,
) {
    let up = Vec3::Y;
    let nose = pos + fwd * (s * len_m * 1.15);
    let tail = pos - fwd * (s * len_m * 1.25) + right * wig;

    let w = s * wid_m;
    let h = s * hgt_m;
    let ring: [Vec3; 6] = [
        pos - right * (w * 0.55) + up * h,
        pos + right * (w * 0.55) + up * h,
        pos + right * w + up * wing_y,
        pos + right * (w * 0.55) - up * (h * 0.82),
        pos - right * (w * 0.55) - up * (h * 0.82),
        pos - right * w + up * wing_y,
    ];

    for k in 0..6usize {
        let kn = (k + 1) % 6;
        let (p0, p1) = (ring[k], ring[kn]);
        let n_front = (p1 - p0).cross(nose - p0).normalize_or_zero();
        let b = verts.len() as u16;
        verts.push(Vertex { position: p0, uv: Vec2::ZERO, color: body_col.into(), normal: vec4(n_front.x, n_front.y, n_front.z, 0.0) });
        verts.push(Vertex { position: p1, uv: Vec2::ZERO, color: body_col.into(), normal: vec4(n_front.x, n_front.y, n_front.z, 0.0) });
        verts.push(Vertex { position: nose, uv: Vec2::ZERO, color: body_col.into(), normal: vec4(n_front.x, n_front.y, n_front.z, 0.0) });
        indices.extend_from_slice(&[b, b + 1, b + 2]);

        let n_back = (tail - p0).cross(p1 - p0).normalize_or_zero();
        let b2 = verts.len() as u16;
        verts.push(Vertex { position: p0, uv: Vec2::ZERO, color: body_col.into(), normal: vec4(n_back.x, n_back.y, n_back.z, 0.0) });
        verts.push(Vertex { position: tail, uv: Vec2::ZERO, color: body_col.into(), normal: vec4(n_back.x, n_back.y, n_back.z, 0.0) });
        verts.push(Vertex { position: p1, uv: Vec2::ZERO, color: body_col.into(), normal: vec4(n_back.x, n_back.y, n_back.z, 0.0) });
        indices.extend_from_slice(&[b2, b2 + 1, b2 + 2]);
    }

    push_taper_branch(verts, indices, pos + fwd * (s * 0.25) + up * (h * 0.85), pos - fwd * (s * 0.45) + up * (h * 1.75), s * 0.07, s * 0.02, fin_col);
    push_taper_branch(verts, indices, tail, tail - fwd * (s * 0.78) + up * (h * 1.15) + right * (wig * 1.3), s * 0.06, s * 0.02, fin_col);
    push_taper_branch(verts, indices, tail, tail - fwd * (s * 0.78) - up * (h * 1.05) + right * (wig * 1.3), s * 0.06, s * 0.02, fin_col);
}

fn push_taper_branch(verts: &mut Vec<Vertex>, indices: &mut Vec<u16>, p0: Vec3, p1: Vec3, r0: f32, r1: f32, col: Color) {
    let dir = p1 - p0;
    let len = dir.length();
    if len < 0.02 { return; }
    let fwd = dir / len;
    let up_ref = if fwd.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
    let rx = fwd.cross(up_ref).normalize();
    let rz = rx.cross(fwd).normalize();
    let b0 = [p0 - rx * r0 - rz * r0, p0 + rx * r0 - rz * r0, p0 + rx * r0 + rz * r0, p0 - rx * r0 + rz * r0];
    let b1 = [p1 - rx * r1 - rz * r1, p1 + rx * r1 - rz * r1, p1 + rx * r1 + rz * r1, p1 - rx * r1 + rz * r1];
    for s in 0..4 {
        let sn = (s + 1) % 4;
        let n = ((b0[s] - p0) + (b0[sn] - p0)).normalize_or_zero();
        push_quad(verts, indices, [b0[s], b0[sn], b1[sn], b1[s]], n, col);
    }
    push_quad(verts, indices, b1, fwd, col);
}

impl OceanWorld {
    pub fn new() -> Self {
        let ocean_mat = load_material(
            ShaderSource::Glsl { vertex: OCEAN_VERT, fragment: OCEAN_FRAG },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_cam_pos", UniformType::Float3),
                    UniformDesc::new("u_spot_pos", UniformType::Float3),
                    UniformDesc::new("u_spot_dir", UniformType::Float3),
                    UniformDesc::new("u_spot_on", UniformType::Float1),
                    UniformDesc::new("u_time", UniformType::Float1),
                    UniformDesc::new("u_lightning", UniformType::Float1),
                    UniformDesc::new("u_fog_color", UniformType::Float3),
                    UniformDesc::new("u_fog_density", UniformType::Float1),
                    UniformDesc::new("u_sub_pos", UniformType::Float3),
                    UniformDesc::new("u_sub_yaw", UniformType::Float1),
                    UniformDesc::new("u_sub_active", UniformType::Float1),
                ],
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    cull_face: CullFace::Nothing,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        ).expect("Failed to load ocean shader");

        let shaft_mat = load_material(
            ShaderSource::Glsl { vertex: SHAFT_VERT, fragment: SHAFT_FRAG },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_cam_pos", UniformType::Float3),
                    UniformDesc::new("u_depth_vis", UniformType::Float1),
                ],
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: false,
                    cull_face: CullFace::Nothing,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        ).expect("Failed to load shaft shader");

        let mut surface_chunks = Vec::new();
        let tile_span = 1600.0_f32;
        let sub = 16usize;
        for tz in -1..2 {
            for tx in -1..2 {
                let (x0, z0, step) = (tx as f32 * tile_span - tile_span * 0.5, tz as f32 * tile_span - tile_span * 0.5, tile_span / sub as f32);
                let (mut verts, mut indices) = (Vec::new(), Vec::new());
                for gz in 0..=sub {
                    for gx in 0..=sub {
                        verts.push(Vertex { position: vec3(x0 + gx as f32 * step, 0.0, z0 + gz as f32 * step), uv: vec2(gx as f32 / sub as f32, gz as f32 / sub as f32), color: WHITE.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                    }
                }
                let stride = (sub + 1) as u16;
                for gz in 0..(sub as u16) {
                    for gx in 0..(sub as u16) {
                        let i0 = gz * stride + gx;
                        indices.extend_from_slice(&[i0, i0 + stride, i0 + stride + 1, i0, i0 + stride + 1, i0 + 1]);
                    }
                }
                surface_chunks.push(Mesh { vertices: verts, indices, texture: None });
            }
        }

        let mut seabed_chunks = Vec::new();
        let (mut r_verts, mut r_indices) = (Vec::new(), Vec::new());
        let shallow_palette = [
            Color::new(1.00, 0.44, 0.22, 1.0),
            Color::new(0.98, 0.28, 0.66, 1.0),
            Color::new(0.18, 0.94, 0.88, 1.0),
            Color::new(0.98, 0.84, 0.24, 1.0),
            Color::new(0.24, 0.92, 0.58, 1.0),
            Color::new(0.72, 0.34, 0.96, 1.0),
        ];
        let mut vents = Vec::new();

        for ci in 0..460u32 {
            let ang = ci as f32 * 2.39996;
            let rad = 31.0 + (ci % 92) as f32 * 2.45;
            let (rx, rz) = (-4.0 + ang.cos() * rad, -4.0 + ang.sin() * rad);
            let ry = crate::world::terrain_height(rx, rz);
            if ry > -3.0 { continue; }

            let n_up = terrain_normal(rx, rz);
            let t_ref = if n_up.x.abs() > 0.85 { Vec3::Z } else { Vec3::X };
            let t_x = n_up.cross(t_ref).normalize();
            let t_z = t_x.cross(n_up).normalize();
            let base_p = vec3(rx, ry, rz) - n_up * 0.15;
            let local_pt = |lx: f32, ly: f32, lz: f32| -> Vec3 { base_p + t_x * lx + n_up * ly + t_z * lz };

            if ry >= -44.0 {
                let raw_c = shallow_palette[(ci as usize) % shallow_palette.len()];
                let col = Color::new((raw_c.r + 0.12).min(1.0), (raw_c.g + 0.12).min(1.0), (raw_c.b + 0.12).min(1.0), 1.0);
                match ci % 6 {
                    0 => {
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), local_pt(0.0, 0.72, 0.0), 0.25, 0.18, col);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.58, 0.0), local_pt(0.0, 0.75, 0.0), 1.22, 1.30, col);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.25, 0.90, -0.20), local_pt(0.25, 1.05, -0.20), 0.88, 0.94, col);
                    }
                    1 => {
                        let stem = local_pt(0.0, 0.68, 0.0);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), stem, 0.30, 0.22, col);
                        for b_idx in 0..5 {
                            let ba = ang + b_idx as f32 * 1.256;
                            let fork = local_pt(ba.cos() * 0.82, 1.38 + (b_idx % 2) as f32 * 0.25, ba.sin() * 0.82);
                            push_taper_branch(&mut r_verts, &mut r_indices, stem, fork, 0.16, 0.09, col);
                            push_taper_branch(&mut r_verts, &mut r_indices, fork, fork + n_up * 0.52 + (t_x * (ba + 0.4).cos() + t_z * (ba + 0.4).sin()) * 0.42, 0.08, 0.03, col);
                        }
                    }
                    2 => {
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), local_pt(0.0, 0.62, 0.0), 0.96, 0.68, col);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.62, 0.0), local_pt(0.0, 0.96, 0.0), 0.68, 0.24, col);
                    }
                    3 => {
                        for t in 0..4 {
                            let ta = ang + t as f32 * 1.57;
                            let (ox, oz) = (ta.cos() * 0.40, ta.sin() * 0.40);
                            let h = 1.25 + (t as f32) * 0.45;
                            push_taper_branch(&mut r_verts, &mut r_indices, local_pt(ox, 0.0, oz), local_pt(ox + ta.cos() * 0.16, h, oz + ta.sin() * 0.16), 0.22, 0.28, col);
                        }
                    }
                    4 => {
                        let kelp_col = Color::new(0.24, 0.62, 0.36, 1.0);
                        let h = 5.5 + (ci % 4) as f32 * 1.1;
                        push_taper_branch(&mut r_verts, &mut r_indices, vec3(rx, ry - 0.15, rz), vec3(rx + 0.38, ry + h * 0.5, rz - 0.28), 0.16, 0.11, kelp_col);
                        push_taper_branch(&mut r_verts, &mut r_indices, vec3(rx + 0.38, ry + h * 0.5, rz - 0.28), vec3(rx - 0.28, ry + h, rz + 0.32), 0.11, 0.04, kelp_col);
                    }
                    _ => {
                        let fan_col = Color::new(0.28, 0.96, 0.92, 1.0);
                        let top = local_pt(0.15, 1.75, -0.15);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), top, 0.16, 0.06, fan_col);
                        push_taper_branch(&mut r_verts, &mut r_indices, top - t_x * 0.72, top + t_x * 0.72, 0.42, 0.14, fan_col);
                    }
                }
            } else {
                let bio_palette = [
                    Color::new(0.12, 0.96, 0.88, 1.0),
                    Color::new(0.74, 0.26, 0.98, 1.0),
                    Color::new(0.98, 0.24, 0.62, 1.0),
                    Color::new(0.22, 0.72, 1.00, 1.0),
                    Color::new(0.98, 0.78, 0.18, 1.0),
                ];
                let bio_c = bio_palette[(ci as usize) % bio_palette.len()];
                match ci % 5 {
                    0 => {
                        for t in 0..5 {
                            let ta = ang + t as f32 * 1.256;
                            let h = 1.6 + (t as f32) * 0.55;
                            let top = local_pt(ta.cos() * 0.55, h, ta.sin() * 0.55);
                            push_taper_branch(&mut r_verts, &mut r_indices, local_pt(ta.cos() * 0.2, 0.0, ta.sin() * 0.2), top, 0.24, 0.30, bio_c);
                        }
                    }
                    1 => {
                        let stem = local_pt(0.0, 1.4, 0.0);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), stem, 0.42, 0.26, bio_c);
                        for b_idx in 0..5 {
                            let ba = ang + b_idx as f32 * 1.256;
                            let tip = local_pt(ba.cos() * 1.45, 2.5 + (b_idx % 2) as f32 * 0.55, ba.sin() * 1.45);
                            push_taper_branch(&mut r_verts, &mut r_indices, stem, tip, 0.22, 0.07, bio_c);
                        }
                    }
                    2 => {
                        let top = local_pt(0.2, 2.8, -0.2);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), top, 0.22, 0.08, bio_c);
                        push_taper_branch(&mut r_verts, &mut r_indices, top - t_x * 1.25, top + t_x * 1.25, 0.65, 0.22, bio_c);
                    }
                    3 => {
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.0, 0.0), local_pt(0.0, 1.1, 0.0), 0.38, 0.26, bio_c);
                        push_taper_branch(&mut r_verts, &mut r_indices, local_pt(0.0, 0.9, 0.0), local_pt(0.0, 1.2, 0.0), 1.85, 1.95, bio_c);
                    }
                    _ => {
                        let chim_col = Color::new(0.14, 0.16, 0.19, 1.0);
                        let h = 4.5 + (ci % 4) as f32 * 1.8;
                        push_taper_branch(&mut r_verts, &mut r_indices, vec3(rx, ry - 0.5, rz), vec3(rx, ry + h, rz), 1.25, 0.52, chim_col);
                        if vents.len() < 28 {
                            vents.push(VentPlume { pos: vec3(rx, ry + h, rz), phase: ci as f32 * 0.7 });
                        }
                    }
                }
            }

            if r_indices.len() >= 4500 || r_verts.len() >= 3000 {
                seabed_chunks.push(Mesh { vertices: std::mem::take(&mut r_verts), indices: std::mem::take(&mut r_indices), texture: None });
            }
        }
        if !r_indices.is_empty() {
            seabed_chunks.push(Mesh { vertices: r_verts, indices: r_indices, texture: None });
        }
        let (mut s_verts, mut s_indices) = (Vec::new(), Vec::new());
        for top_c in [vec3(12.0, -0.35, 62.0), vec3(2.0, -0.35, 68.0), vec3(22.0, -0.35, 68.0), vec3(-8.0, -0.35, 76.0), vec3(32.0, -0.35, 76.0), vec3(12.0, -0.35, 84.0)] {
            let bot_c = top_c + vec3(3.8, -18.5, 2.4);
            let segs = 14u16;
            let base = s_verts.len() as u16;
            let col = Color::new(0.28, 0.62, 0.76, 0.13);
            for s in 0..segs {
                let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
                let dir = vec3(a.cos(), 0.0, a.sin());
                s_verts.push(Vertex { position: top_c + dir * 2.4, uv: vec2(0.0, 0.0), color: col.into(), normal: vec4(dir.x, 0.0, dir.z, 0.0) });
                s_verts.push(Vertex { position: bot_c + dir * 5.2, uv: vec2(0.0, 1.0), color: col.into(), normal: vec4(dir.x, 0.0, dir.z, 0.0) });
            }
            for s in 0..segs {
                let sn = (s + 1) % segs;
                let (i0, i1, i2, i3) = (base + s * 2, base + s * 2 + 1, base + sn * 2, base + sn * 2 + 1);
                s_indices.extend_from_slice(&[i0, i1, i3, i0, i3, i2]);
            }
        }
        let shaft_mesh = Mesh { vertices: s_verts, indices: s_indices, texture: None };

        let school_centers = [
            (Species::BlueTang,  vec3( 16.0,   -6.5,   64.0)),
            (Species::Clownfish, vec3(-18.0,   -9.5,   54.0)),
            (Species::Angelfish, vec3( 36.0,  -14.5,   32.0)),
            (Species::Barracuda, vec3( -8.0,  -24.0,   78.0)),
            (Species::BlueTang,  vec3( 52.0,  -52.0,   72.0)),
            (Species::Angelfish, vec3(-64.0,  -68.0,   48.0)),
            (Species::Barracuda, vec3( 22.0,  -95.0,  105.0)),
            (Species::Clownfish, vec3(-88.0, -125.0,  -45.0)),
            (Species::BlueTang,  vec3( 96.0, -155.0,  -38.0)),
            (Species::Angelfish, vec3( 15.0, -185.0,  145.0)),
            (Species::Barracuda, vec3(-115.0, -210.0,   82.0)),
            (Species::BlueTang,  vec3(128.0, -240.0,   64.0)),
            (Species::Clownfish, vec3(-35.0, -265.0, -165.0)),
            (Species::Angelfish, vec3( 75.0, -280.0, -150.0)),
            (Species::Barracuda, vec3(-155.0, -288.0,  -90.0)),
            (Species::BlueTang,  vec3(150.0, -290.0,  110.0)),
            (Species::Angelfish, vec3(  0.0, -292.0,  185.0)),
            (Species::Barracuda, vec3(-175.0, -294.0,   25.0)),
        ];
        let mut boids = Vec::with_capacity(324);
        for &(sp, sc) in &school_centers {
            for fi in 0..18usize {
                let a = fi as f32 * 0.35 + sc.x * 0.1;
                let r = 1.5 + (fi % 4) as f32 * 0.9;
                let pos = sc + vec3(a.cos() * r, ((fi % 3) as f32 - 1.0) * 1.1, a.sin() * r);
                boids.push(BoidFish {
                    species: sp,
                    pos,
                    vel: vec3(-a.sin(), 0.0, a.cos()) * 2.4,
                    home: sc,
                    phase: fi as f32 * 0.85,
                    scale: if sp == Species::Barracuda { 0.48 } else { 0.28 },
                });
            }
        }

        let mut creatures = Vec::new();
        for m in 0..4usize {
            creatures.push(MarineCreature { species: Species::MantaRay, center: vec3(-28.0 + m as f32 * 22.0, -14.0 - m as f32 * 4.5, 58.0 + (m % 2) as f32 * 18.0), radius: 14.0, speed: 0.30, phase: m as f32 * 1.6, scale: 1.20, heading_offset: 0.0 });
        }
        for t in 0..3usize {
            creatures.push(MarineCreature { species: Species::SeaTurtle, center: vec3(-12.0 + t as f32 * 24.0, -9.0 - t as f32 * 3.5, 48.0 + t as f32 * 12.0), radius: 11.0, speed: 0.24, phase: t as f32 * 2.1, scale: 0.85, heading_offset: 0.0 });
        }
        for sh in 0..4usize {
            creatures.push(MarineCreature { species: Species::ReefShark, center: vec3(-32.0 + sh as f32 * 24.0, -22.0 - sh as f32 * 9.0, 68.0 + (sh % 2) as f32 * 20.0), radius: 18.0, speed: 0.45, phase: sh as f32 * 1.5, scale: 1.05, heading_offset: 0.0 });
        }
        for af in 0..3usize {
            creatures.push(MarineCreature { species: Species::Anglerfish, center: vec3(-36.0 + af as f32 * 38.0, -64.0 - af as f32 * 16.0, 82.0 + af as f32 * 16.0), radius: 12.0, speed: 0.20, phase: af as f32 * 2.4, scale: 0.78, heading_offset: 0.0 });
        }

        let mut jellies = Vec::with_capacity(22);
        for j in 0..22usize {
            let ang = j as f32 * 2.39996;
            let dist = 54.0 + (j % 7) as f32 * 8.5;
            let depth = -25.0 - (j as f32 / 21.0) * 68.0;
            let col = if j % 2 == 0 { Color::new(0.18, 0.92, 1.0, 0.82) } else { Color::new(0.76, 0.32, 1.0, 0.82) };
            jellies.push(JellyAgent { base_pos: vec3(-4.0 + ang.cos() * dist, depth, -4.0 + ang.sin() * dist), phase: j as f32 * 1.15, scale: 0.54 + (j % 3) as f32 * 0.14, color: col });
        }

        let ore_coords: [(f32, f32); 10] = [
            ( 15.0,  58.0),
            (  4.0,  64.0),
            ( 24.0,  62.0),
            (-12.0,  58.0),
            ( 32.0,  46.0),
            (-28.0,  42.0),
            ( 18.0,  76.0),
            ( -4.0,  78.0),
            ( 38.0,  22.0),
            (-36.0,  18.0),
        ];
        let mut ores: Vec<OreNode> = ore_coords.iter().map(|&(ox, oz)| {
            let oy = crate::world::terrain_height(ox, oz);
            OreNode { pos: vec3(ox, oy, oz), collected: false, is_rare: false }
        }).collect();

        // 8 Rare Abyssal Pressure-Crystal Ores (-38m to -95m deep along drop-off cliff & trench)
        let rare_coords: [(f32, f32); 8] = [
            ( 28.0,  96.0),
            (-24.0,  98.0),
            ( 52.0,  84.0),
            (-48.0,  86.0),
            ( 14.0, 118.0),
            (-16.0, 122.0),
            ( 66.0,  42.0),
            (-64.0,  38.0),
        ];
        for &(rx, rz) in &rare_coords {
            let ry = crate::world::terrain_height(rx, rz);
            ores.push(OreNode { pos: vec3(rx, ry, rz), collected: false, is_rare: true });
        }

        let floaters = vec![
            FloatingProp { anchor: vec2(8.5, 42.0), half_len: 0.55, half_wid: 0.55, is_buoy: true },
            FloatingProp { anchor: vec2(15.5, 42.0), half_len: 0.55, half_wid: 0.55, is_buoy: true },
            FloatingProp { anchor: vec2(4.0, 52.0), half_len: 1.55, half_wid: 0.26, is_buoy: false },
            FloatingProp { anchor: vec2(21.0, 48.0), half_len: 1.65, half_wid: 0.28, is_buoy: false },
        ];

        Self { ocean_mat, shaft_mat, surface_chunks, seabed_chunks, shaft_mesh, boids, creatures, jellies, vents, ores, floaters, wakes: Vec::new(), wake_timer: 0.0, time: 0.0 }
    }
    pub fn update(&mut self, dt: f32, player_pos: Vec3, player_speed: f32) {
        self.time += dt;
        let wy = wave_height(player_pos.x, player_pos.z, self.time);
        if (player_pos.y - wy).abs() < 1.35 && player_speed > 0.35 {
            self.wake_timer += dt;
            if self.wake_timer >= 0.22 {
                self.wake_timer = 0.0;
                self.wakes.push(WakeRing { pos: vec3(player_pos.x, wy + 0.035, player_pos.z), age: 0.0, max_age: 1.65 });
            }
        }
        for w in &mut self.wakes {
            w.age += dt;
            w.pos.y = wave_height(w.pos.x, w.pos.z, self.time) + 0.035;
        }
        self.wakes.retain(|w| w.age < w.max_age);

        let step_dt = dt.min(0.04);
        for (i, b) in self.boids.iter_mut().enumerate() {
            // Fast O(N) school orbit + harmonic swirl (zero O(N^2) slowdown!)
            let orbit_ang = self.time * 0.45 + b.phase;
            let r_off = 2.4 + (i % 5) as f32 * 0.85;
            let target = b.home + vec3(orbit_ang.cos() * r_off, (orbit_ang * 1.7).sin() * 1.2, orbit_ang.sin() * r_off);
            let mut steer = (target - b.pos) * 1.4;
            let from_p = b.pos - player_pos;
            let pd_sq = from_p.length_squared();
            if pd_sq < 42.0 && pd_sq > 0.01 {
                let pd = pd_sq.sqrt();
                steer += (from_p / pd) * ((6.5 - pd) * 4.5);
            }
            let max_spd = if b.species == Species::Barracuda { 4.6 } else { 3.1 };
            b.vel = (b.vel + steer * step_dt).clamp_length(1.0, max_spd);
            b.pos += b.vel * step_dt;
            if b.pos.y > -1.0 { b.pos.y = -1.0; b.vel.y = -b.vel.y.abs() * 0.5; }
        }
    }

    pub fn draw_seabed_and_life(&self, cam_pos: Vec3) {
        if cam_pos.y < 1.5 { for chunk in &self.seabed_chunks { draw_mesh(chunk); } }

        let (mut o_verts, mut o_indices) = (Vec::new(), Vec::new());
        let ore_rock = Color::new(0.12, 0.15, 0.19, 1.0);
        for ore in &self.ores {
            if ore.collected { continue; }
            let n_up = terrain_normal(ore.pos.x, ore.pos.z);
            let p = ore.pos - n_up * 0.15;
            push_taper_branch(&mut o_verts, &mut o_indices, p, p + n_up * 0.42, 0.56, 0.36, ore_rock);
        }
        if !o_indices.is_empty() {
            draw_mesh(&Mesh { vertices: o_verts, indices: o_indices, texture: None });
        }

        let (mut f_verts, mut f_indices) = (Vec::new(), Vec::new());

        for b in &self.boids {
            if b.pos.distance_squared(cam_pos) > 78.0 * 78.0 { continue; }
            let fwd = b.vel.normalize_or_zero();
            let fwd = if fwd.length_squared() < 0.01 { Vec3::X } else { fwd };
            let right = fwd.cross(Vec3::Y).normalize_or_zero();
            let s = b.scale;
            let wig = (self.time * 12.0 + b.phase).sin() * s * 0.55;
            let (body_col, fin_col, len_m, wid_m, hgt_m) = match b.species {
                Species::BlueTang  => (Color::new(0.12, 0.42, 0.88, 1.0), Color::new(0.95, 0.82, 0.14, 1.0), 1.3, 0.35, 0.55),
                Species::Clownfish => (Color::new(0.96, 0.42, 0.10, 1.0), Color::new(0.96, 0.96, 0.98, 1.0), 1.2, 0.36, 0.48),
                Species::Angelfish => (Color::new(0.92, 0.84, 0.24, 1.0), Color::new(0.14, 0.16, 0.22, 1.0), 1.1, 0.24, 0.82),
                _                  => (Color::new(0.62, 0.72, 0.78, 1.0), Color::new(0.32, 0.42, 0.52, 1.0), 2.4, 0.26, 0.30),
            };
            push_volumetric_fish(&mut f_verts, &mut f_indices, b.pos, fwd, right, s, len_m, wid_m, hgt_m, wig, 0.0, body_col, fin_col);
            if f_indices.len() >= 2500 { draw_mesh(&Mesh { vertices: std::mem::take(&mut f_verts), indices: std::mem::take(&mut f_indices), texture: None }); }
        }

        for c in &self.creatures {
            let a = self.time * c.speed + c.phase + c.heading_offset;
                        let mut pos = c.center + vec3(a.cos() * c.radius, (a * 1.4).sin() * 1.1, a.sin() * c.radius);
            let c_floor = crate::world::terrain_height(pos.x, pos.z) + 1.2;
            pos.y = pos.y.clamp(c_floor.min(-0.85), -0.8);
            let mut fwd = vec3(-a.sin(), 0.0, a.cos()).normalize();
            let to_p = cam_pos - pos;
            let pd = to_p.length();
            if c.species == Species::ReefShark && pd < 16.0 && pd > 1.0 {
                fwd = (fwd + (to_p / pd) * 0.55).normalize();
            } else if pd < 5.5 && pd > 0.1 && c.species != Species::Anglerfish {
                let flee = -to_p / pd;
                pos += flee * ((5.5 - pd) * 0.45);
                fwd = (fwd + flee * 1.4).normalize();
            }
            let right = fwd.cross(Vec3::Y).normalize_or_zero();
            let s = c.scale;
            let wig = (self.time * (if c.species == Species::MantaRay { 4.2 } else { 7.5 }) + c.phase * 3.0).sin() * s * 0.55;

            let (body_col, fin_col, len_m, wid_m, hgt_m) = match c.species {
                Species::MantaRay   => (Color::new(0.14, 0.18, 0.24, 1.0), Color::new(0.75, 0.82, 0.88, 1.0), 1.8, 2.30, 0.22),
                Species::SeaTurtle  => (Color::new(0.22, 0.34, 0.20, 1.0), Color::new(0.36, 0.44, 0.26, 1.0), 1.4, 1.25, 0.42),
                Species::ReefShark  => (Color::new(0.26, 0.31, 0.37, 1.0), Color::new(0.18, 0.22, 0.28, 1.0), 2.7, 0.48, 0.52),
                _                   => (Color::new(0.03, 0.03, 0.04, 1.0), Color::new(0.18, 0.98, 0.82, 1.0), 1.5, 0.72, 0.68),
            };
            let wing_y = if c.species == Species::MantaRay || c.species == Species::SeaTurtle { wig * 0.85 } else { 0.0 };
            push_volumetric_fish(&mut f_verts, &mut f_indices, pos, fwd, right, s, len_m, wid_m, hgt_m, wig, wing_y, body_col, fin_col);

            if c.species == Species::Anglerfish {
                let nose = pos + fwd * (s * len_m * 1.15);
                let sway_x = (self.time * 3.1 + c.phase).sin() * 0.14;
                let lure_p = nose + Vec3::Y * (s * 0.62) + fwd * (s * 0.42) + right * sway_x;
                push_taper_branch(&mut f_verts, &mut f_indices, nose + Vec3::Y * (s * 0.25), lure_p, 0.03, 0.015, body_col);
                push_taper_branch(&mut f_verts, &mut f_indices, lure_p - Vec3::Y * 0.09, lure_p + Vec3::Y * 0.09, 0.13, 0.13, fin_col);
            }
            if f_indices.len() >= 2500 { draw_mesh(&Mesh { vertices: std::mem::take(&mut f_verts), indices: std::mem::take(&mut f_indices), texture: None }); }
        }
        if !f_indices.is_empty() { draw_mesh(&Mesh { vertices: f_verts, indices: f_indices, texture: None }); }

        let (mut j_verts, mut j_indices) = (Vec::new(), Vec::new());
        for j in &self.jellies {
            let pulse = (self.time * 2.4 + j.phase).sin();
            let bell_r = j.scale * (1.0 - pulse * 0.24);
            let bell_h = j.scale * (0.78 + pulse * 0.20);
                        let mut pos = j.base_pos + vec3((self.time * 0.35 + j.phase).sin() * 0.85, (self.time * 0.55 + j.phase).cos() * 1.1 + pulse * 0.14, (self.time * 0.30 + j.phase).cos() * 0.85);
            let j_floor = crate::world::terrain_height(pos.x, pos.z) + 1.2;
            pos.y = pos.y.clamp(j_floor.min(-0.85), -0.8);
            let segs = 8u16;
            let base = j_verts.len() as u16;
            j_verts.push(Vertex { position: pos + Vec3::Y * bell_h, uv: Vec2::ZERO, color: WHITE.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
            for s in 0..segs {
                let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
                let dir = vec3(a.cos(), 0.0, a.sin());
                j_verts.push(Vertex { position: pos + dir * bell_r, uv: Vec2::ZERO, color: j.color.into(), normal: vec4(dir.x, 0.2, dir.z, 0.0) });
            }
            for s in 0..segs { j_indices.extend_from_slice(&[base, base + 1 + s, base + 1 + (s + 1) % segs]); }
            for t in 0..4 {
                let ta = t as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
                let t_top = pos + vec3(ta.cos() * bell_r * 0.5, 0.0, ta.sin() * bell_r * 0.5);
                let sway = vec3((self.time * 2.0 + j.phase + t as f32).sin() * 0.22, -j.scale * 2.4, (self.time * 1.8 + t as f32).cos() * 0.22);
                push_taper_branch(&mut j_verts, &mut j_indices, t_top, t_top + sway, 0.035, 0.008, j.color);
            }
            if j_indices.len() >= 2600 { draw_mesh(&Mesh { vertices: std::mem::take(&mut j_verts), indices: std::mem::take(&mut j_indices), texture: None }); }
        }
        if !j_indices.is_empty() { draw_mesh(&Mesh { vertices: j_verts, indices: j_indices, texture: None }); }

        let (mut b_verts, mut b_indices) = (Vec::new(), Vec::new());
        for v in &self.vents {
            for b_i in 0..4 {
                let prog = (self.time * 0.45 + v.phase + b_i as f32 * 0.25).fract();
                let bp = v.pos + vec3((prog * 6.0 + v.phase).sin() * 0.55, prog * 14.0, (prog * 5.0).cos() * 0.55);
                push_taper_branch(&mut b_verts, &mut b_indices, bp - Vec3::Y * 0.10, bp + Vec3::Y * 0.10, 0.12 * (1.0 - prog * 0.5), 0.12 * (1.0 - prog * 0.5), Color::new(0.45, 0.72, 0.82, 0.35 * (1.0 - prog)));
            }
        }


        for fl in &self.floaters {
            let (disp, norm) = gerstner_wave(fl.anchor.x, fl.anchor.y, self.time);
            let center = vec3(fl.anchor.x + disp.x * 0.65, disp.y, fl.anchor.y + disp.z * 0.65);
            let up = norm;
            let fwd = vec3(1.0, 0.0, 0.35).cross(up).normalize_or_zero();
            let right = up.cross(fwd).normalize_or_zero();
            let h = if fl.is_buoy { 0.85 } else { 0.18 };
            let col = if fl.is_buoy { Color::new(0.76, 0.22, 0.14, 1.0) } else { Color::new(0.28, 0.20, 0.14, 1.0) };
            let c_bot = center - up * (h * 0.35);
            let c_top = center + up * (h * 0.65);
            let pts_b = [c_bot - fwd * fl.half_len - right * fl.half_wid, c_bot + fwd * fl.half_len - right * fl.half_wid, c_bot + fwd * fl.half_len + right * fl.half_wid, c_bot - fwd * fl.half_len + right * fl.half_wid];
            let pts_t = [c_top - fwd * fl.half_len - right * fl.half_wid, c_top + fwd * fl.half_len - right * fl.half_wid, c_top + fwd * fl.half_len + right * fl.half_wid, c_top - fwd * fl.half_len + right * fl.half_wid];
            push_quad(&mut b_verts, &mut b_indices, pts_t, up, col);
            for s in 0..4 {
                let sn = (s + 1) % 4;
                push_quad(&mut b_verts, &mut b_indices, [pts_b[s], pts_b[sn], pts_t[sn], pts_t[s]], ((pts_b[s] + pts_b[sn]) * 0.5 - c_bot).normalize_or_zero(), col);
            }
        }
        if !b_indices.is_empty() { draw_mesh(&Mesh { vertices: b_verts, indices: b_indices, texture: None }); }
    }

    pub fn draw_surface_and_shafts(&self, cam_pos: Vec3, spot_pos: Vec3, spot_dir: Vec3, spot_on: bool, lightning: f32, fog_color: Vec3, fog_density: f32, sub_pos: Vec3, sub_yaw: f32, sub_active: bool) {
        gl_use_material(&self.ocean_mat);
        self.ocean_mat.set_uniform("u_cam_pos", cam_pos);
        self.ocean_mat.set_uniform("u_spot_pos", spot_pos);
        self.ocean_mat.set_uniform("u_spot_dir", spot_dir);
        self.ocean_mat.set_uniform("u_spot_on", if spot_on { 1.0_f32 } else { 0.0_f32 });
        self.ocean_mat.set_uniform("u_time", self.time);
        self.ocean_mat.set_uniform("u_lightning", lightning);
        self.ocean_mat.set_uniform("u_fog_color", fog_color);
        self.ocean_mat.set_uniform("u_fog_density", fog_density);
        self.ocean_mat.set_uniform("u_sub_pos", sub_pos);
        self.ocean_mat.set_uniform("u_sub_yaw", sub_yaw);
        self.ocean_mat.set_uniform("u_sub_active", if sub_active { 1.0_f32 } else { 0.0_f32 });
        for chunk in &self.surface_chunks { draw_mesh(chunk); }

        if cam_pos.y < -0.45 {
            let depth_vis = (1.0 - ((-cam_pos.y).max(0.0) / 22.0)).clamp(0.0, 1.0);
            if depth_vis > 0.01 {
                gl_use_material(&self.shaft_mat);
                self.shaft_mat.set_uniform("u_cam_pos", cam_pos);
                self.shaft_mat.set_uniform("u_depth_vis", depth_vis);
                draw_mesh(&self.shaft_mesh);
            }
        }
        gl_use_default_material();

        // Render faceted metallic-sheen mineral crystals on uncollected ore nodes with subtle depth fogging
        let (mut c_verts, mut c_indices) = (Vec::new(), Vec::new());
        for (oi, ore) in self.ores.iter().enumerate() {
            if ore.collected { continue; }
            let d_cam = cam_pos.distance(ore.pos);
            let fog_fade = (-d_cam * fog_density).exp().clamp(0.05, 1.0);
            let glint = 0.78 + 0.22 * (self.time * 2.6 + oi as f32 * 1.3).sin();
            let ore_cyan = Color::new(0.10 * glint * fog_fade, 0.62 * glint * fog_fade, 0.68 * glint * fog_fade, 1.0);
            let ore_amber = Color::new(0.68 * glint * fog_fade, 0.46 * glint * fog_fade, 0.12 * glint * fog_fade, 1.0);
            let n_up = terrain_normal(ore.pos.x, ore.pos.z);
            let t_ref = if n_up.x.abs() > 0.85 { Vec3::Z } else { Vec3::X };
            let t_x = n_up.cross(t_ref).normalize();
            let t_z = t_x.cross(n_up).normalize();
            let p = ore.pos + n_up * 0.12;
            for k in 0..4usize {
                let a = oi as f32 * 0.7 + k as f32 * 1.57;
                let dir = (t_x * a.cos() + t_z * a.sin()) * 0.36 + n_up * (0.58 + (k % 2) as f32 * 0.18);
                                let col = if ore.is_rare {
                    if k % 2 == 0 {
                        Color::new(0.86 * glint * fog_fade, 0.16 * glint * fog_fade, 0.96 * glint * fog_fade, 1.0)
                    } else {
                        Color::new(0.96 * glint * fog_fade, 0.14 * glint * fog_fade, 0.38 * glint * fog_fade, 1.0)
                    }
                } else if (oi + k) % 2 == 0 {
                    ore_cyan
                } else {
                    ore_amber
                };
                push_taper_branch(&mut c_verts, &mut c_indices, p, p + dir, 0.14, 0.03, col);
            }
        }
        if !c_indices.is_empty() {
            draw_mesh(&Mesh { vertices: c_verts, indices: c_indices, texture: None });
        }

        if !self.wakes.is_empty() {
            let (mut w_verts, mut w_indices) = (Vec::new(), Vec::new());
            for w in &self.wakes {
                let t = w.age / w.max_age;
                let r_in = 0.25 + t * 2.1;
                let r_out = r_in + 0.08;
                let col = Color::new(0.55, 0.72, 0.80, (1.0 - t) * 0.36);
                let segs = 16u16;
                let base = w_verts.len() as u16;
                for s in 0..segs {
                    let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
                    let d = vec3(a.cos(), 0.0, a.sin());
                    w_verts.push(Vertex { position: w.pos + d * r_in, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                    w_verts.push(Vertex { position: w.pos + d * r_out, uv: Vec2::ZERO, color: col.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) });
                }
                for s in 0..segs {
                    let sn = (s + 1) % segs;
                    let (i0, i1, i2, i3) = (base + s * 2, base + s * 2 + 1, base + sn * 2, base + sn * 2 + 1);
                    w_indices.extend_from_slice(&[i0, i2, i3, i0, i3, i1]);
                }
            }
            draw_mesh(&Mesh { vertices: w_verts, indices: w_indices, texture: None });
        }
    }
}


























