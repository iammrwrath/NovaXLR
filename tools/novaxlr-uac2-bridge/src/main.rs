mod bridge;
mod channels;
mod health;

use anyhow::{anyhow, Result};
use channels::{CapturePair, PlaybackPair, GOXLR_CAPTURE_CHANNELS, GOXLR_PLAYBACK_CHANNELS};
use clap::{Parser, Subcommand};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Default, Deserialize)]
struct BridgeConfig {
    output: Option<String>,
    input: Option<String>,
    #[serde(default)]
    playback_maps: HashMap<String, String>,
    #[serde(default)]
    capture_maps: HashMap<String, String>,
}

#[derive(Parser)]
#[command(
    name = "novaxlr-uac2-bridge",
    version,
    about = "Standalone experimental GoXLR UAC2 (usbaudio2.sys) channel bridge & Windows driver health inspector"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect connected GoXLR USB driver bindings and WASAPI audio endpoints.
    Inspect {
        /// Output as JSON instead of human-readable text.
        #[arg(long)]
        json: bool,
    },
    /// Run a read-only Windows Driver & USB Health Check (Selective Suspend, conflicts, driver mode).
    Health {
        /// Output as JSON instead of human-readable text.
        #[arg(long)]
        json: bool,
    },
    /// Print the GoXLR UAC2 10-ch playback / 8-ch capture channel map.
    Map,
    /// Print step-by-step guidance for switching between legacy TUSBAudio and modern WinUSB + UAC2.
    SwitchGuide,
    /// Run the real-time UAC2 multi-channel playback router (Host -> GoXLR 10-ch).
    Route {
        /// Optional JSON config file containing `output` and `playback_maps`.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Substring of the target multi-channel GoXLR UAC2 output device name.
        #[arg(long, default_value = "GoXLR")]
        output: String,
        /// Channel pair mappings in `pair=input_device_substring` format (e.g. `game=CABLE Output`).
        #[arg(long = "map")]
        maps: Vec<String>,
        /// Validate devices and print routing plan without opening audio streams.
        #[arg(long)]
        dry_run: bool,
    },
    /// Run the real-time UAC2 multi-channel capture splitter (GoXLR 8-ch -> Host).
    RouteCapture {
        /// Optional JSON config file containing `input` and `capture_maps`.
        #[arg(long)]
        config: Option<PathBuf>,
        /// Substring of the source multi-channel GoXLR UAC2 input device name.
        #[arg(long, default_value = "GoXLR")]
        input: String,
        /// Channel pair mappings in `pair=output_device_substring` format (e.g. `chat-mic=CABLE Input`).
        #[arg(long = "map")]
        maps: Vec<String>,
        /// Validate devices and print routing plan without opening audio streams.
        #[arg(long)]
        dry_run: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Inspect { json } => {
            let endpoints = bridge::inspect_audio_endpoints()?;
            let health_report = health::run_health_check();

            if json {
                let payload = serde_json::json!({
                    "usb_devices": health_report.usb_devices,
                    "audio_endpoints": endpoints,
                });
                println!("{}", serde_json::to_string_pretty(&payload)?);
            } else {
                println!("=== GoXLR USB Driver Bindings ===");
                if health_report.usb_devices.is_empty() {
                    println!("  (none detected)");
                } else {
                    for dev in &health_report.usb_devices {
                        println!(
                            "  - {} | Status: {} | Mode: {} | Service: {}",
                            dev.friendly_name, dev.status, dev.driver_mode, dev.service
                        );
                    }
                }

                println!("\n=== WASAPI Audio Endpoints (GoXLR Candidates) ===");
                let goxlr_eps: Vec<_> = endpoints.iter().filter(|e| e.is_goxlr_candidate).collect();
                if goxlr_eps.is_empty() {
                    println!("  (no GoXLR WASAPI endpoints found; showing total {} system endpoints)", endpoints.len());
                } else {
                    for ep in goxlr_eps {
                        let tag = if ep.is_raw_uac2_multichannel {
                            " [RAW UAC2]"
                        } else {
                            ""
                        };
                        println!(
                            "  - [{}] {} ({} ch @ {} Hz){}",
                            ep.direction,
                            ep.name,
                            ep.default_channels,
                            ep.default_sample_rate,
                            tag
                        );
                    }
                }
            }
        }

        Commands::Health { json } => {
            let report = health::run_health_check();
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!("=== NovaXLR Windows Driver & USB Health Check ===");
                println!("USB Selective Suspend : {}", report.usb_selective_suspend);
                println!(
                    "Conflicting Processes : {}",
                    if report.conflicting_processes.is_empty() {
                        "None".to_string()
                    } else {
                        report.conflicting_processes.join(", ")
                    }
                );
                println!("GoXLR USB Interfaces  : {}", report.usb_devices.len());
                for dev in &report.usb_devices {
                    println!(
                        "  - {} [{}] ({})",
                        dev.friendly_name, dev.driver_mode, dev.status
                    );
                }
                println!("\nRecommendations:");
                for rec in &report.recommendations {
                    println!("  * {rec}");
                }
            }
        }

        Commands::Map => {
            println!("=== GoXLR Standard UAC2 Channel Map (48 kHz, 24-bit) ===");
            println!("\nPlayback ({GOXLR_PLAYBACK_CHANNELS} channels, Host -> GoXLR):");
            for pair in PlaybackPair::ALL {
                let (l, r) = pair.channel_indices();
                println!("  Ch {l}-{r} : {}", pair.name());
            }
            println!("\nCapture ({GOXLR_CAPTURE_CHANNELS} channels, GoXLR -> Host):");
            for pair in CapturePair::ALL {
                let (l, r) = pair.channel_indices();
                println!("  Ch {l}-{r} : {}", pair.name());
            }
        }

        Commands::SwitchGuide => {
            let report = health::run_health_check();
            println!("=== NovaXLR Windows Driver Mode Switch Guide ===");
            println!("Detected GoXLR USB Interfaces: {}", report.usb_devices.len());
            for dev in &report.usb_devices {
                println!(
                    "  - {} | Service: {} | Mode: {} | Status: {}",
                    dev.friendly_name, dev.service, dev.driver_mode, dev.status
                );
            }
            println!("\nTo switch from legacy TUSBAudio (Thesycon) -> Modern WinUSB + Windows UAC2:");
            println!("  1. Close the official GoXLR App and NovaXLR daemon.");
            println!("  2. Uninstall the TC-Helicon GoXLR Driver from Windows Apps / Device Manager.");
            println!("  3. Replug the GoXLR: Windows will bind the audio interfaces to built-in `usbaudio2.sys`.");
            println!("  4. Use Zadig (Options -> List All Devices) to bind the GoXLR vendor control interface");
            println!("     (VID 1220, PID 8FE0/8FE4, MI_00 / control interface) to `WinUSB`.");
            println!("  5. Start NovaXLR (it auto-detects WinUSB/libusb, or force with NOVAXLR_USB_BACKEND=libusb).");
            println!("  6. Run `novaxlr-uac2-bridge inspect` and `route` / `route-capture` to map UAC2 channels.");
            println!("\nTo revert back to official TUSBAudio:");
            println!("  - Reinstall the official TC-Helicon GoXLR Driver and restart NovaXLR.");
        }

        Commands::Route {
            config,
            output,
            maps,
            dry_run,
        } => {
            let mut target_output = output;
            let mut pair_mappings = HashMap::new();
            if let Some(cfg_path) = config {
                let raw = std::fs::read_to_string(&cfg_path)?;
                let cfg: BridgeConfig = serde_json::from_str(&raw)?;
                if let Some(cfg_out) = cfg.output {
                    target_output = cfg_out;
                }
                for (k, v) in cfg.playback_maps {
                    let pair = PlaybackPair::parse(&k).ok_or_else(|| {
                        anyhow!("Unknown config pair '{k}'. Valid pairs: system, game, chat, music, sample")
                    })?;
                    pair_mappings.insert(pair, v);
                }
            }
            for entry in maps {
                let (k, v) = entry
                    .split_once('=')
                    .ok_or_else(|| anyhow!("Invalid --map '{entry}', expected `pair=device`"))?;
                let pair = PlaybackPair::parse(k).ok_or_else(|| {
                    anyhow!("Unknown pair '{k}'. Valid pairs: system, game, chat, music, sample")
                })?;
                pair_mappings.insert(pair, v.to_string());
            }
            bridge::run_playback_bridge(&target_output, pair_mappings, dry_run)?;
        }

        Commands::RouteCapture {
            config,
            input,
            maps,
            dry_run,
        } => {
            let mut source_input = input;
            let mut pair_mappings = HashMap::new();
            if let Some(cfg_path) = config {
                let raw = std::fs::read_to_string(&cfg_path)?;
                let cfg: BridgeConfig = serde_json::from_str(&raw)?;
                if let Some(cfg_in) = cfg.input {
                    source_input = cfg_in;
                }
                for (k, v) in cfg.capture_maps {
                    let pair = CapturePair::parse(&k).ok_or_else(|| {
                        anyhow!("Unknown config capture pair '{k}'. Valid pairs: broadcast, chat-mic, sampler, line-out")
                    })?;
                    pair_mappings.insert(pair, v);
                }
            }
            for entry in maps {
                let (k, v) = entry
                    .split_once('=')
                    .ok_or_else(|| anyhow!("Invalid --map '{entry}', expected `pair=device`"))?;
                let pair = CapturePair::parse(k).ok_or_else(|| {
                    anyhow!("Unknown capture pair '{k}'. Valid pairs: broadcast, chat-mic, sampler, line-out")
                })?;
                pair_mappings.insert(pair, v.to_string());
            }
            bridge::run_capture_bridge(&source_input, pair_mappings, dry_run)?;
        }
    }

    Ok(())
}
