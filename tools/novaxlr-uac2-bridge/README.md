# NovaXLR UAC2 Bridge (Standalone Experimental Prototype)

A **100% standalone** experimental crate on branch `feat/standalone-uac2-router` designed to:
1. **Inspect & diagnose** Windows GoXLR driver stability (USB Selective Suspend, driver bindings, conflicting processes, WASAPI endpoints).
2. **Prototype a Thesycon-free audio path** on Windows using Microsoft's built-in USB Audio Class 2.0 driver (`usbaudio2.sys`) + a real-time multi-channel WASAPI splitter/router.

> **Production Safety:** This crate has its own `[workspace]` table and does **not** touch the root `NovaXLR` workspace, `Cargo.lock`, or installed production binaries.

## Commands

```powershell
# Inspect current GoXLR USB driver bindings & WASAPI endpoints
cargo run --manifest-path tools/novaxlr-uac2-bridge/Cargo.toml -- inspect

# Run the Windows Driver & USB Health Check
cargo run --manifest-path tools/novaxlr-uac2-bridge/Cargo.toml -- health

# Print the GoXLR UAC2 10-ch playback / 8-ch capture channel map
cargo run --manifest-path tools/novaxlr-uac2-bridge/Cargo.toml -- map

# Dry-run the multi-channel playback router (Host -> GoXLR 10-ch)
cargo run --manifest-path tools/novaxlr-uac2-bridge/Cargo.toml -- route --output "GoXLR" --map game="CABLE Output" --dry-run

# Dry-run the multi-channel capture splitter (GoXLR 8-ch -> Host)
cargo run --manifest-path tools/novaxlr-uac2-bridge/Cargo.toml -- route-capture --input "GoXLR" --map chat-mic="CABLE Input" --dry-run
```
