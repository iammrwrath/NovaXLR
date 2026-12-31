use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use anyhow::{Result, anyhow};

use super::VoiceLabParams;
use super::presets::builtin_presets;

enum EngineCommand {
    Start(Option<SyncSender<Result<()>>>),
    Restart,
    Stop,
    Shutdown,
}

/// Real-time software VoiceLab audio engine that routes live microphone audio
/// through [`super::VoiceLabProcessor`] on a dedicated worker thread.
pub struct VoiceLabEngine {
    params: Arc<Mutex<VoiceLabParams>>,
    param_gen: Arc<AtomicU64>,
    devices: Arc<Mutex<(Option<String>, Option<String>)>>,
    shutdown: Arc<AtomicBool>,
    tx: Sender<EngineCommand>,
    worker: Option<JoinHandle<()>>,
}

impl Default for VoiceLabEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for VoiceLabEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceLabEngine").finish_non_exhaustive()
    }
}

impl VoiceLabEngine {
    pub fn new() -> Self {
        let params = Arc::new(Mutex::new(VoiceLabParams::default()));
        let param_gen = Arc::new(AtomicU64::new(0));
        let devices = Arc::new(Mutex::new((None, None)));
        let shutdown = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel::<EngineCommand>();

        let worker_params = Arc::clone(&params);
        let worker_gen = Arc::clone(&param_gen);
        let worker_devices = Arc::clone(&devices);
        let worker_shutdown = Arc::clone(&shutdown);
        let worker = thread::Builder::new()
            .name("novaxlr-voicelab".to_string())
            .spawn(move || {
                run_worker(
                    rx,
                    worker_params,
                    worker_gen,
                    worker_devices,
                    worker_shutdown,
                );
            })
            .ok();

        Self {
            params,
            param_gen,
            devices,
            shutdown,
            tx,
            worker,
        }
    }

    pub fn set_preset(&mut self, preset_id: &str) -> Result<()> {
        let preset = builtin_presets()
            .into_iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| anyhow!("Unknown VoiceLab preset: {preset_id}"))?;
        let sanitized = preset.params.sanitized();
        let enabled = sanitized.enabled;

        #[cfg(target_os = "linux")]
        if enabled {
            return Err(anyhow!(
                "Software VoiceLab DSP is not yet supported on Linux"
            ));
        }

        {
            let mut guard = self
                .params
                .lock()
                .map_err(|_| anyhow!("VoiceLab params lock poisoned"))?;
            *guard = sanitized;
        }
        self.param_gen.fetch_add(1, Ordering::Release);

        if enabled {
            let (ack_tx, ack_rx) = mpsc::sync_channel(1);
            self.tx
                .send(EngineCommand::Start(Some(ack_tx)))
                .map_err(|_| anyhow!("VoiceLab worker thread is not running"))?;
            ack_rx
                .recv()
                .map_err(|_| anyhow!("VoiceLab worker terminated while starting DSP"))??;
        } else {
            let _ = self.tx.send(EngineCommand::Stop);
        }
        Ok(())
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<()> {
        #[cfg(target_os = "linux")]
        if enabled {
            return Err(anyhow!(
                "Software VoiceLab DSP is not yet supported on Linux"
            ));
        }

        {
            let mut guard = self
                .params
                .lock()
                .map_err(|_| anyhow!("VoiceLab params lock poisoned"))?;
            guard.enabled = enabled;
        }
        self.param_gen.fetch_add(1, Ordering::Release);

        if enabled {
            let (ack_tx, ack_rx) = mpsc::sync_channel(1);
            self.tx
                .send(EngineCommand::Start(Some(ack_tx)))
                .map_err(|_| anyhow!("VoiceLab worker thread is not running"))?;
            ack_rx
                .recv()
                .map_err(|_| anyhow!("VoiceLab worker terminated while starting DSP"))??;
        } else {
            let _ = self.tx.send(EngineCommand::Stop);
        }
        Ok(())
    }

    pub fn set_devices(
        &mut self,
        input_name: Option<String>,
        output_name: Option<String>,
    ) -> Result<()> {
        let should_restart = {
            let mut dev_guard = self
                .devices
                .lock()
                .map_err(|_| anyhow!("VoiceLab devices lock poisoned"))?;
            *dev_guard = (input_name, output_name);
            self.params.lock().map(|p| p.enabled).unwrap_or(false)
        };
        if should_restart {
            self.tx
                .send(EngineCommand::Restart)
                .map_err(|_| anyhow!("VoiceLab worker thread is not running"))?;
        }
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Ok(mut guard) = self.params.lock() {
            guard.enabled = false;
        }
        self.param_gen.fetch_add(1, Ordering::Release);
        let _ = self.tx.send(EngineCommand::Stop);
    }
}

impl Drop for VoiceLabEngine {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        let _ = self.tx.send(EngineCommand::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn normalize_device_pref(pref: Option<&str>) -> Option<String> {
    let raw = pref?.trim();
    if raw.is_empty() {
        return None;
    }
    let stripped = raw
        .split_once('*')
        .map(|(_, rest)| rest)
        .unwrap_or(raw)
        .trim();
    if stripped.is_empty() {
        None
    } else {
        Some(stripped.to_lowercase())
    }
}

#[cfg(not(target_os = "linux"))]
fn select_input_config(device: &cpal::Device) -> Result<cpal::SupportedStreamConfig> {
    use cpal::traits::DeviceTrait;

    if let Ok(configs) = device.supported_input_configs() {
        let mut best: Option<cpal::SupportedStreamConfig> = None;
        for range in configs {
            if range.min_sample_rate().0 <= 48_000 && range.max_sample_rate().0 >= 48_000 {
                let candidate = range.with_sample_rate(cpal::SampleRate(48_000));
                if matches!(candidate.sample_format(), cpal::SampleFormat::F32) {
                    return Ok(candidate);
                }
                if best.is_none()
                    && matches!(
                        candidate.sample_format(),
                        cpal::SampleFormat::I16 | cpal::SampleFormat::U16
                    )
                {
                    best = Some(candidate);
                }
            }
        }
        if let Some(cfg) = best {
            return Ok(cfg);
        }
    }
    device
        .default_input_config()
        .map_err(|e| anyhow!("Failed to get input config: {e}"))
}

#[cfg(not(target_os = "linux"))]
fn select_output_config(device: &cpal::Device) -> Result<cpal::SupportedStreamConfig> {
    use cpal::traits::DeviceTrait;

    if let Ok(configs) = device.supported_output_configs() {
        let mut best: Option<cpal::SupportedStreamConfig> = None;
        for range in configs {
            if range.min_sample_rate().0 <= 48_000 && range.max_sample_rate().0 >= 48_000 {
                let candidate = range.with_sample_rate(cpal::SampleRate(48_000));
                if matches!(candidate.sample_format(), cpal::SampleFormat::F32) {
                    return Ok(candidate);
                }
                if best.is_none()
                    && matches!(
                        candidate.sample_format(),
                        cpal::SampleFormat::I16 | cpal::SampleFormat::U16
                    )
                {
                    best = Some(candidate);
                }
            }
        }
        if let Some(cfg) = best {
            return Ok(cfg);
        }
    }
    device
        .default_output_config()
        .map_err(|e| anyhow!("Failed to get output config: {e}"))
}

#[cfg(not(target_os = "linux"))]
fn run_worker(
    rx: mpsc::Receiver<EngineCommand>,
    params: Arc<Mutex<VoiceLabParams>>,
    param_gen: Arc<AtomicU64>,
    devices: Arc<Mutex<(Option<String>, Option<String>)>>,
    shutdown: Arc<AtomicBool>,
) {
    use log::{info, warn};

    let mut active_streams: Option<(cpal::Stream, cpal::Stream)> = None;
    let stream_failed = Arc::new(AtomicBool::new(false));

    while let Ok(cmd) = rx.recv() {
        if shutdown.load(Ordering::Acquire) && !matches!(cmd, EngineCommand::Shutdown) {
            if let EngineCommand::Start(Some(ack)) = cmd {
                let _ = ack.send(Err(anyhow!("VoiceLab engine is shutting down")));
            }
            continue;
        }

        match cmd {
            EngineCommand::Stop => {
                if active_streams.take().is_some() {
                    info!("VoiceLab software DSP stream stopped");
                }
                stream_failed.store(false, Ordering::Release);
            }
            EngineCommand::Shutdown => {
                drop(active_streams.take());
                break;
            }
            EngineCommand::Start(ack) => {
                if active_streams.is_some() && !stream_failed.load(Ordering::Acquire) {
                    if let Some(tx) = ack {
                        let _ = tx.send(Ok(()));
                    }
                    continue;
                }
                let result = start_streams(
                    &params,
                    &param_gen,
                    &devices,
                    &stream_failed,
                    &mut active_streams,
                );
                if let Err(ref e) = result {
                    warn!("VoiceLab start failed: {e}");
                }
                if let Some(tx) = ack {
                    let _ = tx.send(result);
                }
            }
            EngineCommand::Restart => {
                if let Err(e) = start_streams(
                    &params,
                    &param_gen,
                    &devices,
                    &stream_failed,
                    &mut active_streams,
                ) {
                    warn!("VoiceLab restart failed: {e}");
                }
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn start_streams(
    params: &Arc<Mutex<VoiceLabParams>>,
    param_gen: &Arc<AtomicU64>,
    devices: &Arc<Mutex<(Option<String>, Option<String>)>>,
    stream_failed: &Arc<AtomicBool>,
    active_streams: &mut Option<(cpal::Stream, cpal::Stream)>,
) -> Result<()> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use log::{info, warn};
    use rb::{RB, RbConsumer, RbInspector, RbProducer, SpscRb};

    use super::VoiceLabProcessor;

    // Stop any existing streams before starting fresh
    *active_streams = None;
    stream_failed.store(false, Ordering::Release);

    let (input_pref, output_pref) = devices.lock().map(|g| g.clone()).unwrap_or((None, None));
    let norm_in = normalize_device_pref(input_pref.as_deref());
    let norm_out = normalize_device_pref(output_pref.as_deref());

    let host = cpal::default_host();

    // Capture ONLY from an explicit user-configured device or a GoXLR VOD / Sampler bus.
    // Never fall back to Chat Mic, Broadcast Stream Mix, or default input when targeting
    // GoXLR Sample output, as that creates an immediate howling feedback loop.
    let input_device = norm_in
        .as_deref()
        .and_then(|name| {
            host.input_devices().ok()?.find(|d| {
                d.name()
                    .map(|n| n.to_lowercase().contains(name))
                    .unwrap_or(false)
            })
        })
        .or_else(|| {
            host.input_devices().ok()?.find(|d| {
                d.name()
                    .map(|n| {
                        let low = n.to_lowercase();
                        (low.contains("goxlr") || low.contains("tc-helicon"))
                            && (low.contains("vod") || low.contains("sampler"))
                    })
                    .unwrap_or(false)
            })
        })
        .or_else(|| {
            host.input_devices().ok()?.find(|d| {
                d.name()
                    .map(|n| {
                        let low = n.to_lowercase();
                        low.contains("vod") || low.contains("sampler")
                    })
                    .unwrap_or(false)
            })
        });

    let output_device = norm_out
        .as_deref()
        .and_then(|name| {
            host.output_devices().ok()?.find(|d| {
                d.name()
                    .map(|n| n.to_lowercase().contains(name))
                    .unwrap_or(false)
            })
        })
        .or_else(|| {
            host.output_devices().ok()?.find(|d| {
                d.name()
                    .map(|n| {
                        let low = n.to_lowercase();
                        (low.contains("goxlr") || low.contains("tc-helicon"))
                            && low.contains("sample")
                    })
                    .unwrap_or(false)
            })
        })
        .or_else(|| {
            host.output_devices().ok()?.find(|d| {
                d.name()
                    .map(|n| n.to_lowercase().contains("sample"))
                    .unwrap_or(false)
            })
        });

    let Some(in_dev) = input_device else {
        return Err(anyhow!(
            "VoiceLab: could not find safe capture device (GoXLR VOD / Sampler). Aborting to prevent audio feedback."
        ));
    };
    let Some(out_dev) = output_device else {
        return Err(anyhow!(
            "VoiceLab: could not find GoXLR Sample output device."
        ));
    };

    let in_config = select_input_config(&in_dev)?;
    let out_config = select_output_config(&out_dev)?;

    let in_channels = in_config.channels() as usize;
    let out_channels = out_config.channels() as usize;
    let in_rate = in_config.sample_rate().0;
    let out_rate = out_config.sample_rate().0;
    if in_rate != out_rate {
        warn!(
            "VoiceLab: input sample rate ({in_rate} Hz) differs from output ({out_rate} Hz); audio timing may drift"
        );
    }
    let sample_rate = out_rate as f32;
    let in_fmt = in_config.sample_format();
    let out_fmt = out_config.sample_format();

    let ring = SpscRb::<f32>::new(4096);
    let producer = ring.producer();
    let consumer = ring.consumer();
    let ring_inspector = ring;

    let in_failed = Arc::clone(stream_failed);
    let in_stream = match in_fmt {
        cpal::SampleFormat::F32 => in_dev.build_input_stream(
            &in_config.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                if in_channels == 0 {
                    return;
                }
                let mut batch = [0.0f32; 512];
                let mut n = 0;
                for frame in data.chunks(in_channels) {
                    let mono: f32 = frame.iter().copied().sum::<f32>() / in_channels as f32;
                    batch[n] = if mono.is_finite() { mono } else { 0.0 };
                    n += 1;
                    if n == batch.len() {
                        let _ = producer.write(&batch[..n]);
                        n = 0;
                    }
                }
                if n > 0 {
                    let _ = producer.write(&batch[..n]);
                }
            },
            move |err| {
                in_failed.store(true, Ordering::Release);
                warn!("VoiceLab input stream error: {err}");
            },
            None,
        ),
        cpal::SampleFormat::I16 => in_dev.build_input_stream(
            &in_config.into(),
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                if in_channels == 0 {
                    return;
                }
                let mut batch = [0.0f32; 512];
                let mut n = 0;
                for frame in data.chunks(in_channels) {
                    let mono: f32 = frame
                        .iter()
                        .map(|&s| s as f32 / i16::MAX as f32)
                        .sum::<f32>()
                        / in_channels as f32;
                    batch[n] = mono;
                    n += 1;
                    if n == batch.len() {
                        let _ = producer.write(&batch[..n]);
                        n = 0;
                    }
                }
                if n > 0 {
                    let _ = producer.write(&batch[..n]);
                }
            },
            move |err| {
                in_failed.store(true, Ordering::Release);
                warn!("VoiceLab input stream error: {err}");
            },
            None,
        ),
        cpal::SampleFormat::U16 => in_dev.build_input_stream(
            &in_config.into(),
            move |data: &[u16], _: &cpal::InputCallbackInfo| {
                if in_channels == 0 {
                    return;
                }
                let mut batch = [0.0f32; 512];
                let mut n = 0;
                for frame in data.chunks(in_channels) {
                    let mono: f32 = frame
                        .iter()
                        .map(|&s| (s as f32 / u16::MAX as f32) * 2.0 - 1.0)
                        .sum::<f32>()
                        / in_channels as f32;
                    batch[n] = mono;
                    n += 1;
                    if n == batch.len() {
                        let _ = producer.write(&batch[..n]);
                        n = 0;
                    }
                }
                if n > 0 {
                    let _ = producer.write(&batch[..n]);
                }
            },
            move |err| {
                in_failed.store(true, Ordering::Release);
                warn!("VoiceLab input stream error: {err}");
            },
            None,
        ),
        other => {
            return Err(anyhow!(
                "VoiceLab unsupported input sample format: {other:?}"
            ));
        }
    };

    let proc_params = Arc::clone(params);
    let proc_gen = Arc::clone(param_gen);
    let mut local_gen = u64::MAX;
    let mut processor = VoiceLabProcessor::new(sample_rate);
    if let Ok(guard) = proc_params.lock() {
        processor.set_params(guard.clone());
        local_gen = proc_gen.load(Ordering::Acquire);
    }
    let mut last_sample = 0.0f32;
    let mut fade_gain = 0.0f32;
    let fade_step = 1.0f32 / (sample_rate * 0.015).max(1.0);
    let max_backlog = ((sample_rate * 0.030) as usize).clamp(512, 2048);

    let sync_params = move |processor: &mut VoiceLabProcessor, local_gen: &mut u64| {
        let current_gen = proc_gen.load(Ordering::Acquire);
        if current_gen != *local_gen
            && let Ok(guard) = proc_params.try_lock()
        {
            processor.set_params(guard.clone());
            *local_gen = current_gen;
        }
    };

    let out_failed = Arc::clone(stream_failed);
    let out_stream = match out_fmt {
        cpal::SampleFormat::F32 => out_dev.build_output_stream(
            &out_config.into(),
            move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                if out_channels == 0 {
                    return;
                }
                sync_params(&mut processor, &mut local_gen);

                let total_frames = data.len() / out_channels;
                let queued = ring_inspector.count();
                if queued > max_backlog + total_frames {
                    let _ = consumer.skip(queued - max_backlog);
                }

                let mut read_buf = [0.0f32; 512];
                let mut frame_idx = 0;
                while frame_idx < total_frames {
                    let chunk = (total_frames - frame_idx).min(read_buf.len());
                    let got = consumer.read(&mut read_buf[..chunk]).unwrap_or(0);
                    for (i, &sample) in read_buf[..chunk].iter().enumerate() {
                        let raw = if i < got {
                            last_sample = sample;
                            last_sample
                        } else {
                            last_sample *= 0.98;
                            if last_sample.abs() < 1e-6 {
                                last_sample = 0.0;
                            }
                            last_sample
                        };
                        fade_gain = (fade_gain + fade_step).min(1.0);
                        let out = processor.process_sample(raw) * fade_gain;
                        let processed = if out.is_finite() {
                            out.clamp(-0.92, 0.92)
                        } else {
                            0.0
                        };
                        let base = (frame_idx + i) * out_channels;
                        for ch in &mut data[base..base + out_channels] {
                            *ch = processed;
                        }
                    }
                    frame_idx += chunk;
                }
            },
            move |err| {
                out_failed.store(true, Ordering::Release);
                warn!("VoiceLab output stream error: {err}");
            },
            None,
        ),
        cpal::SampleFormat::I16 => out_dev.build_output_stream(
            &out_config.into(),
            move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
                if out_channels == 0 {
                    return;
                }
                sync_params(&mut processor, &mut local_gen);

                let total_frames = data.len() / out_channels;
                let queued = ring_inspector.count();
                if queued > max_backlog + total_frames {
                    let _ = consumer.skip(queued - max_backlog);
                }

                let mut read_buf = [0.0f32; 512];
                let mut frame_idx = 0;
                while frame_idx < total_frames {
                    let chunk = (total_frames - frame_idx).min(read_buf.len());
                    let got = consumer.read(&mut read_buf[..chunk]).unwrap_or(0);
                    for (i, &sample) in read_buf[..chunk].iter().enumerate() {
                        let raw = if i < got {
                            last_sample = sample;
                            last_sample
                        } else {
                            last_sample *= 0.98;
                            if last_sample.abs() < 1e-6 {
                                last_sample = 0.0;
                            }
                            last_sample
                        };
                        fade_gain = (fade_gain + fade_step).min(1.0);
                        let out = processor.process_sample(raw) * fade_gain;
                        let processed = if out.is_finite() {
                            out.clamp(-0.92, 0.92)
                        } else {
                            0.0
                        };
                        let sample_i16 = (processed * i16::MAX as f32) as i16;
                        let base = (frame_idx + i) * out_channels;
                        for ch in &mut data[base..base + out_channels] {
                            *ch = sample_i16;
                        }
                    }
                    frame_idx += chunk;
                }
            },
            move |err| {
                out_failed.store(true, Ordering::Release);
                warn!("VoiceLab output stream error: {err}");
            },
            None,
        ),
        cpal::SampleFormat::U16 => out_dev.build_output_stream(
            &out_config.into(),
            move |data: &mut [u16], _: &cpal::OutputCallbackInfo| {
                if out_channels == 0 {
                    return;
                }
                sync_params(&mut processor, &mut local_gen);

                let total_frames = data.len() / out_channels;
                let queued = ring_inspector.count();
                if queued > max_backlog + total_frames {
                    let _ = consumer.skip(queued - max_backlog);
                }

                let mut read_buf = [0.0f32; 512];
                let mut frame_idx = 0;
                while frame_idx < total_frames {
                    let chunk = (total_frames - frame_idx).min(read_buf.len());
                    let got = consumer.read(&mut read_buf[..chunk]).unwrap_or(0);
                    for (i, &sample) in read_buf[..chunk].iter().enumerate() {
                        let raw = if i < got {
                            last_sample = sample;
                            last_sample
                        } else {
                            last_sample *= 0.98;
                            if last_sample.abs() < 1e-6 {
                                last_sample = 0.0;
                            }
                            last_sample
                        };
                        fade_gain = (fade_gain + fade_step).min(1.0);
                        let out = processor.process_sample(raw) * fade_gain;
                        let processed = if out.is_finite() {
                            out.clamp(-0.92, 0.92)
                        } else {
                            0.0
                        };
                        let sample_u16 =
                            ((processed * 0.5 + 0.5).clamp(0.0, 1.0) * u16::MAX as f32) as u16;
                        let base = (frame_idx + i) * out_channels;
                        for ch in &mut data[base..base + out_channels] {
                            *ch = sample_u16;
                        }
                    }
                    frame_idx += chunk;
                }
            },
            move |err| {
                out_failed.store(true, Ordering::Release);
                warn!("VoiceLab output stream error: {err}");
            },
            None,
        ),
        other => {
            return Err(anyhow!(
                "VoiceLab unsupported output sample format: {other:?}"
            ));
        }
    };

    let in_s = in_stream.map_err(|e| anyhow!("VoiceLab failed to build input stream: {e}"))?;
    let out_s = out_stream.map_err(|e| anyhow!("VoiceLab failed to build output stream: {e}"))?;

    out_s
        .play()
        .map_err(|e| anyhow!("VoiceLab failed to start output stream: {e}"))?;
    in_s.play()
        .map_err(|e| anyhow!("VoiceLab failed to start input stream: {e}"))?;

    info!(
        "VoiceLab software DSP active: '{}' ({in_fmt:?}, {in_channels}ch, {in_rate} Hz) -> '{}' ({out_fmt:?}, {out_channels}ch, {out_rate} Hz)",
        in_dev.name().unwrap_or_else(|_| "unknown".into()),
        out_dev.name().unwrap_or_else(|_| "unknown".into()),
    );
    *active_streams = Some((in_s, out_s));
    Ok(())
}

#[cfg(target_os = "linux")]
fn run_worker(
    rx: mpsc::Receiver<EngineCommand>,
    _params: Arc<Mutex<VoiceLabParams>>,
    _param_gen: Arc<AtomicU64>,
    _devices: Arc<Mutex<(Option<String>, Option<String>)>>,
    _shutdown: Arc<AtomicBool>,
) {
    while let Ok(cmd) = rx.recv() {
        match cmd {
            EngineCommand::Start(Some(ack)) => {
                let _ = ack.send(Err(anyhow!(
                    "Software VoiceLab DSP is not yet supported on Linux"
                )));
            }
            EngineCommand::Shutdown => break,
            _ => {}
        }
    }
}
