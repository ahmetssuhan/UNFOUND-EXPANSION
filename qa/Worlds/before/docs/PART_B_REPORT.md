# UNFOUND — Expansion 2 Final Verification Report (`Part B`)

All claims below reflect verbatim outputs observed after the final source/shader edit (`shaders/world.wgsl` Expansion 2 material-group fix).

## 1. Asset Manifest & CC0 Stock Ingestion
- `python tools/validate_manifest.py`: **`ASSET MANIFEST OK: 26 files verified.`** (exit 0).
- `tools/stock_fetch.py`: Fetched **36 verified CC0 1K PBR files** across 12 Poly Haven texture sets (`red_brick_03`, `cobblestone_floor_04`, `asphalt_02`, `concrete_floor_painted`, `roof_slates_02`, `roof_tiles_14`, `wood_planks`, `white_plaster_02`, `marble_01`, `mossy_rock`, `coast_sand_rocks_02`, `forrest_ground_01`) into `%LOCALAPPDATA%\UNFOUND-Expansion\assets\textures\stock\`, logged with SHA-256 checksums in `docs/STOCK_MANIFEST.csv` and attributed in `CREDITS.md`.

## 2. Automated Workspace Test Suite (`cargo test --workspace --offline`)
**67 passed, 0 failed, 0 ignored, 0 compiler warnings** across all 18 crates:
- `gen_anomaly`: **5 passed** (`mx70_above_ten_to_80`, `guardrails_and_repair_1000_dnas`, `twenty_four_puzzles_solvable`, `anomalies_160_and_constraints`, `leaks_and_anomalies_keep_arrival_clear`)
- `gen_city`: **4 passed** (`sixty_four_archetypes_and_city_variety`, `orca_no_overlap_200_ticks`, `idm_zero_player_hits`, `hundred_thousand_names_clean`)
- `gen_core`: **7 passed** (`astronomy::tests::noaa_equinox_noon_elevation`, `catalogue_completeness` verifying >=344 material concepts / 24 styles / 40 light recipes / codes `33..255`, `seeded_variants_differ`, `mx29_thousand_world_variety`, `journey`, `mesh::tests::{format, index_bounds}`)
- `gen_fauna`: **2 passed** (`fabrik_preserves_bone_lengths`, `vfx_catalogue_120`)
- `gen_flat2d`: **1 passed** (`twelve_kinds_sixty_four_anomalies_and_mx27_bfs`)
- `gen_interior`: **2 passed** (`fifty_six_shops_and_mx22_uniqueness`, `thousand_annealed_rooms_walkable`)
- `gen_space`: **1 passed** (`orbit_error`)
- `gen_terrain`: **3 passed** (`cave_catalogue_16_and_walkability`, `corridor`, `seams`)
- `uf_audio`: **6 passed** (`leitmotif_and_markov_valid`, `doppler_modal_and_ir_sane`, `biquad_occludes_high_freq`, `impact_selection_mx30`, `wav_decode_and_resample`, `bounded_audio`)
- `uf_core`: **6 unit + 1 golden (`first_hundred_splitmix_words`) = 7 passed** (including `official_blake3_vectors` & `world_key_determinism_collision_and_codes`)
- `uf_game`: **10 passed** (`all_arrivals` across all 184 families x 4 seeds, `fresh_start_twenty_new_games`, `narrative_english_and_no_home_promise`, `events_72_plus_quiet_window_verified`, `mx77_constellation_stability_10000_plus_100`, `mx78_postcard_roundtrip`, `opening_sequence_and_no_return`, `first_crossing`, `portal_transition_rules`, `controller_edges`)
- `uf_jobs`: **1 passed** (`canceled_job`)
- `uf_physics`: **12 passed** (`glider_and_grapple_stay_bounded`, `ripple_grid_and_buoyancy_stable`, `mx13_voronoi_shatter`, `mx28_buoyancy_floats_wood_sinks_stone`, `rigid_body_stack_and_sleep`, `six_hundred_body_step_budget`, plus controller tests)
- `uf_render`: **2 passed** (`arena::tests::coalesce`, `tests::pcg_parity` on live Vulkan)
- `uf_save`: **1 passed** (`roundtrip_seal_and_recovery`)
- `uf_ui`: **1 passed** (`pointer`)
- `uf_world`: **2 passed** (`lotka_volterra_stays_bounded_50_years`, `chunk_order_independence`)

## 3. Release Verification & Benchmarks (`NVIDIA GeForce RTX 2070 with Max-Q Design / Vulkan`)
- `unfound.exe --qa-nightly` (post-final-edit): **`NIGHTLY QA PASS in 1.05s`**, `families_checked=184 bad_families=0`, `pe_24cities_tris=698872 pe_24cities_objs=90`, `atlas_nodes=200 events_catalog=73`.
- Release binary checks (`--parity`, `--window-smoke 60`, `--traverse 25`, `--sweep 1000 --genomes-only` [172 families, 0 flagged], `--sweep 100 --flood` [86 families, 0 flagged, 0 unreachable], `--story`, `--exp2-qa` 12 PNGs): all exited with code `0`.

### Measured Performance (`tests/perf/exp2_summary_{low,high}.csv`, 1,200 frames / 20 s per scene @ 1920x1080 output)
| Tier | Scene | Res | Mean CPU (ms) | Mean Frame (ms) | p95 (ms) | Max (ms) | Mean FPS | Mean Tris | Peak Pool (MiB) |
|---|---|---|---|---|---|---|---|---|---|
| **LOW** (`0`) | `city` (`F-03`) | `1440x810` | 0.936 | **3.744** | 4.761 | 14.281 | **267.10** | 159,222 | 32 |
| **LOW** (`0`) | `forest` (`F-02`) | `1440x810` | 1.088 | **3.368** | 3.994 | 5.204 | **296.90** | 668,909 | 64 |
| **LOW** (`0`) | `flat2d` (`F-09`) | `1440x810` | 0.791 | **2.836** | 3.370 | 4.187 | **352.63** | 7,764 | 32 |
| **HIGH** (`2`) | `city` (`F-03`) | `1920x1080` | 1.411 | **6.803** | 8.484 | 13.260 | **146.99** | 277,575 | 64 |
| **HIGH** (`2`) | `forest` (`F-02`) | `1920x1080` | 1.466 | **5.719** | 6.376 | 7.740 | **174.86** | 1,160,480 | 128 |
| **HIGH** (`2`) | `flat2d` (`F-09`) | `1920x1080` | 0.837 | **4.111** | 4.635 | 6.595 | **243.23** | 7,764 | 32 |
