pub mod dsp;
pub mod engine;
pub mod presets;

use nnnoiseless::DenoiseState;
use serde::{Deserialize, Serialize};

use self::dsp::{
    AmbientLayer, AmbientParams, AutoTune, AutoTuneParams, Bitcrusher, BitcrusherParams,
    ConvolutionReverb, ConvolverbParams, DeEsser, DeEsserParams, DeviceFilter, DeviceFilterParams,
    Distortion, DistortionParams, Dynamics, DynamicsParams, EchoDelay, EchoDelayParams,
    FormantParams, FormantShifter, Modulation, ModulationParams, PitchShifter, PitchShifterParams,
    Reverb, ReverbParams, RingModParams, RingModulator, SoftLimiter, Vocoder, VocoderParams,
    VoiceEq, VoiceEqParams,
};
use self::presets::{VoiceLabPreset, builtin_presets};

/// Complete parameter configuration for the NovaXLR VoiceLab DSP chain.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceLabParams {
    pub enabled: bool,
    pub dry_wet: f32,
    pub pitch: PitchShifterParams,
    pub ring_mod: RingModParams,
    pub vocoder: VocoderParams,
    pub distortion: DistortionParams,
    pub bitcrusher: BitcrusherParams,
    pub device_filter: DeviceFilterParams,
    pub modulation: ModulationParams,
    pub echo: EchoDelayParams,
    pub reverb: ReverbParams,
    #[serde(default)]
    pub de_esser: DeEsserParams,
    #[serde(default)]
    pub eq: VoiceEqParams,
    #[serde(default)]
    pub formant: FormantParams,
    #[serde(default)]
    pub convolverb: ConvolverbParams,
    #[serde(default)]
    pub dynamics: DynamicsParams,
    #[serde(default)]
    pub autotune: AutoTuneParams,
    #[serde(default)]
    pub ambient: AmbientParams,
}

impl Default for VoiceLabParams {
    fn default() -> Self {
        Self {
            enabled: false,
            dry_wet: 1.0,
            pitch: PitchShifterParams::default(),
            ring_mod: RingModParams::default(),
            vocoder: VocoderParams::default(),
            distortion: DistortionParams::default(),
            bitcrusher: BitcrusherParams::default(),
            device_filter: DeviceFilterParams::default(),
            modulation: ModulationParams::default(),
            echo: EchoDelayParams::default(),
            reverb: ReverbParams::default(),
            de_esser: DeEsserParams::default(),
            eq: VoiceEqParams::default(),
            formant: FormantParams::default(),
            convolverb: ConvolverbParams::default(),
            dynamics: DynamicsParams::default(),
            autotune: AutoTuneParams::default(),
            ambient: AmbientParams::default(),
        }
    }
}

#[inline]
fn sanitize_f32(val: f32, default: f32, min: f32, max: f32) -> f32 {
    if val.is_finite() {
        val.clamp(min, max)
    } else {
        default
    }
}

impl VoiceLabParams {
    /// Returns a copy with all floating-point parameters guaranteed finite and within safe bounds.
    pub fn sanitized(&self) -> Self {
        let mut p = self.clone();
        p.dry_wet = sanitize_f32(p.dry_wet, 1.0, 0.0, 1.0);
        p.pitch.semitones = sanitize_f32(p.pitch.semitones, 0.0, -12.0, 12.0);
        p.pitch.mix = sanitize_f32(p.pitch.mix, 1.0, 0.0, 1.0);
        p.ring_mod.freq_hz = sanitize_f32(p.ring_mod.freq_hz, 80.0, 20.0, 1000.0);
        p.ring_mod.mix = sanitize_f32(p.ring_mod.mix, 0.5, 0.0, 1.0);
        p.vocoder.carrier_hz = sanitize_f32(p.vocoder.carrier_hz, 110.0, 20.0, 2000.0);
        p.vocoder.mix = sanitize_f32(p.vocoder.mix, 0.8, 0.0, 1.0);
        p.distortion.drive = sanitize_f32(p.distortion.drive, 1.0, 0.0, 50.0);
        p.distortion.tone_hz = sanitize_f32(p.distortion.tone_hz, 4000.0, 200.0, 20000.0);
        p.distortion.mix = sanitize_f32(p.distortion.mix, 0.5, 0.0, 1.0);
        p.bitcrusher.bits = sanitize_f32(p.bitcrusher.bits, 8.0, 1.0, 24.0);
        p.bitcrusher.downsample = p.bitcrusher.downsample.clamp(1, 64);
        p.bitcrusher.mix = sanitize_f32(p.bitcrusher.mix, 0.5, 0.0, 1.0);
        p.device_filter.low_cut_hz = sanitize_f32(p.device_filter.low_cut_hz, 300.0, 20.0, 20000.0);
        p.device_filter.high_cut_hz =
            sanitize_f32(p.device_filter.high_cut_hz, 3400.0, 20.0, 20000.0);
        p.device_filter.q = sanitize_f32(p.device_filter.q, 0.707, 0.1, 10.0);
        p.modulation.rate_hz = sanitize_f32(p.modulation.rate_hz, 1.5, 0.05, 20.0);
        p.modulation.depth_ms = sanitize_f32(p.modulation.depth_ms, 3.0, 0.0, 30.0);
        p.modulation.feedback = sanitize_f32(p.modulation.feedback, 0.2, -0.95, 0.95);
        p.modulation.mix = sanitize_f32(p.modulation.mix, 0.5, 0.0, 1.0);
        p.echo.delay_ms = sanitize_f32(p.echo.delay_ms, 180.0, 1.0, 1000.0);
        p.echo.feedback = sanitize_f32(p.echo.feedback, 0.3, 0.0, 0.92);
        p.echo.mix = sanitize_f32(p.echo.mix, 0.3, 0.0, 1.0);
        p.reverb.room_size = sanitize_f32(p.reverb.room_size, 0.5, 0.0, 1.0);
        p.reverb.damping = sanitize_f32(p.reverb.damping, 0.5, 0.0, 1.0);
        p.reverb.mix = sanitize_f32(p.reverb.mix, 0.3, 0.0, 1.0);
        p.de_esser.freq_hz = sanitize_f32(p.de_esser.freq_hz, 6800.0, 3500.0, 11000.0);
        p.de_esser.threshold = sanitize_f32(p.de_esser.threshold, 0.06, 0.005, 0.5);
        p.de_esser.amount = sanitize_f32(p.de_esser.amount, 0.65, 0.0, 0.9);
        p.eq.low_gain_db = sanitize_f32(p.eq.low_gain_db, 0.0, -12.0, 12.0);
        p.eq.mid_gain_db = sanitize_f32(p.eq.mid_gain_db, 0.0, -12.0, 12.0);
        p.eq.high_gain_db = sanitize_f32(p.eq.high_gain_db, 0.0, -12.0, 12.0);
        p.formant.shift_semitones = sanitize_f32(p.formant.shift_semitones, 0.0, -8.0, 8.0);
        p.formant.mix = sanitize_f32(p.formant.mix, 1.0, 0.0, 1.0);
        p.convolverb.mix = sanitize_f32(p.convolverb.mix, 0.35, 0.0, 1.0);
        p.dynamics.gate_threshold_db =
            sanitize_f32(p.dynamics.gate_threshold_db, -48.0, -60.0, -10.0);
        p.dynamics.comp_threshold_db =
            sanitize_f32(p.dynamics.comp_threshold_db, -18.0, -40.0, 0.0);
        p.dynamics.comp_ratio = sanitize_f32(p.dynamics.comp_ratio, 3.0, 1.0, 12.0);
        p.dynamics.makeup_db = sanitize_f32(p.dynamics.makeup_db, 2.0, -6.0, 12.0);
        p.autotune.key %= 12;
        p.autotune.retune_speed = sanitize_f32(p.autotune.retune_speed, 0.85, 0.05, 1.0);
        p.autotune.mix = sanitize_f32(p.autotune.mix, 1.0, 0.0, 1.0);
        p.ambient.level = sanitize_f32(p.ambient.level, 0.04, 0.0, 0.25);
        p
    }
}

const RNNOISE_FRAME_SIZE: usize = DenoiseState::FRAME_SIZE;
const RNNOISE_SCALE: f32 = 32768.0;

/// Real-time 48 kHz RNNoise AI speech denoiser (10 ms frame buffer, zero allocations per sample).
struct VoiceDenoiser {
    state: Box<DenoiseState<'static>>,
    in_buf: [f32; RNNOISE_FRAME_SIZE],
    out_buf: [f32; RNNOISE_FRAME_SIZE],
    pos: usize,
    primed: bool,
}

impl VoiceDenoiser {
    fn new() -> Self {
        Self {
            state: DenoiseState::new(),
            in_buf: [0.0; RNNOISE_FRAME_SIZE],
            out_buf: [0.0; RNNOISE_FRAME_SIZE],
            pos: 0,
            primed: false,
        }
    }

    fn reset(&mut self) {
        self.state = DenoiseState::new();
        self.in_buf.fill(0.0);
        self.out_buf.fill(0.0);
        self.pos = 0;
        self.primed = false;
    }

    #[inline]
    fn process_sample(&mut self, input: f32) -> f32 {
        let out = if self.primed {
            self.out_buf[self.pos] / RNNOISE_SCALE
        } else {
            0.0
        };

        self.in_buf[self.pos] = (input * RNNOISE_SCALE).clamp(-32768.0, 32767.0);
        self.pos += 1;

        if self.pos >= RNNOISE_FRAME_SIZE {
            self.state.process_frame(&mut self.out_buf, &self.in_buf);
            self.pos = 0;
            self.primed = true;
        }

        if out.is_finite() { out } else { 0.0 }
    }
}

/// Real-time VoiceLab DSP processor chaining RNNoise AI noise suppression, pitch, modulation,
/// synthesis, grit, filters, and space, followed by a speech-gated RMS loudness matcher.
pub struct VoiceLabProcessor {
    params: VoiceLabParams,
    denoise_enabled: bool,
    denoiser: VoiceDenoiser,
    pitch: PitchShifter,
    ring_mod: RingModulator,
    vocoder: Vocoder,
    distortion: Distortion,
    bitcrusher: Bitcrusher,
    device_filter: DeviceFilter,
    modulation: Modulation,
    echo: EchoDelay,
    reverb: Reverb,
    de_esser: DeEsser,
    eq: VoiceEq,
    formant: FormantShifter,
    convolverb: ConvolutionReverb,
    dynamics: Dynamics,
    autotune: AutoTune,
    ambient: AmbientLayer,
    limiter: SoftLimiter,
    dry_rms_sq: f32,
    wet_rms_sq: f32,
    norm_gain: f32,
    env_coeff: f32,
    gain_coeff: f32,
}

impl VoiceLabProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let sr = if sample_rate.is_finite() {
            sample_rate.clamp(8000.0, 384_000.0)
        } else {
            48_000.0
        };
        let denoise_enabled = (sr - 48_000.0).abs() <= 1.0;
        if !denoise_enabled {
            log::warn!(
                "VoiceLab: sample rate is {} Hz (RNNoise requires 48000 Hz); bypassing AI denoiser",
                sr
            );
        }
        Self {
            params: VoiceLabParams::default(),
            denoise_enabled,
            denoiser: VoiceDenoiser::new(),
            pitch: PitchShifter::new(sr),
            ring_mod: RingModulator::new(sr),
            vocoder: Vocoder::new(sr),
            distortion: Distortion::new(sr),
            bitcrusher: Bitcrusher::new(),
            device_filter: DeviceFilter::new(sr),
            modulation: Modulation::new(sr),
            echo: EchoDelay::new(sr),
            reverb: Reverb::new(sr),
            de_esser: DeEsser::new(sr),
            eq: VoiceEq::new(sr),
            formant: FormantShifter::new(),
            convolverb: ConvolutionReverb::new(sr),
            dynamics: Dynamics::new(sr),
            autotune: AutoTune::new(sr),
            ambient: AmbientLayer::new(sr),
            limiter: SoftLimiter::new(0.95),
            dry_rms_sq: 0.0,
            wet_rms_sq: 0.0,
            norm_gain: 1.0,
            // ~50ms RMS loudness window and ~60ms smooth gain slewing (zero pumping)
            env_coeff: (-1.0 / (0.050 * sr)).exp(),
            gain_coeff: (-1.0 / (0.060 * sr)).exp(),
        }
    }

    pub fn params(&self) -> &VoiceLabParams {
        &self.params
    }

    pub fn set_params(&mut self, params: VoiceLabParams) {
        let sanitized = params.sanitized();
        if self.params != sanitized {
            self.convolverb.set_ir(sanitized.convolverb.ir);
            self.params = sanitized;
            self.reset_fx();
        }
    }

    /// Resets only the FX chain and loudness tracker without heap-allocating or unpriming RNNoise.
    pub fn reset_fx(&mut self) {
        self.pitch.reset();
        self.ring_mod.reset();
        self.vocoder.reset();
        self.distortion.reset();
        self.bitcrusher.reset();
        self.device_filter.reset();
        self.modulation.reset();
        self.echo.reset();
        self.reverb.reset();
        self.de_esser.reset();
        self.eq.reset();
        self.formant.reset();
        self.convolverb.reset();
        self.dynamics.reset();
        self.autotune.reset();
        self.ambient.reset();
        self.dry_rms_sq = 0.0;
        self.wet_rms_sq = 0.0;
        self.norm_gain = 1.0;
    }

    pub fn reset(&mut self) {
        self.denoiser.reset();
        self.reset_fx();
    }

    /// Loads one of the built-in presets by ID. Returns `true` if found.
    pub fn apply_preset(&mut self, preset_id: &str) -> bool {
        if let Some(preset) = builtin_presets().into_iter().find(|p| p.id == preset_id) {
            self.set_params(preset.params);
            true
        } else {
            false
        }
    }

    /// Lists all built-in presets.
    pub fn available_presets() -> Vec<VoiceLabPreset> {
        builtin_presets()
    }

    /// Processes a single mono sample through the VoiceLab DSP chain without allocating.
    #[inline]
    pub fn process_sample(&mut self, input: f32) -> f32 {
        let dry = if input.is_finite() { input } else { 0.0 };
        if !self.params.enabled {
            return dry;
        }

        // Run RNNoise AI noise suppression on the clean microphone signal BEFORE VoiceLab FX
        // so background fan/keyboard noise is removed without muting synthetic/deep voice FX.
        let clean_voice = if self.denoise_enabled {
            self.denoiser.process_sample(dry)
        } else {
            dry
        };

        let mut x = clean_voice;
        x = self.dynamics.process(x, &self.params.dynamics);
        x = self.de_esser.process(x, &self.params.de_esser);
        x = self.autotune.process(x, &self.params.autotune);
        x = self.pitch.process(x, &self.params.pitch);
        x = self.formant.process(x, &self.params.formant);
        x = self.vocoder.process(x, &self.params.vocoder);
        x = self.ring_mod.process(x, &self.params.ring_mod);
        x = self.distortion.process(x, &self.params.distortion);
        x = self.bitcrusher.process(x, &self.params.bitcrusher);
        x = self.device_filter.process(x, &self.params.device_filter);
        x = self.modulation.process(x, &self.params.modulation);
        x = self.echo.process(x, &self.params.echo);
        x = self.reverb.process(x, &self.params.reverb);
        x = self.convolverb.process(x, &self.params.convolverb);
        x = self.eq.process(x, &self.params.eq);
        x = self.ambient.process(x, &self.params.ambient);

        let raw_wet = if x.is_finite() { x } else { 0.0 };

        // Speech-gated RMS loudness matching: smoothly normalize wet output to match the
        // denoised microphone RMS while speaking so quiet FX (Vocoder, Telephone, Walkie-Talkie,
        // 8-Bit) and loud FX (Meme Mic, Demon, Megaphone) all come through at the same volume.
        let one_minus_env = 1.0 - self.env_coeff;
        self.dry_rms_sq =
            self.env_coeff * self.dry_rms_sq + one_minus_env * (clean_voice * clean_voice);
        self.wet_rms_sq = self.env_coeff * self.wet_rms_sq + one_minus_env * (raw_wet * raw_wet);
        if self.dry_rms_sq < 1e-20 || !self.dry_rms_sq.is_finite() {
            self.dry_rms_sq = 0.0;
        }
        if self.wet_rms_sq < 1e-20 || !self.wet_rms_sq.is_finite() {
            self.wet_rms_sq = 0.0;
        }

        let dry_rms = self.dry_rms_sq.sqrt();
        let wet_rms = self.wet_rms_sq.sqrt();
        // Only adapt gain during active speech (> -50 dBFS) so silence/room noise is never boosted
        // and echo/reverb tails decay naturally at the established voice level.
        if dry_rms > 0.003 && wet_rms > 0.0015 {
            let target_gain = (dry_rms / wet_rms).clamp(0.18, 4.5);
            self.norm_gain =
                self.gain_coeff * self.norm_gain + (1.0 - self.gain_coeff) * target_gain;
        }

        let wet = self.limiter.process(raw_wet * self.norm_gain);
        let dry_wet = sanitize_f32(self.params.dry_wet, 1.0, 0.0, 1.0);
        let out = clean_voice + (wet - clean_voice) * dry_wet;
        if out.is_finite() { out } else { 0.0 }
    }

    /// Processes an in-place buffer of mono samples.
    pub fn process_buffer(&mut self, samples: &mut [f32]) {
        for sample in samples.iter_mut() {
            *sample = self.process_sample(*sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::dsp::{AmbientKind, DistortionMode, IrPreset, MusicalScale, RingWaveform};
    use super::*;
    use std::f32::consts::TAU;

    fn sine_wave(len: usize, freq_hz: f32, sample_rate: f32) -> Vec<f32> {
        (0..len)
            .map(|i| 0.5 * (TAU * freq_hz * (i as f32) / sample_rate).sin())
            .collect()
    }

    fn max_abs_diff(a: &[f32], b: &[f32]) -> f32 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).abs())
            .fold(0.0_f32, f32::max)
    }

    #[test]
    fn bypass_leaves_audio_unchanged() {
        let mut proc = VoiceLabProcessor::new(48000.0);
        let input = sine_wave(1024, 220.0, 48000.0);
        let mut output = input.clone();
        proc.process_buffer(&mut output);
        assert!(max_abs_diff(&input, &output) < 1e-6);
    }

    #[test]
    fn all_builtin_presets_produce_finite_bounded_output() {
        let presets = builtin_presets();
        assert_eq!(presets.len(), 21);

        let input = sine_wave(1024, 220.0, 48000.0);
        for preset in presets {
            let mut proc = VoiceLabProcessor::new(48000.0);
            assert!(proc.apply_preset(&preset.id));

            let mut output = input.clone();
            proc.process_buffer(&mut output);

            for (idx, &sample) in output.iter().enumerate() {
                assert!(
                    sample.is_finite(),
                    "Preset '{}' produced non-finite sample at {}",
                    preset.id,
                    idx
                );
                assert!(
                    (-1.5..=1.5).contains(&sample),
                    "Preset '{}' sample {} out of bounds (-1.5..=1.5) at {}",
                    preset.id,
                    sample,
                    idx
                );
            }

            if preset.id != "clean" {
                assert!(
                    max_abs_diff(&input, &output) > 1e-3,
                    "Preset '{}' did not measurably modify audio",
                    preset.id
                );
            }
        }
    }

    #[test]
    fn unknown_preset_returns_false() {
        let mut proc = VoiceLabProcessor::new(48000.0);
        assert!(!proc.apply_preset("non_existent_preset"));
    }

    #[test]
    fn all_builtin_presets_are_volume_normalized() {
        let sr = 48000.0;
        let len = (sr * 0.6) as usize; // 600ms realistic vocal phrase
        let measure_start = (sr * 0.25) as usize; // measure steady-state after 250ms settle

        // Multi-harmonic speech-like waveform spanning vocal fundamentals + formants
        let make_speech = |target_rms: f32| -> Vec<f32> {
            let raw: Vec<f32> = (0..len)
                .map(|i| {
                    let t = i as f32 / sr;
                    0.45 * (TAU * 150.0 * t).sin()
                        + 0.30 * (TAU * 300.0 * t).sin()
                        + 0.25 * (TAU * 620.0 * t).sin()
                        + 0.18 * (TAU * 1250.0 * t).sin()
                        + 0.10 * (TAU * 2400.0 * t).sin()
                })
                .collect();
            let cur_rms = (raw.iter().map(|s| s * s).sum::<f32>() / raw.len() as f32).sqrt();
            let scale = target_rms / cur_rms;
            raw.into_iter().map(|s| s * scale).collect()
        };

        let rms = |buf: &[f32]| -> f32 {
            (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt()
        };

        for &level in &[0.06_f32, 0.20_f32] {
            let input = make_speech(level);
            let dry_rms = rms(&input[measure_start..]);

            for preset in builtin_presets() {
                let mut proc = VoiceLabProcessor::new(sr);
                assert!(proc.apply_preset(&preset.id));

                let mut output = input.clone();
                proc.process_buffer(&mut output);

                let out_rms = rms(&output[measure_start..]);
                let diff_db = 20.0 * (out_rms / dry_rms).log10();
                assert!(
                    diff_db.abs() <= 2.5,
                    "Preset '{}' at input RMS {:.2} drifted by {:.2} dB (dry={:.4}, out={:.4})",
                    preset.id,
                    level,
                    diff_db,
                    dry_rms,
                    out_rms
                );
            }
        }
    }

    #[test]
    fn individual_dsp_modules_modify_signal() {
        let input = sine_wave(1024, 330.0, 48000.0);

        let cases: Vec<(&str, VoiceLabParams)> = vec![
            (
                "pitch",
                VoiceLabParams {
                    enabled: true,
                    pitch: PitchShifterParams {
                        enabled: true,
                        semitones: 5.0,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "ring_mod",
                VoiceLabParams {
                    enabled: true,
                    ring_mod: RingModParams {
                        enabled: true,
                        freq_hz: 110.0,
                        waveform: RingWaveform::Sine,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "vocoder",
                VoiceLabParams {
                    enabled: true,
                    vocoder: VocoderParams {
                        enabled: true,
                        carrier_hz: 140.0,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "distortion",
                VoiceLabParams {
                    enabled: true,
                    distortion: DistortionParams {
                        enabled: true,
                        drive: 10.0,
                        mode: DistortionMode::HardClip,
                        tone_hz: 4000.0,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "bitcrusher",
                VoiceLabParams {
                    enabled: true,
                    bitcrusher: BitcrusherParams {
                        enabled: true,
                        bits: 4.0,
                        downsample: 8,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "device_filter",
                VoiceLabParams {
                    enabled: true,
                    device_filter: DeviceFilterParams {
                        enabled: true,
                        low_cut_hz: 800.0,
                        high_cut_hz: 2000.0,
                        q: 1.5,
                    },
                    ..Default::default()
                },
            ),
            (
                "modulation",
                VoiceLabParams {
                    enabled: true,
                    modulation: ModulationParams {
                        enabled: true,
                        rate_hz: 4.0,
                        depth_ms: 5.0,
                        feedback: 0.4,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "echo",
                VoiceLabParams {
                    enabled: true,
                    echo: EchoDelayParams {
                        enabled: true,
                        delay_ms: 10.0,
                        feedback: 0.5,
                        mix: 0.8,
                    },
                    ..Default::default()
                },
            ),
            (
                "reverb",
                VoiceLabParams {
                    enabled: true,
                    reverb: ReverbParams {
                        enabled: true,
                        room_size: 0.8,
                        damping: 0.3,
                        mix: 0.8,
                    },
                    ..Default::default()
                },
            ),
            (
                "de_esser",
                VoiceLabParams {
                    enabled: true,
                    de_esser: DeEsserParams {
                        enabled: true,
                        freq_hz: 6800.0,
                        threshold: 0.02,
                        amount: 0.8,
                    },
                    ..Default::default()
                },
            ),
            (
                "eq",
                VoiceLabParams {
                    enabled: true,
                    eq: VoiceEqParams {
                        enabled: true,
                        low_gain_db: 6.0,
                        mid_gain_db: -4.0,
                        high_gain_db: 4.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "formant",
                VoiceLabParams {
                    enabled: true,
                    formant: FormantParams {
                        enabled: true,
                        shift_semitones: 3.0,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "convolverb",
                VoiceLabParams {
                    enabled: true,
                    convolverb: ConvolverbParams {
                        enabled: true,
                        ir: IrPreset::Cathedral,
                        mix: 0.8,
                    },
                    ..Default::default()
                },
            ),
            (
                "dynamics",
                VoiceLabParams {
                    enabled: true,
                    dynamics: DynamicsParams {
                        enabled: true,
                        gate_threshold_db: -45.0,
                        comp_threshold_db: -20.0,
                        comp_ratio: 4.0,
                        makeup_db: 3.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "autotune",
                VoiceLabParams {
                    enabled: true,
                    autotune: AutoTuneParams {
                        enabled: true,
                        key: 0,
                        scale: MusicalScale::Minor,
                        retune_speed: 0.9,
                        mix: 1.0,
                    },
                    ..Default::default()
                },
            ),
            (
                "ambient",
                VoiceLabParams {
                    enabled: true,
                    ambient: AmbientParams {
                        enabled: true,
                        kind: AmbientKind::RadioStatic,
                        level: 0.1,
                    },
                    ..Default::default()
                },
            ),
        ];

        for (name, params) in cases {
            let mut proc = VoiceLabProcessor::new(48000.0);
            proc.set_params(params);
            let mut output = input.clone();
            proc.process_buffer(&mut output);
            assert!(
                max_abs_diff(&input, &output) > 1e-3,
                "Module '{}' failed to modify signal",
                name
            );
        }
    }
}
