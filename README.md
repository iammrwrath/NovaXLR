<div align="center">

<img src="assets/branding/novaxlr-logo.png" alt="NovaXLR Logo" width="128" height="128" />

# NovaXLR

### Next-Generation Audio Controller & Routing Suite for TC-Helicon GoXLR

<br/>

<img src="assets/branding/novaxlr-banner.png" alt="NovaXLR Banner" width="100%" />

<br/><br/>

[![Latest release](https://img.shields.io/github/v/release/iammrwrath/NovaXLR?style=for-the-badge&labelColor=0d1117&color=0ea5e9)](https://github.com/iammrwrath/NovaXLR/releases)
[![Downloads](https://img.shields.io/github/downloads/iammrwrath/NovaXLR/total?style=for-the-badge&labelColor=0d1117&color=f59e0b)](https://github.com/iammrwrath/NovaXLR/releases)
[![Platform](https://img.shields.io/badge/Platform-Windows_10_|_11-blue?style=for-the-badge&labelColor=0d1117&color=38bdf8)](https://github.com/iammrwrath/NovaXLR/releases/latest)
[![License](https://img.shields.io/github/license/iammrwrath/NovaXLR?style=for-the-badge&labelColor=0d1117&color=10b981)](LICENSE)

<br/>

[**Download**](#-download) · [**Features**](#-features) · [**Screenshots**](#-screenshots) · [**Stream Deck Plugin**](#-elgato-stream-deck-plugin) · [**Credits**](#-acknowledgments) · [**Support**](#-support)

</div>

> [!WARNING]
> **Active Development / Beta Notice**: NovaXLR is currently in active development. You may encounter bugs, unexpected behavior, or UI quirks. If you find any issues, please [open an issue on GitHub](https://github.com/iammrwrath/NovaXLR/issues) with reproduction steps and logs.

---

## 🎛️ Overview

**NovaXLR** is a modernized audio mixer, DSP voice effects, soundboard, and routing controller suite for **TC-Helicon GoXLR** and **GoXLR Mini** devices on Windows. Engineered for streamers, content creators, and audio power users, NovaXLR delivers studio-grade hardware control alongside software-powered features (like **VoiceLab FX**, **Soundboard**, and **Hardware Button Mapping**) in an Obsidian dark interface with native Elgato Stream Deck integration.

<div align="center">
  <img src="assets/screenshots/mixer.png" alt="NovaXLR Mixer UI" width="100%" />
</div>

---

## ✨ Features

* **Obsidian Studio UI & Live Hardware Visualiser**: Deep obsidian backdrop (`#080a0e`), translucent glass panels, frameless native desktop wrapper, a live Telemetry HUD (`Profile`, `Mic Profile`, `Device`, `Status`), and an interactive clickable GoXLR / GoXLR Mini hardware visualiser.
* **Full Audio Mixer & Submixes**: Precision fader control over 8 input channels (`Microphone`, `Voice Chat`, `Music`, `Game`, `Console`, `Line In`, `System`, `Samples`) and 3 output channels (`Line Out`, `Headphones`, `Mic Monitor`) with independent Submix routing support.
* **Microphone Studio & Profiles**: Complete vocal chain with Mic Setup, Noise Gate, Multi-Band Equaliser, Compressor, De-Esser, Bleep controls, and quick-switchable Mic Profiles.
* **NovaXLR VoiceLab FX (Software DSP + Hardware FX)**: 15+ built-in real-time software DSP voice presets with **RNNoise AI Noise Suppression** across `Characters`, `Sci-Fi & Robot`, `Devices`, `Spaces`, and `Memes & Fun`—available on both **GoXLR Mini** and **GoXLR Full**—plus full hardware Voice FX (`Reverb`, `Echo`, `Pitch`, `Gender`, `Megaphone`, `Robot`, `HardTune`, and 6 preset banks) on GoXLR Full.
* **Software Soundboard & Hardware Sampler**: Searchable built-in Soundboard for both GoXLR Mini and GoXLR Full with folder/category pills, inline folder creation, automatic `.wav`, `.mp3`, `.ogg`, and `.flac` discovery, and 1-click **Stop All**. GoXLR Full also includes the 3-bank × 4-pad hardware Sampler with waveform editing.
* **Hardware Button Mapping (Mini / Pro)**: Remap the physical **Bleep (`!@#$`)** button to trigger any Soundboard sample, or remap any **Fader Mute (A / B / C / D)** button to toggle a Voice FX preset or cycle through a **Random Voice FX Pool**.
* **Audio Routing Matrix**: Clean 8×5 input-to-output routing grid (`Headphones`, `Stream Mix`, `Chat Mic`, `Sampler`, `Line Out`) with built-in feedback-loop protection.
* **RGB Lighting Studio**: Customize Global, Accent, Mixer, and Cough LED zones with a live color wheel, hex input, animated lighting modes (`Rainbow Retro`, `Rainbow Bright`, `Rainbow Dark`, `Simple`), gradient modifiers, and waterfall direction controls.
* **System Hub, Profiles & In-App Updates**: Unified System hub (`Mic Setup`, `Device Settings`, `NovaXLR Settings`, `Updates`, `Power Action`, `About`, `Licenses`, `Help`), profile management, multi-language support, firmware update manager, and 1-click in-app updates from GitHub Releases.

---

## 📸 Screenshots

<table>
  <tr>
    <td width="50%">
      <strong>Microphone Studio</strong><br/>
      <img src="assets/screenshots/mic.png" alt="Microphone Studio" width="100%" />
    </td>
    <td width="50%">
      <strong>Configuration &amp; Hardware Button Mapping</strong><br/>
      <img src="assets/screenshots/config.png" alt="Configuration and Button Mapping" width="100%" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>NovaXLR VoiceLab FX (Software DSP)</strong><br/>
      <img src="assets/screenshots/effects.png" alt="NovaXLR VoiceLab FX" width="100%" />
    </td>
    <td width="50%">
      <strong>Software Soundboard</strong><br/>
      <img src="assets/screenshots/soundboard.png" alt="Software Soundboard" width="100%" />
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>RGB Lighting Studio</strong><br/>
      <img src="assets/screenshots/lighting.png" alt="RGB Lighting Studio" width="100%" />
    </td>
    <td width="50%">
      <strong>Audio Routing Matrix</strong><br/>
      <img src="assets/screenshots/routing.png" alt="Audio Routing Matrix" width="100%" />
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <strong>System Hub</strong><br/>
      <img src="assets/screenshots/system.png" alt="System Hub" width="65%" />
    </td>
  </tr>
</table>

---

## 🎮 Elgato Stream Deck Plugin

NovaXLR includes an official Elgato Stream Deck plugin (`com.iammrwrath.novaxlr.sdPlugin`) with zero-latency WebSocket communication, real-time key feedback, and Stream Deck + dial support:

| Action | Icon | Description |
| :--- | :---: | :--- |
| **Profile Switch** | `PROFILE` | Switch directly between your custom NovaXLR profiles with live active indicator. |
| **Mic Profile Switch** | `MIC` | Swap microphone presets (Broadcast, Voiceover, Discord, Gaming). |
| **Channel Mute** | `MUTE` | Toggle mute state on any channel (Mic, Chat, Music, Game, System, etc.) with real-time status. |
| **Fader Mute** | `FADER` | Toggle mute on physical Faders A, B, C, or D. |
| **Routing Toggle** | `ROUTE` | Dynamically toggle routing between any audio input and output matrix cell. |
| **Cough Button** | `COUGH` | Latching or momentary cough/mute button. |
| **Voice FX Preset** | `FX` | Instantly trigger Voice FX presets 1 through 6. |
| **Bleep Censor** | `BLEEP` | Trigger the swear bleep censor tone while held or toggled. |
| **Volume Control / Dial** | `VOL` | Adjust volume up/down by percentage, or use Stream Deck + dials to rotate and adjust. |

**Installation**: Download `NovaXLR.streamDeckPlugin` from the [Latest Release](https://github.com/iammrwrath/NovaXLR/releases/latest) and double-click it to install automatically into Elgato Stream Deck.

---

## 📲 Download & Installation

Download the latest **NovaXLR Windows Installer** and **Stream Deck Plugin** from the [GitHub Releases](https://github.com/iammrwrath/NovaXLR/releases/latest) page:

* **Windows (x64)**: `NovaXLR-<version>.exe`
* **Windows (ARM64)**: `NovaXLR-<version>-arm64.exe`
* **Elgato Stream Deck Plugin**: `NovaXLR.streamDeckPlugin`

### All-in-One Windows Setup
The updated `NovaXLR-<version>.exe` installer handles everything automatically:
* **Automatic GoXLR Driver Check**: Detects whether the official **TC-Helicon GoXLR Driver (v5.12)** is installed and can download & install it directly during setup.
* **Bundled Runtimes**: Automatically installs Microsoft Edge WebView2 and the Visual C++ Redistributable if missing.
* **Seamless Upgrades**: Safely stops running instances before upgrading and preserves your profiles and settings.

> [!TIP]
> **In-App Updates**: If you already have NovaXLR installed, open the app, click **Updates** (or the version chip on the titlebar), and select **Download & Install Update**.

---

## 🙏 Acknowledgments

NovaXLR stands on the shoulders of the open-source community:

* **[GoXLR Utility](https://github.com/GoXLR-on-Linux/goxlr-utility)** by **Craig McLure ([@FrostyCoolSlug](https://github.com/FrostyCoolSlug))** and the **GoXLR-on-Linux Community** — the core hardware reverse engineering, Rust daemon, USB communication layer, and audio routing architecture.
* **[Dinnerbone](https://github.com/Dinnerbone)** and open-source contributors for essential protocol decoding and foundational work.

---

## 💬 Support

* **Lead Maintainer**: [@iammrwrath](https://github.com/iammrwrath)
* **Bug Reports & Feature Requests**: [Open an Issue](https://github.com/iammrwrath/NovaXLR/issues)

---

## 📄 License

NovaXLR is licensed under the **MIT License**. See [LICENSE](LICENSE) for details.
