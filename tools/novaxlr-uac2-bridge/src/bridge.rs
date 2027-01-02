use crate::channels::{
    extract_stereo_from_multichannel, write_stereo_into_multichannel, CapturePair, PlaybackPair,
    GOXLR_CAPTURE_CHANNELS, GOXLR_PLAYBACK_CHANNELS, GOXLR_SAMPLE_RATE,
};
use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::HeapRb;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[derive(Debug, Serialize)]
pub struct AudioEndpointSummary {
    pub direction: String,
    pub name: String,
    pub default_channels: u16,
    pub default_sample_rate: u32,
    pub is_goxlr_candidate: bool,
    pub is_raw_uac2_multichannel: bool,
}

/// Enumerates all WASAPI output & input devices and flags GoXLR / raw UAC2 candidates.
pub fn inspect_audio_endpoints() -> Result<Vec<AudioEndpointSummary>> {
    let host = cpal::default_host();
    let mut results = Vec::new();

    if let Ok(outputs) = host.output_devices() {
        for dev in outputs {
            let name = dev.name().unwrap_or_else(|_| "Unknown".to_string());
            let (channels, rate) = dev
                .default_output_config()
                .map(|c| (c.channels(), c.sample_rate().0))
                .unwrap_or((0, 0));

            let lower = name.to_ascii_lowercase();
            let is_goxlr = lower.contains("goxlr") || lower.contains("tc-helicon");
            let is_raw_uac2 = is_goxlr && channels as usize >= GOXLR_PLAYBACK_CHANNELS;

            results.push(AudioEndpointSummary {
                direction: "output".to_string(),
                name,
                default_channels: channels,
                default_sample_rate: rate,
                is_goxlr_candidate: is_goxlr,
                is_raw_uac2_multichannel: is_raw_uac2,
            });
        }
    }

    if let Ok(inputs) = host.input_devices() {
        for dev in inputs {
            let name = dev.name().unwrap_or_else(|_| "Unknown".to_string());
            let (channels, rate) = dev
                .default_input_config()
                .map(|c| (c.channels(), c.sample_rate().0))
                .unwrap_or((0, 0));

            let lower = name.to_ascii_lowercase();
            let is_goxlr = lower.contains("goxlr") || lower.contains("tc-helicon");
            let is_raw_uac2 = is_goxlr && channels >= 8;

            results.push(AudioEndpointSummary {
                direction: "input".to_string(),
                name,
                default_channels: channels,
                default_sample_rate: rate,
                is_goxlr_candidate: is_goxlr,
                is_raw_uac2_multichannel: is_raw_uac2,
            });
        }
    }

    Ok(results)
}

/// Routes one or more stereo input devices into specific channel pairs of a multi-channel
/// output device (e.g. GoXLR running on Windows `usbaudio2.sys` with 10 output channels).
pub fn run_playback_bridge(
    target_output_query: &str,
    pair_mappings: HashMap<PlaybackPair, String>,
    dry_run: bool,
) -> Result<()> {
    let host = cpal::default_host();

    let output_device = host
        .output_devices()?
        .find(|d| {
            d.name()
                .map(|n| n.to_ascii_lowercase().contains(&target_output_query.to_ascii_lowercase()))
                .unwrap_or(false)
        })
        .ok_or_else(|| anyhow!("No output audio device matching '{target_output_query}' found"))?;

    let out_name = output_device.name().unwrap_or_else(|_| "Unknown".to_string());
    let out_cfg = output_device
        .default_output_config()
        .context("Failed to read default output config")?;

    println!(
        "[bridge] Target output: '{}' ({} ch @ {} Hz)",
        out_name,
        out_cfg.channels(),
        out_cfg.sample_rate().0
    );

    if (out_cfg.channels() as usize) < GOXLR_PLAYBACK_CHANNELS {
        println!(
            "[bridge] WARNING: Target device only exposes {} channels (GoXLR raw UAC2 expects {} channels).",
            out_cfg.channels(),
            GOXLR_PLAYBACK_CHANNELS
        );
    }

    if out_cfg.sample_rate().0 != GOXLR_SAMPLE_RATE {
        println!(
            "[bridge] WARNING: Target sample rate is {} Hz (GoXLR native UAC2 is {} Hz).",
            out_cfg.sample_rate().0,
            GOXLR_SAMPLE_RATE
        );
    }

    if dry_run {
        println!("[bridge] Dry-run mode active. Configured pair mappings:");
        for (pair, src_query) in &pair_mappings {
            let (l, r) = pair.channel_indices();
            println!("  - {} (ch {l}-{r}) <- '{src_query}'", pair.name());
        }
        return Ok(());
    }

    if pair_mappings.is_empty() {
        return Err(anyhow!(
            "No channel mappings provided. Pass at least one `--map pair=device` or `--config <file>`."
        ));
    }

    let out_channels = out_cfg.channels() as usize;
    if out_channels == 0 {
        return Err(anyhow!("Target output device '{out_name}' reports 0 channels"));
    }
    let out_sample_rate = out_cfg.sample_rate().0;
    let stream_cfg: cpal::StreamConfig = out_cfg.into();

    let mut input_streams = Vec::new();
    let mut consumers = Vec::new();

    for (pair, src_query) in pair_mappings {
        let in_dev = host
            .input_devices()?
            .find(|d| {
                d.name()
                    .map(|n| n.to_ascii_lowercase().contains(&src_query.to_ascii_lowercase()))
                    .unwrap_or(false)
            })
            .ok_or_else(|| anyhow!("No input device matching '{src_query}' for {}", pair.name()))?;

        let in_name = in_dev.name().unwrap_or_else(|_| "Unknown".to_string());
        let in_cfg = in_dev.default_input_config()?;
        let in_ch = in_cfg.channels() as usize;
        if in_ch == 0 {
            return Err(anyhow!("Input device '{in_name}' reports 0 channels"));
        }
        if in_cfg.sample_rate().0 != out_sample_rate {
            println!(
                "[bridge] WARNING: Sample rate mismatch for {} ('{}' is {} Hz, target is {} Hz). Set both to {} Hz in Windows Sound settings to avoid drift.",
                pair.name(),
                in_name,
                in_cfg.sample_rate().0,
                out_sample_rate,
                out_sample_rate
            );
        }

        println!(
            "[bridge] Mapping {} (ch {:?}) <- '{}' ({} ch @ {} Hz)",
            pair.name(),
            pair.channel_indices(),
            in_name,
            in_ch,
            in_cfg.sample_rate().0
        );

        // ~100ms stereo [L, R] frame ring buffer at 48 kHz (atomic stereo frames prevent L/R swaps)
        let rb = HeapRb::<[f32; 2]>::new(4800);
        let (mut prod, cons) = rb.split();

        let in_stream_cfg: cpal::StreamConfig = in_cfg.into();
        let in_stream = in_dev.build_input_stream(
            &in_stream_cfg,
            move |data: &[f32], _| {
                if in_ch >= 2 {
                    for frame in data.chunks_exact(in_ch) {
                        let _ = prod.try_push([frame[0], frame[1]]);
                    }
                } else {
                    for &sample in data {
                        let _ = prod.try_push([sample, sample]);
                    }
                }
            },
            move |err| eprintln!("[bridge] Input stream error ({}): {err}", pair.name()),
            None,
        )?;

        in_stream.play()?;
        input_streams.push(in_stream);
        consumers.push((pair, cons));
    }

    let mut scratch = Vec::with_capacity(4800 * 2);
    let out_stream = output_device.build_output_stream(
        &stream_cfg,
        move |data: &mut [f32], _| {
            data.fill(0.0);
            let frames = data.len() / out_channels;
            scratch.resize(frames * 2, 0.0);

            for (pair, cons) in &mut consumers {
                scratch.fill(0.0);
                for f in 0..frames {
                    match cons.try_pop() {
                        Some([l, r]) => {
                            scratch[f * 2] = l;
                            scratch[f * 2 + 1] = r;
                        }
                        None => break,
                    }
                }
                write_stereo_into_multichannel(&scratch, data, out_channels, *pair, 1.0);
            }
        },
        |err| eprintln!("[bridge] Output stream error: {err}"),
        None,
    )?;

    out_stream.play()?;
    println!("[bridge] Running live UAC2 channel router. Press Ctrl+C to stop.");

    let running = Arc::new(AtomicBool::new(true));
    while running.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(250));
    }

    drop(out_stream);
    drop(input_streams);
    Ok(())
}

/// Splits an 8-channel UAC2 capture stream (GoXLR -> Host) into one or more stereo
/// output devices (e.g. virtual cables for Broadcast Stream Mix, Chat Mic, Sampler, Line Out).
pub fn run_capture_bridge(
    source_input_query: &str,
    pair_mappings: HashMap<CapturePair, String>,
    dry_run: bool,
) -> Result<()> {
    let host = cpal::default_host();

    let input_device = host
        .input_devices()?
        .find(|d| {
            d.name()
                .map(|n| n.to_ascii_lowercase().contains(&source_input_query.to_ascii_lowercase()))
                .unwrap_or(false)
        })
        .ok_or_else(|| anyhow!("No input audio device matching '{source_input_query}' found"))?;

    let in_name = input_device.name().unwrap_or_else(|_| "Unknown".to_string());
    let in_cfg = input_device
        .default_input_config()
        .context("Failed to read default input config")?;

    println!(
        "[capture-bridge] Source input: '{}' ({} ch @ {} Hz)",
        in_name,
        in_cfg.channels(),
        in_cfg.sample_rate().0
    );

    if (in_cfg.channels() as usize) < GOXLR_CAPTURE_CHANNELS {
        println!(
            "[capture-bridge] WARNING: Source device only exposes {} channels (GoXLR raw UAC2 expects {} channels).",
            in_cfg.channels(),
            GOXLR_CAPTURE_CHANNELS
        );
    }

    if dry_run {
        println!("[capture-bridge] Dry-run mode active. Configured capture pair mappings:");
        for (pair, dst_query) in &pair_mappings {
            let (l, r) = pair.channel_indices();
            println!("  - {} (ch {l}-{r}) -> '{dst_query}'", pair.name());
        }
        return Ok(());
    }

    if pair_mappings.is_empty() {
        return Err(anyhow!(
            "No capture channel mappings provided. Pass at least one `--map pair=device` or `--config <file>`."
        ));
    }

    let in_channels = in_cfg.channels() as usize;
    if in_channels == 0 {
        return Err(anyhow!("Source input device '{in_name}' reports 0 channels"));
    }
    let in_sample_rate = in_cfg.sample_rate().0;
    let in_stream_cfg: cpal::StreamConfig = in_cfg.into();

    let mut output_streams = Vec::new();
    let mut producers = Vec::new();

    for (pair, dst_query) in pair_mappings {
        let out_dev = host
            .output_devices()?
            .find(|d| {
                d.name()
                    .map(|n| n.to_ascii_lowercase().contains(&dst_query.to_ascii_lowercase()))
                    .unwrap_or(false)
            })
            .ok_or_else(|| anyhow!("No output device matching '{dst_query}' for {}", pair.name()))?;

        let out_name = out_dev.name().unwrap_or_else(|_| "Unknown".to_string());
        let out_cfg = out_dev.default_output_config()?;
        let out_ch = out_cfg.channels() as usize;
        if out_ch == 0 {
            return Err(anyhow!("Output device '{out_name}' reports 0 channels"));
        }
        if out_cfg.sample_rate().0 != in_sample_rate {
            println!(
                "[capture-bridge] WARNING: Sample rate mismatch for {} ('{}' is {} Hz, source is {} Hz). Set both to {} Hz in Windows Sound settings to avoid drift.",
                pair.name(),
                out_name,
                out_cfg.sample_rate().0,
                in_sample_rate,
                in_sample_rate
            );
        }

        println!(
            "[capture-bridge] Routing {} (ch {:?}) -> '{}' ({} ch @ {} Hz)",
            pair.name(),
            pair.channel_indices(),
            out_name,
            out_ch,
            out_cfg.sample_rate().0
        );

        let rb = HeapRb::<[f32; 2]>::new(4800);
        let (prod, mut cons) = rb.split();

        let out_stream_cfg: cpal::StreamConfig = out_cfg.into();
        let out_stream = out_dev.build_output_stream(
            &out_stream_cfg,
            move |data: &mut [f32], _| {
                data.fill(0.0);
                for frame in data.chunks_exact_mut(out_ch) {
                    let [l, r] = cons.try_pop().unwrap_or([0.0, 0.0]);
                    if out_ch >= 2 {
                        frame[0] = l;
                        frame[1] = r;
                    } else if out_ch == 1 {
                        frame[0] = (l + r) * 0.5;
                    }
                }
            },
            move |err| eprintln!("[capture-bridge] Output stream error ({}): {err}", pair.name()),
            None,
        )?;

        out_stream.play()?;
        output_streams.push(out_stream);
        producers.push((pair, prod));
    }

    let mut stereo_scratch = Vec::with_capacity(4800 * 2);
    let in_stream = input_device.build_input_stream(
        &in_stream_cfg,
        move |data: &[f32], _| {
            let frames = data.len() / in_channels;
            stereo_scratch.resize(frames * 2, 0.0);

            for (pair, prod) in &mut producers {
                extract_stereo_from_multichannel(data, in_channels, &mut stereo_scratch, *pair);
                for &stereo in stereo_scratch.as_chunks::<2>().0 {
                    let _ = prod.try_push(stereo);
                }
            }
        },
        |err| eprintln!("[capture-bridge] Input stream error: {err}"),
        None,
    )?;

    in_stream.play()?;
    println!("[capture-bridge] Running live UAC2 capture splitter. Press Ctrl+C to stop.");

    let running = Arc::new(AtomicBool::new(true));
    while running.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(250));
    }

    drop(in_stream);
    drop(output_streams);
    Ok(())
}
