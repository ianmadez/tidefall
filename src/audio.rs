use macroquad::audio::{Sound, load_sound_from_bytes, play_sound, play_sound_once, set_sound_volume, PlaySoundParams};

fn build_wav_bytes(samples: &[i16], sr: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity((44 + data_bytes) as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sr.to_le_bytes());
    out.extend_from_slice(&(sr * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples { out.extend_from_slice(&s.to_le_bytes()); }
    out
}

fn hash_white(seed: u32) -> f32 {
    let x = seed.wrapping_mul(747796405_u32).wrapping_add(2891336453_u32);
    let w = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277803737_u32);
    (((w >> 22) ^ w) & 65535) as f32 / 32767.5 - 1.0
}

#[derive(Default)]
struct PinkGen {
    b0: f32, b1: f32, b2: f32, b3: f32, b4: f32, b5: f32, b6: f32,
}

impl PinkGen {
    fn next(&mut self, white: f32) -> f32 {
        self.b0 = 0.99886 * self.b0 + white * 0.0555179;
        self.b1 = 0.99332 * self.b1 + white * 0.0750759;
        self.b2 = 0.96900 * self.b2 + white * 0.1538520;
        self.b3 = 0.86650 * self.b3 + white * 0.3104856;
        self.b4 = 0.55000 * self.b4 + white * 0.5329522;
        self.b5 = -0.7616 * self.b5 - white * 0.0168980;
        let pink = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + white * 0.5362;
        self.b6 = white * 0.115926;
        pink * 0.18
    }
}

struct Biquad {
    b0: f32, b1: f32, b2: f32, a1: f32, a2: f32,
    z1: f32, z2: f32,
}

impl Biquad {
    fn bandpass(sr: f32, fc: f32, q: f32) -> Self {
        let mut s = Self { b0: 0.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 };
        s.set_bandpass(sr, fc, q);
        s
    }

    fn set_bandpass(&mut self, sr: f32, fc: f32, q: f32) {
        let w0 = std::f32::consts::TAU * (fc / sr).clamp(0.001, 0.45);
        let alpha = w0.sin() / (2.0 * q);
        let cos_w = w0.cos();
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.b1 = 0.0;
        self.b2 = -alpha / a0;
        self.a1 = (-2.0 * cos_w) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn lowpass(sr: f32, fc: f32, q: f32) -> Self {
        let mut s = Self { b0: 0.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 };
        s.set_lowpass(sr, fc, q);
        s
    }

    fn set_lowpass(&mut self, sr: f32, fc: f32, q: f32) {
        let w0 = std::f32::consts::TAU * (fc / sr).clamp(0.001, 0.45);
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 - cos_w) * 0.5) / a0;
        self.b1 = (1.0 - cos_w) / a0;
        self.b2 = ((1.0 - cos_w) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

pub struct StormAudio {
    dry_step_out: Sound,
    dry_step_in: Sound,
    puddle_step: Sound,
    wade_loop: Sound,
    ocean_splash: Sound,
    thunder_outdoor: Sound,
    thunder_indoor: Sound,
    heartbeat: Sound,
    panic_breath: Sound,
    abyssal_groan: Sound,
    hb_timer: f32,
    breath_timer: f32,
    groan_timer: f32,
    pending_thunder: Option<(f32, f32)>,
}

impl StormAudio {
    pub async fn new() -> Self {
        let sr_u32 = 44100u32;
        let sr = sr_u32 as f32;
        let tau = std::f32::consts::TAU;

        // 1. Multi-Layered Pink-Noise Footstep Splash ("Splish / Swoosh")
        let dur_step = 0.30_f32;
        let n_step = (sr * dur_step) as usize;
        let mut step_pcm = Vec::with_capacity(n_step);
        let mut pink_s = PinkGen::default();
        let mut bp1 = Biquad::bandpass(sr, 400.0, 2.2);
        let mut bp2 = Biquad::bandpass(sr, 520.0, 2.4);
        for i in 0..n_step {
            let t = i as f32 / sr;
            let pink = pink_s.next(hash_white(i as u32 + 19));
            let thud = if t < 0.045 {
                let u = t / 0.045;
                (tau * (150.0 - u * 70.0) * t).sin() * (u * std::f32::consts::PI).sin() * 0.42
            } else { 0.0 };
            let b1 = if t < 0.22 {
                let u = t / 0.22;
                bp1.set_bandpass(sr, 400.0 + u * 1800.0, 2.1);
                let mod_irr = 0.72 + 0.28 * (t * 67.0).sin() * (t * 113.0).cos();
                bp1.process(pink) * (t * 65.0).min(1.0) * (-t * 13.0).exp() * mod_irr * 2.4
            } else { 0.0 };
            let b2 = if t >= 0.055 {
                let t2 = t - 0.055;
                let u2 = (t2 / 0.245).clamp(0.0, 1.0);
                bp2.set_bandpass(sr, 480.0 + u2 * 1650.0, 2.3);
                let mod_irr = 0.70 + 0.30 * (t2 * 83.0).cos();
                bp2.process(pink) * (t2 * 55.0).min(1.0) * (-t2 * 11.5).exp() * mod_irr * 2.1
            } else { 0.0 };
            step_pcm.push((((thud + b1 + b2) * 0.85).tanh() * 19000.0) as i16);
        }

        // 2. Continuous Pink-Noise Wading ("Sweesh", 600 - 1800 Hz)
        let dur_wade = 1.6_f32;
        let n_wade = (sr * dur_wade) as usize;
        let mut wade_pcm = Vec::with_capacity(n_wade);
        let mut pink_w = PinkGen::default();
        let mut wbp = Biquad::bandpass(sr, 950.0, 1.8);
        for i in 0..n_wade {
            let t = i as f32 / sr;
            let pink = pink_w.next(hash_white(i as u32 + 5003));
            let sweep = 0.5 + 0.5 * (tau * t * 2.0 / dur_wade).sin();
            wbp.set_bandpass(sr, 650.0 + sweep * 950.0, 1.8);
            wade_pcm.push(((wbp.process(pink) * (1.2 + 0.6 * sweep)).tanh() * 15000.0) as i16);
        }

        // 3. Ocean Splash
        let dur_spl = 0.85_f32;
        let n_spl = (sr * dur_spl) as usize;
        let mut spl_pcm = Vec::with_capacity(n_spl);
        let mut pink_o = PinkGen::default();
        let mut sbp = Biquad::bandpass(sr, 550.0, 1.6);
        for i in 0..n_spl {
            let t = i as f32 / sr;
            let u = (t / dur_spl).clamp(0.0, 1.0);
            let pink = pink_o.next(hash_white(i as u32 + 22007));
            sbp.set_bandpass(sr, 380.0 + (u * std::f32::consts::PI).sin() * 1400.0, 1.6);
            let env = (t * 48.0).min(1.0) * (-t * 5.2).exp();
            let thump = (tau * (92.0 - t * 40.0) * t).sin() * (-t * 8.5).exp() * 0.52;
            spl_pcm.push((((sbp.process(pink) * env * 2.6 + thump) * 0.85).tanh() * 22000.0) as i16);
        }

        // 4. Deep Brownian Thunder
        let dur_th = 5.4_f32;
        let n_th = (sr * dur_th) as usize;
        let mut th_out_pcm = Vec::with_capacity(n_th);
        let mut th_in_pcm = Vec::with_capacity(n_th);
        let mut tlp1 = Biquad::lowpass(sr, 480.0, 0.707);
        let mut tlp2 = Biquad::lowpass(sr, 480.0, 0.707);
        let mut ilp1 = Biquad::lowpass(sr, 160.0, 0.707);
        let mut ilp2 = Biquad::lowpass(sr, 160.0, 0.707);
        let mut last = 0.0_f32;
        for i in 0..n_th {
            let t = i as f32 / sr;
            let u = (t / dur_th).clamp(0.0, 1.0);
            let white = hash_white(i as u32 + 99001);
            last = (last + 0.03 * white) / 1.03;
            let fc = 55.0 + 425.0 * (-u * 4.2).exp();
            tlp1.set_lowpass(sr, fc, 0.707);
            tlp2.set_lowpass(sr, fc, 0.707);
            let filtered = tlp2.process(tlp1.process(last * 4.5));
            let p0 = (t * 45.0).min(1.0) * (-t * 4.4).exp() * 1.00;
            let p1 = (-(t - 0.95).powi(2) / 0.20).exp() * 0.72;
            let p2 = (-(t - 2.35).powi(2) / 0.58).exp() * 0.50;
            let tail = (-t * 0.62).exp() * 0.26;
            let sig_out = filtered * (p0 + p1 + p2 + tail);
            let sig_in = ilp2.process(ilp1.process(sig_out)) * 1.45;
            th_out_pcm.push(((sig_out * 0.95).tanh() * 25000.0) as i16);
            th_in_pcm.push(((sig_in * 0.95).tanh() * 25000.0) as i16);
        }

                // 0. Weighty Boot-Heel Dry Footsteps (65ms 95->42 Hz sub-bass heel impact + 50ms 280-650 Hz grit/wood scuff)
        let n_dry = (sr * 0.12) as usize;
        let mut dry_out_pcm = Vec::with_capacity(n_dry);
        let mut dry_in_pcm = Vec::with_capacity(n_dry);
        let mut dlp = Biquad::lowpass(sr, 520.0, 0.85);
        let mut ilp = Biquad::lowpass(sr, 420.0, 1.4);
        for i in 0..n_dry {
            let t = i as f32 / sr;
            let heel = if t < 0.065 {
                let u = t / 0.065;
                let f = 95.0 - u * 53.0;
                (tau * f * t).sin() * (u * std::f32::consts::PI).sin() * 0.65
            } else { 0.0 };
            let scuff = if t < 0.055 {
                let w = hash_white(i as u32 + 311);
                dlp.process(w) * (t * 90.0).min(1.0) * (-t * 48.0).exp() * 0.55
            } else { 0.0 };
            let wood_res = if t < 0.085 {
                (tau * 138.0 * t).sin() * (-t * 36.0).exp() * 0.34
            } else { 0.0 };
            let s_out = ((heel + scuff) * 0.90).tanh();
            let s_in = ((heel * 1.1 + ilp.process(scuff) + wood_res) * 0.95).tanh();
            dry_out_pcm.push((s_out * 18000.0) as i16);
            dry_in_pcm.push((s_in * 19000.0) as i16);
        }
        let dry_step_out = load_sound_from_bytes(&build_wav_bytes(&dry_out_pcm, sr_u32)).await.expect("dry_out wav");
        let dry_step_in = load_sound_from_bytes(&build_wav_bytes(&dry_in_pcm, sr_u32)).await.expect("dry_in wav");
        let puddle_step = load_sound_from_bytes(&build_wav_bytes(&step_pcm, sr_u32)).await.expect("step wav");
        let wade_loop = load_sound_from_bytes(&build_wav_bytes(&wade_pcm, sr_u32)).await.expect("wade wav");
        let ocean_splash = load_sound_from_bytes(&build_wav_bytes(&spl_pcm, sr_u32)).await.expect("splash wav");
        let thunder_outdoor = load_sound_from_bytes(&build_wav_bytes(&th_out_pcm, sr_u32)).await.expect("th_out wav");
        let thunder_indoor = load_sound_from_bytes(&build_wav_bytes(&th_in_pcm, sr_u32)).await.expect("th_in wav");

        // 8. Procedural Horror Audio: Lub-Dub Heartbeat, Helmet Breath & Abyssal Groan
        let mut hb_pcm = Vec::with_capacity((sr * 0.42) as usize);
        for i in 0..hb_pcm.capacity() {
            let t = i as f32 / sr;
            let lub = if t < 0.11 {
                let u = t / 0.11;
                (tau * (58.0 - u * 22.0) * t).sin() * (u * std::f32::consts::PI).sin()
            } else { 0.0 };
            let dub = if t >= 0.16 && t < 0.28 {
                let u = (t - 0.16) / 0.12;
                (tau * (48.0 - u * 18.0) * t).sin() * (u * std::f32::consts::PI).sin() * 0.85
            } else { 0.0 };
            hb_pcm.push(((lub + dub).tanh() * 24000.0) as i16);
        }
        let mut br_pcm = Vec::with_capacity((sr * 0.95) as usize);
        let mut bp_br = Biquad::bandpass(sr, 520.0, 2.2);
        
        for i in 0..br_pcm.capacity() {
            let t = i as f32 / sr;
            let env = (t / 0.95 * std::f32::consts::PI).sin().powf(1.4);
            let s = bp_br.process(hash_white(i as u32 + 733)) * env * 1.6;
            br_pcm.push((s.tanh() * 16000.0) as i16);
        }
        let mut gr_pcm = Vec::with_capacity((sr * 2.6) as usize);
        for i in 0..gr_pcm.capacity() {
            let t = i as f32 / sr;
            let env = (t / 2.6 * std::f32::consts::PI).sin();
            let f1 = 34.0 + (t * 2.1).sin() * 6.5 - t * 3.2;
            let f2 = 69.0 + (t * 3.4).cos() * 9.0;
            let w = (tau * f1 * t).sin() * 0.65 + (tau * f2 * t).sin() * 0.35;
            gr_pcm.push(((w * env).tanh() * 21000.0) as i16);
        }
        let heartbeat = load_sound_from_bytes(&build_wav_bytes(&hb_pcm, sr_u32)).await.expect("hb");
        let panic_breath = load_sound_from_bytes(&build_wav_bytes(&br_pcm, sr_u32)).await.expect("br");
        let abyssal_groan = load_sound_from_bytes(&build_wav_bytes(&gr_pcm, sr_u32)).await.expect("gr");

        play_sound(&wade_loop, PlaySoundParams { looped: true, volume: 0.0 });
        Self {
            dry_step_out, dry_step_in, puddle_step, wade_loop, ocean_splash,
            thunder_outdoor, thunder_indoor, heartbeat, panic_breath, abyssal_groan,
            hb_timer: 0.4, breath_timer: 1.2, groan_timer: 6.0, pending_thunder: None,
        }
    }

    pub fn update_horror(&mut self, dt: f32, panic: f32, depth_m: f32) {
        if panic > 0.12 {
            self.hb_timer -= dt;
            if self.hb_timer <= 0.0 {
                set_sound_volume(&self.heartbeat, (panic * 0.78).clamp(0.08, 0.78));
                play_sound_once(&self.heartbeat);
                self.hb_timer = (0.88 - panic * 0.48).clamp(0.36, 0.90);
            }
            self.breath_timer -= dt;
            if self.breath_timer <= 0.0 {
                set_sound_volume(&self.panic_breath, (panic * 0.48).clamp(0.05, 0.48));
                play_sound_once(&self.panic_breath);
                self.breath_timer = (2.1 - panic * 0.95).clamp(1.05, 2.2);
            }
        }
        if depth_m > 55.0 {
            self.groan_timer -= dt;
            if self.groan_timer <= 0.0 {
                let d_fac = ((depth_m - 55.0) / 180.0).clamp(0.25, 0.90);
                set_sound_volume(&self.abyssal_groan, d_fac * 0.65);
                play_sound_once(&self.abyssal_groan);
                self.groan_timer = 11.0 + ((depth_m * 17.3).sin().abs()) * 9.0;
            }
        }
    }

    pub fn trigger_footstep(&self, speed_ratio: f32, is_indoors: bool) {
        let snd = if is_indoors { &self.dry_step_in } else { &self.dry_step_out };
        set_sound_volume(snd, (0.14 + speed_ratio * 0.24).clamp(0.12, 0.38));
        play_sound_once(snd);
    }

    pub fn trigger_puddle_step(&self, volume: f32) {
        set_sound_volume(&self.puddle_step, (volume * 0.45).clamp(0.06, 0.35));
        play_sound_once(&self.puddle_step);
    }

    pub fn trigger_ocean_splash(&self) {
        set_sound_volume(&self.ocean_splash, 0.55);
        play_sound_once(&self.ocean_splash);
    }

    pub fn schedule_thunder(&mut self, distance_m: f32) {
        let delay = (distance_m / 343.0).clamp(0.08, 3.2);
        let vol = (1.0 - distance_m / 240.0).clamp(0.30, 0.95);
        self.pending_thunder = Some((delay, vol));
    }

    pub fn update(&mut self, dt: f32, wading_intensity: f32, cam_indoors: bool) {
        set_sound_volume(&self.wade_loop, (wading_intensity * 0.34).clamp(0.0, 0.34));
        if let Some((ref mut timer, vol)) = self.pending_thunder {
            *timer -= dt;
            if *timer <= 0.0 {
                let snd = if cam_indoors { &self.thunder_indoor } else { &self.thunder_outdoor };
                set_sound_volume(snd, if cam_indoors { vol * 0.65 } else { vol });
                play_sound_once(snd);
                self.pending_thunder = None;
            }
        }
    }
}



