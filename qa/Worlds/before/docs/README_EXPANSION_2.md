# UNFOUND — Expansion 2 (`X25` + `X26–X66`) Developer & Player Reference

## Major Systems Added in Expansion 2
1. **512-Bit `WorldKey` & Fresh New-Game Starts (`X25`, `X57`):**
   - Pure-Rust `#![forbid(unsafe_code)]` BLAKE3 (`uf_core::blake3`) derives 64-byte `WorldKey` identities (`child_key`, `threshold_destination`, `world_seed64` bridge, Crockford base32 short & `MX-78` RS/CRC full codes).
   - Every unseeded New Game draws fresh OS CSPRNG entropy (`WorldKey::random_os()`), generating unique Room Zero architecture, palette (12 themes), season/exterior window weather (24 views), and hobby props while avoiding repeating the last 3 starts (`recent_starts.ron`).
   - Save format bumped cleanly to v2 (`UNFOUND\x02`) with explicit `"Incompatible save version (v1); please start a new journey."` detection.
2. **184 World Families, Colossal Parallel Earth Cities & Parks (`F-65..F-184`):**
   - 24 colossal Parallel Earth megacities (`F-129..F-152`: Parallel Istanbul, Alanya, Tokyo, New York, Paris, London, Venice, Cairo, Kyoto, Rio, etc.) with 128 building archetypes (`archetypes_exp2.ron`), 16 bridge archetypes (`bridges.rs`), 12 road/curb/crosswalk/tram-rail profiles (`MX-85`), 24 urban parks (`parks.rs`), ORCA+Helbing pedestrian crowds (`crowd.rs`), and IDM multi-lane street traffic + trams/ferries (`traffic.rs`).
   - 24 Real-Earth nature biomes (`F-153..F-176`, including Cappadocia tuffs, Pamukkale travertines, Norwegian Fjords, Guilin karst, Halong bays in `earth_nature.rs`) and 8 micro/macro scale worlds (`F-177..F-184`).
3. **Anomaly Genome Engine (`X46`), Hybrids (`X28`), Ecosystems (`X29`) & 72 Dynamic Events (`X30`):**
   - `gen_anomaly::genome_engine`: compositional DNA synthesis with `> 10^80` distinct valid states (verified `10^82.44` lower bound in `mx70_above_ten_to_80`), 64-bit SimHash novelty tracking, and automatic safety repair across 1,000 random samples.
   - `anomalies_exp2.ron` (`AX2-001..AX2-216`), `events.ron` (`EV-001..EV-072 + EV-073 Quiet Window`), and `uf_world::ecosystem` (`MX-32` Lotka–Volterra populations + `MX-33` memory decay).
4. **Creatures (`X35`), 20 Reality Tools (`X37`), 24 Puzzles (`X38`), 22 2D Modes (`X47`), Music & Audio (`X40–X41`), Shaders (`X42`), Atlas (`X51`):**
   - 24 creature species (`creatures.ron`) with `MX-49` FABRIK limb IK; `uf_physics::{water_sim, deformation, traversal}` (Gerstner/shallow water waves, snow/sand footprints, glider & grapple); 24 solvable procedural puzzle archetypes (`puzzles.rs`); 22 2D/2.5D modes (`gen_flat2d`); Room Zero 3/4 music-box leitmotif + Markov adaptive score + Doppler/modal resonators (`uf_audio::{music, modal}`).
   - `uf_render::stock` (`MX-79` dynamic resolution scaler + CC0 stock PBR index), PBR clearcoat/fabric sheen/thin-film iridescence/anisotropy/bounced GI in `shaders/world.wgsl`, AgX-inspired filmlike shoulder in `shaders/post.wgsl`, and `uf_game::atlas2` (`MX-77` stable celestial constellation + `MX-78` PNG postcard chunk round-trip).

## Controls, Hotkeys & Developer Labs
- **Movement & Interaction:** `WASD`, `Space` (Jump / Rise), `Shift` (Run), `Ctrl` (Crouch / Dive), `E` / Left Click (Interact), `G` (Grab / Throw rigid bodies), `Tab` (Atlas), `P` (Photo mode), `F` (Find Threshold).
- **20 Reality Tools (`X37`):** `0..9` direct select, `[` / `]` cycle all 21 slots (`None` + 20 tools).
- **Diagnostics & Labs:**
  - `F3`: Performance / telemetry / 512-bit WorldKey overlay (`off` -> compact -> full 128-hex key + tile map).
  - `F4`: Style zone debug toggle.
  - `F6`: Portal transition cycler (gallery/debug).
  - `F7`: Anomaly cycler (gallery/debug).
  - `F8`: 20-World Composer lookahead preview panel.
  - `F9`: Voiceover take cycler.
  - `F10`: Expansion 2 Developer Labs overlay (`RandomnessMode`, `PresenceMode`, `Real` preset, Parallel Earth / Megastructure / Event / Hybrid / Scale diagnostics).
- **Gallery Mode:** `N` / `M` cycle across all 184 world families.

## CLI Lab Flags (`unfound.exe`)
`--parity`, `--window-smoke <N>`, `--traverse <N>`, `--sweep <N> [--genomes-only | --flood]`, `--qa-nightly`, `--exp2-qa`, `--golden [--views]`, `--baseline --seconds <S> --tier <0|1|2>`, `--story [--film]`, `--out <DIR>`.
