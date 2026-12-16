# UNFOUND — Phase 0 Report (`PROMPT X§1`)

## 1. Summary of Completed Work
Phase 0 audited the existing 18-crate Rust (`wgpu` + `winit`) demo without altering gameplay, established all expansion governance/skills/manifest tooling, upgraded the F3 debug overlay, added a chunk order-independence determinism test, and captured 60-second LOW and HIGH baselines.

### Key Deliverables Created / Verified
- **Governance & Skills:** `AGENTS.md` (updated for `X0..X25`), `.agents/skills/{add-material, add-anomaly, add-building-archetype, add-shop-type, import-art, import-voice, source-sfx, perf-check}/SKILL.md`.
- **Specification Docs:** Verbatim copies of `UNFOUND_MASTER.md` (`272,385` bytes) and `UNFOUND_EXPANSION.md` (`153,580` bytes, including appended `X25 — 512-bit world keys`) stored in `%LOCALAPPDATA%\UNFOUND-Expansion\docs\`, with reference indices in `docs/UNFOUND_MASTER.md` and `docs/UNFOUND_EXPANSION.md` (embedding full `X25`).
- **Asset Manifest & Pipelines:** `assets/ASSET_MANIFEST.csv` (3 existing assets hashed & verified by `tools/validate_manifest.py`), `.gitignore`, `art_inbox/`, `voice_inbox/`, `sfx_inbox/`, and CLI stubs (`tools/{voice,sfx,art}_import.py`, `tools/run_cargo.ps1`).
- **Engine Diagnostics & Determinism:** Expanded `F3` overlay (`crates/uf_game/src/interface.rs`, `crates/uf_render`, `crates/unfound/src/main.rs`) with CPU ms, draw calls, instances, active lights, chunk memory, universe seed, and anomaly/splice counts; added `uf_world::tests::chunk_order_independence`; added `--baseline` capture mode (`crates/unfound/src/lab.rs`).
- **Audit & Baseline Docs:** `docs/AUDIT.md`, `docs/BUILD.md`, `docs/DECISIONS.md`, `docs/BUDGETS.md`, `docs/CHANGELOG.md`, `tests/baseline/summary_{low,high}.csv`.

## 2. Verification Results
- `python tools/validate_manifest.py`: **PASS** (`3 files verified`, exit `0`).
- `cargo test --workspace`: **PASS** (25/25 tests passed, 0 failures, 0 warnings).
- `cargo build --release -p unfound`: **PASS** (`3m 34s`, 0 warnings).
- Release `--parity`, `--window-smoke 60` (`60 frames, 34346 triangles, Audio ready = true`), `--traverse 15` (`15 worlds, 1 departure events`), `--sweep 500 --genomes-only` (`500 IDs, 64 families, 0 flagged, 0 unreachable`): **PASS**.
- Release `--baseline --seconds 60` on RTX 2070 Max-Q (`1920x1080` output):
  - **LOW (`1440x810`):** `city` `2.824 ms` (`354.15 fps`), `forest` `2.772 ms` (`360.72 fps`), `flat2d` `1.302 ms` (`768.26 fps`).
  - **HIGH (`1920x1080`):** `city` `5.660 ms` (`176.67 fps`), `forest` `4.864 ms` (`205.58 fps`), `flat2d` `1.296 ms` (`771.70 fps`).
- Visually inspected `t00`, `t20`, and `t40` PNG screenshots across all 3 scenes (`%LOCALAPPDATA%\UNFOUND-Expansion\baseline\`).

## 3. Top 10 Risks
1. **Controlled Folder Access on `OneDrive\Resimler`:** External CLI processes (`cargo`, `python`, `unfound.exe`) cannot write into the workspace while it sits under `OneDrive\Resimler` (`EnableControlledFolderAccess = 1`). Moving the working copy to e.g. `C:\Dev\UNFOUND` before Phases 1–2 will prevent asset import blockers.
2. **Orphaned City Shopfront Module (`crates/gen_city/src/street.rs`):** 309 lines of shopfront/street detail exist in `gen_city` but are not wired into `lib.rs`.
3. **Uniform City Grids & Single-Mesh Chunks:** Current `gen_city` repeats 32 m crossroad chunks; `Arena` draws one mesh per chunk with CPU per-frame `live` re-upload, which will bottleneck `X9` (150k+ instances) without GPU instancing/culling (`M-74`).
4. **No Real PBR Texture/Material Pipeline Yet:** Materials (`0..32`) are analytic noise in `world.wgsl`, making style-aware 160-material expansion (`X5`, `X6`) a major Phase 3 lift.
5. **No Sample-Based Audio Decoder Yet:** `uf_audio` is 100% synthetic (`Mixer`); Phases 1–2 (`X2`, `X3`) require adding WAV/Ogg playback and occlusion/reverb routing.
6. **OS System Font Coupling:** `uf_ui` reads `C:\Windows\Fonts\segoeui.ttf` / `georgia.ttf` instead of bundled OFL fonts.
7. **Fragile `en.ron` Parsing:** `departure_text()` uses raw line-prefix matching rather than typed RON deserialisation.
8. **Save Schema Migration for `X25`:** Upgrading `WorldId` (`u64`) to 512-bit `WorldKey` (`[u8; 64]`) breaks existing v1 save slots; best executed early (right after `blake3` approval).
9. **Warmup Frame Spike & Integrated GPU Validation:** `flat2d` LOW hit a single `40.870 ms` warmup spike, and Intel UHD (`--integrated`) has not yet been benchmarked.
10. **Lack of GPU Pass Timestamps:** `TIMESTAMP_QUERY` is not yet wired in `uf_render/src/gpu.rs`, hiding per-pass GPU breakdown.

## 4. Recommended Phase Order Adjustment
1. **Before/with Phase 1 (`PROMPT X§2`):** Approve **`blake3` + `getrandom`** so `PROMPT X§22` (512-bit world keys) can upgrade `uf_core` and `uf_save` early before any long-term Phase 1+ saves are created.
2. **Move workspace out of `OneDrive\Resimler` (recommended):** Ensures `tools/voice_import.py`, `tools/sfx_import.py`, and `tools/art_import.py` can write binary files directly into `assets/` in Phases 1–2.
3. **Continue to Phase 1 (`PROMPT X§2` + opening SFX of `X§3`):** Next prompt to run once blocking decisions below are confirmed.

## 5. Blocking & Non-Blocking Questions for the Owner (`X23` + `X§22`)
See `docs/AUDIT.md` Section 8 for the full 13-item checklist. Key blocking approvals before their respective prompts:
- **Item #13 (`X§22`):** Do you approve adding **`blake3`** and **`getrandom`** for 512-bit world keys?
- **Item #8 (`X§18`):** Do you approve adding **`rapier3d` + `rapier2d`** for Phase 9 physics?
- **Items #1–#3 (`X§2`):** Confirm Mother's wording (`"Honey..."` vs `"Son..."`), Departure delivery (`quiet` vs `loud`), and whether to play the 20 s follow-up + distant `"...Honey?"` after the doors close.
- **Items #4–#7, #9–#12:** Confirm city population (`empty`), hand lamp (`yes`), vehicles (`bicycle + boat`), scare anomalies (`no`), manual vs API Gemini workflow (`manual`), and target release platform (`Windows`).
