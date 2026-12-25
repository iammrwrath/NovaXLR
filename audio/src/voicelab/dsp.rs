use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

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

/// Dual-tap crossfaded delay-line pitch shifter (zero runtime allocations).
pub struct PitchShifter {
    buffer: Vec<f32>,
    write_idx: usize,
    phase: f32,
    sample_rate: f32,
}

impl PitchShifter {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        // ~90ms buffer for smooth pitch-shifting grains
        let len = ((sr * 0.09).ceil() as usize).max(256);
        Self {
            buffer: vec![0.0; len],
            write_idx: 0,
            phase: 0.0,
            sample_rate: sr,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_idx = 0;
        self.phase = 0.0;
    }

    fn read_fractional(&self, delay_samples: f32) -> f32 {
        let len = self.buffer.len();
        let clamped_delay = delay_samples.clamp(1.0, (len - 2) as f32);
        let read_pos = (self.write_idx as f32) - clamped_delay;
        let wrapped = if read_pos < 0.0 {
            read_pos + len as f32
        } else {
            read_pos
        };
        let i0 = (wrapped.floor() as usize) % len;
        let i1 = (i0 + 1) % len;
        let frac = wrapped - wrapped.floor();
        lerp(self.buffer[i0], self.buffer[i1], frac)
    }

    pub fn process(&mut self, input: f32, params: &PitchShifterParams) -> f32 {
        let len = self.buffer.len();
        self.buffer[self.write_idx] = input;

        if !params.enabled || params.mix <= 0.0 || params.semitones.abs() < 0.01 {
            self.write_idx = (self.write_idx + 1) % len;
            return input;
        }

        let semitones = params.semitones.clamp(-12.0, 12.0);
        let ratio = 2.0_f32.powf(semitones / 12.0);
        let window_samples = (self.sample_rate * 0.045).clamp(128.0, (len - 4) as f32);
        let phase_inc = (1.0 - ratio) / window_samples;

        self.phase = (self.phase + phase_inc).rem_euclid(1.0);
        let phase_b = (self.phase + 0.5).rem_euclid(1.0);

        let delay_a = 1.0 + self.phase * window_samples;
        let delay_b = 1.0 + phase_b * window_samples;

        let win_a = 0.5 - 0.5 * (TAU * self.phase).cos();
        let win_b = 0.5 - 0.5 * (TAU * phase_b).cos();

        // Dual Hann-windowed crossfade on shifted grains loses ~2-3 dB RMS; compensate gently.
        let wet =
            (self.read_fractional(delay_a) * win_a + self.read_fractional(delay_b) * win_b) * 1.25;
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

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let out = self.b0 * input + self.z1;
        self.z1 = sanitize_sample(self.b1 * input - self.a1 * out + self.z2);
        self.z2 = sanitize_sample(self.b2 * input - self.a2 * out);
        sanitize_sample(out)
    }
}

/// Parameters for the 8-band channel vocoder.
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

const VOCODER_BANDS: usize = 8;
const VOCODER_FREQS: [f32; VOCODER_BANDS] =
    [150.0, 320.0, 560.0, 950.0, 1500.0, 2400.0, 3800.0, 5800.0];

/// 8-band bandpass filterbank envelope follower modulating an internal sawtooth carrier.
pub struct Vocoder {
    mod_filters: [Biquad; VOCODER_BANDS],
    car_filters: [Biquad; VOCODER_BANDS],
    envelopes: [f32; VOCODER_BANDS],
    carrier_phase: f32,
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
            mod_filters[i].set_bandpass(sr, f, 2.8);
            car_filters[i].set_bandpass(sr, f, 2.8);
        }

        Self {
            mod_filters,
            car_filters,
            envelopes: [0.0; VOCODER_BANDS],
            carrier_phase: 0.0,
            sample_rate: sr,
            attack_coeff: (-1.0 / (0.005 * sr)).exp(),
            release_coeff: (-1.0 / (0.040 * sr)).exp(),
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
    }

    pub fn process(&mut self, input: f32, params: &VocoderParams) -> f32 {
        if !params.enabled || params.mix <= 0.0 {
            return input;
        }

        let carrier_hz = params.carrier_hz.clamp(60.0, 400.0);
        self.carrier_phase = (self.carrier_phase + carrier_hz / self.sample_rate).rem_euclid(1.0);
        // Band-limited-ish bipolar sawtooth + sub-octave square warmth
        let saw = 2.0 * self.carrier_phase - 1.0;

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

            let car_band = self.car_filters[i].process(saw);
            wet += car_band * (self.envelopes[i] * 14.0);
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
