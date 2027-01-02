/**
 * Curated NovaXLR VoiceLab FX Presets.
 *
 * Each preset provides:
 * - `hardware`: GoXLR hardware DSP parameters mapped to goxlr-utility IPC commands
 * - `software`: Matching parameters for the Rust software DSP VoiceLab engine (`goxlr-audio::voicelab`)
 */

export const VOICELAB_CATEGORIES = [
    "All",
    "Utility",
    "Characters",
    "Sci-Fi & Robot",
    "Devices",
    "Spaces",
    "Memes & Fun",
];

export const VOICELAB_PRESETS = [
    {
        id: "clean",
        name: "Clean / Bypass",
        category: "Utility",
        description: "Reset all voice effects to clean, unprocessed microphone audio.",
        hardware: {
            fxEnabled: false,
            reverb: { style: "Library", amount: 0 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: false, style: "Megaphone", amount: 0, postGain: 0 },
            robot: { enabled: false, style: "Robot1", waveform: 0, pulseWidth: 50, dryMix: -36 },
            hardTune: { enabled: false, style: "Natural", amount: 0, rate: 0, window: 0 },
        },
        software: {
            enabled: false,
            dry_wet: 1.0,
        },
    },
    {
        id: "chipmunk",
        name: "Chipmunk",
        category: "Characters",
        description: "High-pitched +8 semitone cartoon voice with bright formant lift.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 8 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 8, character: 75 },
            gender: { style: "Wide", amount: 28 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            de_esser: { enabled: true, freq_hz: 6800.0, threshold: 0.05, amount: 0.7 },
            pitch: { enabled: true, semitones: 8.0, mix: 1.0 },
            eq: { enabled: true, low_gain_db: -3.0, mid_gain_db: 2.0, high_gain_db: -1.5 },
        },
    },
    {
        id: "titan",
        name: "Titan / Giant",
        category: "Characters",
        description: "Deep -6 semitone booming voice with dark cavern weight.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "DarkBloom", amount: 32, decay: 1800 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: -6, character: 30 },
            gender: { style: "Wide", amount: -32 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            pitch: { enabled: true, semitones: -6.0, mix: 0.92 },
            reverb: { enabled: true, room_size: 0.72, damping: 0.55, mix: 0.3 },
            eq: { enabled: true, low_gain_db: 4.5, mid_gain_db: 1.5, high_gain_db: -2.0 },
        },
    },
    {
        id: "demon",
        name: "Demon",
        category: "Characters",
        description: "Sub-pitched dark voice with metallic grit, saturation, and hall decay.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Chapel", amount: 42, decay: 2600 },
            echo: { style: "ClassicSlap", amount: 18, feedback: 22 },
            pitch: { style: "Wide", amount: -8, character: 20 },
            gender: { style: "Wide", amount: -40 },
            megaphone: { enabled: true, style: "Overdrive", amount: 35, postGain: 2 },
            robot: { enabled: true, style: "Robot2", waveform: 1, pulseWidth: 45, dryMix: -10 },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            de_esser: { enabled: true, freq_hz: 6200.0, threshold: 0.06, amount: 0.6 },
            pitch: { enabled: true, semitones: -7.5, mix: 0.85 },
            ring_mod: { enabled: true, freq_hz: 45.0, waveform: "Sine", mix: 0.25 },
            distortion: { enabled: true, drive: 5.5, mode: "SoftClip", tone_hz: 3200.0, mix: 0.45 },
            reverb: { enabled: true, room_size: 0.85, damping: 0.45, mix: 0.4 },
            eq: { enabled: true, low_gain_db: 5.0, mid_gain_db: 1.0, high_gain_db: -3.0 },
        },
    },
    {
        id: "anime_high",
        name: "Anime High",
        category: "Characters",
        description: "Bright +4.5 semitone vocal lift with clean studio polish.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "RealPlate", amount: 14, decay: 900 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 5, character: 82 },
            gender: { style: "Medium", amount: 18 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            de_esser: { enabled: true, freq_hz: 7000.0, threshold: 0.05, amount: 0.65 },
            pitch: { enabled: true, semitones: 4.5, mix: 0.95 },
            modulation: { enabled: true, rate_hz: 1.8, depth_ms: 2.5, feedback: 0.2, mix: 0.2 },
            eq: { enabled: true, low_gain_db: -2.0, mid_gain_db: 2.5, high_gain_db: 2.0 },
        },
    },
    {
        id: "cyber_robot",
        name: "Cyber Robot",
        category: "Sci-Fi & Robot",
        description: "Metallic square-carrier robot modulation with crisp vocal bite.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "MusicClub", amount: 15 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: false },
            robot: { enabled: true, style: "Robot1", waveform: 2, pulseWidth: 50, dryMix: -24 },
            hardTune: { enabled: true, style: "Hard", amount: 85, rate: 95, window: 120 },
        },
        software: {
            enabled: true,
            ring_mod: { enabled: true, freq_hz: 95.0, waveform: "Square", mix: 0.65 },
            modulation: { enabled: true, rate_hz: 4.5, depth_ms: 3.5, feedback: 0.55, mix: 0.35 },
            device_filter: { enabled: true, low_cut_hz: 220.0, high_cut_hz: 4800.0, q: 1.1 },
        },
    },
    {
        id: "scifi_vocoder",
        name: "Sci-Fi Vocoder",
        category: "Sci-Fi & Robot",
        description: "Synthesized sawtooth vocoder texture with subtle space ambience.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "DarkBloom", amount: 26 },
            echo: { style: "Eighth", amount: 12, feedback: 20 },
            pitch: { style: "Wide", amount: 0, character: 60 },
            gender: { style: "Medium", amount: -6 },
            megaphone: { enabled: false },
            robot: { enabled: true, style: "Robot3", waveform: 1, pulseWidth: 65, dryMix: -30 },
            hardTune: { enabled: true, style: "Hard", amount: 100, rate: 100, window: 60 },
        },
        software: {
            enabled: true,
            vocoder: { enabled: true, carrier_hz: 115.0, mix: 0.85 },
            reverb: { enabled: true, room_size: 0.55, damping: 0.35, mix: 0.25 },
        },
    },
    {
        id: "alien",
        name: "Alien",
        category: "Sci-Fi & Robot",
        description: "Rapid flanger warble, +3 semitone lift, and extraterrestrial ring mod.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "DarkBloom", amount: 30 },
            echo: { style: "PingPong", amount: 24, feedback: 45 },
            pitch: { style: "Wide", amount: 3, character: 85 },
            gender: { style: "Wide", amount: 22 },
            megaphone: { enabled: false },
            robot: { enabled: true, style: "Robot2", waveform: 0, pulseWidth: 30, dryMix: -16 },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            pitch: { enabled: true, semitones: 3.0, mix: 0.75 },
            ring_mod: { enabled: true, freq_hz: 180.0, waveform: "Sine", mix: 0.45 },
            modulation: { enabled: true, rate_hz: 7.5, depth_ms: 6.5, feedback: 0.65, mix: 0.55 },
        },
    },
    {
        id: "retro_8bit",
        name: "8-Bit Retro",
        category: "Sci-Fi & Robot",
        description: "Quantized chiptune bitcrusher and sample-rate decimation.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 6 },
            echo: { style: "ClassicSlap", amount: 16, feedback: 20 },
            pitch: { style: "Wide", amount: 2, character: 40 },
            gender: { style: "Narrow", amount: 0 },
            megaphone: { enabled: true, style: "BuzzCutt", amount: 45, postGain: 0 },
            robot: { enabled: true, style: "Robot1", waveform: 2, pulseWidth: 25, dryMix: -18 },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            bitcrusher: { enabled: true, bits: 5.0, downsample: 6, mix: 0.9 },
            device_filter: { enabled: true, low_cut_hz: 250.0, high_cut_hz: 5200.0, q: 0.8 },
        },
    },
    {
        id: "megaphone",
        name: "Megaphone",
        category: "Devices",
        description: "Midrange bullhorn projection with punchy overdrive and slapback.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 10 },
            echo: { style: "ClassicSlap", amount: 18, feedback: 15 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: true, style: "Megaphone", amount: 72, postGain: 3 },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            distortion: { enabled: true, drive: 4.5, mode: "SoftClip", tone_hz: 3600.0, mix: 0.5 },
            device_filter: { enabled: true, low_cut_hz: 550.0, high_cut_hz: 2900.0, q: 1.4 },
            echo: { enabled: true, delay_ms: 65.0, feedback: 0.15, mix: 0.2 },
        },
    },
    {
        id: "walkie_talkie",
        name: "Walkie-Talkie",
        category: "Devices",
        description: "Tight tactical comms bandpass with slight squelch crunch.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 0 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: true, style: "Radio", amount: 78, postGain: 2 },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            distortion: { enabled: true, drive: 3.5, mode: "HardClip", tone_hz: 2800.0, mix: 0.4 },
            bitcrusher: { enabled: true, bits: 9.0, downsample: 3, mix: 0.35 },
            device_filter: { enabled: true, low_cut_hz: 650.0, high_cut_hz: 2400.0, q: 1.6 },
        },
    },
    {
        id: "vintage_radio",
        name: "Vintage Radio",
        category: "Devices",
        description: "Warm 1940s broadcast tube saturation and narrow AM bandwidth.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "RealPlate", amount: 12 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: -4 },
            megaphone: { enabled: true, style: "Tweed", amount: 55, postGain: 1 },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            distortion: { enabled: true, drive: 2.8, mode: "SoftClip", tone_hz: 2600.0, mix: 0.45 },
            device_filter: { enabled: true, low_cut_hz: 380.0, high_cut_hz: 2500.0, q: 1.1 },
        },
    },
    {
        id: "telephone",
        name: "Telephone",
        category: "Devices",
        description: "Classic narrowband 300 Hz - 3.2 kHz PSTN handset filter.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 0 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: true, style: "OnThePhone", amount: 65, postGain: 2 },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            device_filter: { enabled: true, low_cut_hz: 320.0, high_cut_hz: 3100.0, q: 1.2 },
        },
    },
    {
        id: "cave_echo",
        name: "Cave Echo",
        category: "Spaces",
        description: "Long rhythmic cavern echoes with deep stone reverb.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "DarkBloom", amount: 52, decay: 2800 },
            echo: { style: "MultiTap", amount: 42, feedback: 52, tempo: 110 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            echo: { enabled: true, delay_ms: 280.0, feedback: 0.5, mix: 0.45 },
            reverb: { enabled: true, room_size: 0.88, damping: 0.35, mix: 0.5 },
        },
    },
    {
        id: "cathedral",
        name: "Cathedral",
        category: "Spaces",
        description: "Lush expansive hall tail for dramatic cinematic announcements.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Chapel", amount: 68, decay: 3800 },
            echo: { style: "Quarter", amount: 14, feedback: 24, tempo: 95 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            reverb: { enabled: true, room_size: 0.94, damping: 0.25, mix: 0.62 },
        },
    },
    {
        id: "meme_mic",
        name: "Overdriven Meme Mic",
        category: "Memes & Fun",
        description: "Chaotic overdriven fuzz, lo-fi bitcrush, and crispy midrange.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 4 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: true, style: "Overdrive", amount: 95, postGain: 6 },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            distortion: { enabled: true, drive: 18.0, mode: "Fuzz", tone_hz: 4200.0, mix: 0.85 },
            bitcrusher: { enabled: true, bits: 6.0, downsample: 4, mix: 0.55 },
            device_filter: { enabled: true, low_cut_hz: 240.0, high_cut_hz: 4600.0, q: 1.2 },
        },
    },
    {
        id: "studio_broadcast",
        name: "Studio Broadcast",
        category: "Utility",
        description: "Warm radio-host presence with RNNoise, de-esser, and studio 3-band EQ.",
        hardware: {
            fxEnabled: false,
            reverb: { style: "Library", amount: 6 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            dynamics: { enabled: true, gate_threshold_db: -46.0, comp_threshold_db: -18.0, comp_ratio: 3.2, makeup_db: 2.5 },
            de_esser: { enabled: true, freq_hz: 6800.0, threshold: 0.055, amount: 0.65 },
            convolverb: { enabled: true, ir: "StudioRoom", mix: 0.16 },
            eq: { enabled: true, low_gain_db: 3.5, mid_gain_db: 2.0, high_gain_db: 2.5 },
        },
    },
    {
        id: "gender_fem",
        name: "Femme Voice",
        category: "Characters",
        description: "Clean +3.5 semitone WSOLA pitch + spectral formant lift and de-esser.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "RealPlate", amount: 10, decay: 800 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 4, character: 72 },
            gender: { style: "Medium", amount: 22 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            de_esser: { enabled: true, freq_hz: 7000.0, threshold: 0.05, amount: 0.7 },
            pitch: { enabled: true, semitones: 3.5, mix: 1.0 },
            formant: { enabled: true, shift_semitones: 2.5, mix: 0.85 },
            eq: { enabled: true, low_gain_db: -3.5, mid_gain_db: 2.5, high_gain_db: 2.0 },
        },
    },
    {
        id: "gender_masc",
        name: "Deep Masc",
        category: "Characters",
        description: "Clean -3.5 semitone WSOLA pitch + deeper spectral formant and chest warmth.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Library", amount: 10, decay: 900 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: -4, character: 38 },
            gender: { style: "Medium", amount: -22 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            de_esser: { enabled: true, freq_hz: 6400.0, threshold: 0.06, amount: 0.55 },
            pitch: { enabled: true, semitones: -3.5, mix: 1.0 },
            formant: { enabled: true, shift_semitones: -2.5, mix: 0.85 },
            eq: { enabled: true, low_gain_db: 4.0, mid_gain_db: 1.0, high_gain_db: -1.5 },
        },
    },
    {
        id: "ghost_cathedral",
        name: "Phantom / Ghost",
        category: "Spaces",
        description: "Haunting -2 semitone whisper with cathedral IR convolution and eerie echo.",
        hardware: {
            fxEnabled: true,
            reverb: { style: "Chapel", amount: 55, decay: 3200 },
            echo: { style: "ClassicSlap", amount: 26, feedback: 38 },
            pitch: { style: "Wide", amount: -2, character: 42 },
            gender: { style: "Medium", amount: -10 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: false },
        },
        software: {
            enabled: true,
            de_esser: { enabled: true, freq_hz: 6500.0, threshold: 0.05, amount: 0.65 },
            pitch: { enabled: true, semitones: -2.0, mix: 0.7 },
            echo: { enabled: true, delay_ms: 210.0, feedback: 0.32, mix: 0.18 },
            reverb: { enabled: true, room_size: 0.88, damping: 0.4, mix: 0.32 },
            convolverb: { enabled: true, ir: "Cathedral", mix: 0.35 },
            eq: { enabled: true, low_gain_db: -2.0, mid_gain_db: 1.5, high_gain_db: -2.5 },
            ambient: { enabled: true, kind: "CaveWind", level: 0.035 },
        },
    },
    {
        id: "autotune_cyber",
        name: "Hard-Tune / AutoTune",
        category: "Sci-Fi & Robot",
        description: "Real-time software AutoTune snapped to C Minor with studio polish (works on GoXLR Mini & Full).",
        hardware: {
            fxEnabled: true,
            reverb: { style: "RealPlate", amount: 16, decay: 900 },
            echo: { style: "Quarter", amount: 0, feedback: 0 },
            pitch: { style: "Wide", amount: 0, character: 50 },
            gender: { style: "Medium", amount: 0 },
            megaphone: { enabled: false },
            robot: { enabled: false },
            hardTune: { enabled: true, style: "Natural", amount: 90, rate: 95, window: 150 },
        },
        software: {
            enabled: true,
            dynamics: { enabled: true, gate_threshold_db: -48.0, comp_threshold_db: -16.0, comp_ratio: 3.5, makeup_db: 2.0 },
            de_esser: { enabled: true, freq_hz: 6800.0, threshold: 0.055, amount: 0.65 },
            autotune: { enabled: true, key: 0, scale: "Minor", retune_speed: 0.92, mix: 1.0 },
            reverb: { enabled: true, room_size: 0.45, damping: 0.5, mix: 0.16 },
            eq: { enabled: true, low_gain_db: 1.5, mid_gain_db: 2.0, high_gain_db: 2.5 },
        },
    },
];

/**
 * Applies a VoiceLab preset's hardware GoXLR settings to the active device via websocket.
 */
export async function applyHardwareVoicePreset(websocket, serial, preset) {
    if (!serial || !preset || !preset.hardware) {
        return;
    }

    const hw = preset.hardware;
    const commands = [];

    // Ensure HardTune is disabled while setting continuous Pitch semitones (-24..24)
    if (hw.hardTune) {
        commands.push({ SetHardTuneEnabled: false });
    }

    if (hw.reverb) {
        if (hw.reverb.style !== undefined) commands.push({ SetReverbStyle: hw.reverb.style });
        if (hw.reverb.amount !== undefined) commands.push({ SetReverbAmount: hw.reverb.amount });
        if (hw.reverb.decay !== undefined) commands.push({ SetReverbDecay: hw.reverb.decay });
    }

    if (hw.echo) {
        if (hw.echo.style !== undefined) commands.push({ SetEchoStyle: hw.echo.style });
        if (hw.echo.amount !== undefined) commands.push({ SetEchoAmount: hw.echo.amount });
        if (hw.echo.feedback !== undefined) commands.push({ SetEchoFeedback: hw.echo.feedback });
        if (hw.echo.tempo !== undefined) commands.push({ SetEchoTempo: hw.echo.tempo });
    }

    if (hw.pitch) {
        if (hw.pitch.style !== undefined) commands.push({ SetPitchStyle: hw.pitch.style });
        if (hw.pitch.amount !== undefined) commands.push({ SetPitchAmount: hw.pitch.amount });
        if (hw.pitch.character !== undefined) commands.push({ SetPitchCharacter: hw.pitch.character });
    }

    if (hw.hardTune && hw.hardTune.enabled) {
        if (hw.hardTune.style !== undefined) commands.push({ SetHardTuneStyle: hw.hardTune.style });
        if (hw.hardTune.amount !== undefined) commands.push({ SetHardTuneAmount: hw.hardTune.amount });
        if (hw.hardTune.rate !== undefined) commands.push({ SetHardTuneRate: hw.hardTune.rate });
        if (hw.hardTune.window !== undefined) commands.push({ SetHardTuneWindow: hw.hardTune.window });
        commands.push({ SetHardTuneEnabled: true });
    }

    if (hw.gender) {
        if (hw.gender.style !== undefined) commands.push({ SetGenderStyle: hw.gender.style });
        if (hw.gender.amount !== undefined) commands.push({ SetGenderAmount: hw.gender.amount });
    }

    if (hw.megaphone) {
        commands.push({ SetMegaphoneEnabled: Boolean(hw.megaphone.enabled) });
        if (hw.megaphone.enabled) {
            if (hw.megaphone.style !== undefined) commands.push({ SetMegaphoneStyle: hw.megaphone.style });
            if (hw.megaphone.amount !== undefined) commands.push({ SetMegaphoneAmount: hw.megaphone.amount });
            if (hw.megaphone.postGain !== undefined) commands.push({ SetMegaphonePostGain: hw.megaphone.postGain });
        }
    }

    if (hw.robot) {
        commands.push({ SetRobotEnabled: Boolean(hw.robot.enabled) });
        if (hw.robot.enabled) {
            if (hw.robot.style !== undefined) commands.push({ SetRobotStyle: hw.robot.style });
            if (hw.robot.waveform !== undefined) commands.push({ SetRobotWaveform: hw.robot.waveform });
            if (hw.robot.pulseWidth !== undefined) commands.push({ SetRobotPulseWidth: hw.robot.pulseWidth });
            if (hw.robot.dryMix !== undefined) commands.push({ SetRobotDryMix: hw.robot.dryMix });
        }
    }

    if (hw.fxEnabled !== undefined) {
        commands.push({ SetFXEnabled: Boolean(hw.fxEnabled) });
    }

    for (const cmd of commands) {
        await websocket.send_command(serial, cmd);
    }
}
