use serde::{Deserialize, Serialize};

/// TC-Helicon USB Vendor ID and Product IDs for GoXLR hardware.
#[allow(dead_code)]
pub const VID_GOXLR: u16 = 0x1220;
#[allow(dead_code)]
pub const PID_GOXLR_FULL: u16 = 0x8fe0;
#[allow(dead_code)]
pub const PID_GOXLR_MINI: u16 = 0x8fe4;

/// Native GoXLR UAC2 sample rate (48 kHz).
pub const GOXLR_SAMPLE_RATE: u32 = 48_000;

/// Total interleaved channels exposed by GoXLR over standard USB Audio Class 2.0.
pub const GOXLR_PLAYBACK_CHANNELS: usize = 10; // 5 stereo pairs
pub const GOXLR_CAPTURE_CHANNELS: usize = 8; // 4 stereo pairs

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlaybackPair {
    System,
    Game,
    Chat,
    Music,
    Sample,
}

impl PlaybackPair {
    pub const ALL: [PlaybackPair; 5] = [
        PlaybackPair::System,
        PlaybackPair::Game,
        PlaybackPair::Chat,
        PlaybackPair::Music,
        PlaybackPair::Sample,
    ];

    /// Zero-based (left, right) channel indices in the 10-channel UAC2 playback stream.
    pub fn channel_indices(self) -> (usize, usize) {
        match self {
            PlaybackPair::System => (0, 1),
            PlaybackPair::Game => (2, 3),
            PlaybackPair::Chat => (4, 5),
            PlaybackPair::Music => (6, 7),
            PlaybackPair::Sample => (8, 9),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PlaybackPair::System => "System",
            PlaybackPair::Game => "Game",
            PlaybackPair::Chat => "Chat",
            PlaybackPair::Music => "Music",
            PlaybackPair::Sample => "Sample",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "system" | "sys" => Some(PlaybackPair::System),
            "game" => Some(PlaybackPair::Game),
            "chat" => Some(PlaybackPair::Chat),
            "music" => Some(PlaybackPair::Music),
            "sample" | "samples" => Some(PlaybackPair::Sample),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CapturePair {
    BroadcastStreamMix,
    ChatMic,
    Sampler,
    LineOut,
}

impl CapturePair {
    pub const ALL: [CapturePair; 4] = [
        CapturePair::BroadcastStreamMix,
        CapturePair::ChatMic,
        CapturePair::Sampler,
        CapturePair::LineOut,
    ];

    /// Zero-based (left, right) channel indices in the 8-channel UAC2 capture stream.
    pub fn channel_indices(self) -> (usize, usize) {
        match self {
            CapturePair::BroadcastStreamMix => (0, 1),
            CapturePair::ChatMic => (2, 3),
            CapturePair::Sampler => (4, 5),
            CapturePair::LineOut => (6, 7),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            CapturePair::BroadcastStreamMix => "Broadcast Stream Mix",
            CapturePair::ChatMic => "Chat Mic",
            CapturePair::Sampler => "Sampler",
            CapturePair::LineOut => "Line Out",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "broadcast" | "stream" | "broadcast-stream-mix" => Some(CapturePair::BroadcastStreamMix),
            "chat-mic" | "chatmic" | "mic" => Some(CapturePair::ChatMic),
            "sampler" | "sample" => Some(CapturePair::Sampler),
            "line-out" | "lineout" | "headphones" => Some(CapturePair::LineOut),
            _ => None,
        }
    }
}

/// Interleaves a stereo f32 buffer `[L0, R0, L1, R1, ...]` into the target channel pair
/// inside a multi-channel output frame buffer (`frame_count * out_channels`).
/// Existing samples in other channels are preserved.
pub fn write_stereo_into_multichannel(
    stereo_in: &[f32],
    multi_out: &mut [f32],
    out_channels: usize,
    pair: PlaybackPair,
    gain: f32,
) {
    let (ch_l, ch_r) = pair.channel_indices();
    if ch_r >= out_channels {
        return;
    }

    let in_frames = stereo_in.len() / 2;
    let out_frames = multi_out.len() / out_channels;
    let frames = in_frames.min(out_frames);

    for f in 0..frames {
        let out_base = f * out_channels;
        multi_out[out_base + ch_l] = stereo_in[f * 2] * gain;
        multi_out[out_base + ch_r] = stereo_in[f * 2 + 1] * gain;
    }
}

/// Extracts a stereo f32 buffer `[L0, R0, L1, R1, ...]` from a multi-channel capture buffer.
pub fn extract_stereo_from_multichannel(
    multi_in: &[f32],
    in_channels: usize,
    stereo_out: &mut [f32],
    pair: CapturePair,
) {
    let (ch_l, ch_r) = pair.channel_indices();
    if ch_r >= in_channels {
        stereo_out.fill(0.0);
        return;
    }

    let in_frames = multi_in.len() / in_channels;
    let out_frames = stereo_out.len() / 2;
    let frames = in_frames.min(out_frames);

    for f in 0..frames {
        let in_base = f * in_channels;
        stereo_out[f * 2] = multi_in[in_base + ch_l];
        stereo_out[f * 2 + 1] = multi_in[in_base + ch_r];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stereo_interleave_places_samples_in_exact_goxlr_pair() {
        let mut out = vec![0.0_f32; GOXLR_PLAYBACK_CHANNELS * 2];
        let game_stereo = [0.25_f32, -0.5, 0.75, -1.0];
        write_stereo_into_multichannel(
            &game_stereo,
            &mut out,
            GOXLR_PLAYBACK_CHANNELS,
            PlaybackPair::Game,
            1.0,
        );

        // Frame 0: Game is channels 2 & 3
        assert_eq!(out[2], 0.25);
        assert_eq!(out[3], -0.5);
        // Frame 1: offset 10 + 2, 10 + 3
        assert_eq!(out[12], 0.75);
        assert_eq!(out[13], -1.0);
        // Unrelated channels remain untouched
        assert_eq!(out[0], 0.0);
        assert_eq!(out[8], 0.0);
    }

    #[test]
    fn stereo_deinterleave_extracts_exact_capture_pair() {
        let mut multi = vec![0.0_f32; GOXLR_CAPTURE_CHANNELS * 2];
        // ChatMic is channels 2 & 3
        multi[2] = 0.4;
        multi[3] = 0.6;
        multi[8 + 2] = -0.2;
        multi[8 + 3] = -0.8;

        let mut stereo = [0.0_f32; 4];
        extract_stereo_from_multichannel(&multi, GOXLR_CAPTURE_CHANNELS, &mut stereo, CapturePair::ChatMic);
        assert_eq!(stereo, [0.4, 0.6, -0.2, -0.8]);
    }
}
