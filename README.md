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

[**Download**](#-download) · [**Features**](#-features) · [**Stream Deck Plugin**](#-elgato-stream-deck-plugin) · [**Credits**](#-acknowledgments) · [**Support**](#-support)

</div>

> [!WARNING]
> **Active Development / Beta Notice**: NovaXLR is currently in active development. You may encounter bugs, unexpected behavior, or UI quirks. If you find any issues, please [open an issue on GitHub](https://github.com/iammrwrath/NovaXLR/issues) with reproduction steps and logs.

---

## 🎛️ Overview

**NovaXLR** is a modernized audio mixer and routing controller suite for **TC-Helicon GoXLR** and **GoXLR Mini** devices on Windows. Engineered for streamers, content creators, and audio power users, NovaXLR delivers studio-grade control with an Obsidian dark aesthetic, full-window dynamic responsiveness, and native Elgato Stream Deck integration.

<div align="center">
  <img src="assets/examples/novaxlr_ui_preview_1796236046617.jpg" alt="NovaXLR UI Preview" width="100%" />
</div>

---

## ✨ Features

* **Obsidian Studio UI**: Deep obsidian backdrop (`#080a0e`), translucent glass panels, frameless integrated titlebar, and a symmetrical 4x2 system grid for quick access to Mic Setup, Settings, Device Options, and Updates.
* **Dynamic Responsive Layout**: Edge-to-edge scaling across 1080p, 1440p, 4K, and ultrawide monitors with zero outer viewport scrollbars and a proportional real-time hardware visualizer.
* **In-App 1-Click Updates**: Automatically checks GitHub Releases and lets you download and install updates directly from the titlebar.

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

## 📲 Download

Download the **NovaXLR Windows Installer** and **Stream Deck Plugin** from the [GitHub Releases](https://github.com/iammrwrath/NovaXLR/releases/latest) page.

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
