# UNFOUND — Changelog

## 2026-12-14 · Turkish interface and English audio

* Added the bilingual 76-line script, per-journey line history, situational triggers, Turkish glyphs, subtitles and a voice archive. F9 opens the archive without changing the current journey.
* Integrated 14 distinct story recordings, one alternate VL-006 and four voice auditions. The 62 pending lines remain readable. An English PCM VL-###.wav placed in the expansion voice inbox is picked up on the next launch. Use tools/import_audio.py to rebuild the packaged copies and manifest from the local source cache.
* Replaced the generated score and effect fallbacks with two Musopen recordings and 48 stock clips. Music ducks under speech. The same mixer feeds the game and film exporter. Kept legacy synthesis sources disconnected. Default doorway crossings have no flash or added musical cue. F-key diagnostics are still available.
* Added a portrait, robot, usable second wardrobe, park bars, benches and café scenes for narrative triggers. The second wardrobe cannot return the player to Room Zero.
* Verify with cargo test --workspace --locked, python tools/validate_manifest.py, and unfound --audio-qa, --language-qa, --traverse 25 and --window-smoke 420 --present --devices. Use --lang en for English captions.
* The legacy developer panels and OS errors can still show English technical labels. Packaged voice count reflects the supplied batch. The archive contains all lines, including scene-dependent memories.

## [AI Studio Voice Lines Batch (Partial — Free Tier Quota)] 2026-12-14
### Added
- `tools/ai_studio_tts.py`: Gemini 3.8 TTS generator (`--audition` and `--generate`) with all 77 UNFOUND lines (`VL-001`..`VL-076` + `VL-006_alt_home`), Voice Design persona (`UNFOUND Protagonist Soft`, ID `voice_bh05lfay6tuh`), `Sulafat` mother voice, WAV PCM QC (`inspect_wav`), and fail-fast daily-429 quota detection via direct REST (`POST /v1beta/interactions`).
- Generated 6 Phase 1 audition WAVs in `%LOCALAPPDATA%\UNFOUND-Expansion\art_inbox\voice\audition\` (`VL-001_BoyCustom.wav`, `VL-001_Enceladus.wav`, `VL-001_Puck.wav`, `VL-002_Sulafat.wav`, `VL-002_Vindemiatrix.wav`, `VL-002_Achernar.wav`) and `audition_notes.txt` / `voices_registry.json`.
- Generated and QC-verified **15 / 77** production WAVs in `%LOCALAPPDATA%\UNFOUND-Expansion\art_inbox\voice\` (`VL-001`, `VL-002`, `VL-003`, `VL-004`, `VL-005`, `VL-006`, `VL-006_alt_home`, `VL-007`, `VL-008`, `VL-011`, `VL-012`, `VL-013`, `VL-014`, `VL-015`, `VL-019`; `24000 Hz` mono 16-bit PCM, total `95.39 s`) plus `voices.txt`.

### How to Test
- `python tools/ai_studio_tts.py --audition`
- `python -u tools/ai_studio_tts.py --generate --model gemini-3.8-flash-lite-tts --boy-voice BoyCustom --mother-voice Sulafat --skip-existing --workers 2` (resumes cleanly over the remaining 62 lines once quota/billing is available).

### Known Limits
- Both `gemini-3.8-flash-tts` and `gemini-3.8-flash-lite-tts` hit the API key's Free Tier daily cap (`10 requests per day`, `3 requests per minute`); 62 lines remain pending until Paid Tier billing is enabled, quota resets, or lines are generated via the Google AI Studio web UI.
- Output WAVs reside in `%LOCALAPPDATA%\UNFOUND-Expansion\art_inbox\voice\` due to Windows Defender Controlled Folder Access on `OneDrive\Resimler`.

## [Expansion 2 Complete — X25 + X26..X66] 2026-12-14
### Added
- **Wave 1 (512-bit `WorldKey` & Fresh New Game Start — `X25`, `X57`):**
  - Pure-Rust `#![forbid(unsafe_code)]` BLAKE3 (`crates/uf_core/src/blake3.rs`) & `WorldKey` (`from_seed_text`, `random_os`, `child_key`, `world_seed64`, `threshold_destination`, Crockford short & `MX-78` full codes).
  - Save format v2 (`UNFOUND\x02` in `crates/uf_save/src/lib.rs`) with explicit v1 incompatibility detection, `visit_counts`, `world_memory`, `seen_simhashes`, `seen_vo_lines`, `pinned_worlds`, and `RecentStarts` anti-repeat history.
  - Procedural Room Zero variants (`crates/gen_interior/src/bedroom.rs`: 12 palettes, 8 room shapes, 24 window exterior vistas/seasons, 6 hobbies, music-box shelf prop) + `MX-80` gentle first-hop sampling across all enabled families.
- **Wave 2 (184 Families, Verified CC0 Stock, Parallel Earth Cities, Parks, Crowds & Traffic):**
  - Merged `assets/data/families_exp2.ron` (`F-65..F-184`), `materials_exp2.ron` (`344`+ material concepts across codes `33..=255`), `archetypes_exp2.ron` (`128` archetypes), `parallel_cities.ron`, `realistic_places.ron`, and `interior_programs.ron`.
  - Fetched 36 verified CC0 1K PBR files (`docs/STOCK_MANIFEST.csv`, `CREDITS.md`) via `tools/stock_fetch.py` (`tools/texture_factory.py`, `tools/nb3_batch.py`, `tools/earth_import.py`).
  - Added colossal multi-district cities (`gen_city::{megacity,bridges,parks,crowd,traffic}`): 40–240 m setback skyscrapers, 16 bridge archetypes, 12 road/sidewalk/crosswalk/tram-rail styles, 24 urban parks, ORCA+Helbing pedestrians with invented clean names, and IDM traffic + trams/ferries.
- **Wave 3 (Anomaly Genome Engine `X46`, Hybrids `X28`, Ecosystems `X29`, 72 Events `X30`):**
  - `gen_anomaly::genome_engine` (`> 10^80` proven lower bound, SimHash novelty, `RandomnessMode`), `assets/data/anomalies_exp2.ron` (`440` anomaly leaves), `assets/data/events.ron` (`72` events + `EV-073`), `uf_game::events` scheduler with Calm filter, `MX-31` hybrid terrain blend, and `uf_world::ecosystem` (`MX-32` Lotka–Volterra).
- **Wave 4–6 (Megastructures, Water/Deformation/Weather 2.0, Earth Nature, Space 2.0, Creatures, 20 Tools, 24 Puzzles, 22 2D Modes, Music/Audio, Rendering/Shaders, Accessibility, Atlas 2.0, QA):**
  - `gen_core::astronomy` (`MX-93`), `gen_terrain::earth_nature` (`MX-94` Cappadocia/Pamukkale/Fjords/Guilin/Micro), `uf_physics::{water_sim,deformation,traversal}`, `gen_fauna::creatures` (`creatures.ron`, `MX-49` FABRIK), `gen_anomaly::puzzles` (`24` solvable puzzles), `uf_audio::{music,modal}` (Room Zero 3/4 leitmotif, Markov score, Doppler/modal resonators), `gen_flat2d` (`22` 2D/2.5D modes), `Tool` (`20` Reality Tools on `0-9`/`[`/`]`), `assets/strings/en.ron` (`96` inner voice + `16` PE lines).
  - `uf_render::stock` (`MX-79` dynamic scaler), `uf_game::atlas2` (`MX-77` constellation, `MX-78` PNG postcard chunks), `Settings` Accessibility 2.0 (`F10` Developer Labs), `shaders/world.wgsl` (PBR clearcoat/sheen/iridescence/anisotropy/GI + `193..=255` material group fix), `shaders/post.wgsl` (`MX-95` AgX-inspired highlight shoulder), and `--qa-nightly` / `--exp2-qa` in `lab.rs`.

### How to Test
- `python tools/validate_manifest.py` -> `ASSET MANIFEST OK: 26 files verified.`
- `$env:CARGO_TARGET_DIR="$env:LOCALAPPDATA\UNFOUND-Expansion\target"; $env:UNFOUND_HOME="$env:LOCALAPPDATA\UNFOUND-Expansion\profile"; cargo test --workspace --offline` -> **67 passed, 0 failed, 0 warnings**
- `unfound.exe --qa-nightly` -> `NIGHTLY QA PASS in 1.05s` (`families_checked=184 bad_families=0`)
- `unfound.exe --baseline --seconds 20 --tier 0` & `--tier 2` -> `tests/perf/exp2_summary_{low,high}.csv` (`267–353 fps` LOW, `147–243 fps` HIGH)

### Known Limits
- Stock CC0 textures and compiled outputs reside in `%LOCALAPPDATA%\UNFOUND-Expansion\` due to Windows Controlled Folder Access on `OneDrive\Resimler`.

## [Waves 1–4 Complete — X2..X23 Expansion] 2026-12-14
### Added
- **Wave 1 (Opening Sequence, Audio Bus & Import Tooling):**
  - Typed RON `Strings` & `OpeningTimeline` loaders (`assets/strings/en.ron`, `assets/data/{opening_timeline,voice_lines,sfx_catalogue,invented_names}.ron`).
  - Room Zero Mother/Boy voice pipeline in `uf_audio` (WAV PCM decoder/resampler, RBJ `Biquad` LPF/HPF `M-84`, `HRTF-lite` `M-85`, door/wardrobe occlusion, `-12 dB` Departure ducking, kitchen glow strip, `SealCut` cutoff, `F9` VO take cycler, `MX-30` material impact sound mapping).
  - Working asset tools (`tools/voice_import.py --generate-placeholders`, `tools/sfx_import.py`, `tools/art_import.py`).
- **Wave 2 (160 Materials, 24 Render Styles, Voronoi Zones & 40 Light Recipes):**
  - `assets/data/{materials,styles,light_recipes}.ron`, `MaterialCatalog` (`MX-04` seeded variants, `MX-07` cap, `delta_e_oklab`), `Mesh::set_style_override` in `gen_core`.
  - Expanded `uf_render` / WGSL (`common`, `sky`, `world`, `post`): 32 dynamic lights, Rayleigh+Mie sky (`M-93`), GGX PBR (`M-44`), `MX-08` PS1 vertex snap, `MX-21` window interior mapping, per-pixel style ID packing across all 24 render styles + 8 spatial transition blends, 24 portal curtain transitions, `F4` Style Zone Debug, and Photo Mode Light Recipe + Sun Elev controls.
- **Wave 3 (Cities, Interiors, Kits & 120 VFX):**
  - `assets/data/{clutter_tables,archetypes,shop_types,vfx}.ron`; `kits.rs` (`lathe`, `sweep_rect`, 24 `window_kit`, 16 `roof_kit`, `prop_kit`, `car_prop`, `MX-10` `scatter_clutter`).
  - `gen_interior` (`MX-23` annealed furniture layout + BFS walkability, `MX-24` salon wall art packer, 56 `ShopCatalog` shops with `MX-22` uniqueness).
  - `gen_city` (`street.rs` wired in, Voronoi `districts.rs` + 64 `ArchetypeCatalog` massing + `MX-19` twist + `MX-20` 97th-floor sky gardens); `gen_fauna` (`VfxCatalog` 120 effects + `MX-11` boids/VFX); `F6` 24 portal transition cycler & `MX-12` 3D<->2D dolly-zoom morph.
- **Wave 4 (Caves, 160+64 Anomalies, 12 2D Kinds, Pure-Rust Physics, Tools & World Composer):**
  - `assets/data/caves.ron` (16 cave types), `gen_terrain/src/caves.rs` (`MX-25` Perlin worms, vaulted tunnels, speleothems, 8 cave opening events `X16.3`), and `MX-26` 32-ray Sabine `RT60` reverb in `uf_game`.
  - `assets/data/anomalies.ron` (160 3D anomalies), `gen_anomaly/{catalogue,leaks,lib}.rs` (max-2 Intense & incompatibility rules, cross-world `set_style_override` leaks, Room Zero callbacks `#88`/`#157`), runtime `StyleBubble` / `SilenceZone` / `MX-15` `GazeShift`, and `F7` anomaly browser.
  - `assets/data/anomalies_2d.ron` (64 2D anomalies), `gen_flat2d` upgraded with all 12 `flat_kind` visual modes and `MX-27` BFS jump-reachability verifier.
  - `uf_physics/src/bodies.rs` (`#![forbid(unsafe_code)]`, 60 Hz 2-substep rigid-body solver, sleeping, 15 m active bubble, 200/400/600 tier caps, grab/throw, `MX-13` Voronoi shatter, `MX-28` multi-point buoyancy), `Walker::tick_with_env` (ledge mantling, ice slide, bounce, umbrella glide), and Exploration Tools `1..6` + `KeyG` grab/throw + persistent chalk marks.
  - `gen_core/src/composer.rs` (`WorldPlan`, `MX-29` `sequence_variety_score`, `compose_next`, `preview_sequence`), `Universe::threshold_cache` + `chalk_marks` persistence in `uf_save`, live `Composer S` on `F3` overlay, and `F8` 20-world Composer preview panel.

### How to Test
- `python tools/validate_manifest.py` (`ASSET MANIFEST OK: 17 files verified`)
- `$env:CARGO_TARGET_DIR="$env:LOCALAPPDATA\UNFOUND-Expansion\target"; $env:UNFOUND_HOME="$env:LOCALAPPDATA\UNFOUND-Expansion\profile"; cargo test --workspace` (47 tests pass, 0 warnings)
- `cargo build --release -p unfound` (0 warnings)
- `Start-Process` checks against `$env:CARGO_TARGET_DIR\release\unfound.exe`: `--parity`, `--window-smoke 60`, `--traverse 20`, `--sweep 1000 --genomes-only`, `--sweep 100 --flood`, `--story`, `--golden --views`, `--baseline --seconds 20 --tier 0`, `--baseline --seconds 20 --tier 2`.

### Known Limits
- `blake3`+`getrandom` (`X25` 512-bit world keys) and `rapier3d`/`rapier2d` (`X18.2`) remain formally proposed in `docs/AUDIT.md` awaiting owner approval before adding external crates to `Cargo.toml`.

## [Phase 0 — PROMPT X§1] 2026-12-14
### Added
- Governance & skills: `AGENTS.md` (with `X0..X25`), 8 skills under `.agents/skills/` (`add-material`, `add-anomaly`, `add-building-archetype`, `add-shop-type`, `import-art`, `import-voice`, `source-sfx`, `perf-check`), inbox placeholders (`art_inbox/`, `voice_inbox/`, `sfx_inbox/`), and `.gitignore` inbox/secret rules.
- Asset manifest & tooling: `assets/ASSET_MANIFEST.csv` registering all existing `assets/` files with SHA-256 hashes; `tools/validate_manifest.py`, `tools/voice_import.py`, `tools/sfx_import.py`, `tools/art_import.py`, and `tools/run_cargo.ps1`.
- Documentation: `docs/AUDIT.md`, `docs/BUILD.md`, `docs/DECISIONS.md`, `docs/BUDGETS.md`, `docs/reports/phase_0.md`, reference indices `docs/UNFOUND_MASTER.md` and `docs/UNFOUND_EXPANSION.md` (including Section `X25 — 512-bit world keys` appended verbatim to the full local spec copy).
- Debug overlay (`F3`): added CPU frame time (`ms`), active draw calls, instance count, active light count, CPU chunk memory (`MiB`), universe seed (`hex`), and active anomaly/splice readout in `uf_render` / `uf_game` / `unfound`.
- Testing & baseline tooling:
  - Added `uf_world::tests::chunk_order_independence` verifying deterministic chunk checksums across forward, reverse, and shuffled generation orders (`F-02`, `F-03`, `F-09`).
  - Added `--baseline` headless capture mode in `crates/unfound/src/lab.rs` writing per-frame CSVs, summary CSVs, and `t00`/`t20`/`t40` PNG screenshots (`tests/baseline/` summaries mirrored).

### How to Test
- `python tools/validate_manifest.py`
- `$env:CARGO_TARGET_DIR="$env:LOCALAPPDATA\UNFOUND-Expansion\target"; cargo test --workspace` (25 tests pass)
- `Start-Process -FilePath "$env:LOCALAPPDATA\UNFOUND-Expansion\target\release\unfound.exe" -ArgumentList @("--window-smoke","60","--present","--devices") -Wait -PassThru -NoNewWindow`
- `Start-Process -FilePath "$env:LOCALAPPDATA\UNFOUND-Expansion\target\release\unfound.exe" -ArgumentList @("--baseline","--tier","0","--seconds","60","--out","$env:LOCALAPPDATA\UNFOUND-Expansion\baseline") -Wait -PassThru -NoNewWindow`

### Known Limits
- Windows Defender Controlled Folder Access (`EnableControlledFolderAccess = 1`) on `C:\Users\ahmet\OneDrive\Resimler` prevents external CLI processes from writing binary files into the workspace; full binary baseline artifacts and verbatim large spec copies are stored in `%LOCALAPPDATA%\UNFOUND-Expansion\`.
- No gameplay, audio, or rendering changes yet (Phase 0 audit only). `blake3`+`getrandom` (`X25`) and `rapier3d`+`rapier2d` (`X18`) are formally proposed in `docs/AUDIT.md` awaiting owner approval.
