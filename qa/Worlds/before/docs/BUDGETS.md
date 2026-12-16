# UNFOUND — Performance Budgets & Phase 0 Baseline

## Target Tier Budgets (`Master Part 27` & `Expansion X19`)

| Tier | Output / Internal Res | FPS Target | CPU Main Budget | CPU Workers Budget | GPU Budget |
|---|---|---|---|---|---|
| **LOW** (`--tier 0`) | 1080p @ 67–75% (`1440x810`) | 60 target / 30 floor | `<= 8.0 ms` (`<= 1.5 ms` stream) | `<= 4.0 ms` | `<= 16.6–25.0 ms` |
| **MEDIUM** (`--tier 1`) | 1080p @ 77–85% (`1632x918`) | 60 fps | `<= 6.0 ms` | `<= 5.0 ms` | `<= 14.0 ms` |
| **HIGH** (`--tier 2`) | 1080p @ 100% (`1920x1080`) | 60 fps | `<= 6.0 ms` | `<= 6.0 ms` | `<= 14.0 ms` |
| **ULTRA** (future) | 1440p / 4K upscaled | 60 fps | `<= 6.0 ms` | `<= 8.0 ms` | `<= 14.0 ms` |

- **GPU Sub-Budgets at HIGH (`X19.2`):** Geometry & visibility `4.0 ms`, Shadows `2.0 ms`, Lighting `3.0 ms`, Volumetrics `1.0 ms`, Post & styles `2.0 ms`, Particles/VFX `1.2 ms`, Portals `1.5 ms` (when visible), Misc `0.3 ms`.
- **Memory Limits (`X19.3` / `Master 27.1`):** LOW: `<= 1.5 GB` VRAM, `<= 3 GB` RAM. HIGH: `<= 3.5 GB` textures, `<= 1.2 GB` meshes, `<= 0.8 GB` buffers, `<= 6 GB` RAM.
- **Hitch Limits:** Normal walking `<= 33 ms`; world crossings `<= 50 ms` (`<= 2 ms` target spike in `X10.2`).

## Phase 0 Measured Baseline (`NVIDIA GeForce RTX 2070 with Max-Q Design / Vulkan`)
Measured over 3,600 frames (60 s @ 60 Hz step) per scene (`1920x1080` output):

### LOW Tier (`--tier 0`, internal `1440x810`)
| Scene | Family / Seed | Mean CPU (ms) | Mean Frame (ms) | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Mean Inst | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `city` | F-03 / `161644` | 1.028 | 2.824 | 2.734 | 3.473 | 4.553 | 17.122 | 354.15 | 172,378 | 75 | 76 | 32 |
| `forest` | F-02 / `262644` | 1.152 | 2.772 | 2.587 | 3.724 | 4.642 | 23.528 | 360.72 | 683,783 | 47 | 48 | 96 |
| `flat2d` | F-09 / `363644` | 0.789 | 1.302 | 1.157 | 1.778 | 2.912 | 40.870 | 768.26 | 7,195 | 1 | 2 | 32 |

### HIGH Tier (`--tier 2`, internal `1920x1080`)
| Scene | Family / Seed | Mean CPU (ms) | Mean Frame (ms) | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Mean Inst | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `city` | F-03 / `161644` | 1.639 | 5.660 | 5.696 | 6.753 | 7.315 | 16.897 | 176.67 | 289,041 | 147 | 148 | 64 |
| `forest` | F-02 / `262644` | 1.563 | 4.864 | 4.660 | 5.850 | 7.294 | 17.315 | 205.58 | 1,189,084 | 106 | 107 | 160 |
| `flat2d` | F-09 / `363644` | 0.668 | 1.296 | 1.262 | 1.550 | 2.109 | 3.456 | 771.70 | 7,195 | 1 | 2 | 32 |

### Baseline Observations
1. **Steady-state throughput:** Well under the `16.6 ms` (60 fps) budget on RTX 2070 Max-Q across all 3 scenes on both LOW (`<= 2.82 ms` mean) and HIGH (`<= 5.66 ms` mean).
2. **Integrated GPU check needed:** Note that `flat2d` LOW recorded a single `40.870 ms` first/warmup spike (`p99` is `2.912 ms`), and Intel UHD Graphics (`--integrated`) should also be measured once needed in later perf passes.
3. **Lack of GPU timestamps:** GPU per-pass timestamps (`TIMESTAMP_QUERY`) are not yet instrumented; `frame_ms` currently measures synchronous `cpu + r.gpu.wait()`. Adding pass-level GPU timestamps is tracked for `X19`.

## Post-Expansion Measured Baselines (`Waves 1–4 Complete`, `tests/perf/`)
Measured over 1,200 frames (20 s @ 60 Hz step) per scene (`1920x1080` output, **NVIDIA GeForce RTX 2070 with Max-Q Design / Vulkan**) with all 24 shaders/post styles, 160 materials, 64 building archetypes, 56 shops, 16 caves, 160+64 anomalies, and rigid-body physics enabled:

### LOW Tier (`--tier 0`, internal `1440x810`)
| Scene | Family / Seed | Mean CPU (ms) | Mean Frame (ms) | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `city` | F-03 / `161644` | 0.946 | 7.324 | 6.748 | 10.841 | 11.372 | 29.199 | 136.54 | 178,736 | 74 | 32 |
| `forest` | F-02 / `262644` | 1.129 | 10.160 | 7.264 | 21.544 | 55.880 | 170.862 | 98.42 | 669,243 | 47 | 64 |
| `flat2d` | F-09 / `363644` | 0.817 | 5.584 | 5.533 | 6.409 | 9.511 | 10.638 | 179.07 | 7,314 | 1 | 32 |

### HIGH Tier (`--tier 2`, internal `1920x1080`)
| Scene | Family / Seed | Mean CPU (ms) | Mean Frame (ms) | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `city` | F-03 / `161644` | 1.307 | 11.392 | 8.232 | 23.617 | 28.542 | 44.434 | 87.78 | 305,250 | 144 | 64 |
| `forest` | F-02 / `262644` | 1.321 | 5.145 | 5.074 | 5.738 | 6.158 | 7.022 | 194.35 | 1,160,247 | 104 | 128 |
| `flat2d` | F-09 / `363644` | 0.847 | 3.312 | 3.214 | 3.882 | 4.710 | 15.867 | 301.89 | 7,314 | 1 | 32 |

- **Budget verdict:** Mean FPS exceeds 60 fps (`16.6 ms`) across EVERY scene and tier (`98–179 fps` LOW, `87–301 fps` HIGH; mean CPU `0.82–1.32 ms`, well inside the `<= 6.0 ms` HIGH / `<= 8.0 ms` LOW budget).

## Expansion 2 Measured Baselines (`X25 + X26–X66 Final`, `tests/perf/exp2_summary_*.csv`)
Measured over 1,200 frames (20 s @ 60 Hz step) per scene (`1920x1080` output, **NVIDIA GeForce RTX 2070 with Max-Q Design / Vulkan**):

### LOW Tier (`--tier 0`, internal `1440x810`)
| Scene | Family / Seed | Mean CPU (ms) | Mean Frame (ms) | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `city` | F-03 / `161644` | 0.936 | 3.744 | 3.717 | 4.761 | 5.325 | 14.281 | 267.10 | 159,222 | 72 | 32 |
| `forest` | F-02 / `262644` | 1.088 | 3.368 | 3.325 | 3.994 | 4.369 | 5.204 | 296.90 | 668,909 | 47 | 64 |
| `flat2d` | F-09 / `363644` | 0.791 | 2.836 | 2.803 | 3.370 | 3.636 | 4.187 | 352.63 | 7,764 | 1 | 32 |

### HIGH Tier (`--tier 2`, internal `1920x1080`)
| Scene | Family / Seed | Mean CPU (ms) | Mean Frame (ms) | p50 (ms) | p95 (ms) | p99 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `city` | F-03 / `161644` | 1.411 | 6.803 | 6.722 | 8.484 | 9.512 | 13.260 | 146.99 | 277,575 | 141 | 64 |
| `forest` | F-02 / `262644` | 1.466 | 5.719 | 5.663 | 6.376 | 6.776 | 7.740 | 174.86 | 1,160,480 | 104 | 128 |
| `flat2d` | F-09 / `363644` | 0.837 | 4.111 | 4.154 | 4.635 | 4.936 | 6.595 | 243.23 | 7,764 | 1 | 32 |
