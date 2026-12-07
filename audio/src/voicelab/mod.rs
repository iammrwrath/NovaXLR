pub mod dsp;
pub mod engine;
pub mod presets;

use serde::{Deserialize, Serialize};

use self::dsp::{
    Bitcrusher, BitcrusherParams, DeviceFilter, DeviceFilterParams, Distortion, DistortionParams,
    EchoDelay, EchoDelayParams, Modulation, ModulationParams, PitchShifter, PitchShifterParams,
    Reverb, ReverbParams, RingModParams, RingModulator, SoftLimiter, Vocoder, VocoderParams,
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
        }
    }
}

/// Real-time VoiceLab DSP processor chaining pitch, modulation, synthesis, grit, filters, and space.
pub struct VoiceLabProcessor {
    params: VoiceLabParams,
    pitch: PitchShifter,
    ring_mod: RingModulator,
    vocoder: Vocoder,
    distortion: Distortion,
    bitcrusher: Bitcrusher,
    device_filter: DeviceFilter,
    modulation: Modulation,
    echo: EchoDelay,
    reverb: Reverb,
    limiter: SoftLimiter,
}

impl VoiceLabProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            params: VoiceLabParams::default(),
            pitch: PitchShifter::new(sr),
            ring_mod: RingModulator::new(sr),
            vocoder: Vocoder::new(sr),
            distortion: Distortion::new(sr),
            bitcrusher: Bitcrusher::new(),
            device_filter: DeviceFilter::new(sr),
            modulation: Modulation::new(sr),
            echo: EchoDelay::new(sr),
            reverb: Reverb::new(sr),
            limiter: SoftLimiter::new(1.0),
        }
    }

    pub fn params(&self) -> &VoiceLabParams {
        &self.params
    }

    pub fn set_params(&mut self, params: VoiceLabParams) {
        self.params = params;
    }

    pub fn reset(&mut self) {
        self.pitch.reset();
        self.ring_mod.reset();
        self.vocoder.reset();
        self.distortion.reset();
        self.bitcrusher.reset();
        self.device_filter.reset();
        self.modulation.reset();
        self.echo.reset();
        self.reverb.reset();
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

        let mut x = dry;
        x = self.pitch.process(x, &self.params.pitch);
        x = self.vocoder.process(x, &self.params.vocoder);
        x = self.ring_mod.process(x, &self.params.ring_mod);
        x = self.distortion.process(x, &self.params.distortion);
        x = self.bitcrusher.process(x, &self.params.bitcrusher);
        x = self.device_filter.process(x, &self.params.device_filter);
        x = self.modulation.process(x, &self.params.modulation);
        x = self.echo.process(x, &self.params.echo);
        x = self.reverb.process(x, &self.params.reverb);

        let wet = self.limiter.process(x);
        let dry_wet = self.params.dry_wet.clamp(0.0, 1.0);
        dry + (wet - dry) * dry_wet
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
    use super::dsp::{DistortionMode, RingWaveform};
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
        assert_eq!(presets.len(), 16);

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
