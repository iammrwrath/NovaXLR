use serde::{Deserialize, Serialize};

use super::VoiceLabParams;
use super::dsp::{
    AmbientKind, AmbientParams, AutoTuneParams, BitcrusherParams, ConvolverbParams, DeEsserParams,
    DeviceFilterParams, DistortionMode, DistortionParams, DynamicsParams, EchoDelayParams,
    FormantParams, IrPreset, ModulationParams, MusicalScale, PitchShifterParams, ReverbParams,
    RingModParams, RingWaveform, VocoderParams, VoiceEqParams,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceLabPreset {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    pub params: VoiceLabParams,
}

/// Returns the 21 built-in NovaXLR VoiceLab DSP presets (GoXLR Mini & Full compatible).
pub fn builtin_presets() -> Vec<VoiceLabPreset> {
    vec![
        VoiceLabPreset {
            id: "clean".to_string(),
            name: "Clean / Bypass".to_string(),
            category: "Utility".to_string(),
            description: "Unprocessed microphone signal with VoiceLab bypassed.".to_string(),
            params: VoiceLabParams::default(),
        },
        VoiceLabPreset {
            id: "chipmunk".to_string(),
            name: "Chipmunk".to_string(),
            category: "Characters".to_string(),
            description: "High-pitched +8 semitone cartoon voice with clean sibilance control."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6800.0,
                    threshold: 0.05,
                    amount: 0.70,
                },
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: 8.0,
                    mix: 1.0,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: -3.0,
                    mid_gain_db: 2.0,
                    high_gain_db: -1.5,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "titan".to_string(),
            name: "Titan / Giant".to_string(),
            category: "Characters".to_string(),
            description: "Deep -6 semitone booming voice with sub-bass weight and cavern tail."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: -6.0,
                    mix: 0.92,
                },
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.72,
                    damping: 0.55,
                    mix: 0.30,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: 4.5,
                    mid_gain_db: 1.5,
                    high_gain_db: -2.0,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "demon".to_string(),
            name: "Demon".to_string(),
            category: "Characters".to_string(),
            description: "Sub-pitched dark voice with ring grit, saturation, and hall decay."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6200.0,
                    threshold: 0.06,
                    amount: 0.60,
                },
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: -7.5,
                    mix: 0.85,
                },
                ring_mod: RingModParams {
                    enabled: true,
                    freq_hz: 45.0,
                    waveform: RingWaveform::Sine,
                    mix: 0.25,
                },
                distortion: DistortionParams {
                    enabled: true,
                    drive: 5.5,
                    mode: DistortionMode::SoftClip,
                    tone_hz: 3200.0,
                    mix: 0.45,
                },
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.85,
                    damping: 0.45,
                    mix: 0.40,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: 5.0,
                    mid_gain_db: 1.0,
                    high_gain_db: -3.0,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "anime_high".to_string(),
            name: "Anime High".to_string(),
            category: "Characters".to_string(),
            description: "Bright +4.5 semitone vocal lift with de-esser and studio polish."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 7000.0,
                    threshold: 0.05,
                    amount: 0.65,
                },
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: 4.5,
                    mix: 0.95,
                },
                modulation: ModulationParams {
                    enabled: true,
                    rate_hz: 1.8,
                    depth_ms: 2.5,
                    feedback: 0.20,
                    mix: 0.20,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: -2.0,
                    mid_gain_db: 2.5,
                    high_gain_db: 2.0,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "cyber_robot".to_string(),
            name: "Cyber Robot".to_string(),
            category: "Sci-Fi & Robot".to_string(),
            description: "Metallic square-carrier ring modulation with crisp vocal bite."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                ring_mod: RingModParams {
                    enabled: true,
                    freq_hz: 95.0,
                    waveform: RingWaveform::Square,
                    mix: 0.65,
                },
                modulation: ModulationParams {
                    enabled: true,
                    rate_hz: 4.5,
                    depth_ms: 3.5,
                    feedback: 0.55,
                    mix: 0.35,
                },
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 220.0,
                    high_cut_hz: 4800.0,
                    q: 1.1,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "scifi_vocoder".to_string(),
            name: "Sci-Fi Vocoder".to_string(),
            category: "Sci-Fi & Robot".to_string(),
            description: "8-band sawtooth synthesizer vocoder with space ambience.".to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                vocoder: VocoderParams {
                    enabled: true,
                    carrier_hz: 115.0,
                    mix: 0.85,
                },
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.55,
                    damping: 0.35,
                    mix: 0.25,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "alien".to_string(),
            name: "Alien".to_string(),
            category: "Sci-Fi & Robot".to_string(),
            description: "Rapid flanger warble, pitch shift, and extraterrestrial ring mod."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: 3.0,
                    mix: 0.75,
                },
                ring_mod: RingModParams {
                    enabled: true,
                    freq_hz: 180.0,
                    waveform: RingWaveform::Sine,
                    mix: 0.45,
                },
                modulation: ModulationParams {
                    enabled: true,
                    rate_hz: 7.5,
                    depth_ms: 6.5,
                    feedback: 0.65,
                    mix: 0.55,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "retro_8bit".to_string(),
            name: "8-Bit Retro".to_string(),
            category: "Sci-Fi & Robot".to_string(),
            description: "Quantized chiptune bitcrusher and sample-rate decimation.".to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                bitcrusher: BitcrusherParams {
                    enabled: true,
                    bits: 5.0,
                    downsample: 6,
                    mix: 0.90,
                },
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 250.0,
                    high_cut_hz: 5200.0,
                    q: 0.8,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "megaphone".to_string(),
            name: "Megaphone".to_string(),
            category: "Devices".to_string(),
            description: "Midrange horn projection with punchy overdrive and slapback.".to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                distortion: DistortionParams {
                    enabled: true,
                    drive: 4.5,
                    mode: DistortionMode::SoftClip,
                    tone_hz: 3600.0,
                    mix: 0.50,
                },
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 550.0,
                    high_cut_hz: 2900.0,
                    q: 1.4,
                },
                echo: EchoDelayParams {
                    enabled: true,
                    delay_ms: 65.0,
                    feedback: 0.15,
                    mix: 0.20,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "walkie_talkie".to_string(),
            name: "Walkie-Talkie".to_string(),
            category: "Devices".to_string(),
            description: "Tight tactical comms bandpass with slight squelch crunch.".to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                distortion: DistortionParams {
                    enabled: true,
                    drive: 3.5,
                    mode: DistortionMode::HardClip,
                    tone_hz: 2800.0,
                    mix: 0.40,
                },
                bitcrusher: BitcrusherParams {
                    enabled: true,
                    bits: 9.0,
                    downsample: 3,
                    mix: 0.35,
                },
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 650.0,
                    high_cut_hz: 2400.0,
                    q: 1.6,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "vintage_radio".to_string(),
            name: "Vintage Radio".to_string(),
            category: "Devices".to_string(),
            description: "Warm 1940s broadcast tube saturation and narrow AM bandwidth."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                distortion: DistortionParams {
                    enabled: true,
                    drive: 2.8,
                    mode: DistortionMode::SoftClip,
                    tone_hz: 2600.0,
                    mix: 0.45,
                },
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 380.0,
                    high_cut_hz: 2500.0,
                    q: 1.1,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "telephone".to_string(),
            name: "Telephone".to_string(),
            category: "Devices".to_string(),
            description: "Classic narrowband 300 Hz - 3.2 kHz PSTN handset filter.".to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 320.0,
                    high_cut_hz: 3100.0,
                    q: 1.2,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "cave_echo".to_string(),
            name: "Cave Echo".to_string(),
            category: "Spaces".to_string(),
            description: "Long rhythmic cavern echoes with deep stone reverb.".to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                echo: EchoDelayParams {
                    enabled: true,
                    delay_ms: 280.0,
                    feedback: 0.50,
                    mix: 0.45,
                },
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.88,
                    damping: 0.35,
                    mix: 0.50,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "cathedral".to_string(),
            name: "Cathedral".to_string(),
            category: "Spaces".to_string(),
            description: "Lush expansive hall tail for dramatic cinematic announcements."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.94,
                    damping: 0.25,
                    mix: 0.62,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "meme_mic".to_string(),
            name: "Overdriven Meme Mic".to_string(),
            category: "Memes & Fun".to_string(),
            description: "Chaotic overdriven fuzz, lo-fi bitcrush, and crispy midrange."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                distortion: DistortionParams {
                    enabled: true,
                    drive: 18.0,
                    mode: DistortionMode::Fuzz,
                    tone_hz: 4200.0,
                    mix: 0.85,
                },
                bitcrusher: BitcrusherParams {
                    enabled: true,
                    bits: 6.0,
                    downsample: 4,
                    mix: 0.55,
                },
                device_filter: DeviceFilterParams {
                    enabled: true,
                    low_cut_hz: 240.0,
                    high_cut_hz: 4600.0,
                    q: 1.2,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "studio_broadcast".to_string(),
            name: "Studio Broadcast".to_string(),
            category: "Utility".to_string(),
            description: "Warm radio-host presence with RNNoise, de-esser, studio IR room, and 3-band EQ."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6800.0,
                    threshold: 0.055,
                    amount: 0.65,
                },
                dynamics: DynamicsParams {
                    enabled: true,
                    gate_threshold_db: -46.0,
                    comp_threshold_db: -18.0,
                    comp_ratio: 3.2,
                    makeup_db: 2.5,
                },
                convolverb: ConvolverbParams {
                    enabled: true,
                    ir: IrPreset::StudioRoom,
                    mix: 0.16,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: 3.5,
                    mid_gain_db: 2.0,
                    high_gain_db: 2.5,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "gender_fem".to_string(),
            name: "Femme Voice".to_string(),
            category: "Characters".to_string(),
            description: "Clean +3.5 semitone WSOLA pitch + spectral formant lift and de-esser."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 7000.0,
                    threshold: 0.05,
                    amount: 0.70,
                },
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: 3.5,
                    mix: 1.0,
                },
                formant: FormantParams {
                    enabled: true,
                    shift_semitones: 2.5,
                    mix: 0.85,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: -3.5,
                    mid_gain_db: 2.5,
                    high_gain_db: 2.0,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "gender_masc".to_string(),
            name: "Deep Masc".to_string(),
            category: "Characters".to_string(),
            description: "Clean -3.5 semitone WSOLA pitch + deeper spectral formant and chest warmth."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6400.0,
                    threshold: 0.06,
                    amount: 0.55,
                },
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: -3.5,
                    mix: 1.0,
                },
                formant: FormantParams {
                    enabled: true,
                    shift_semitones: -2.5,
                    mix: 0.85,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: 4.0,
                    mid_gain_db: 1.0,
                    high_gain_db: -1.5,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "ghost_cathedral".to_string(),
            name: "Phantom / Ghost".to_string(),
            category: "Spaces".to_string(),
            description: "Haunting -2 semitone whisper with cathedral IR convolution and eerie echo."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6500.0,
                    threshold: 0.05,
                    amount: 0.65,
                },
                pitch: PitchShifterParams {
                    enabled: true,
                    semitones: -2.0,
                    mix: 0.70,
                },
                echo: EchoDelayParams {
                    enabled: true,
                    delay_ms: 210.0,
                    feedback: 0.32,
                    mix: 0.18,
                },
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.88,
                    damping: 0.40,
                    mix: 0.32,
                },
                convolverb: ConvolverbParams {
                    enabled: true,
                    ir: IrPreset::Cathedral,
                    mix: 0.35,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: -2.0,
                    mid_gain_db: 1.5,
                    high_gain_db: -2.5,
                },
                ambient: AmbientParams {
                    enabled: true,
                    kind: AmbientKind::CaveWind,
                    level: 0.035,
                },
                ..Default::default()
            },
        },
        VoiceLabPreset {
            id: "autotune_cyber".to_string(),
            name: "Hard-Tune / AutoTune".to_string(),
            category: "Sci-Fi & Robot".to_string(),
            description: "Real-time software AutoTune snapped to C Minor with studio polish (works on GoXLR Mini & Full)."
                .to_string(),
            params: VoiceLabParams {
                enabled: true,
                dry_wet: 1.0,
                dynamics: DynamicsParams {
                    enabled: true,
                    gate_threshold_db: -48.0,
                    comp_threshold_db: -16.0,
                    comp_ratio: 3.5,
                    makeup_db: 2.0,
                },
                de_esser: DeEsserParams {
                    enabled: true,
                    freq_hz: 6800.0,
                    threshold: 0.055,
                    amount: 0.65,
                },
                autotune: AutoTuneParams {
                    enabled: true,
                    key: 0,
                    scale: MusicalScale::Minor,
                    retune_speed: 0.92,
                    mix: 1.0,
                },
                reverb: ReverbParams {
                    enabled: true,
                    room_size: 0.45,
                    damping: 0.50,
                    mix: 0.16,
                },
                eq: VoiceEqParams {
                    enabled: true,
                    low_gain_db: 1.5,
                    mid_gain_db: 2.0,
                    high_gain_db: 2.5,
                },
                ..Default::default()
            },
        },
    ]
}
