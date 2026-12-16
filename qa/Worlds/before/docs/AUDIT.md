# UNFOUND — Phase 0 Codebase & Architecture Audit

> **Scope:** Full audit of the existing UNFOUND demo workspace prior to expansion phases (`P1`–`P10`), including Addendum `X25 — 512-bit world keys` (`PROMPT X§22`).
> **Note:** No gameplay, audio, or rendering behavior was altered during Phase 0; only the requested F3 overlay metrics, `chunk_order_independence` test, `--baseline` capture mode, governance files, and tool stubs were added.

---

## 1. Stack, Versions & Hardware (`X1.2`)

| Component | Observed Value |
|---|---|
| **Language & Edition** | Rust (`edition = "2024"`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`) |
| **Linker** | `rust-lld.exe` on `x86_64-pc-windows-msvc` (`.cargo/config.toml`) |
| **Graphics API** | `wgpu = "30.0.2"` (features: `std`, `wgsl`, `vulkan`, `dx12`; no third-party game engine) |
| **Window & Input** | `winit = "0.30.13"` (`ApplicationHandler`), `gilrs = "0.11"` (gamepad) |
| **Math & Data** | `glam = "0.29.3"`, `bytemuck = "1.25.2"`, `serde = "1"`, `ron = "0.12"`, `serde_json = "1"`, `lz4_flex = "0.12"` |
| **Audio / UI / Media** | `cpal = "0.18.2"`, `fontdue = "0.9"`, `crossbeam-channel = "0.5.17"`, `image = "0.25.10"` (PNG) |
| **Safety Policy** | `#![forbid(unsafe_code)]` across all 18 workspace crates |
| **Target Platform** | Windows desktop (`x86_64-pc-windows-msvc`, release uses `windows_subsystem = "windows"`) |
| **Detected Host Hardware** | Intel Core i7-10750H (6 cores / 12 threads), 16 GB RAM, **NVIDIA GeForce RTX 2070 with Max-Q Design (Vulkan)**, Intel UHD Graphics (DX12) |

### Workspace Crates (18 crates, 38 `.rs` files, ~351 KB Rust source)
`uf_core`, `uf_jobs`, `uf_physics`, `uf_audio`, `uf_save`, `uf_ui`, `uf_world`, `uf_render`, `uf_game`, `gen_core`, `gen_terrain`, `gen_interior`, `gen_city`, `gen_flora`, `gen_fauna`, `gen_space`, `gen_flat2d`, `gen_anomaly`, `unfound` (binary).

---

## 2. Master Design Bible Status (`Parts 0–32`)

| Master Part | Status | % Est. | Files / Symbols | Summary & Gaps vs. Master + Expansion |
|---|---|---|---|---|
| **Part 2–3: Engine & Layout** | Done | 85% | `Cargo.toml`, `.cargo/config.toml`, `crates/unfound/src/main.rs` | Clean 18-crate workspace, shader hot-reload (`poll_data`). Missing: `uf_tools` (`egui` devtools), `#include`/`#define` WGSL preprocessor, `tracy` feature, GPU timestamp queries. |
| **Part 4: Determinism & Seed Tree** | Done (64-bit) | 85% | `crates/uf_core/src/lib.rs`, `tests/golden.rs` | `Rng` (PCG32), `mix` (SplitMix64), `hash2`/`hash3`/`hash4`, `u01`, `Choice` (Vose), `Label`, `WorldId`, `gpu_hash` parity. Needs upgrade to **512-bit `WorldKey` (BLAKE3)** per `X25` (`PROMPT X§22`). |
| **Part 5: Coords, Floating Origin & Streaming** | Partial | 65% | `uf_core::WorldPos`, `uf_world::{Stream, origin, priority}` | `i64` chunk + `f32` local with `normalise`/`delta`/`render`, priority + hysteresis + 1.35 ms/4 MB integration budget. **Gap:** No `LayerCache` for cross-chunk hydrology/roads; no disk region cache; `Stream::tick` rebases per-chunk only. |
| **Part 6: FPS Controller & Physics** | Partial | 60% | `crates/uf_physics/src/lib.rs` (`Walker`, `Mode`) | 60 Hz fixed step + interpolation, collide-and-slide vs chunk `Aabb` solids + heightfield fast path, `Ground/Air/Swim/Float/Flat/Sit`, coyote time, jump buffer, step-up/down. **Gap:** No rigid-body physics, joints, cloth, ropes, buoyancy, or triangle-mesh collision (`X18`). |
| **Part 7: Room Zero, Wardrobe, Departure, Thresholds** | Partial | 70% | `gen_interior/src/{bedroom,door}.rs`, `gen_anomaly/src/threshold.rs`, `uf_game/src/lib.rs` | Room Zero layout, time loop (16:44/16:45 clock, 47s bird, 3m reset), gaze hallucinations (`Stars`/`Paper`), wardrobe open, Departure subtitle + `room_zero_sealed` flag, Parallel Room, 10 threshold meshes + live portal preview. **Gap:** No mother/boy VO (`X2`), only 1 blend transition curtain (`post.wgsl` vs 24 types in `X10`), portal uses single fixed look direction on exit (`gate()` on `ORIGIN` cell). |
| **Part 8: World Genome** | Partial | 65% | `crates/gen_core/src/genome.rs`, `assets/data/families.ron` | `Catalog`, `Genome`, `Summary::distance` (`M-30` >= 0.25), strangeness curve, intro urn (`F-01..09`), `splice`, `anomaly`, `motif`. **Gap:** Single `families.ron` rather than per-family schemas; lacks World Composer lookahead (`X21`, `MX-29`), light recipes (`X7`), and style zone maps (`X6`). |
| **Part 9: World Families (64)** | Partial | 45% | `assets/data/families.ron`, `gen_*` crates | All 64 IDs registered and traversable (`--sweep 500` clean), but share ~10 coarse `Kind` generators with palette/parameter tweaks rather than 64 deep bespoke recipes. |
| **Part 10: Terrain** | Partial | 40% | `crates/gen_terrain/src/lib.rs` | Lattice-split f64 value noise + domain warp + pixel greedy meshing (`pixel()`) + LOD skirts + water plane. **Gap:** Missing Perlin/OpenSimplex/Worley, analytic derivatives, droplet/thermal erosion, coarse hydrology/rivers (`M-26`), real 3D cave volumes (`X16`), and GPU compute field generation. |
| **Part 11: Vegetation** | Partial | 35% | `crates/gen_flora/src/{lib,details,landscape}.rs` | Stratified tree scatter, giant trunks, voxel trees, undergrowth grass/flowers/crystals/fungi/corals/ruins, wind vertex sway in `world.wgsl`. **Gap:** No space colonization (`M-25`), no L-systems (`M-24`), no per-world cached species meshes or GPU grass scatter (`X9`/`X11`). |
| **Part 12: Fauna** | Partial | 25% | `crates/gen_fauna/src/lib.rs` | Animated procedural mantas, birds, fish, insects/fireflies, and sky traffic generated per-frame into `live: Mesh`. **Gap:** No GPU boids (`M-80`/`MX-11`), no curl noise (`M-81`), no FABRIK IK (`M-83`), no per-world species body-plan generator. |
| **Part 13: Cities** | Partial | 30% | `crates/gen_city/src/{lib,brass}.rs`, (`street.rs` unused) | Repeating 32x32 m crossroad chunks with 4 corner lots, brass clock/gear fronts, airships, skybridges, tower mode. **Gap:** Uniform repeating street grid (`street.rs` is orphaned/dead code!), no tensor-field roads (`M-34`), no half-edge blocks/lots (`M-35`), only 1 basic building block grammar vs 64 archetypes (`X11`). |
| **Part 14: Interiors** | Partial | 35% | `crates/gen_interior/src/{lib,bedroom,rooms}.rs` | Fixed Room Zero + mutated Parallel Room, basic `apartment()` in city lots, and uniform 4x4 grid `Rooms` generator (library, mall, train, cathedral, catacombs). **Gap:** No treemap floor plans (`M-39`), no annealing furniture layout (`MX-23`), no 56 unique shop types (`X12`), no salon painting packing (`MX-24`). |
| **Part 15: Procedural Textures & Materials** | Partial | 25% | `gen_core::mat` (`0..32`), `shaders/world.wgsl` (`tex_color`) | Analytic triplanar noise in `world.wgsl` for 33 material IDs + procedural neon glyphs. **Gap:** No baked procedural PBR texture arrays, no 160-concept style-aware material library (`X5`), no Nano Banana art import pipeline (`X4`), no per-material physics/audio mapping. |
| **Part 16: Shaders, Styles & Lighting** | Partial | 45% | `crates/uf_render/src/{lib,pipeline,arena}.rs`, `shaders/{world,post,sky}.wgsl` | Single-cascade snapped shadow map, forward shading with up to 12 point lights, 12 `style` IDs in `world.wgsl`/`post.wgsl`, wet puddles, window grid shader. **Gap:** No Forward+ clustered lighting, no LTC area lights, no GPU irradiance probes (`MX-16`), no Hi-Z occlusion culling, no style tile classification (`MX-09`) or in-world spatial style transitions (`X6`). |
| **Part 17: Sky, Atmosphere, Weather** | Partial | 50% | `shaders/sky.wgsl`, `gen_fauna::animate` | Procedural sky gradient, aurora, dual moons/planets, 2D fBm clouds, analytic distance/height fog, 9 CPU-meshed weather particle modes. **Gap:** No Hillaire physical scattering LUTs (`M-93`), no raymarched clouds (`M-94`), no GPU weather particle volume or volumetric froxels (`X7`). |
| **Part 18: LOD & Impostors** | Partial | 35% | `uf_world::Stream::plan`, `uf_render::arena` | Distance-ring LOD `0..3` chunk generation + CPU frustum AABB cull + slab allocator (`Arena`, 32 MiB pages). **Gap:** No QEM mesh simplification (`M-55`), no SSE LOD selection, no octahedral impostors (`M-57`), no HLOD proxies (`M-58`). |
| **Part 19: 2D Worlds & Dimension Shifts** | Partial | 45% | `crates/gen_flat2d/src/lib.rs`, `uf_game/src/lib.rs` | Ortho side-view 2D strip chunks, 6-layer parallax silhouettes, animated scarfed protagonist silhouette, one-way platforms. **Gap:** Only 2 flat families (`F-09`, `F-46`), no jump-reachability repair (`MX-27`), no 2D<->3D dolly-zoom fold (`MX-12`/`M-79`), no 64 2D anomalies (`X17`). |
| **Part 20: Space** | Partial | 40% | `crates/gen_space/src/lib.rs`, `shaders/sky.wgsl` | Kepler solver (`eccentric`), `system()`, spinning orrery, ring space station, displaced asteroids, spiral galaxy & ringed planets in `sky.wgsl`. **Gap:** No black-hole lensing (`M-98`), no scaled-space multi-tier coords (`M-96`), no "planet shadow" genome inheritance. |
| **Part 21: Anomalies** | Minimal | 10% | `crates/gen_anomaly/src/lib.rs` (`dress`) | Only 3 small static anomalies (`SKY` window, floating chairs, crystal cluster) + simple `splice` props. **Gap:** Missing 160 3D anomalies, 64 2D anomalies, cross-world leaks (`X15`), comfort/WCAG filters. |
| **Part 22: Post-Processing & DOF** | Done (Basic) | 65% | `shaders/post.wgsl` | 3-mip bloom, golden-angle disk DOF with focus smoothing, contact AO/edges, ACES Narkowicz tonemap, vignette, film grain, rain droplets, vision modes. **Gap:** No TAA, no tiled scatter-gather bokeh, no lens dirt, no 3D grading LUTs (`M-40`). |
| **Part 23: Narrative & Subtitles** | Minimal | 30% | `assets/strings/en.ron`, `uf_game/src/lib.rs`, `uf_ui/src/lib.rs` | Departure line + alternates in `en.ron`, subtitle renderer, 5 motif hooks. **Gap:** `en.ron` parsed by naive string prefix (`departure_text()`), no Inner Voice beats/director (`23.3`, `23.5`), no Mother's call (`X2`). |
| **Part 24: Audio** | Partial | 50% | `crates/uf_audio/src/lib.rs` | Real-time safe `cpal` callback (`Mixer`), 32 voices, 4-line delay reverb, procedural wind/rain/music/foley cues. **Gap:** 100% synthetic (no WAV/Ogg sample playback, no stock SFX library `X3`, no AI Studio VO bus `X2`, no raycast RT60 `MX-26`, no HRTF-lite `M-85`). |
| **Part 25–26: UI, Settings, Saves & Atlas** | Done (Core) | 75% | `crates/uf_ui/src/lib.rs`, `crates/uf_save/src/lib.rs`, `crates/uf_game/src/interface.rs` | Title/Pause/Settings/Controls/Atlas/Photo/Journeys UI, LZ4+FNV-1a atomic 4-slot rolling saves, `sealed` file marker, auto-thumbnail capture. **Gap:** Uses OS Windows fonts (`segoeui.ttf`/`georgia.ttf` instead of bundled OFL fonts), 64-bit seeds instead of 128-hex 512-bit keys (`X25`). |
| **Part 27–28: Performance & Testing** | Partial | 65% | `crates/unfound/src/lab.rs`, crate unit tests | 24 unit tests + `--parity`, `--sweep`, `--traverse`, `--golden`, `--benchmark`, `--story`, `--window-smoke`. **Gap:** No `SSIM` visual diff (`M-67`), no aesthetic metrics (`M-68`), no steady-state allocation counter, no GPU timestamps. |

---

## 3. Determinism Audit (`X1.2`, `X1.4`)

Scanned all 38 `.rs` files for `SystemTime`, `Instant`, `RandomState`, `HashMap`, `HashSet`, `thread_rng`, `rand::`, and `unsafe`:
1. **`crates/uf_save/src/lib.rs:6,8` (`now()`, `universe_seed()`)** — Uses `SystemTime::now()` for save `created_at` timestamp and `RandomState::new().hash_one(...)` **once** when creating a brand-new universe without an explicit seed. **Verdict:** Compliant with Master Part 4 (never called inside world/chunk generation). Note: `X25` will replace `universe_seed()` with `getrandom` 64-byte CSPRNG when no seed text is supplied.
2. **`crates/uf_world/src/lib.rs:118,124,150`** — Uses `Instant::now()` only for performance telemetry (`micros`, `jobs_us`). **Wait — Subtle Timing Risk at line 135:** `if start.elapsed().as_micros() >= 1350 { break }` governs how many ready chunks integrate per frame. It does NOT affect chunk payloads, only frame pacing.
3. **`crates/unfound/src/main.rs:73-74,83,193,243,355`** — Uses `HashSet<KeyCode>` (input state only, order-independent) and `Instant`/`SystemTime` (frame dt & shader hot-reload polling only).
4. **Generation Containers:** All chunk storage (`Stream::tiles`, `Stream::tasks`, `Stream::wanted`) and GPU cache tables (`Arena::table`) use deterministic `BTreeMap` and `Vec`.
5. **Verified Determinism:** Added `uf_world::tests::chunk_order_independence`, confirming bit-identical chunk `checksum()` across forward, reverse, and shuffled 3x3 chunk generation for `F-02`, `F-03`, and `F-09`.

---

## 4. Families, Render Styles, Streaming & Portals Inventory

- **World Families (`assets/data/families.ron`):** All 64 families (`F-01`..`F-64`) are defined and active (`extra_families: true`, `hybrids: true`, `anomalies: true`, `intro_tour: true`), mapped onto `Kind` variants: `Pixel` (`1, 61`), `Grove` (`2, 10, 14, 15, 16, 20, 21, 33, 42, 48, 50, 64`), `Urban` (`3, 4, 5, 24, 25, 26, 27, 28, 56, 57`), `Tower` (`6, 52`), `Rooms` (`7, 23, 30, 31, 37, 39, 54, 60, 63`), `Void` (`8, 45`), `Flat` (`9, 46`), `Cave` (`12`), `Dune` (`11, 13, 17, 18, 19, 22, 29, 32, 34, 35, 36, 38, 40, 41, 43, 44, 47, 49, 51, 53, 55, 58, 59, 62`).
- **Render Styles (`Genome::style_name`, `shaders/{world,post}.wgsl`):** 12 styles (`0..11`): `Luminous`, `Pixel lit`, `Gouache`, `Ink wash`, `Neon noir`, `Bleached`, `Etched`, `Cut paper`, `Wireframe`, `Deep space`, `Silhouette`, `Prism`. (Expansion `X6.2` targets 24 styles with per-pixel `style_id` tile classification.)
- **Chunk Streaming (`uf_world/src/lib.rs`):** 32 m chunks (`EDGE = 32.0`). Radii by tier & eco flag: `Flat` 3–4, `Rooms` 2, `Void`/`Tower` 3–6, `Urban` 5–12, terrain `4–10` chunks. Integration budget `<= 2` chunks/frame, `<= 1.35 ms`, `<= 4 MiB` upload; max 10 in-flight worker tasks; 4-tile-per-frame retirement.
- **Portals (`gen_anomaly/src/threshold.rs`, `uf_render/src/lib.rs`):** Background pre-generation arms at `<= 31 m` (`<= 4` tasks, 1 chunk/frame). Preview texture (`256/384/512` px) refreshes every `3 - tier` frames using the destination's `ORIGIN` chunk. Crossing fades over `~0.68 s` via `post.wgsl::curtain`.

---

## 5. Performance Baseline Summary (`tests/baseline/`)

Captured in Release (`--baseline --seconds 60`, `1920x1080` output, **NVIDIA GeForce RTX 2070 with Max-Q Design / Vulkan**):

| Tier | Scene | Res | Mean CPU (ms) | Mean Frame (ms) | p95 (ms) | Max (ms) | Mean FPS | Mean Tris | Mean Draws | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|---|
| **LOW** (`0`) | `city` (`F-03`, `161644`) | `1440x810` | 1.028 | 2.824 | 3.473 | 17.122 | 354.15 | 172,378 | 75 | 32 |
| **LOW** (`0`) | `forest` (`F-02`, `262644`) | `1440x810` | 1.152 | 2.772 | 3.724 | 23.528 | 360.72 | 683,783 | 47 | 96 |
| **LOW** (`0`) | `flat2d` (`F-09`, `363644`) | `1440x810` | 0.789 | 1.302 | 1.778 | 40.870 | 768.26 | 7,195 | 1 | 32 |
| **HIGH** (`2`) | `city` (`F-03`, `161644`) | `1920x1080` | 1.639 | 5.660 | 6.753 | 16.897 | 176.67 | 289,041 | 147 | 64 |
| **HIGH** (`2`) | `forest` (`F-02`, `262644`) | `1920x1080` | 1.563 | 4.864 | 5.850 | 17.315 | 205.58 | 1,189,084 | 106 | 160 |
| **HIGH** (`2`) | `flat2d` (`F-09`, `363644`) | `1920x1080` | 0.668 | 1.296 | 1.550 | 3.456 | 771.70 | 7,195 | 1 | 32 |

*(Full per-frame CSVs and all 18 PNGs live in `%LOCALAPPDATA%\UNFOUND-Expansion\baseline\`; summary CSVs are mirrored in `tests/baseline/`.)*

---

## 6. Concrete Bugs, Dead Code & Risks Found

1. **[HIGH — Environment Blocker] Windows Controlled Folder Access on `OneDrive\Resimler`:** `EnableControlledFolderAccess = 1` prevents `cargo`, `python`, and `unfound.exe` from creating directories or writing files inside the project folder. Workaround uses `%LOCALAPPDATA%\UNFOUND-Expansion\` for build/binary outputs, but Phases 1–2 (`voice_import`, `sfx_import`, `art_import`) need to write binary assets into `assets/`. **Action:** Move the workspace copy out of `OneDrive\Resimler` (e.g. `C:\Dev\UNFOUND`) or allow the tools in Windows Security.
2. **[MEDIUM — Dead Code] Orphaned `crates/gen_city/src/street.rs`:** `crates/gen_city/src/lib.rs` declares `mod brass;`, NOT `mod street;` — so `street.rs` (309 lines of detailed shopfronts, awnings, vending machines, curbs, traffic lights, cracks, and posters!) is **never compiled or called** in the current demo! Wiring/upgrading `street.rs` into `gen_city` gives an immediate richness boost for `X11`/`X12`.
3. **[MEDIUM — Fragile Parser] `departure_text()` in `crates/uf_game/src/lib.rs:44-47`:** Reads `assets/strings/en.ron` by raw string prefix slicing (`strip_prefix("departure_line: ")`) instead of `serde` + `ron` deserialisation. Must be replaced with a proper typed `Strings` struct before adding Mother's call & Inner Voice lines (`X2`, `Part 23`).
4. **[MEDIUM — Portability] OS System Font Dependency in `crates/uf_ui/src/lib.rs:24-40`:** Loads `segoeui.ttf` / `georgia.ttf` from `C:\Windows\Fonts` instead of bundled OFL fonts under `assets/fonts/`.
5. **[MEDIUM — Geometry/Culling Scalability] Per-chunk single-draw CPU meshing:** Every chunk emits one monolithic `Mesh` with CPU-side per-frame `live: Mesh` re-upload for fauna/weather/animated doors (`uf_render/src/arena.rs`). Scaling to 150k–400k instances (`X9`) requires true GPU instancing & compute culling (`M-74`).
6. **[LOW — Telemetry] Warmup Spike in `flat2d` LOW (`40.87 ms`):** One frame exceeded 33 ms during the LOW 2D baseline walk (likely shader/pipeline or chunk integration spike; `p99` is `2.912 ms`). Also no GPU timestamp queries exist yet (`TIMESTAMP_QUERY` not requested in `uf_render/src/gpu.rs`).
7. **[LOW — Traversal] `--baseline` City Walk Entered an Apartment Wall at `t = 20 s`:** Inspecting `city_F03_s161644_high_t20.png` showed the blind forward sine walk entered an open storefront doorway and brushed an interior wall. City sidewalks/doorways work cleanly, though automated walk agents for `X20` will need simple wall-sliding / obstacle-avoidance navigation.

---

## 7. Formal Dependency Proposals (Awaiting Owner Approval)

> **Post-Expansion Note (2026-12-14):** Waves 1–4 implemented a pure-Rust `#![forbid(unsafe_code)]` rigid-body solver (`uf_physics::bodies`) and delivered `X2`–`X23` without adding unapproved external crates. The two crate additions below remain **proposed and unadded** awaiting your explicit confirmation:

Per `AGENTS.md` / `Master System Prompt` Rule 1, `X18.2`, and `X25` Rule 7, **no crates have been added yet**. We propose the following additions for owner approval:

### Proposal A — 512-Bit World Keys (`X25` / `PROMPT X§22`)
- **Crates:** `blake3 = "1.8"` (official BLAKE3 reference implementation, supports XOF 64-byte output) + `getrandom = "0.3"` (safe OS CSPRNG for 64-byte unseeded universe keys under `#![forbid(unsafe_code)]`).
- **Scope:** `uf_core` (`WorldKey`, `child_key`, `world_seed64`, Crockford base32 short code), `gen_core`, `uf_save` (128-hex key serialization + `"incompatible save version"` for old v1 saves), `uf_game`/`uf_ui` (F3 overlay world code + full key toggle).
- **Performance Impact:** Zero measurable frame-time impact (BLAKE3 executes only once per New Game / Threshold / Composer candidate, never per frame).

### Proposal B — Rigid-Body Physics & Joints (`X18.2` / `PROMPT X§18`)
- **Crates:** `rapier3d = "0.23"` (or latest 0.30-compatible release, with `enhanced-determinism` if cross-machine deterministic physics is desired) and `rapier2d = "0.23"` in `uf_physics`.
- **Scope:** Physical props, hinged doors, prismatic drawers, PBD cloth/ropes, Voronoi-shattered debris (`MX-13`), buoyancy (`MX-28`), capped at 200 (LOW) / 600 (HIGH) active sleeping islands within 15 m of the player.
- **Note on `#![forbid(unsafe_code)]`:** Both `blake3` (disable optional `neon`/`avx512` FFI if needed, pure Rust SIMD is safe or behind internal crate boundary) and `rapier3d` are external workspace dependencies and do not violate `#![forbid(unsafe_code)]` inside UNFOUND's own crates.

---

## 8. Owner Decisions Checklist (`X23` + `X§22`)

Defaults apply unless the owner overrides them:

| # | Question | Default |
|---|---|---|
| 1 | Mother's line: `"Honey, dinner's ready! Come before it gets cold!"` or `"Son, dinner's ready! Come before it gets cold!"`? | `"Honey..."` (keep `"Son..."` as alt) |
| 2 | Departure line delivery: quiet/whispered or loud? | Quiet |
| 3 | Play the second call (`"Did you hear me?"`) and distant `"...Honey?"` after the wardrobe closes? | Yes / Yes |
| 4 | Cities: completely empty of people, or rare distant silhouettes? | Empty, traces only |
| 5 | Does the boy have a hand lamp (found in the first cave world)? | Yes |
| 6 | Optional vehicles (bicycle, boat, cart)? | Bicycle + boat |
| 7 | Allow "scare" anomalies? | No |
| 8 | Approve **`rapier3d` + `rapier2d`** dependency for Phase 9 (`X18.2`)? | **BLOCKING for X§18** — awaiting yes |
| 9 | Use Gemini API from scripts (`.env` API key + spending cap) or manual AI Studio / Nano Banana only? | Manual (`art_inbox/` & `voice_inbox/`) |
| 10 | Reference GPU confirmation? | Detected: **RTX 2070 Max-Q** (HIGH) + **Intel UHD** (LOW target) |
| 11 | Which rare Room Zero callbacks are allowed (wardrobe copy, non-enterable painting, TV screen)? | All three, very rare |
| 12 | Target platforms for release builds? | Windows (`x86_64-pc-windows-msvc`) first |
| 13 | Approve **`blake3` + `getrandom`** dependencies for **512-bit world keys (`X25` / `PROMPT X§22`)**? | **BLOCKING for X§22** — awaiting yes |

---

## 9. Expansion 2 Audit (`PROMPT X§23`, `X26.5` & `X57.2`)

| Expansion 1 Section | Status | File References & Expansion 2 Readiness |
|---|---|---|
| `X2` Opening VO & kitchen strip | Done | `crates/uf_audio/src/lib.rs`, `crates/gen_interior/src/bedroom.rs`, `crates/uf_game/src/lib.rs` |
| `X3` Audio bus, biquad, HRTF-lite, MX-30 | Done | `crates/uf_audio/src/lib.rs`, `tools/sfx_import.py`, `assets/data/sfx_catalogue.ron` |
| `X4–X5` 160 Materials & art import pipeline | Done | `crates/gen_core/src/materials.rs`, `tools/art_import.py`, `assets/data/materials.ron` |
| `X6–X7` 24 Styles, Voronoi zones, GGX, 40 recipes | Done | `shaders/{common,sky,world,post}.wgsl`, `assets/data/{styles,light_recipes}.ron` |
| `X8–X9` High-poly kits & MX-10 clutter | Done | `crates/gen_core/src/kits.rs`, `assets/data/clutter_tables.ron` |
| `X10` 24 portal curtains & MX-12 3D↔2D morph | Done | `shaders/post.wgsl`, `crates/uf_game/src/lib.rs` |
| `X11–X12` 64 Archetypes, Voronoi districts, 56 shops | Done | `crates/gen_city/src/{lib,street,districts}.rs`, `crates/gen_interior/src/shops.rs` |
| `X13` Annealed interiors & MX-24 salon art | Done | `crates/gen_interior/src/layout.rs` |
| `X14` 120 VFX & boids | Done | `crates/gen_fauna/src/lib.rs`, `assets/data/vfx.ron` |
| `X15` 160 3D anomalies, leaks, MX-15 gaze | Done | `crates/gen_anomaly/src/{catalogue,leaks,lib}.rs` |
| `X16` 16 Cave types, MX-25 worms, MX-26 RT60 | Done | `crates/gen_terrain/src/caves.rs`, `crates/uf_game/src/lib.rs` |
| `X17` 12 2D kinds, 64 anomalies, MX-27 BFS | Done | `crates/gen_flat2d/src/lib.rs`, `assets/data/anomalies_2d.ron` |
| `X18` Rigid-body physics, MX-13/28, 6 tools | Done (Pure Rust) | `crates/uf_physics/src/{bodies,lib}.rs` |
| `X19–X21` Budgets, sweeps, MX-29 Composer | Done | `crates/gen_core/src/composer.rs`, `tests/perf/summary_{low,high}.csv` |
| `X25` 512-bit world keys | Partial -> Upgradable | Implemented via pure-Rust BLAKE3 in Wave 1 without external crates |

### X57.2 Root Cause of Fixed New-Game Start
1. `Genome::home()` hardcoded `id: 0`, constant `Layout::load` geometry from `assets/data/room_zero.ron`, fixed `bedroom.rs` backdrop (`Rng::new(61)` / `bedroom` props), and fixed morning-afternoon Room Zero light colors.
2. `Catalog::compose_next` / `Catalog::next` restricted `hop == 1` after Parallel Room strictly to `matches!(f.id, 1 | 2 | 3 | 5)` (`F-01`, `F-02`, `F-03`, `F-05`) rather than sampling across all gentle enabled families with `recent_starts` avoidance (`MX-80`).
3. `uf_save::universe_seed()` produced only 64-bit entropy rather than 512-bit OS-CSPRNG `WorldKey` (`X25` / `X57.2`). Fixed in Expansion 2 Wave 1.

---

## 10. Post-Expansion 2 Final Sign-Off (`2026-12-14`)
- **All 18 workspace crates** compile cleanly with `#![forbid(unsafe_code)]`, `0` compiler warnings, and **`67/67` passing automated tests**.
- **All 184 world families (`F-01..F-184`)**, **24 Parallel Earth megacities (`F-129..F-152`)**, **73 dynamic event entries (`EV-001..EV-073`)**, **344+ material concepts**, **20 Reality Tools**, **24 Puzzle archetypes**, **24 Creature species**, and **22 2D/2.5D modes** verified via `--qa-nightly` (`0` bad families), `--traverse 25`, `--sweep 100 --flood`, and visual inspection of 12 `--exp2-qa` captures.
