# UNFOUND Expansion Summary (`Waves 1–4`)

## 1. Delivered Subsystems

- **Opening Narrative & Audio Pipeline (`uf_audio`, `uf_game`, `gen_interior`, `tools/*`):**
  - Typed RON string & timeline loaders (`assets/strings/en.ron`, `assets/data/{opening_timeline,voice_lines,sfx_catalogue,invented_names}.ron`).
  - WAV PCM decoder/resampler, RBJ `Biquad` occlusion filters (`M-84`), `HRTF-lite` spatial panner (`M-85`), kitchen light strip & glow swell, `-12 dB` Departure ducking, `SealCut` permanent mid-line silence, Sabine `RT60` reverb (`MX-26`), `MX-30` material impact sound mapping, `F9` VO take cycler, and working SAPI5/DSP asset tools (`voice_import.py`, `sfx_import.py`, `art_import.py`).
- **Materials, 24 Render Styles & Lighting (`gen_core`, `uf_render`, `shaders/*`):**
  - 160 material concepts (`assets/data/materials.ron`, `MX-04`/`MX-07`), 24 render styles (`assets/data/styles.ron`), and 40 light recipes (`assets/data/light_recipes.ron`).
  - 32-light forward shading, GGX PBR (`M-44`), Rayleigh+Mie sky (`M-93`), `MX-08` PS1 vertex snap, `MX-21` window interior mapping, per-pixel style ID packing with 8 Voronoi transition blends, 24 portal curtains, `F4` Style Zone Debug, and Photo Mode Light Recipe + Sun Elev controls.
- **Cities, Interiors & VFX (`gen_core`, `gen_interior`, `gen_city`, `gen_fauna`):**
  - 62 clutter tables (`MX-10`), `lathe`/`sweep_rect` kits (24 window, 16 roof, 30 car variants), `MX-23` annealed furniture layout + BFS walkability over 1,000 rooms, `MX-24` salon art packer, and 56 unique `ShopCatalog` shops (`MX-22`).
  - Orphaned `street.rs` wired into `gen_city`, Voronoi `districts.rs`, 64 `ArchetypeCatalog` building massings (`MX-14`), twisted spires (`MX-19`), 97th-floor sky gardens (`MX-20`), 120 `VfxCatalog` effects + `MX-11` boids, `F6` portal transition cycler, and `MX-12` 3D<->2D dolly-zoom morph.
- **Caves, Anomalies, 2D Worlds, Physics & Composer (`gen_terrain`, `gen_anomaly`, `gen_flat2d`, `uf_physics`, `gen_core`, `uf_save`):**
  - `assets/data/caves.ron` (16 cave types), `MX-25` Perlin-worm tunnels, vaulted ribs, speleothems, 8 `OpeningEvent` formations (`X16.3`), and 32-ray Sabine `RT60`.
  - `assets/data/anomalies.ron` (160 3D anomalies), `catalogue.rs` (`<= 2` Intense, incompatibility rules), `leaks.rs` (`set_style_override` donor fragments), `StyleBubble` / `SilenceZone` / `MX-15` `GazeShift`, Room Zero callbacks `#88`/`#157`, and `F7` anomaly browser.
  - `assets/data/anomalies_2d.ron` (64 2D anomalies), all 12 `flat_kind` visual modes, and `MX-27` BFS jump-reachability verifier across 100+ chunks.
  - `uf_physics::bodies` (`#![forbid(unsafe_code)]`, 60 Hz 2-substep rigid-body solver, sleeping, 15 m bubble, 200/400/600 caps, grab/throw, `MX-13` Voronoi shatter, `MX-28` buoyancy), `Walker::tick_with_env` (mantling, ice, bounce, umbrella), and Exploration Tools `1..6` + persistent chalk marks.
  - `gen_core::composer` (`WorldPlan`, `MX-29` `S >= 0.45` across 95%+ of 1,000-world walks), `Universe::threshold_cache` + `chalk_marks` persistence, `Composer S` debug metric, and `F8` 20-world preview panel.

## 2. Verification Summary

- **Manifest:** `python tools/validate_manifest.py` -> `ASSET MANIFEST OK: 17 files verified.`
- **Unit & Simulation Tests:** `cargo test --workspace` -> **47/47 tests passed**, **0 compiler warnings**.
- **Release CLI Verification (`unfound.exe`, RTX 2070 Max-Q / Vulkan):**
  - `--parity` -> pass
  - `--window-smoke 60` -> pass (`60 frames, 34358 triangles`)
  - `--traverse 20` -> pass (`20 worlds, 1 departure events`)
  - `--sweep 1000 --genomes-only` -> pass (`1000 IDs, 64 families, 0 flagged, 0 unreachable, min dist 0.5902`)
  - `--sweep 100 --flood` -> pass (`100 IDs, 54 families, 0 flagged, 0 unreachable, min dist 0.6405`)
  - `--story`, `--golden --views` (33 PNGs + extra `F12`/`F18` captures visually inspected) -> pass
- **Performance (`tests/perf/summary_{low,high}.csv`):**
  - **LOW (`1440x810`):** `city` `7.324 ms` (`136.54 fps`), `forest` `10.160 ms` (`98.42 fps`), `flat2d` `5.584 ms` (`179.07 fps`).
  - **HIGH (`1920x1080`):** `city` `11.392 ms` (`87.78 fps`), `forest` `5.145 ms` (`194.35 fps`), `flat2d` `3.312 ms` (`301.89 fps`).

## 3. Pending External Crate Confirmations
- `blake3` + `getrandom` (`X25` 512-bit world keys) and optional `rapier3d`/`rapier2d` (`X18.2`) remain documented in `docs/AUDIT.md` awaiting owner approval.
