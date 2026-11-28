<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:6d7245674a6c409757446c82568422585ef5362bd77ba3bac744998fcd6a7027 -->

# Xbox Emulator

**An experimental Windows compatibility layer for an Xbox Series title, built on VIctory.**

This fork focuses on smoother frame delivery, faster texture streaming and
more reliable rendering on PC. It translates the title's shaders and maps its
graphics work to Direct3D 12. The immediate goal is stable gameplay at 30 FPS
without ray tracing, with better image quality and lower frame times as the
project develops.

[Get started](#get-started) · [Settings](#settings) ·
[Performance](#performance-and-status) · [Troubleshooting](#troubleshooting) ·
[Credits](#credits)

> This is a work in progress. You need your own copy of the supported title.
> This repository does not distribute the game, its executable, shaders or
> assets. It is not affiliated with the game's developer or publisher.

## What this fork brings

- **Texture streaming:** background uploads, bounded work per frame and a
  queue that gives new textures and retries a turn. Texture readback also
  returns shader-written data to the title when the CPU needs it.
- **Graphics performance:** parallel command recording, asynchronous
  submission, GPU-assisted buffer work and optional renderer experiments.
- **Lighting:** an estimated indirect-light option for play without ray tracing,
  plus an experimental path for the title's ray-traced lighting.
- **Shader and pipeline caching:** translate shaders ahead of time and warm
  pipelines used in previous sessions.
- **Diagnostics:** frame timing, capture and replay tools for investigating
  rendering issues.

Hardware and scenes affect results. These changes do not guarantee a
particular frame rate, and the newest changes still need gameplay measurements.

## Requirements

- Windows 10 or 11, 64-bit.
- A CPU with AVX2.
- A Direct3D 12 GPU supporting Shader Model 6.6 and mesh shaders.
- [Rust via rustup](https://rustup.rs/) and the Microsoft C++ build tools with
  the **Desktop development with C++** workload. The repository pins its
  Rust toolchain in [rust-toolchain.toml](rust-toolchain.toml).
- Your own copy of the supported title, stored outside this repository.

The project has been tested primarily on a Windows 11 system with 64 GB of
RAM and a Radeon RX 7900 XTX. Memory use is high; 64 GB of RAM is recommended
for now. Results on other configurations can differ.

## Get started

Run these commands in PowerShell:

```powershell
git clone https://github.com/rpcoid/xbox-emulator.git
cd xbox-emulator

# Configure paths to your files, outside this repository.
Copy-Item victory.example.toml victory.toml
notepad victory.toml

# Build the diagnostic profile used by the launcher by default.
cargo build --locked --profile diag -p victory --features diagnostics
```

Set `[paths].game_dir` in `victory.toml` to your title's directory. The
default cache is `%LOCALAPPDATA%\victory\cache`; saves and settings use
`%LOCALAPPDATA%\victory\data`. The example configuration explains how to
change these locations.

Start the title with the path to your own executable:

```powershell
.\scripts\play.ps1 -Exe "D:\path\to\your\title.exe"
```

The launcher applies this fork's recommended settings and uses
`target\diag\victory.exe`. Run it from a normal PowerShell window. To check
your configuration, use:

```powershell
cargo run -p victory -- config
```

### Optional: prepare shaders and pipelines

Shader compilation can cause stutter, especially on the first run. To
translate shaders ahead of time, supply the paths to your shader archives:

```powershell
.\target\diag\victory.exe shaders "D:\path\to\your\shader-archive"
```

To record pipelines for warming, play a session with
`VICTORY_PIPELINE_BOOK=1`, then warm the pipelines it used before the next
run:

```powershell
.\scripts\play.ps1 -Exe "D:\path\to\your\title.exe" -More @{ VICTORY_PIPELINE_BOOK = '1' }
.\target\diag\victory.exe warm --used
```

## Settings

Pass launcher options after `-Exe`:

| Option | Purpose |
| --- | --- |
| `-Safe` | Try a more conservative set of renderer settings when troubleshooting. |
| `-RayTracing` | Enable the title's experimental ray-traced indirect lighting. |
| `-WindowMax 1920x1080` | Limit the displayed window size while preserving its proportions; this does not change the game's render resolution. |
| `-Build release` | Use `target\release\victory.exe` after building with `cargo build --release --locked -p victory`. |
| `-Fsr4K quality` | Enable the PC FSR 4K profile; `balanced` and `performance` are also available. |

For FSR 4K, set `[paths].fidelityfx_dir` in `victory.toml` or
`VICTORY_FIDELITYFX_DIR` to a folder containing AMD's signed
`amd_fidelityfx_upscaler_dx12.dll`. The profile targets the retail 1.0.2.1
Series X 4K SDR configuration. See the
[AMD FidelityFX SDK 2.4.0 binaries](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/tree/v2.4.0/Kits/FidelityFX/signedbin).

The launcher sets `VICTORY_AMBIENT=0.8` for its non-ray-traced light
estimate. Use `-More` to pass a setting explicitly:

```powershell
.\scripts\play.ps1 -Exe "D:\path\to\your\title.exe" -More @{ VICTORY_AMBIENT_PROBE_LIMIT = '2' }
```

`VICTORY_AMBIENT_PROBE_LIMIT` accepts values from 1 to 4; the default is 4.
Lower values reduce the title probe contribution in estimate mode. The
launcher clears inherited `VICTORY_*` settings other than path settings, so
use `-More` for other overrides.

### Experimental renderer switches

These switches are off by default and can be supplied through `-More`:

| Switch | Purpose |
| --- | --- |
| `VICTORY_PORT_CONSTANTS=1` | Lets the GPU read the title's constants heap in place. |
| `VICTORY_PORT_DESCRIPTORS=1` | Tracks patched descriptor writes instead of scanning every changed heap page. |
| `VICTORY_PORT_CBV=1` | Lets translated shaders read constant buffers in place. |
| `VICTORY_PORT_GUARD=1` | Changes how write guards coordinate faults and refreshes. |
| `VICTORY_PORT_JOURNAL=1` | Changes how heap records and journal notes are gathered. |

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:b20b92c89a971855667670c28c5b45e7aaf0c4300ab22d4afaee2f11ed76c507 -->

For a room that stays too dark without ray tracing, try adding
`VICTORY_AMBIENT_FLOOR = '0.02'` to your existing `-More` table. This is a
starting point for comparison, in the same units as `VICTORY_AMBIENT=constant:<level>`.
The floor is off by default and applies only to the diffuse estimate. It
does not raise the cap on retained probes.

`VICTORY_WIDE_THREADS` sets the number of helper threads for buffer
refreshes and copy-back (1 to 15). The default is a quarter of logical CPUs,
with 2 to 6 helpers. Compare the same route before changing it permanently.

The ambient floor and worker tuning were adapted from
[VIctory-BigCheese's AMD branch](https://github.com/computermakemegta6/VIctory-BigCheese/tree/amd).

See [the detailed command and switch guide](docs/README-fxceless.md) for direct
CLI usage, controls and diagnostics.

<!-- /coderabbit-ai-generated:v1 -->

## Performance and status

The latest published measurements in the existing notes are from **November
26, 2026**, on Windows 11 with an Intel i9-12900K, 64 GB RAM and Radeon RX
7900 XTX, with ray tracing off:

| Scenario | Observed frame time |
| --- | --- |
| City street, Series S, renderer patches 1, 2, 5, 6 and 7 | About 45 ms (about 22 FPS) |
| Same scene before those patches | 57–75 ms (about 13–17 FPS) |
| Series X, renderer patches 1 and 2 | About 53 ms (about 19 FPS) |

These are historical measurements from one machine, not results for the
latest changes. The notes report about 30 GB of private memory and 10.5 GB of
VRAM on that system. See [performance findings](docs/findings.md) for context.

Known issues include distant object flicker, delayed textures, uneven indoor
lighting and first-run pipeline stutter. Ray tracing and renderer patches
remain experimental; capturing frames in the world can trigger the title's
watchdog.

## Troubleshooting

- **Rendering problems:** start with `-Safe`, then compare settings one at a
  time. Try `-RayTracing` when investigating indirect lighting.
- **Stutter:** record pipelines during a session, then use `warm --used` as
  shown above.
- **Out of memory or Windows error 1455:** check **Committed** in Task
  Manager's Memory view. Close other applications or increase the Windows
  paging file, then retry.
- **Wrong GPU:** pass `-More @{ VICTORY_D3D12_ADAPTER = 'NVIDIA' }` with
  part of an adapter name, or use a zero-based DXGI adapter index.
- **More detail:** see [the troubleshooting and diagnostics guide](docs/README-fxceless.md)
  and [ray tracing notes](docs/fork-ray-tracing.md).

## Project guides

- [Performance findings](docs/findings.md)
- [Architecture](docs/architecture.md)
- [Frame capture and replay](docs/replay.md)
- [Ray tracing](docs/fork-ray-tracing.md)
- [Asset policy](docs/asset-policy.md)

## Credits

This project builds on the work of VIctory and its community:

- [Marvisak/VIctory](https://github.com/Marvisak/VIctory) and contributors:
  the loader, runtime services, Direct3D 12 backend and shader recompiler.
- [fxceless/victory-fork](https://github.com/fxceless/victory-fork):
  the starting fork and contributions from its authors.
- [DexNom/VIctory](https://github.com/DexNom/VIctory): ray tracing, texture
  work and the PC FidelityFX bridge.
- [Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD):
  the ambient-light idea, pipeline workers and work by romainhedouin.
- [FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY).
- [myokex/victory-amd](https://github.com/myokex/victory-amd), Spexivus,
  joroyt and tightfall: memory guard work; Joshua Odom: title memory reads.
- Geckomacabre and cxy0072019-sketch: texture readback.
- [crossducking/RAZDA4A-XEN](https://github.com/crossducking/RAZDA4A-XEN):
  research behind texture queue fairness and descriptor fixes.
- [XCL](https://github.com/ivall/xcl) (GPL-2.0-only) was consulted for
  behavior; its code is not included.

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE). The BCPack format tables
are an exception to that license; details are in the
[asset policy](docs/asset-policy.md).


<!-- /coderabbit-ai-generated:v1 -->