<h1 align="center">Splice Studio - Screen Capture and Live Streaming Suite on Windows 10/11</h1>

<p align="center"><i>Splice Studio records screens, cameras, and game audio while mixing multiple scenes and filters in real time. Streamers, tutorial authors, and support engineers run it to broadcast to Twitch or YouTube or to capture clean local archives. This page documents specifications, configuration paths, CLI flags, hotkeys, and known fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Splice Studio on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://vi5antoso86.github.io/splice-studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#encoder-comparison">Encoder Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Splice Studio is a Windows-native capture and broadcast application built around a scene graph, per-source filter chains, and a plugin bridge for encoder and output extensions.

### What It Does

Captures desktop regions, full monitors, game windows, and connected cameras as discrete sources, composites them into switchable scenes, and encodes the result to a local file or an RTMP/RTMPS endpoint. Audio is routed through a per-scene mixer with separate tracks for game, microphone, and system output.

### Who It Is For

Live broadcasters who need scene switching under a hotkey, instructors recording multi-camera lessons, and IT staff documenting reproducible procedures on a laptop. The settings surface is exposed as plain JSON so profiles can be versioned, diffed, and deployed across machines.

### What Ships in the Build

The installer bundles the capture engine, the scene editor, a tray agent, and `splice-cli.exe`. Encoder plugins (hardware variants and third-party filters) are installed separately into the plugin directory described below.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (build 19044) | Windows 11 22H2 or later |
| CPU | 4-core x86-64, SSE4.2 | 8-core with AVX2 |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11.1 capable, 2 GB VRAM | DX12 capable, 6 GB VRAM, hardware encoder |
| Storage | 2 GB free on system drive | NVMe SSD with 50 GB for capture buffer |
| Capture | Single 1080p60 monitor | Dual monitors with mixed DPI or refresh rates |

## Key Features

* **Scene Graph Composition** , layers unlimited bitmap, display, window, camera, and text sources per scene with per-source transform.
* **Hardware Encoding Paths** , selects QuickSync, NVENC, AMF, or software x264 at stream start and falls back automatically when initialization fails.
* **Per-Source Filter Chains** , applies crop, color key, LUT, noise gate, and gain filters in a chainable order with per-filter bypass.
* **Replay Buffer** , holds a rolling configurable window of encoded frames in RAM and flushes to disk on hotkey.
* **Profile Switching** , swaps the entire source and output tree between saved profiles without restarting the engine.
* **Plugin Bridge** , loads signed DLLs from the plugin directory to add encoders, filters, or output protocols.
* **Tray Agent Control** , starts, stops, and toggles recording from the system tray without raising the main window.
* **Recording and Streaming Simultaneously** , fans one encoder output to both a local archive and an RTMP target from a single capture pass.

## Configuration

| Path | Purpose |
| --- | --- |
| `%APPDATA%\SpliceStudio\profiles\` | Named configuration profiles, one JSON file each. |
| `%LOCALAPPDATA%\SpliceStudio\logs\` | Rolling engine, encoder, and plugin logs. |
| `%LOCALAPPDATA%\SpliceStudio\cache\` | Thumbnail cache, scene previews, and shader cache. |
| `%APPDATA%\SpliceStudio\scenes\` | Scene definitions and per-source parameter snapshots. |
| `%PROGRAMDATA%\SpliceStudio\plugins\` | Machine-wide plugin DLLs loaded by all users. |
| `%PROGRAMDATA%\SpliceStudio\presets\` | Shared encoder presets deployed by administrators. |

| Setting | Default | Notes |
| --- | --- | --- |
| `general.autostartTray` | `false` | Launch minimized to tray at login. |
| `general.updateChannel` | `stable` | Accepts `stable`, `beta`, or `pinned`. |
| `logging.level` | `info` | `debug` and `trace` increase disk churn. |
| `general.telemetry` | `false` | Opt-in diagnostics, off by default. |
| `hotkeys.recordingToggle` | `Ctrl+Shift+R` | Applies globally unless the tray agent is disabled. |
| `output.replayBufferSeconds` | `30` | Range 5 to 300, bounded by available RAM. |
| `encoder.fallbackToSoftware` | `true` | Retries x264 when a hardware encoder fails at start. |

## Encoder Comparison

| Encoder | Typical 1080p60 Bitrate | GPU Load | Latency | When to Pick |
| --- | --- | --- | --- | --- |
| NVENC (H.264) | 6000 kbps | 8 to 14 % | 2 to 3 frames | NVIDIA 20-series or newer, single-PC streaming. |
| QuickSync (H.264) | 6000 kbps | 6 to 12 % | 3 to 4 frames | Intel iGPU with a discrete GPU doing the game. |
| AMF (H.264) | 6500 kbps | 9 to 15 % | 2 to 4 frames | AMD RDNA cards on recent Adrenalin drivers. |
| x264 software | 6000 kbps | 35 to 60 % | 4 to 6 frames | No hardware encoder, or quality-critical archival. |
| AV1 (hardware) | 4000 kbps | 10 to 18 % | 3 to 5 frames | RTX 40-series or Arc GPUs targeting YouTube ingest. |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Start or stop recording | `Ctrl+Shift+R` |
| Start or stop streaming | `Ctrl+Shift+S` |
| Save replay buffer to disk | `Ctrl+Shift+B` |
| Cycle to next scene | `Ctrl+Shift+N` |
| Cycle to previous scene | `Ctrl+Shift+P` |
| Toggle microphone mute | `Ctrl+Shift+M` |
| Toggle desktop audio mute | `Ctrl+Shift+A` |
| Show or hide main window | `Ctrl+Shift+H` |
| Open settings | `Ctrl+,` |
| Screenshot current scene to clipboard | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--profile` | name | Load a saved profile by name at startup. |
| `--scene` | name | Activate a specific scene on launch. |
| `--start-recording` | none | Begin recording immediately after engine init. |
| `--stream` | url | Push to the given RTMP or RTMPS endpoint. |
| `--stream-key-file` | path | Read the stream key from a file instead of the profile. |
| `--log-level` | `info`, `debug`, `trace` | Override the configured log verbosity. |
| `--plugins-path` | path | Add an extra directory to the plugin search order. |
| `--no-tray` | none | Run without the tray agent, useful for kiosk or headless setups. |

```bash
splice-cli.exe run --profile "Workshop" --scene "Slides" --start-recording --log-level debug
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Normal shutdown after requested operation. |
| 2 | Invalid flag or argument combination. |
| 3 | Encoder initialization failed. |
| 4 | RTMP handshake or ingest rejected. |
| 5 | Plugin load failure in a required path. |

## Troubleshooting

### Hardware encoder fails to initialize

Streaming start aborts with "encoder init failed" shortly after clicking Start.

1. Confirm the GPU driver is current and supports the selected encoder (NVENC, QuickSync, or AMF).
2. In Settings, Encoder, set the fallback option to software and retry to isolate the hardware path.
3. Close other applications holding the hardware encoder session; some browsers pin it during uploads.
4. Check `%LOCALAPPDATA%\SpliceStudio\logs\encoder.log` for the driver-reported error code.
5. Reduce resolution or fps one step and retest before filing a report.

### Black preview when capturing a game window

The preview shows only a black rectangle even while the game is running.

1. Switch the source type from window capture to game capture and re-select the process.
2. For DX12 and Vulkan titles, enable the "allow capture of overlays" toggle and restart the game.
3. Run Splice Studio and the game at the same privilege level; an elevated game blocks non-elevated capture.
4. Disable any third-party overlay (Discord, GeForce Experience) and retest.

### Audio drift between microphone and game track

Recorded tracks gradually desync over a long session.

1. Set the microphone sample rate and the game output rate to the same value (typically 48 kHz).
2. Disable any virtual audio cable in the scene and route devices directly while testing.
3. Raise the audio buffer in Settings, Audio, from 20 ms to 40 ms.
4. Trim initial silence in the mixer so both tracks start at the same frame.

### RTMP connect but stream disconnects after several minutes

The stream starts, then drops with a connection reset around the 3 to 5 minute mark.

1. Lower the target bitrate by 20 percent and confirm the upstream bandwidth holds.
2. Change the keyframe interval to 2 seconds to match common ingest expectations.
3. Switch ingest region and retest; transient ISP routing causes this pattern.
4. Check `%LOCALAPPDATA%\SpliceStudio\logs\output.log` for the disconnect reason emitted by the transport layer.

## FAQ

### Can Splice Studio record and stream at the same time from one capture pass?

Yes. Recording and streaming consume the same encoded output by default, so CPU and GPU cost does not double. Independent quality targets per destination are available in the Output tab, at the cost of a second encode.

### How do I move a full setup to another PC?

Copy the entire `%APPDATA%\SpliceStudio\profiles` and `scenes` directories, plus any plugin DLLs from `%PROGRAMDATA%\SpliceStudio\plugins`. Reinstall the build on the target machine, launch once, then replace the folders before starting the engine.

### Does Splice Studio support AV1 ingest on YouTube?

Hardware AV1 encoders are selectable when the GPU exposes them through the plugin bridge. YouTube accepts AV1 over RTMPS at the lower bitrates listed in the encoder comparison above; if the hardware encoder is unavailable, x264 remains the default fallback.

## Notes

Splice Studio is an independent application. Twitch, YouTube, NVIDIA, Intel, AMD, and Microsoft are trademarks of their respective owners. Canonical settings live in the profile JSON; anything documented here reflects the current stable channel unless a beta-specific note is called out.