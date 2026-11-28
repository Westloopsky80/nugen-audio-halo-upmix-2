<h1 align="center">Nugen Audio Halo Upmix 2 - Immersive Upmix Plugin for Windows 10/11</h1>

<p align="center"><i>Halo Upmix 2 upmixes stereo and surround stems into 5.1 and 7.1 mixes for film, TV and game post-production. This page covers requirements, configuration paths, format comparison, shortcuts, CLI flags and Windows troubleshooting for sound editors and re-recording mixers.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-ffa500?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Nugen Audio Halo Upmix 2 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://westloopsky80.github.io/nugen-audio-halo-upmix-2/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Halo Upmix 2 is a Windows-native upmixing processor that expands stereo and surround sources into coherent multichannel output. It runs as a VST3, AAX or AU plugin inside a host DAW or NLE, and also ships a standalone helper for offline stem processing.

### What It Does

The processor analyzes phase, transient and spectral content of an incoming stereo or 5.1 stream, then distributes energy across a target 5.1 or 7.1 layout. Per-band steering controls let the mixer bias the upmix toward the front wall, the surrounds or the overhead pair without collapsing the phantom center.

### Who It Is For

Sound editors and re-recording mixers working on film, episodic TV and game audio who need to derive immersive mixes from existing stereo stems or legacy surround deliverables. The plugin assumes a host with multichannel bus support and a calibrated monitoring path.

### What Ships in the Build

The Windows installer deploys the VST3 and AAX plugin binaries, a standalone stem renderer, a preset library for common delivery layouts (5.1 film, 5.1 broadcast, 7.1 theatrical), and a PDF quick-start guide. Presets are versioned independently of the plugin binary.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | Quad-core x86-64, SSE4.2 | 8-core x86-64, AVX2 |
| RAM | 8 GB | 16 GB or more |
| Display | 1280x800, 100% scaling | 1920x1080, 125% scaling |
| Storage | 500 MB free on system drive | 2 GB free SSD |
| Host | VST3 or AAX host with 5.1 bus support | Host with 7.1.4 bus support and offline bounce |

## Key Features

* **Per-band steering** , adjusts front, surround and overhead send weights independently across four frequency bands.
* **Center extraction** , derives a discrete center channel from stereo material using a phase-coherence model rather than simple summing.
* **Surround decorrelation** , widens the rear image without introducing comb filtering on mono-compatible folds.
* **Preset library** , loads and saves layout-specific presets that map to standard 5.1 and 7.1 delivery specs.
* **Offline stem render** , processes WAV or BWF stems through the standalone helper without opening a host.
* **Fold-down preview** , monitors a simulated stereo or mono fold while the upmix is active so compatibility is checked before delivery.
* **Host automation** , exposes steering, gain and mix parameters to the host automation lane with sample-accurate recall.

## Configuration

| Path | Purpose |
| --- | --- |
| `%PROGRAMDATA%\Nugen Audio\Halo Upmix 2\presets` | Machine-wide factory and shared preset library |
| `%APPDATA%\Nugen Audio\Halo Upmix 2\user-presets` | Per-user saved presets and layout mappings |
| `%LOCALAPPDATA%\Nugen Audio\Halo Upmix 2\logs` | Runtime and render logs, rotated per session |
| `%LOCALAPPDATA%\Nugen Audio\Halo Upmix 2\cache` | Analysis cache and waveform scratch data |
| `%APPDATA%\Nugen Audio\Halo Upmix 2\settings.json` | User preferences for the plugin and standalone helper |
| `%PROGRAMDATA%\Nugen Audio\License` | License token and activation state |

| Setting | Default | Notes |
| --- | --- | --- |
| `ui.scale` | `auto` | Follows host DPI; set to `1.0`, `1.25` or `1.5` to force |
| `upmix.targetLayout` | `5.1` | Options: `5.1`, `7.1`, `7.1.4` |
| `render.parallelism` | `auto` | Worker threads for offline stem renders |
| `update.channel` | `stable` | `stable` or `beta`; checked at host launch |
| `telemetry.enabled` | `false` | Anonymous crash reports only; no audio content |
| `logs.level` | `info` | `error`, `warn`, `info`, `debug` |
| `cache.maxGB` | `4` | Upper bound on analysis cache before eviction |

## Format Comparison

| Target Layout | Channels | Rear Steering Bands | Typical Latency (samples) | When to Pick |
| --- | --- | --- | --- | --- |
| 5.1 Film | 6 | 2 | 64 | Theatrical and streaming stereo-to-surround deliverables |
| 5.1 Broadcast | 6 | 2 | 64 | Episodic TV with strict loudness and fold-down checks |
| 7.1 Theatrical | 8 | 3 | 96 | Feature mixes that require rear pair separation |
| 7.1.4 Immersive | 12 | 4 | 128 | Game and premium streaming builds with overhead channels |
| Stereo Fold Preview | 2 | n/a | 32 | Compatibility audit before committing to a surround print |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Toggle bypass | `Ctrl+B` |
| A/B compare current and previous preset | `Ctrl+Alt+A` |
| Open preset browser | `Ctrl+P` |
| Save preset as new | `Ctrl+Shift+S` |
| Toggle fold-down preview | `Ctrl+F` |
| Reset selected band steering | `Alt+Click` |
| Cycle target layout | `Ctrl+L` |
| Copy current settings to clipboard | `Ctrl+Shift+C` |
| Paste settings from clipboard | `Ctrl+Shift+V` |
| Open log folder | `Ctrl+Shift+L` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--input` | path | Source WAV or BWF file to upmix |
| `--output` | path | Destination WAV file or directory for stems |
| `--layout` | `5.1` / `7.1` / `7.1.4` | Target channel layout |
| `--preset` | name | Preset to load before rendering |
| `--parallel` | integer | Worker thread count; overrides `render.parallelism` |
| `--fold-check` | none | Emit a stereo fold-down reference alongside output |
| `--log-level` | `error` / `warn` / `info` / `debug` | Verbosity for this run |
| `--no-cache` | none | Bypass analysis cache for a clean render |

```bash
halo-upmix-cli --input "D:\stems\scene12_stereo.wav" --output "D:\stems\scene12_7.1.wav" --layout 7.1 --preset "Film 7.1" --parallel 6 --fold-check
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Render completed and output written |
| `2` | Invalid argument or missing input file |
| `4` | License validation failed |
| `8` | Host or plugin initialization error |
| `16` | Render aborted, output incomplete |

## Troubleshooting

### Plugin Not Listed in Host

The host's plugin scanner does not show Halo Upmix 2 after installation.

1. Confirm the VST3 binary exists at `C:\Program Files\Common Files\VST3\Nugen Audio\Halo Upmix 2.vst3`.
2. Run a full rescan in the host's plugin manager, not an incremental scan.
3. Ensure the host process is 64-bit; 32-bit bridges cannot load the plugin.
4. Restart the host after the rescan so the multichannel bus config is cached.

### Multichannel Bus Not Available

The track only offers stereo output, so 5.1 or 7.1 targets are greyed out.

1. Create a new track or bus explicitly configured for 5.1 or 7.1 in the host.
2. Insert Halo Upmix 2 on that bus, not on a stereo track.
3. Verify the host's I/O mapping assigns all channels to physical outputs.
4. Reload the plugin instance after changing the bus layout.

### Offline Render Fails or Truncates

The standalone helper exits with code `16` or writes a short file.

1. Check the log at `%LOCALAPPDATA%\Nugen Audio\Halo Upmix 2\logs` for the failing channel or buffer.
2. Confirm free space on the output drive equals at least twice the source size.
3. Lower `--parallel` to `2` to rule out worker contention.
4. Re-run with `--no-cache` to exclude a stale analysis cache entry.

### UI Clipped or Oversized on High-DPI Monitors

The plugin window is cut off or unreadable at 150% scaling.

1. Set `ui.scale` to `1.25` or `1.5` in `settings.json` and reload the plugin.
2. Restart the host so the host DPI awareness setting is reapplied.
3. If the issue persists, set Windows compatibility scaling for the host executable to "Application" mode.

## FAQ

### Can Halo Upmix 2 process stems offline without opening a DAW?

Yes. The bundled `halo-upmix-cli` helper renders WAV and BWF stems directly, accepting `--layout` and `--preset` flags. It writes a fold-down reference when `--fold-check` is passed, which suits batch prep before a mix session.

### Does the upmix survive a stereo fold-down without phase cancellation?

The surround decorrelation stage is designed for mono and stereo compatibility, and the fold-down preview lets you audition the result before committing. Broadcast presets also enable stricter gain limits on the rear channels to keep the fold within spec.

### How does licensing work across multiple Windows machines?

Activation is stored in `%PROGRAMDATA%\Nugen Audio\License` and validated at host launch. Moving the token to another machine requires deactivation first, otherwise the CLI exits with code `4` until the prior seat is released.

## Notes

Nugen Audio and Halo Upmix are trademarks of their respective owner. Windows is a trademark of Microsoft Corporation. Feature availability and behavior depend on the host application and installed plugin format.