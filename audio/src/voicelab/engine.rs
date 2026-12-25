use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use anyhow::{Result, anyhow};

use super::VoiceLabParams;
use super::presets::builtin_presets;

enum EngineCommand {
    Start,
    Restart,
    Stop,
    Shutdown,
}

/// Real-time software VoiceLab audio engine that routes live microphone audio
/// through [`super::VoiceLabProcessor`] on a dedicated worker thread.
pub struct VoiceLabEngine {
    params: Arc<Mutex<VoiceLabParams>>,
    devices: Arc<Mutex<(Option<String>, Option<String>)>>,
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
        let devices = Arc::new(Mutex::new((None, None)));
        let (tx, rx) = mpsc::channel::<EngineCommand>();

        let worker_params = Arc::clone(&params);
        let worker_devices = Arc::clone(&devices);
        let worker = thread::Builder::new()
            .name("novaxlr-voicelab".to_string())
            .spawn(move || {
                run_worker(rx, worker_params, worker_devices);
            })
            .ok();

        Self {
            params,
            devices,
            tx,
            worker,
        }
    }

    pub fn set_preset(&mut self, preset_id: &str) -> Result<()> {
        let preset = builtin_presets()
            .into_iter()
            .find(|p| p.id == preset_id)
            .ok_or_else(|| anyhow!("Unknown VoiceLab preset: {preset_id}"))?;
        let enabled = preset.params.enabled;
        {
            let mut guard = self
                .params
                .lock()
                .map_err(|_| anyhow!("VoiceLab params lock poisoned"))?;
            *guard = preset.params;
        }
        if enabled {
            let _ = self.tx.send(EngineCommand::Start);
        } else {
            let _ = self.tx.send(EngineCommand::Stop);
        }
        Ok(())
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<()> {
        {
            let mut guard = self
                .params
                .lock()
                .map_err(|_| anyhow!("VoiceLab params lock poisoned"))?;
            guard.enabled = enabled;
        }
        if enabled {
            let _ = self.tx.send(EngineCommand::Start);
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
            let _ = self.tx.send(EngineCommand::Restart);
        }
        Ok(())
    }

    pub fn stop(&mut self) {
        let _ = self.tx.send(EngineCommand::Stop);
    }
}

impl Drop for VoiceLabEngine {
    fn drop(&mut self) {
        let _ = self.tx.send(EngineCommand::Shutdown);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn run_worker(
    rx: mpsc::Receiver<EngineCommand>,
    params: Arc<Mutex<VoiceLabParams>>,
    devices: Arc<Mutex<(Option<String>, Option<String>)>>,
) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use log::{info, warn};
    use rb::{RB, RbConsumer, RbProducer, SpscRb};

    use super::VoiceLabProcessor;

    let mut active_streams: Option<(cpal::Stream, cpal::Stream)> = None;

    while let Ok(cmd) = rx.recv() {
        match cmd {
            EngineCommand::Stop => {
                if active_streams.take().is_some() {
                    info!("VoiceLab software DSP stream stopped");
                }
            }
            EngineCommand::Shutdown => {
                drop(active_streams.take());
                break;
            }
            EngineCommand::Start | EngineCommand::Restart => {
                if matches!(cmd, EngineCommand::Start) && active_streams.is_some() {
                    continue;
                }
                // Stop any existing streams before starting fresh
                active_streams = None;

                let (input_pref, output_pref) =
                    devices.lock().map(|g| g.clone()).unwrap_or((None, None));

                let host = cpal::default_host();

                let input_device = input_pref
                    .as_deref()
                    .and_then(|name| {
                        host.input_devices().ok()?.find(|d| {
                            d.name()
                                .map(|n| n.to_lowercase().contains(&name.to_lowercase()))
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
                    })
                    .or_else(|| {
                        host.input_devices().ok()?.find(|d| {
                            d.name()
                                .map(|n| n.to_lowercase().contains("chat mic"))
                                .unwrap_or(false)
                        })
                    })
                    .or_else(|| {
                        host.input_devices().ok()?.find(|d| {
                            d.name()
                                .map(|n| n.to_lowercase().contains("broadcast stream mix"))
                                .unwrap_or(false)
                        })
                    })
                    .or_else(|| host.default_input_device());

                let output_device = output_pref
                    .as_deref()
                    .and_then(|name| {
                        host.output_devices().ok()?.find(|d| {
                            d.name()
                                .map(|n| n.to_lowercase().contains(&name.to_lowercase()))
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
                                .map(|n| {
                                    let low = n.to_lowercase();
                                    low.contains("sample") || low.contains("music")
                                })
                                .unwrap_or(false)
                        })
                    })
                    .or_else(|| host.default_output_device());

                let (Some(in_dev), Some(out_dev)) = (input_device, output_device) else {
                    warn!("VoiceLab: could not find input or output audio device");
                    continue;
                };

                let Ok(in_config) = in_dev.default_input_config() else {
                    warn!("VoiceLab: failed to get default input config");
                    continue;
                };
                let Ok(out_config) = out_dev.default_output_config() else {
                    warn!("VoiceLab: failed to get default output config");
                    continue;
                };

                let in_channels = in_config.channels() as usize;
                let out_channels = out_config.channels() as usize;
                let sample_rate = out_config.sample_rate().0 as f32;
                let in_fmt = in_config.sample_format();
                let out_fmt = out_config.sample_format();

                let ring = SpscRb::<f32>::new(4096);
                let producer = ring.producer();
                let consumer = ring.consumer();

                let in_stream = match in_fmt {
                    cpal::SampleFormat::F32 => in_dev.build_input_stream(
                        &in_config.into(),
                        move |data: &[f32], _: &cpal::InputCallbackInfo| {
                            if in_channels == 0 {
                                return;
                            }
                            for frame in data.chunks(in_channels) {
                                let mono: f32 =
                                    frame.iter().copied().sum::<f32>() / in_channels as f32;
                                let _ = producer.write(&[mono]);
                            }
                        },
                        move |err| {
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
                            for frame in data.chunks(in_channels) {
                                let mono: f32 = frame
                                    .iter()
                                    .map(|&s| s as f32 / i16::MAX as f32)
                                    .sum::<f32>()
                                    / in_channels as f32;
                                let _ = producer.write(&[mono]);
                            }
                        },
                        move |err| {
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
                            for frame in data.chunks(in_channels) {
                                let mono: f32 = frame
                                    .iter()
                                    .map(|&s| (s as f32 / u16::MAX as f32) * 2.0 - 1.0)
                                    .sum::<f32>()
                                    / in_channels as f32;
                                let _ = producer.write(&[mono]);
                            }
                        },
                        move |err| {
                            warn!("VoiceLab input stream error: {err}");
                        },
                        None,
                    ),
                    other => {
                        warn!("VoiceLab unsupported input sample format: {other:?}");
                        continue;
                    }
                };

                let proc_params = Arc::clone(&params);
                let mut processor = VoiceLabProcessor::new(sample_rate);
                let mut sample_buf = [0.0f32; 1];
                let mut last_sample = 0.0f32;
                let mut fade_gain = 0.0f32;
                let fade_step = 1.0f32 / (sample_rate * 0.015).max(1.0);

                let out_stream = match out_fmt {
                    cpal::SampleFormat::F32 => out_dev.build_output_stream(
                        &out_config.into(),
                        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                            if out_channels == 0 {
                                return;
                            }
                            if let Ok(guard) = proc_params.try_lock() {
                                processor.set_params(guard.clone());
                            }
                            for frame in data.chunks_mut(out_channels) {
                                let raw = if consumer.read(&mut sample_buf).unwrap_or(0) > 0 {
                                    last_sample = sample_buf[0];
                                    last_sample
                                } else {
                                    last_sample *= 0.98;
                                    last_sample
                                };
                                fade_gain = (fade_gain + fade_step).min(1.0);
                                let processed =
                                    (processor.process_sample(raw) * fade_gain).clamp(-0.92, 0.92);
                                for ch in frame.iter_mut() {
                                    *ch = processed;
                                }
                            }
                        },
                        move |err| {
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
                            if let Ok(guard) = proc_params.try_lock() {
                                processor.set_params(guard.clone());
                            }
                            for frame in data.chunks_mut(out_channels) {
                                let raw = if consumer.read(&mut sample_buf).unwrap_or(0) > 0 {
                                    last_sample = sample_buf[0];
                                    last_sample
                                } else {
                                    last_sample *= 0.98;
                                    last_sample
                                };
                                fade_gain = (fade_gain + fade_step).min(1.0);
                                let processed =
                                    (processor.process_sample(raw) * fade_gain).clamp(-0.92, 0.92);
                                let sample_i16 = (processed * i16::MAX as f32) as i16;
                                for ch in frame.iter_mut() {
                                    *ch = sample_i16;
                                }
                            }
                        },
                        move |err| {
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
                            if let Ok(guard) = proc_params.try_lock() {
                                processor.set_params(guard.clone());
                            }
                            for frame in data.chunks_mut(out_channels) {
                                let raw = if consumer.read(&mut sample_buf).unwrap_or(0) > 0 {
                                    last_sample = sample_buf[0];
                                    last_sample
                                } else {
                                    last_sample *= 0.98;
                                    last_sample
                                };
                                fade_gain = (fade_gain + fade_step).min(1.0);
                                let processed =
                                    (processor.process_sample(raw) * fade_gain).clamp(-0.92, 0.92);
                                let sample_u16 = ((processed * 0.5 + 0.5).clamp(0.0, 1.0)
                                    * u16::MAX as f32)
                                    as u16;
                                for ch in frame.iter_mut() {
                                    *ch = sample_u16;
                                }
                            }
                        },
                        move |err| {
                            warn!("VoiceLab output stream error: {err}");
                        },
                        None,
                    ),
                    other => {
                        warn!("VoiceLab unsupported output sample format: {other:?}");
                        continue;
                    }
                };

                match (in_stream, out_stream) {
                    (Ok(in_s), Ok(out_s)) => {
                        if let Err(e) = in_s.play() {
                            warn!("VoiceLab failed to start input stream: {e}");
                            continue;
                        }
                        if let Err(e) = out_s.play() {
                            warn!("VoiceLab failed to start output stream: {e}");
                            continue;
                        }
                        info!(
                            "VoiceLab software DSP active: '{}' ({in_fmt:?}, {in_channels}ch) -> '{}' ({out_fmt:?}, {out_channels}ch, {} Hz)",
                            in_dev.name().unwrap_or_else(|_| "unknown".into()),
                            out_dev.name().unwrap_or_else(|_| "unknown".into()),
                            sample_rate
                        );
                        active_streams = Some((in_s, out_s));
                    }
                    (Err(e), _) => warn!("VoiceLab failed to build input stream: {e}"),
                    (_, Err(e)) => warn!("VoiceLab failed to build output stream: {e}"),
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn run_worker(
    rx: mpsc::Receiver<EngineCommand>,
    _params: Arc<Mutex<VoiceLabParams>>,
    _devices: Arc<Mutex<(Option<String>, Option<String>)>>,
) {
    while let Ok(cmd) = rx.recv() {
        if matches!(cmd, EngineCommand::Shutdown) {
            break;
        }
    }
}
