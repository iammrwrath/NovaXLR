use rustfft::{Fft, FftPlanner, num_complex::Complex};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

#[inline]
fn sanitize_sample(x: f32) -> f32 {
    if !x.is_finite() || x.abs() < 1e-20 {
        0.0
    } else {
        x.clamp(-16.0, 16.0)
    }
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Parameters for the dual-tap crossfaded delay-line pitch shifter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PitchShifterParams {
    pub enabled: bool,
    pub semitones: f32,
    pub mix: f32,
}

impl Default for PitchShifterParams {
    fn default() -> Self {
        Self {
            enabled: false,
            semitones: 0.0,
            mix: 1.0,
        }
    }
}

/// WSOLA (Waveform Similarity Overlap-Add) pitch shifter with Catmull-Rom cubic interpolation
/// (zero runtime allocations). Aligns incoming grain phase via cross-correlation to eliminate
/// metallic comb-filtering and warble on vocals.
pub struct PitchShifter {
    buffer: Vec<f32>,
    write_idx: usize,
    phase: f32,
    offset_a: f32,
    offset_b: f32,
    sample_rate: f32,
}

impl PitchShifter {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        // ~110ms buffer to accommodate 45ms grains + ±6ms WSOLA alignment search
        let len = ((sr * 0.11).ceil() as usize).max(512);
        Self {
            buffer: vec![0.0; len],
            write_idx: 0,
            phase: 0.0,
            offset_a: 0.0,
            offset_b: 0.0,
            sample_rate: sr,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_idx = 0;
        self.phase = 0.0;
        self.offset_a = 0.0;
        self.offset_b = 0.0;
    }

    #[inline]
    fn sample_at(&self, delay_samples: usize) -> f32 {
        let len = self.buffer.len();
        let d = delay_samples.min(len - 1);
        let idx = (self.write_idx + len - d) % len;
        self.buffer[idx]
    }

    /// 4-point Catmull-Rom cubic interpolation for clean high-frequency pitch shifting.
    fn read_cubic(&self, delay_samples: f32) -> f32 {
        let len = self.buffer.len();
        let clamped_delay = delay_samples.clamp(2.0, (len - 3) as f32);
        let read_pos = (self.write_idx as f32) - clamped_delay;
        let wrapped = if read_pos < 0.0 {
            read_pos + len as f32
        } else {
            read_pos
        };
        let i1 = (wrapped.floor() as usize) % len;
        let i0 = (i1 + len - 1) % len;
        let i2 = (i1 + 1) % len;
        let i3 = (i1 + 2) % len;
        let t = wrapped - wrapped.floor();

        let y0 = self.buffer[i0];
        let y1 = self.buffer[i1];
        let y2 = self.buffer[i2];
        let y3 = self.buffer[i3];

        let c0 = y1;
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        sanitize_sample(((c3 * t + c2) * t + c1) * t + c0)
    }

    /// Finds the small lag offset (±search_range) that best phase-aligns a new grain at
    /// `base_delay` with the currently audible grain at `ref_delay`.
    fn find_wsola_offset(&self, base_delay: f32, ref_delay: f32) -> f32 {
        let max_lag = ((self.sample_rate * 0.0055) as isize).clamp(8, 264);
        let step = (max_lag / 24).max(1);
        let corr_len: usize = 32;
        let len = self.buffer.len() as isize;
        let base = base_delay as isize;
        let ref_d = (ref_delay as isize).max(0) as usize;

        let mut best_lag: isize = 0;
        let mut best_score = f32::NEG_INFINITY;

        let mut lag = -max_lag;
        while lag <= max_lag {
            let cand = base + lag;
            if cand >= (corr_len as isize + 2) && cand < (len - 3) {
                let mut dot = 0.0_f32;
                let mut energy = 1e-6_f32;
                for k in (0..corr_len).step_by(2) {
                    let s_ref = self.sample_at(ref_d.saturating_add(k));
                    let s_cand = self.sample_at((cand as usize).saturating_add(k));
                    dot += s_ref * s_cand;
                    energy += s_cand * s_cand;
                }
                let score = dot / energy.sqrt();
                if score > best_score {
                    best_score = score;
                    best_lag = lag;
                }
            }
            lag += step;
        }

        best_lag as f32
    }

    pub fn process(&mut self, input: f32, params: &PitchShifterParams) -> f32 {
        let len = self.buffer.len();
        self.buffer[self.write_idx] = input;

        if !params.enabled || params.mix <= 0.0 {
            self.write_idx = (self.write_idx + 1) % len;
            return input;
        }

        let semitones = params.semitones.clamp(-12.0, 12.0);
        let ratio = 2.0_f32.powf(semitones / 12.0);
        let window_samples = (self.sample_rate * 0.042).clamp(128.0, (len - 560).max(128) as f32);
        let phase_inc = (1.0 - ratio) / window_samples;

        let prev_phase = self.phase;
        let prev_phase_b = (prev_phase + 0.5).rem_euclid(1.0);

        self.phase = (self.phase + phase_inc).rem_euclid(1.0);
        let phase_b = (self.phase + 0.5).rem_euclid(1.0);

        let base_margin = (self.sample_rate * 0.006).clamp(16.0, 300.0);

        // Re-align grain A when its Hann window crosses zero (phase wraps)
        if (prev_phase - self.phase).abs() > 0.5 {
            let base_a = base_margin + self.phase * window_samples;
            let ref_b = base_margin + phase_b * window_samples + self.offset_b;
            self.offset_a = self.find_wsola_offset(base_a, ref_b);
        }
        // Re-align grain B when its Hann window crosses zero
        if (prev_phase_b - phase_b).abs() > 0.5 {
            let base_b = base_margin + phase_b * window_samples;
            let ref_a = base_margin + self.phase * window_samples + self.offset_a;
            self.offset_b = self.find_wsola_offset(base_b, ref_a);
        }

        let delay_a = base_margin + self.phase * window_samples + self.offset_a;
        let delay_b = base_margin + phase_b * window_samples + self.offset_b;

        let win_a = 0.5 - 0.5 * (TAU * self.phase).cos();
        let win_b = 0.5 - 0.5 * (TAU * phase_b).cos();

        // Scale RMS compensation smoothly from 1.0 at 0 st to 1.22 when shifting (click-free AutoTune)
        let rms_comp = 1.0 + 0.22 * semitones.abs().min(1.0);
        let wet =
            (self.read_cubic(delay_a) * win_a + self.read_cubic(delay_b) * win_b) * rms_comp;
        self.write_idx = (self.write_idx + 1) % len;

        let mix = params.mix.clamp(0.0, 1.0);
        lerp(input, wet, mix)
    }
}

/// Carrier waveform for the ring modulator.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RingWaveform {
    #[default]
    Sine,
    Square,
}

/// Parameters for the ring modulator.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RingModParams {
    pub enabled: bool,
    pub freq_hz: f32,
    pub waveform: RingWaveform,
    pub mix: f32,
}

impl Default for RingModParams {
    fn default() -> Self {
        Self {
            enabled: false,
            freq_hz: 80.0,
            waveform: RingWaveform::Sine,
            mix: 0.5,
        }
    }
}

/// Sine/square carrier ring modulator for robotic and alien textures.
pub struct RingModulator {
    phase: f32,
    sample_rate: f32,
}

impl RingModulator {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            phase: 0.0,
            sample_rate: sample_rate.max(8000.0),
        }
    }

    pub fn reset(&mut self) {
        self.phase = 0.0;
    }

    pub fn process(&mut self, input: f32, params: &RingModParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }
        let freq = params.freq_hz.clamp(20.0, 1000.0);
        self.phase = (self.phase + freq / self.sample_rate).rem_euclid(1.0);

        let carrier = match params.waveform {
            // Multiply sine by sqrt(2) so ring modulation preserves RMS loudness.
            RingWaveform::Sine => (TAU * self.phase).sin() * std::f32::consts::SQRT_2,
            RingWaveform::Square => {
                if self.phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
        };

        let wet = input * carrier;
        lerp(input, wet, params.mix.clamp(0.0, 1.0))
    }
}

/// Second-order biquad IIR filter (Direct Form II Transposed).
#[derive(Debug, Clone, Copy)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn new() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn reset(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    fn set_lowpass(&mut self, sample_rate: f32, freq_hz: f32, q: f32) {
        let nyquist = sample_rate * 0.49;
        let f = freq_hz.clamp(20.0, nyquist.max(20.0));
        let q = q.clamp(0.1, 20.0);
        let w0 = TAU * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = (1.0 + alpha).max(1e-6);

        self.b0 = ((1.0 - cos_w0) * 0.5) / a0;
        self.b1 = (1.0 - cos_w0) / a0;
        self.b2 = ((1.0 - cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_highpass(&mut self, sample_rate: f32, freq_hz: f32, q: f32) {
        let nyquist = sample_rate * 0.49;
        let f = freq_hz.clamp(20.0, nyquist.max(20.0));
        let q = q.clamp(0.1, 20.0);
        let w0 = TAU * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = (1.0 + alpha).max(1e-6);

        self.b0 = ((1.0 + cos_w0) * 0.5) / a0;
        self.b1 = (-(1.0 + cos_w0)) / a0;
        self.b2 = ((1.0 + cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_bandpass(&mut self, sample_rate: f32, freq_hz: f32, q: f32) {
        let nyquist = sample_rate * 0.49;
        let f = freq_hz.clamp(20.0, nyquist.max(20.0));
        let q = q.clamp(0.1, 20.0);
        let w0 = TAU * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = (1.0 + alpha).max(1e-6);

        self.b0 = alpha / a0;
        self.b1 = 0.0;
        self.b2 = -alpha / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_low_shelf(&mut self, sample_rate: f32, freq_hz: f32, gain_db: f32) {
        let nyquist = sample_rate * 0.49;
        let f = freq_hz.clamp(20.0, nyquist.max(20.0));
        let a = 10.0_f32.powf(gain_db.clamp(-18.0, 18.0) / 40.0);
        let w0 = TAU * f / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha).max(1e-6);

        self.b0 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    fn set_high_shelf(&mut self, sample_rate: f32, freq_hz: f32, gain_db: f32) {
        let nyquist = sample_rate * 0.49;
        let f = freq_hz.clamp(20.0, nyquist.max(20.0));
        let a = 10.0_f32.powf(gain_db.clamp(-18.0, 18.0) / 40.0);
        let w0 = TAU * f / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha).max(1e-6);

        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    fn set_peaking(&mut self, sample_rate: f32, freq_hz: f32, q: f32, gain_db: f32) {
        let nyquist = sample_rate * 0.49;
        let f = freq_hz.clamp(20.0, nyquist.max(20.0));
        let q = q.clamp(0.2, 12.0);
        let a = 10.0_f32.powf(gain_db.clamp(-18.0, 18.0) / 40.0);
        let w0 = TAU * f / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = (1.0 + alpha / a).max(1e-6);

        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let out = self.b0 * input + self.z1;
        self.z1 = sanitize_sample(self.b1 * input - self.a1 * out + self.z2);
        self.z2 = sanitize_sample(self.b2 * input - self.a2 * out);
        sanitize_sample(out)
    }
}

/// Parameters for the 16-band channel vocoder.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VocoderParams {
    pub enabled: bool,
    pub carrier_hz: f32,
    pub mix: f32,
}

impl Default for VocoderParams {
    fn default() -> Self {
        Self {
            enabled: false,
            carrier_hz: 120.0,
            mix: 0.85,
        }
    }
}

const VOCODER_BANDS: usize = 16;
const VOCODER_FREQS: [f32; VOCODER_BANDS] = [
    120.0, 175.0, 240.0, 320.0, 420.0, 550.0, 720.0, 940.0, 1220.0, 1580.0, 2050.0, 2650.0,
    3400.0, 4350.0, 5500.0, 6800.0,
];

/// 16-band bandpass filterbank envelope follower modulating an internal sawtooth+sub carrier.
pub struct Vocoder {
    mod_filters: [Biquad; VOCODER_BANDS],
    car_filters: [Biquad; VOCODER_BANDS],
    envelopes: [f32; VOCODER_BANDS],
    carrier_phase: f32,
    sub_phase: f32,
    sample_rate: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl Vocoder {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut mod_filters = [Biquad::new(); VOCODER_BANDS];
        let mut car_filters = [Biquad::new(); VOCODER_BANDS];

        for i in 0..VOCODER_BANDS {
            let f = VOCODER_FREQS[i];
            mod_filters[i].set_bandpass(sr, f, 4.2);
            car_filters[i].set_bandpass(sr, f, 4.2);
        }

        Self {
            mod_filters,
            car_filters,
            envelopes: [0.0; VOCODER_BANDS],
            carrier_phase: 0.0,
            sub_phase: 0.0,
            sample_rate: sr,
            attack_coeff: (-1.0 / (0.004 * sr)).exp(),
            release_coeff: (-1.0 / (0.035 * sr)).exp(),
        }
    }

    pub fn reset(&mut self) {
        for f in &mut self.mod_filters {
            f.reset();
        }
        for f in &mut self.car_filters {
            f.reset();
        }
        self.envelopes.fill(0.0);
        self.carrier_phase = 0.0;
        self.sub_phase = 0.0;
    }

    pub fn process(&mut self, input: f32, params: &VocoderParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }

        let carrier_hz = params.carrier_hz.clamp(60.0, 400.0);
        self.carrier_phase = (self.carrier_phase + carrier_hz / self.sample_rate).rem_euclid(1.0);
        self.sub_phase = (self.sub_phase + (carrier_hz * 0.5) / self.sample_rate).rem_euclid(1.0);
        // Bipolar sawtooth + subtle sub-octave warmth for fuller speech intelligibility
        let saw = 2.0 * self.carrier_phase - 1.0;
        let sub = if self.sub_phase < 0.5 { 0.25 } else { -0.25 };
        let carrier = saw + sub;

        let mut wet = 0.0;
        for i in 0..VOCODER_BANDS {
            let mod_band = self.mod_filters[i].process(input).abs();
            let env = self.envelopes[i];
            let coeff = if mod_band > env {
                self.attack_coeff
            } else {
                self.release_coeff
            };
            self.envelopes[i] = sanitize_sample(coeff * env + (1.0 - coeff) * mod_band);

            let car_band = self.car_filters[i].process(carrier);
            wet += car_band * (self.envelopes[i] * 10.5);
        }

        lerp(input, wet, params.mix.clamp(0.0, 1.0))
    }
}

/// Distortion clipping style.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DistortionMode {
    #[default]
    SoftClip,
    HardClip,
    Fuzz,
}

/// Parameters for the distortion processor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DistortionParams {
    pub enabled: bool,
    pub drive: f32,
    pub mode: DistortionMode,
    pub tone_hz: f32,
    pub mix: f32,
}

impl Default for DistortionParams {
    fn default() -> Self {
        Self {
            enabled: false,
            drive: 4.0,
            mode: DistortionMode::SoftClip,
            tone_hz: 4500.0,
            mix: 0.6,
        }
    }
}

/// Drive + soft/hard/fuzz saturation with post-saturation tone lowpass.
pub struct Distortion {
    tone_filter: Biquad,
    sample_rate: f32,
    cached_tone_hz: f32,
}

impl Distortion {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut tone_filter = Biquad::new();
        tone_filter.set_lowpass(sr, 4500.0, 0.707);
        Self {
            tone_filter,
            sample_rate: sr,
            cached_tone_hz: 4500.0,
        }
    }

    pub fn reset(&mut self) {
        self.tone_filter.reset();
    }

    pub fn process(&mut self, input: f32, params: &DistortionParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }

        let tone_hz = params
            .tone_hz
            .clamp(400.0, (self.sample_rate * 0.45).max(400.0));
        if (tone_hz - self.cached_tone_hz).abs() > 1.0 {
            self.tone_filter
                .set_lowpass(self.sample_rate, tone_hz, 0.707);
            self.cached_tone_hz = tone_hz;
        }

        let drive = params.drive.clamp(1.0, 30.0);
        let x = input * drive;
        let shaped = match params.mode {
            DistortionMode::SoftClip => x.tanh(),
            DistortionMode::HardClip => x.clamp(-0.8, 0.8) / 0.8,
            DistortionMode::Fuzz => {
                // Asymmetric rectifying fuzz
                let asym = if x >= 0.0 { x * 1.25 } else { x * 0.75 };
                (asym / (1.0 + asym.abs())).clamp(-1.0, 1.0)
            }
        };

        let filtered = self.tone_filter.process(shaped);
        lerp(input, filtered, params.mix.clamp(0.0, 1.0))
    }
}

/// Parameters for the bitcrusher processor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BitcrusherParams {
    pub enabled: bool,
    pub bits: f32,
    pub downsample: u32,
    pub mix: f32,
}

impl Default for BitcrusherParams {
    fn default() -> Self {
        Self {
            enabled: false,
            bits: 8.0,
            downsample: 4,
            mix: 1.0,
        }
    }
}

/// Bit-depth quantization + sample-rate decimation for retro 8-bit/lo-fi voices.
pub struct Bitcrusher {
    held_sample: f32,
    counter: u32,
}

impl Default for Bitcrusher {
    fn default() -> Self {
        Self::new()
    }
}

impl Bitcrusher {
    pub fn new() -> Self {
        Self {
            held_sample: 0.0,
            counter: 0,
        }
    }

    pub fn reset(&mut self) {
        self.held_sample = 0.0;
        self.counter = 0;
    }

    pub fn process(&mut self, input: f32, params: &BitcrusherParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }

        let downsample = params.downsample.clamp(1, 32);
        if self.counter == 0 {
            let bits = params.bits.clamp(1.0, 16.0);
            let levels = 2.0_f32.powf(bits - 1.0);
            // Square-root companding prevents normal conversational mic levels from
            // falling into the zero-quantization deadzone at low bit depths (e.g. 5-bit).
            let clamped = input.clamp(-1.0, 1.0);
            let companded = clamped.signum() * clamped.abs().sqrt();
            let quantized = (companded * levels).round() / levels;
            self.held_sample = quantized.signum() * quantized * quantized;
        }
        self.counter = (self.counter + 1) % downsample;

        lerp(input, self.held_sample, params.mix.clamp(0.0, 1.0))
    }
}

/// Parameters for the device bandpass/HPF/LPF filter.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeviceFilterParams {
    pub enabled: bool,
    pub low_cut_hz: f32,
    pub high_cut_hz: f32,
    pub q: f32,
}

impl Default for DeviceFilterParams {
    fn default() -> Self {
        Self {
            enabled: false,
            low_cut_hz: 300.0,
            high_cut_hz: 3200.0,
            q: 0.9,
        }
    }
}

/// Cascaded highpass + lowpass biquad filter for Telephone, Walkie-Talkie, Megaphone, Radio.
pub struct DeviceFilter {
    hp: Biquad,
    lp: Biquad,
    sample_rate: f32,
    cached_low: f32,
    cached_high: f32,
    cached_q: f32,
}

impl DeviceFilter {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut hp = Biquad::new();
        let mut lp = Biquad::new();
        hp.set_highpass(sr, 300.0, 0.9);
        lp.set_lowpass(sr, 3200.0, 0.9);
        Self {
            hp,
            lp,
            sample_rate: sr,
            cached_low: 300.0,
            cached_high: 3200.0,
            cached_q: 0.9,
        }
    }

    pub fn reset(&mut self) {
        self.hp.reset();
        self.lp.reset();
    }

    pub fn process(&mut self, input: f32, params: &DeviceFilterParams) -> f32 {
        if !params.enabled {
            return input;
        }

        let nyquist = self.sample_rate * 0.45;
        let low = params.low_cut_hz.clamp(20.0, nyquist.max(20.0));
        let high = params
            .high_cut_hz
            .clamp(low + 50.0, nyquist.max(low + 50.0));
        let q = params.q.clamp(0.3, 8.0);

        if (low - self.cached_low).abs() > 0.5
            || (high - self.cached_high).abs() > 0.5
            || (q - self.cached_q).abs() > 0.01
        {
            self.hp.set_highpass(self.sample_rate, low, q);
            self.lp.set_lowpass(self.sample_rate, high, q);
            self.cached_low = low;
            self.cached_high = high;
            self.cached_q = q;
        }

        let after_hp = self.hp.process(input);
        self.lp.process(after_hp)
    }
}

/// Parameters for LFO modulation (chorus / flanger / alien).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ModulationParams {
    pub enabled: bool,
    pub rate_hz: f32,
    pub depth_ms: f32,
    pub feedback: f32,
    pub mix: f32,
}

impl Default for ModulationParams {
    fn default() -> Self {
        Self {
            enabled: false,
            rate_hz: 1.5,
            depth_ms: 4.0,
            feedback: 0.35,
            mix: 0.5,
        }
    }
}

/// LFO-modulated short delay line for Chorus, Flanger, and Alien textures.
pub struct Modulation {
    buffer: Vec<f32>,
    write_idx: usize,
    lfo_phase: f32,
    sample_rate: f32,
}

impl Modulation {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let len = ((sr * 0.05).ceil() as usize).max(128);
        Self {
            buffer: vec![0.0; len],
            write_idx: 0,
            lfo_phase: 0.0,
            sample_rate: sr,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_idx = 0;
        self.lfo_phase = 0.0;
    }

    pub fn process(&mut self, input: f32, params: &ModulationParams) -> f32 {
        let len = self.buffer.len();
        if !params.enabled || params.mix <= 0.0 {
            self.buffer[self.write_idx] = input;
            self.write_idx = (self.write_idx + 1) % len;
            return input;
        }

        let rate = params.rate_hz.clamp(0.05, 30.0);
        self.lfo_phase = (self.lfo_phase + rate / self.sample_rate).rem_euclid(1.0);
        let lfo = 0.5 + 0.5 * (TAU * self.lfo_phase).sin();

        let depth_samples =
            (params.depth_ms.clamp(0.1, 25.0) * 0.001 * self.sample_rate).min((len - 3) as f32);
        let delay_samples = (1.0 + lfo * depth_samples).clamp(1.0, (len - 2) as f32);

        let read_pos = self.write_idx as f32 - delay_samples;
        let wrapped = if read_pos < 0.0 {
            read_pos + len as f32
        } else {
            read_pos
        };
        let i0 = (wrapped.floor() as usize) % len;
        let i1 = (i0 + 1) % len;
        let frac = wrapped - wrapped.floor();
        let delayed = lerp(self.buffer[i0], self.buffer[i1], frac);

        let fb = params.feedback.clamp(-0.90, 0.90);
        self.buffer[self.write_idx] = sanitize_sample(input + delayed * fb);
        self.write_idx = (self.write_idx + 1) % len;

        lerp(input, delayed, params.mix.clamp(0.0, 1.0))
    }
}

/// Parameters for the feedback echo delay line.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EchoDelayParams {
    pub enabled: bool,
    pub delay_ms: f32,
    pub feedback: f32,
    pub mix: f32,
}

impl Default for EchoDelayParams {
    fn default() -> Self {
        Self {
            enabled: false,
            delay_ms: 240.0,
            feedback: 0.35,
            mix: 0.35,
        }
    }
}

/// Feedback delay line (up to 1000ms).
pub struct EchoDelay {
    buffer: Vec<f32>,
    write_idx: usize,
    sample_rate: f32,
}

impl EchoDelay {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let len = ((sr * 1.0).ceil() as usize).max(256);
        Self {
            buffer: vec![0.0; len],
            write_idx: 0,
            sample_rate: sr,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_idx = 0;
    }

    pub fn process(&mut self, input: f32, params: &EchoDelayParams) -> f32 {
        let len = self.buffer.len();
        if !params.enabled || params.mix <= 0.0 {
            self.buffer[self.write_idx] = input;
            self.write_idx = (self.write_idx + 1) % len;
            return input;
        }

        let delay_samples = ((params.delay_ms.clamp(10.0, 800.0) * 0.001) * self.sample_rate)
            .clamp(1.0, (len - 2) as f32);
        let read_pos = self.write_idx as f32 - delay_samples;
        let wrapped = if read_pos < 0.0 {
            read_pos + len as f32
        } else {
            read_pos
        };
        let i0 = (wrapped.floor() as usize) % len;
        let i1 = (i0 + 1) % len;
        let frac = wrapped - wrapped.floor();
        let delayed = lerp(self.buffer[i0], self.buffer[i1], frac);

        let fb = params.feedback.clamp(0.0, 0.85);
        self.buffer[self.write_idx] = sanitize_sample(input + delayed * fb);
        self.write_idx = (self.write_idx + 1) % len;

        lerp(input, input + delayed, params.mix.clamp(0.0, 1.0))
    }
}

/// Parameters for the Freeverb-style Schroeder reverb.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ReverbParams {
    pub enabled: bool,
    pub room_size: f32,
    pub damping: f32,
    pub mix: f32,
}

impl Default for ReverbParams {
    fn default() -> Self {
        Self {
            enabled: false,
            room_size: 0.6,
            damping: 0.4,
            mix: 0.35,
        }
    }
}

struct CombFilter {
    buffer: Vec<f32>,
    idx: usize,
    filter_store: f32,
}

impl CombFilter {
    fn new(size: usize) -> Self {
        Self {
            buffer: vec![0.0; size.max(16)],
            idx: 0,
            filter_store: 0.0,
        }
    }

    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.idx = 0;
        self.filter_store = 0.0;
    }

    #[inline]
    fn process(&mut self, input: f32, feedback: f32, damp: f32) -> f32 {
        let output = self.buffer[self.idx];
        self.filter_store = sanitize_sample(output * (1.0 - damp) + self.filter_store * damp);
        self.buffer[self.idx] = sanitize_sample(input + self.filter_store * feedback);
        self.idx = (self.idx + 1) % self.buffer.len();
        output
    }
}

struct AllpassFilter {
    buffer: Vec<f32>,
    idx: usize,
}

impl AllpassFilter {
    fn new(size: usize) -> Self {
        Self {
            buffer: vec![0.0; size.max(16)],
            idx: 0,
        }
    }

    fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.idx = 0;
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let buf_out = self.buffer[self.idx];
        let output = -input + buf_out;
        self.buffer[self.idx] = sanitize_sample(input + buf_out * 0.5);
        self.idx = (self.idx + 1) % self.buffer.len();
        output
    }
}

/// Freeverb-style 4-comb + 2-allpass Schroeder reverb.
pub struct Reverb {
    combs: [CombFilter; 4],
    allpasses: [AllpassFilter; 2],
}

impl Reverb {
    pub fn new(sample_rate: f32) -> Self {
        let scale = sample_rate.max(8000.0) / 44100.0;
        let comb_tunings = [1116, 1188, 1277, 1356];
        let allpass_tunings = [556, 441];

        Self {
            combs: [
                CombFilter::new((comb_tunings[0] as f32 * scale).round() as usize),
                CombFilter::new((comb_tunings[1] as f32 * scale).round() as usize),
                CombFilter::new((comb_tunings[2] as f32 * scale).round() as usize),
                CombFilter::new((comb_tunings[3] as f32 * scale).round() as usize),
            ],
            allpasses: [
                AllpassFilter::new((allpass_tunings[0] as f32 * scale).round() as usize),
                AllpassFilter::new((allpass_tunings[1] as f32 * scale).round() as usize),
            ],
        }
    }

    pub fn reset(&mut self) {
        for c in &mut self.combs {
            c.reset();
        }
        for a in &mut self.allpasses {
            a.reset();
        }
    }

    pub fn process(&mut self, input: f32, params: &ReverbParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }

        let feedback = 0.28 + params.room_size.clamp(0.0, 1.0) * 0.64; // <= 0.92
        let damp = params.damping.clamp(0.0, 0.95);
        let scaled_in = input * 0.25;

        let mut acc = 0.0;
        for comb in &mut self.combs {
            acc += comb.process(scaled_in, feedback, damp);
        }

        for ap in &mut self.allpasses {
            acc = ap.process(acc);
        }

        lerp(input, acc, params.mix.clamp(0.0, 1.0))
    }
}

/// Parameters for the split-band vocal De-Esser (tames harsh 5-9 kHz sibilance).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeEsserParams {
    pub enabled: bool,
    pub freq_hz: f32,
    pub threshold: f32,
    pub amount: f32,
}

impl Default for DeEsserParams {
    fn default() -> Self {
        Self {
            enabled: false,
            freq_hz: 6800.0,
            threshold: 0.06,
            amount: 0.65,
        }
    }
}

/// Split-band dynamic sibilance reducer (zero runtime allocations).
pub struct DeEsser {
    sib_filter: Biquad,
    env: f32,
    sample_rate: f32,
    last_freq_hz: f32,
    attack_coeff: f32,
    release_coeff: f32,
}

impl DeEsser {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut sib_filter = Biquad::new();
        sib_filter.set_bandpass(sr, 6800.0, 1.8);
        Self {
            sib_filter,
            env: 0.0,
            sample_rate: sr,
            last_freq_hz: 6800.0,
            attack_coeff: (-1.0 / (0.0015 * sr)).exp(),
            release_coeff: (-1.0 / (0.035 * sr)).exp(),
        }
    }

    pub fn reset(&mut self) {
        self.sib_filter.reset();
        self.env = 0.0;
    }

    pub fn process(&mut self, input: f32, params: &DeEsserParams) -> f32 {
        if !params.enabled || params.amount <= 0.0 {
            return input;
        }
        let freq = params.freq_hz.clamp(3500.0, 11000.0);
        if (freq - self.last_freq_hz).abs() > 10.0 {
            self.sib_filter.set_bandpass(self.sample_rate, freq, 1.8);
            self.last_freq_hz = freq;
        }

        let sib = self.sib_filter.process(input);
        let level = sib.abs();
        let coeff = if level > self.env {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.env = sanitize_sample(coeff * self.env + (1.0 - coeff) * level);

        let thresh = params.threshold.clamp(0.005, 0.5);
        if self.env > thresh {
            let excess = ((self.env - thresh) / self.env).clamp(0.0, 1.0);
            let reduction = excess * params.amount.clamp(0.0, 0.9);
            sanitize_sample(input - sib * reduction)
        } else {
            input
        }
    }
}

/// Parameters for the 3-band vocal post-FX EQ (bass warmth, mid presence, high air/de-harshing).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VoiceEqParams {
    pub enabled: bool,
    pub low_gain_db: f32,
    pub mid_gain_db: f32,
    pub high_gain_db: f32,
}

impl Default for VoiceEqParams {
    fn default() -> Self {
        Self {
            enabled: false,
            low_gain_db: 0.0,
            mid_gain_db: 0.0,
            high_gain_db: 0.0,
        }
    }
}

/// 3-band RBJ biquad EQ (140 Hz low shelf, 1.4 kHz presence peak, 6.5 kHz high shelf).
pub struct VoiceEq {
    low_shelf: Biquad,
    mid_peak: Biquad,
    high_shelf: Biquad,
    sample_rate: f32,
    last_low_db: f32,
    last_mid_db: f32,
    last_high_db: f32,
}

impl VoiceEq {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut eq = Self {
            low_shelf: Biquad::new(),
            mid_peak: Biquad::new(),
            high_shelf: Biquad::new(),
            sample_rate: sr,
            last_low_db: 0.0,
            last_mid_db: 0.0,
            last_high_db: 0.0,
        };
        eq.low_shelf.set_low_shelf(sr, 140.0, 0.0);
        eq.mid_peak.set_peaking(sr, 1400.0, 1.0, 0.0);
        eq.high_shelf.set_high_shelf(sr, 6500.0, 0.0);
        eq
    }

    pub fn reset(&mut self) {
        self.low_shelf.reset();
        self.mid_peak.reset();
        self.high_shelf.reset();
    }

    pub fn process(&mut self, input: f32, params: &VoiceEqParams) -> f32 {
        if !params.enabled {
            return input;
        }
        let low = params.low_gain_db.clamp(-12.0, 12.0);
        let mid = params.mid_gain_db.clamp(-12.0, 12.0);
        let high = params.high_gain_db.clamp(-12.0, 12.0);

        if (low - self.last_low_db).abs() > 0.05 {
            self.low_shelf.set_low_shelf(self.sample_rate, 140.0, low);
            self.last_low_db = low;
        }
        if (mid - self.last_mid_db).abs() > 0.05 {
            self.mid_peak
                .set_peaking(self.sample_rate, 1400.0, 1.0, mid);
            self.last_mid_db = mid;
        }
        if (high - self.last_high_db).abs() > 0.05 {
            self.high_shelf
                .set_high_shelf(self.sample_rate, 6500.0, high);
            self.last_high_db = high;
        }

        let mut x = input;
        if low.abs() > 0.05 {
            x = self.low_shelf.process(x);
        }
        if mid.abs() > 0.05 {
            x = self.mid_peak.process(x);
        }
        if high.abs() > 0.05 {
            x = self.high_shelf.process(x);
        }
        x
    }
}

/// Parameters for the STFT Spectral Formant Shifter (vocal tract resonance shifting).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FormantParams {
    pub enabled: bool,
    /// Formant shift in semitones (-8.0 = deeper/larger throat, +8.0 = brighter/smaller throat).
    pub shift_semitones: f32,
    pub mix: f32,
}

impl Default for FormantParams {
    fn default() -> Self {
        Self {
            enabled: false,
            shift_semitones: 0.0,
            mix: 1.0,
        }
    }
}

const FORMANT_FFT_SIZE: usize = 512;
const FORMANT_HOP_SIZE: usize = 128;

/// Real-time STFT spectral-envelope formant shifter using `rustfft` (zero per-sample allocations).
/// Extracts the smooth log-magnitude vocal tract envelope, warps it by `shift_semitones`, and
/// preserves the fine harmonic excitation structure for clean gender/character voice shaping.
pub struct FormantShifter {
    fft_fwd: Arc<dyn Fft<f32>>,
    fft_inv: Arc<dyn Fft<f32>>,
    window: [f32; FORMANT_FFT_SIZE],
    in_ring: [f32; FORMANT_FFT_SIZE],
    out_ring: [f32; FORMANT_FFT_SIZE],
    ring_pos: usize,
    hop_counter: usize,
    spectrum: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    log_mag: [f32; FORMANT_FFT_SIZE / 2 + 1],
    env: [f32; FORMANT_FFT_SIZE / 2 + 1],
}

impl Default for FormantShifter {
    fn default() -> Self {
        Self::new()
    }
}

impl FormantShifter {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft_fwd = planner.plan_fft_forward(FORMANT_FFT_SIZE);
        let fft_inv = planner.plan_fft_inverse(FORMANT_FFT_SIZE);
        let scratch_len = fft_fwd
            .get_inplace_scratch_len()
            .max(fft_inv.get_inplace_scratch_len());

        let mut window = [0.0_f32; FORMANT_FFT_SIZE];
        for (i, w) in window.iter_mut().enumerate() {
            *w = 0.5 - 0.5 * (TAU * (i as f32) / (FORMANT_FFT_SIZE as f32)).cos();
        }

        Self {
            fft_fwd,
            fft_inv,
            window,
            in_ring: [0.0; FORMANT_FFT_SIZE],
            out_ring: [0.0; FORMANT_FFT_SIZE],
            ring_pos: 0,
            hop_counter: 0,
            spectrum: vec![Complex::new(0.0, 0.0); FORMANT_FFT_SIZE],
            scratch: vec![Complex::new(0.0, 0.0); scratch_len],
            log_mag: [0.0; FORMANT_FFT_SIZE / 2 + 1],
            env: [0.0; FORMANT_FFT_SIZE / 2 + 1],
        }
    }

    pub fn reset(&mut self) {
        self.in_ring.fill(0.0);
        self.out_ring.fill(0.0);
        self.ring_pos = 0;
        self.hop_counter = 0;
    }

    fn process_frame(&mut self, shift_semitones: f32) {
        // 1. Copy windowed frame from circular input buffer
        for i in 0..FORMANT_FFT_SIZE {
            let idx = (self.ring_pos + i) % FORMANT_FFT_SIZE;
            self.spectrum[i] = Complex::new(self.in_ring[idx] * self.window[i], 0.0);
        }

        // 2. Forward FFT
        self.fft_fwd
            .process_with_scratch(&mut self.spectrum, &mut self.scratch);

        let bins = FORMANT_FFT_SIZE / 2 + 1;
        for k in 0..bins {
            let mag = self.spectrum[k].norm().max(1e-7);
            self.log_mag[k] = mag.ln();
        }

        // 3. Smooth log-magnitude spectrum to estimate vocal-tract formant envelope
        let smooth_radius: usize = 6;
        for k in 0..bins {
            let lo = k.saturating_sub(smooth_radius);
            let hi = (k + smooth_radius).min(bins - 1);
            let mut sum = 0.0_f32;
            for j in lo..=hi {
                sum += self.log_mag[j];
            }
            self.env[k] = sum / ((hi - lo + 1) as f32);
        }

        // 4. Warp formant envelope by ratio = 2^(semitones / 12)
        let ratio = 2.0_f32.powf(shift_semitones.clamp(-8.0, 8.0) / 12.0);
        for k in 1..(bins - 1) {
            let src_bin = ((k as f32) / ratio).clamp(0.0, (bins - 1) as f32);
            let b0 = src_bin.floor() as usize;
            let b1 = (b0 + 1).min(bins - 1);
            let frac = src_bin - (b0 as f32);
            let warped_env = lerp(self.env[b0], self.env[b1], frac);
            let gain = (warped_env - self.env[k]).clamp(-2.5, 2.5).exp();
            self.spectrum[k] *= gain;
            // Maintain Hermitian symmetry for real inverse FFT
            self.spectrum[FORMANT_FFT_SIZE - k] = self.spectrum[k].conj();
        }

        // 5. Inverse FFT + overlap-add (75% overlap Hann window normalization = 1.5)
        self.fft_inv
            .process_with_scratch(&mut self.spectrum, &mut self.scratch);

        let norm = 1.0 / ((FORMANT_FFT_SIZE as f32) * 1.5);
        for i in 0..FORMANT_FFT_SIZE {
            let idx = (self.ring_pos + i) % FORMANT_FFT_SIZE;
            let sample = self.spectrum[i].re * norm * self.window[i];
            self.out_ring[idx] = sanitize_sample(self.out_ring[idx] + sample);
        }
    }

    pub fn process(&mut self, input: f32, params: &FormantParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 || params.shift_semitones.abs() < 0.05 {
            return input;
        }

        // Read time-aligned dry sample (512-sample STFT delay) before overwriting to avoid comb-filtering
        let dry_delayed = self.in_ring[self.ring_pos];
        self.in_ring[self.ring_pos] = input;
        let wet = self.out_ring[self.ring_pos];
        self.out_ring[self.ring_pos] = 0.0;

        self.ring_pos = (self.ring_pos + 1) % FORMANT_FFT_SIZE;
        self.hop_counter += 1;

        if self.hop_counter >= FORMANT_HOP_SIZE {
            self.hop_counter = 0;
            self.process_frame(params.shift_semitones);
        }

        lerp(dry_delayed, wet, params.mix.clamp(0.0, 1.0))
    }
}

/// Built-in acoustic impulse response (IR) profiles for FFT Convolution Reverb.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IrPreset {
    #[default]
    StudioRoom,
    Cathedral,
    MegaphoneHorn,
    TelephoneHandset,
}

/// Parameters for the partitioned FFT Convolution Reverb (`VAudioNodeConvolverb`-style).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ConvolverbParams {
    pub enabled: bool,
    pub ir: IrPreset,
    pub mix: f32,
}

impl Default for ConvolverbParams {
    fn default() -> Self {
        Self {
            enabled: false,
            ir: IrPreset::StudioRoom,
            mix: 0.35,
        }
    }
}

const CONV_BLOCK_SIZE: usize = 256;
const CONV_FFT_SIZE: usize = CONV_BLOCK_SIZE * 2;
const CONV_NUM_PARTS: usize = 16; // 16 * 256 = 4096 samples (~85ms dense early/mid IR)

/// Uniformly partitioned FFT overlap-add convolution reverb (zero per-sample allocations).
pub struct ConvolutionReverb {
    fft_fwd: Arc<dyn Fft<f32>>,
    fft_inv: Arc<dyn Fft<f32>>,
    ir_parts: Vec<Vec<Complex<f32>>>,
    fdl: Vec<Vec<Complex<f32>>>,
    fdl_pos: usize,
    in_buf: [f32; CONV_BLOCK_SIZE],
    dry_delay: [f32; CONV_BLOCK_SIZE],
    out_buf: [f32; CONV_BLOCK_SIZE],
    overlap: [f32; CONV_BLOCK_SIZE],
    pos: usize,
    ir_time: Vec<f32>,
    work: Vec<Complex<f32>>,
    acc: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    sample_rate: f32,
    active_ir: IrPreset,
}

impl ConvolutionReverb {
    pub fn new(sample_rate: f32) -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft_fwd = planner.plan_fft_forward(CONV_FFT_SIZE);
        let fft_inv = planner.plan_fft_inverse(CONV_FFT_SIZE);
        let scratch_len = fft_fwd
            .get_inplace_scratch_len()
            .max(fft_inv.get_inplace_scratch_len());

        let mut conv = Self {
            fft_fwd,
            fft_inv,
            ir_parts: vec![vec![Complex::new(0.0, 0.0); CONV_FFT_SIZE]; CONV_NUM_PARTS],
            fdl: vec![vec![Complex::new(0.0, 0.0); CONV_FFT_SIZE]; CONV_NUM_PARTS],
            fdl_pos: 0,
            in_buf: [0.0; CONV_BLOCK_SIZE],
            dry_delay: [0.0; CONV_BLOCK_SIZE],
            out_buf: [0.0; CONV_BLOCK_SIZE],
            overlap: [0.0; CONV_BLOCK_SIZE],
            pos: usize::default(),
            ir_time: vec![0.0; CONV_BLOCK_SIZE * CONV_NUM_PARTS],
            work: vec![Complex::new(0.0, 0.0); CONV_FFT_SIZE],
            acc: vec![Complex::new(0.0, 0.0); CONV_FFT_SIZE],
            scratch: vec![Complex::new(0.0, 0.0); scratch_len],
            sample_rate: sample_rate.max(8000.0),
            active_ir: IrPreset::StudioRoom,
        };
        conv.load_ir(IrPreset::StudioRoom);
        conv
    }

    pub fn reset(&mut self) {
        for slot in &mut self.fdl {
            slot.fill(Complex::new(0.0, 0.0));
        }
        self.fdl_pos = 0;
        self.in_buf.fill(0.0);
        self.dry_delay.fill(0.0);
        self.out_buf.fill(0.0);
        self.overlap.fill(0.0);
        self.pos = 0;
    }

    /// Switches the active IR profile off the audio hot path (no-op if unchanged).
    pub fn set_ir(&mut self, ir: IrPreset) {
        if ir != self.active_ir {
            self.load_ir(ir);
            self.reset();
        }
    }

    /// Synthesizes a deterministic, RMS-normalized impulse response for the selected acoustic space
    /// and pre-computes its partitioned FFT spectra (called only on IR change, never per sample).
    fn load_ir(&mut self, ir: IrPreset) {
        self.active_ir = ir;
        let total_len = CONV_BLOCK_SIZE * CONV_NUM_PARTS;
        self.ir_time.fill(0.0);
        let ir_time = &mut self.ir_time;

        // Deterministic xorshift32 noise for reproducible acoustic reflections
        let mut rng: u32 = match ir {
            IrPreset::StudioRoom => 0x1357_9BDF,
            IrPreset::Cathedral => 0x2468_ACE1,
            IrPreset::MegaphoneHorn => 0xCAFE_BABE,
            IrPreset::TelephoneHandset => 0xDEAD_BEEF,
        };
        let mut next_noise = || -> f32 {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            ((rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0
        };

        let mut lp_state = 0.0_f32;
        let mut hp_state = 0.0_f32;
        let mut hp_prev = 0.0_f32;

        match ir {
            IrPreset::StudioRoom => {
                ir_time[0] = 0.65;
                // Crisp early studio reflections
                for &(ms, gain) in &[(4.5, 0.32), (9.0, -0.24), (14.5, 0.18), (22.0, -0.12)] {
                    let idx = ((ms * 0.001 * self.sample_rate) as usize).min(total_len - 1);
                    ir_time[idx] += gain;
                }
                let decay = -4.5 / (total_len as f32);
                for (i, s) in ir_time.iter_mut().enumerate().skip(1) {
                    let n = next_noise() * (decay * (i as f32)).exp() * 0.12;
                    lp_state = 0.55 * lp_state + 0.45 * n;
                    *s += lp_state;
                }
            }
            IrPreset::Cathedral => {
                ir_time[0] = 0.35;
                for &(ms, gain) in &[
                    (11.0, 0.38),
                    (23.0, -0.32),
                    (37.0, 0.28),
                    (53.0, -0.24),
                    (71.0, 0.20),
                ] {
                    let idx = ((ms * 0.001 * self.sample_rate) as usize).min(total_len - 1);
                    ir_time[idx] += gain;
                }
                let decay = -2.2 / (total_len as f32);
                for (i, s) in ir_time.iter_mut().enumerate().skip(1) {
                    let n = next_noise() * (decay * (i as f32)).exp() * 0.22;
                    lp_state = 0.72 * lp_state + 0.28 * n;
                    *s += lp_state;
                }
            }
            IrPreset::MegaphoneHorn => {
                // Short resonant horn reflections (1.2 kHz - 2.8 kHz metallic body)
                let horn_len = ((0.018 * self.sample_rate) as usize).min(total_len);
                ir_time[0] = 0.55;
                for (i, s) in ir_time.iter_mut().enumerate().take(horn_len).skip(1) {
                    let t = i as f32 / self.sample_rate;
                    let ring = (TAU * 1350.0 * t).sin() * 0.35 + (TAU * 2650.0 * t).sin() * 0.22;
                    let env = (-180.0 * t).exp();
                    let raw = (ring + next_noise() * 0.15) * env;
                    // High-pass to keep horn crisp
                    hp_state = 0.88 * (hp_state + raw - hp_prev);
                    hp_prev = raw;
                    *s += hp_state;
                }
            }
            IrPreset::TelephoneHandset => {
                let phone_len = ((0.010 * self.sample_rate) as usize).min(total_len);
                ir_time[0] = 0.5;
                for (i, s) in ir_time.iter_mut().enumerate().take(phone_len).skip(1) {
                    let t = i as f32 / self.sample_rate;
                    let ring = (TAU * 1100.0 * t).sin() * 0.30 + (TAU * 2100.0 * t).sin() * 0.18;
                    let env = (-320.0 * t).exp();
                    let raw = ring * env;
                    hp_state = 0.82 * (hp_state + raw - hp_prev);
                    hp_prev = raw;
                    *s += hp_state;
                }
            }
        }

        // Normalize IR energy so convolution output stays level-matched
        let energy: f32 = ir_time.iter().map(|&v| v * v).sum::<f32>().sqrt().max(1e-6);
        let scale = 1.0 / energy;
        for s in ir_time.iter_mut() {
            *s *= scale;
        }

        // Partition IR into CONV_NUM_PARTS FFT blocks
        for p in 0..CONV_NUM_PARTS {
            let part = &mut self.ir_parts[p];
            part.fill(Complex::new(0.0, 0.0));
            let base = p * CONV_BLOCK_SIZE;
            for (dst, &src) in part
                .iter_mut()
                .zip(self.ir_time[base..base + CONV_BLOCK_SIZE].iter())
            {
                *dst = Complex::new(src, 0.0);
            }
            self.fft_fwd.process_with_scratch(part, &mut self.scratch);
        }
    }

    fn process_block(&mut self) {
        // 1. Zero-padded FFT of current input block into FDL slot
        let slot = &mut self.fdl[self.fdl_pos];
        for i in 0..CONV_BLOCK_SIZE {
            slot[i] = Complex::new(self.in_buf[i], 0.0);
            slot[CONV_BLOCK_SIZE + i] = Complex::new(0.0, 0.0);
        }
        self.fft_fwd.process_with_scratch(slot, &mut self.scratch);

        // 2. Complex multiply-accumulate across all partitions
        self.acc.fill(Complex::new(0.0, 0.0));
        for p in 0..CONV_NUM_PARTS {
            let fdl_idx = (self.fdl_pos + CONV_NUM_PARTS - p) % CONV_NUM_PARTS;
            let x = &self.fdl[fdl_idx];
            let h = &self.ir_parts[p];
            for k in 0..CONV_FFT_SIZE {
                self.acc[k] += x[k] * h[k];
            }
        }

        // 3. Inverse FFT + overlap-add
        self.work.copy_from_slice(&self.acc);
        self.fft_inv
            .process_with_scratch(&mut self.work, &mut self.scratch);

        let norm = 1.0 / (CONV_FFT_SIZE as f32);
        for i in 0..CONV_BLOCK_SIZE {
            self.out_buf[i] = sanitize_sample(self.work[i].re * norm + self.overlap[i]);
            self.overlap[i] = sanitize_sample(self.work[CONV_BLOCK_SIZE + i].re * norm);
        }

        self.fdl_pos = (self.fdl_pos + 1) % CONV_NUM_PARTS;
    }

    pub fn process(&mut self, input: f32, params: &ConvolverbParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }
        if params.ir != self.active_ir {
            self.load_ir(params.ir);
            self.reset();
        }

        // Time-align dry signal with the 1-block (256-sample) FFT convolution latency
        // to prevent metallic comb-filtering on short IRs (MegaphoneHorn, TelephoneHandset).
        let dry_delayed = self.dry_delay[self.pos];
        self.dry_delay[self.pos] = input;
        self.in_buf[self.pos] = input;
        let wet = self.out_buf[self.pos];
        self.pos += 1;

        if self.pos >= CONV_BLOCK_SIZE {
            self.pos = 0;
            self.process_block();
        }

        lerp(dry_delayed, wet, params.mix.clamp(0.0, 1.0))
    }
}

/// Parameters for the per-preset Noise Gate + Soft-Knee Compressor (`Dynamics`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DynamicsParams {
    pub enabled: bool,
    /// Noise gate threshold in dBFS (-60.0 to -10.0; -60.0 effectively disables gating).
    pub gate_threshold_db: f32,
    /// Compressor threshold in dBFS (-40.0 to 0.0).
    pub comp_threshold_db: f32,
    /// Compression ratio (1.0 = no compression, 10.0 = heavy limiting).
    pub comp_ratio: f32,
    /// Output makeup gain in dB (-6.0 to +12.0).
    pub makeup_db: f32,
}

impl Default for DynamicsParams {
    fn default() -> Self {
        Self {
            enabled: false,
            gate_threshold_db: -48.0,
            comp_threshold_db: -18.0,
            comp_ratio: 3.0,
            makeup_db: 2.0,
        }
    }
}

/// Real-time Noise Gate + Soft-Knee Vocal Compressor (zero allocations, Mini & Full compatible).
pub struct Dynamics {
    env: f32,
    gate_gain: f32,
    attack_coeff: f32,
    release_coeff: f32,
    gate_open_coeff: f32,
    gate_close_coeff: f32,
}

impl Dynamics {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            env: 0.0,
            gate_gain: 1.0,
            attack_coeff: (-1.0 / (0.005 * sr)).exp(),
            release_coeff: (-1.0 / (0.065 * sr)).exp(),
            gate_open_coeff: (-1.0 / (0.003 * sr)).exp(),
            gate_close_coeff: (-1.0 / (0.080 * sr)).exp(),
        }
    }

    pub fn reset(&mut self) {
        self.env = 0.0;
        self.gate_gain = 1.0;
    }

    pub fn process(&mut self, input: f32, params: &DynamicsParams) -> f32 {
        if !params.enabled {
            return input;
        }
        let level = input.abs();
        let env_c = if level > self.env {
            self.attack_coeff
        } else {
            self.release_coeff
        };
        self.env = sanitize_sample(env_c * self.env + (1.0 - env_c) * level);
        let level_db = 20.0 * self.env.max(1e-6).log10();

        // 1. Smooth noise gate
        let gate_thresh = params.gate_threshold_db.clamp(-60.0, -10.0);
        let target_gate = if level_db >= gate_thresh { 1.0 } else { 0.05 };
        let gc = if target_gate > self.gate_gain {
            self.gate_open_coeff
        } else {
            self.gate_close_coeff
        };
        self.gate_gain = gc * self.gate_gain + (1.0 - gc) * target_gate;

        // 2. Soft-knee compressor (6 dB knee)
        let comp_thresh = params.comp_threshold_db.clamp(-40.0, 0.0);
        let ratio = params.comp_ratio.clamp(1.0, 12.0);
        let over_db = level_db - comp_thresh;
        let reduction_db = if over_db <= -3.0 {
            0.0
        } else if over_db < 3.0 {
            let x = over_db + 3.0;
            (1.0 - 1.0 / ratio) * (x * x) / 12.0
        } else {
            over_db * (1.0 - 1.0 / ratio)
        };

        let makeup = params.makeup_db.clamp(-6.0, 12.0);
        let total_gain = 10.0_f32.powf((makeup - reduction_db) / 20.0) * self.gate_gain;
        sanitize_sample(input * total_gain)
    }
}

/// Musical scale for software AutoTune pitch snapping.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MusicalScale {
    #[default]
    Chromatic,
    Major,
    Minor,
    Pentatonic,
}

/// Parameters for software AutoTune (F0 pitch tracker + musical scale snap + WSOLA shifter).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AutoTuneParams {
    pub enabled: bool,
    /// Root key in semitones (0 = C, 1 = C#, ..., 11 = B).
    pub key: u8,
    pub scale: MusicalScale,
    /// Retune speed (0.0 = natural slow, 1.0 = instant robotic T-Pain snap).
    pub retune_speed: f32,
    pub mix: f32,
}

impl Default for AutoTuneParams {
    fn default() -> Self {
        Self {
            enabled: false,
            key: 0,
            scale: MusicalScale::Minor,
            retune_speed: 0.85,
            mix: 1.0,
        }
    }
}

const AUTOTUNE_WIN: usize = 512;
const AUTOTUNE_HOP: usize = 128;

/// Real-time software AutoTune using autocorrelation F0 tracking + scale quantization + WSOLA.
pub struct AutoTune {
    ring: [f32; AUTOTUNE_WIN],
    ring_pos: usize,
    hop_counter: usize,
    current_shift: f32,
    target_shift: f32,
    shifter: PitchShifter,
    sample_rate: f32,
}

impl AutoTune {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            ring: [0.0; AUTOTUNE_WIN],
            ring_pos: 0,
            hop_counter: 0,
            current_shift: 0.0,
            target_shift: 0.0,
            shifter: PitchShifter::new(sr),
            sample_rate: sr,
        }
    }

    pub fn reset(&mut self) {
        self.ring.fill(0.0);
        self.ring_pos = 0;
        self.hop_counter = 0;
        self.current_shift = 0.0;
        self.target_shift = 0.0;
        self.shifter.reset();
    }

    fn estimate_f0(&self) -> Option<f32> {
        let min_lag = ((self.sample_rate / 500.0) as usize).clamp(16, AUTOTUNE_WIN / 2 - 1);
        let max_lag = ((self.sample_rate / 75.0) as usize).clamp(min_lag + 1, AUTOTUNE_WIN - 64);

        let mut energy = 0.0_f32;
        for &s in &self.ring {
            energy += s * s;
        }
        if energy < 0.0005 {
            return None;
        }

        let mut best_lag = 0usize;
        let mut best_corr = 0.0_f32;
        let compare_len = (AUTOTUNE_WIN - max_lag).min(192);

        let corr_at = |lag: usize| -> f32 {
            let mut dot = 0.0_f32;
            let mut e1 = 1e-6_f32;
            let mut e2 = 1e-6_f32;
            for i in (0..compare_len).step_by(2) {
                let a = self.ring[(self.ring_pos + i) % AUTOTUNE_WIN];
                let b = self.ring[(self.ring_pos + i + lag) % AUTOTUNE_WIN];
                dot += a * b;
                e1 += a * a;
                e2 += b * b;
            }
            dot / (e1 * e2).sqrt()
        };

        for lag in (min_lag..=max_lag).step_by(2) {
            let corr = corr_at(lag);
            if corr > best_corr {
                best_corr = corr;
                best_lag = lag;
            }
        }

        if best_corr > 0.55 && best_lag > 0 {
            // Refine coarse 2-sample lag to 1-sample + parabolic sub-sample accuracy
            // to eliminate 20-40 cent pitch quantization wobble on higher voices.
            let lo = best_lag.saturating_sub(1).max(min_lag);
            let hi = (best_lag + 1).min(max_lag);
            for lag in lo..=hi {
                let corr = corr_at(lag);
                if corr > best_corr {
                    best_corr = corr;
                    best_lag = lag;
                }
            }

            let refined_lag = if best_lag > min_lag && best_lag < max_lag {
                let c_prev = corr_at(best_lag - 1);
                let c_next = corr_at(best_lag + 1);
                let denom = c_prev - 2.0 * best_corr + c_next;
                if denom.abs() > 1e-6 {
                    let delta = (0.5 * (c_prev - c_next) / denom).clamp(-0.5, 0.5);
                    (best_lag as f32) + delta
                } else {
                    best_lag as f32
                }
            } else {
                best_lag as f32
            };

            Some(self.sample_rate / refined_lag)
        } else {
            None
        }
    }

    fn snap_semitone(midi_note: f32, key: u8, scale: MusicalScale) -> f32 {
        let intervals: &[i32] = match scale {
            MusicalScale::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            MusicalScale::Major => &[0, 2, 4, 5, 7, 9, 11],
            MusicalScale::Minor => &[0, 2, 3, 5, 7, 8, 10],
            MusicalScale::Pentatonic => &[0, 2, 4, 7, 9],
        };
        let key_off = (key % 12) as f32;
        let rel = midi_note - key_off;
        let octave = (rel / 12.0).floor();

        let mut best_target = rel.round();
        let mut best_dist = f32::INFINITY;
        for oct_shift in -1..=1 {
            for &iv in intervals {
                let cand = (octave + oct_shift as f32) * 12.0 + (iv as f32);
                let dist = (cand - rel).abs();
                if dist < best_dist {
                    best_dist = dist;
                    best_target = cand;
                }
            }
        }
        (best_target - rel).clamp(-6.0, 6.0)
    }

    pub fn process(&mut self, input: f32, params: &AutoTuneParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }

        self.ring[self.ring_pos] = input;
        self.ring_pos = (self.ring_pos + 1) % AUTOTUNE_WIN;
        self.hop_counter += 1;

        if self.hop_counter >= AUTOTUNE_HOP {
            self.hop_counter = 0;
            if let Some(f0) = self.estimate_f0() {
                let midi = 69.0 + 12.0 * (f0 / 440.0).log2();
                self.target_shift = Self::snap_semitone(midi, params.key, params.scale);
            } else {
                self.target_shift *= 0.85;
            }
        }

        let speed = params.retune_speed.clamp(0.05, 1.0);
        let alpha = 0.002 + speed * 0.06;
        self.current_shift += (self.target_shift - self.current_shift) * alpha;

        let pitch_params = PitchShifterParams {
            enabled: true,
            semitones: self.current_shift,
            mix: params.mix.clamp(0.0, 1.0),
        };
        self.shifter.process(input, &pitch_params)
    }
}

/// Procedural background ambient bed type.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmbientKind {
    #[default]
    RadioStatic,
    CaveWind,
    VinylCrackle,
}

/// Parameters for the subtle procedural background ambient layer (speech-gated).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AmbientParams {
    pub enabled: bool,
    pub kind: AmbientKind,
    /// Ambient bed level (0.0 to 0.25).
    pub level: f32,
}

impl Default for AmbientParams {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: AmbientKind::RadioStatic,
            level: 0.04,
        }
    }
}

/// Zero-allocation procedural ambient texture generator (radio static, cave wind, vinyl crackle).
pub struct AmbientLayer {
    rng: u32,
    bp: Biquad,
    lp: Biquad,
    lfo_phase: f32,
    speech_env: f32,
    sample_rate: f32,
}

impl AmbientLayer {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        let mut bp = Biquad::new();
        bp.set_bandpass(sr, 1800.0, 1.2);
        let mut lp = Biquad::new();
        lp.set_lowpass(sr, 380.0, 0.707);
        Self {
            rng: 0x5EED_1234,
            bp,
            lp,
            lfo_phase: 0.0,
            speech_env: 0.0,
            sample_rate: sr,
        }
    }

    pub fn reset(&mut self) {
        self.bp.reset();
        self.lp.reset();
        self.lfo_phase = 0.0;
        self.speech_env = 0.0;
    }

    #[inline]
    fn next_noise(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        ((self.rng as f32) / (u32::MAX as f32)) * 2.0 - 1.0
    }

    pub fn process(&mut self, input: f32, params: &AmbientParams) -> f32 {
        if !params.enabled || params.level <= 0.0 {
            return input;
        }
        // Only fade in ambient bed while speech is active so silence stays quiet
        let target = if input.abs() > 0.004 { 1.0 } else { 0.0 };
        self.speech_env += (target - self.speech_env) * 0.002;

        let n = self.next_noise();
        let texture = match params.kind {
            AmbientKind::RadioStatic => self.bp.process(n) * 0.65,
            AmbientKind::CaveWind => {
                self.lfo_phase = (self.lfo_phase + 0.18 / self.sample_rate).rem_euclid(1.0);
                let swell = 0.6 + 0.4 * (TAU * self.lfo_phase).sin();
                self.lp.process(n) * swell * 1.4
            }
            AmbientKind::VinylCrackle => {
                let pop = if n.abs() > 0.996 { n * 3.5 } else { 0.0 };
                self.bp.process(n) * 0.12 + pop
            }
        };

        let lvl = params.level.clamp(0.0, 0.25) * self.speech_env;
        sanitize_sample(input + texture * lvl)
    }
}

/// Final output safety limiter (`tanh` ceiling) to prevent clipping and NaN propagation.
pub struct SoftLimiter {
    ceiling: f32,
}

impl SoftLimiter {
    pub fn new(ceiling: f32) -> Self {
        Self {
            ceiling: ceiling.clamp(0.25, 1.5),
        }
    }

    #[inline]
    pub fn process(&self, input: f32) -> f32 {
        let clean = sanitize_sample(input);
        (clean / self.ceiling).tanh() * self.ceiling
    }
}

// Keep PI referenced cleanly in case consumers inspect constants or extend filters
#[allow(dead_code)]
const _PI_REF: f32 = PI;
