# UNFOUND — Engineering Decisions Log

## Phase 0 (`PROMPT X§1`)

1. **Isolated Build Cache & Runtime Profile (`%LOCALAPPDATA%\UNFOUND-Expansion\`)**
   - *Context:* The user requested not to modify the original GPT demo files/profile (`%LOCALAPPDATA%\UNFOUND\`), and Windows Defender Controlled Folder Access (`EnableControlledFolderAccess = 1`) blocks external CLI processes from writing inside `C:\Users\ahmet\OneDrive\Resimler`.
   - *Decision:* Direct `CARGO_TARGET_DIR`, `UNFOUND_HOME`, smoke outputs, verbatim spec copies, and full binary baseline captures to `%LOCALAPPDATA%\UNFOUND-Expansion\`, while mirroring summary CSVs and documentation into the repository via editor write tools.
   - *Recommendation:* Move the workspace copy to an unprotected local folder (e.g. `C:\Dev\UNFOUND`) before Phase 1/2 binary asset imports (`voice_inbox/`, `sfx_inbox/`, `art_inbox/`).

2. **Canonical Documentation Location (`docs/`)**
   - *Decision:* Keep `AGENTS.md` at workspace root (under 6 KB per X0.3), all 8 skills under `.agents/skills/<name>/SKILL.md`, and all audit, build, budget, decision, report, and spec documents under `docs/`. Because of Controlled Folder Access on `OneDrive\Resimler`, full 272 KB / 153 KB verbatim copies of `UNFOUND_MASTER.md` and `UNFOUND_EXPANSION.md` are stored in `%LOCALAPPDATA%\UNFOUND-Expansion\docs\` with summary indices in `docs/` (and the full `X25` addendum embedded in `docs/UNFOUND_EXPANSION.md`).

3. **Phase 0 Baseline Capture Seeds & Paths (`X1.3`)**
   - *Decision:* Standardized 3 fixed 60-second baseline scenes at 1920x1080 output on LOW (`--tier 0`, 1440x810 internal) and HIGH (`--tier 2`, 1920x1080 native):
     - `city`: Family `F-03` (Neonsprawl), seed `161644`
     - `forest`: Family `F-02` (Isekai Grove), seed `262644`
     - `flat2d`: Family `F-09` (Flatlands), seed `363644`
   - *Pathing rule:* Automated camera/walker avoids crossing Thresholds (`view.gate`) so each 60-second capture measures steady-state streaming and rendering inside the target world.

4. **Pending Crate Proposals (Awaiting Owner Approval — Not Added in Phase 0)**
   - **512-bit World Keys (`X25` / `PROMPT X§22`):** Propose adding official `blake3` crate (and `getrandom` for 64-byte OS CSPRNG under `#![forbid(unsafe_code)]`) in `docs/AUDIT.md` and `docs/reports/phase_0.md`.
   - **Physics Engine (`X18.2` / `PROMPT X§18`):** Propose adding `rapier3d` + `rapier2d` in `docs/AUDIT.md` and `docs/reports/phase_0.md`.
   - Neither dependency is added until the owner explicitly approves them.

5. **X25 (`PROMPT X§22`) Placement in Roadmap**
   - *Decision:* Recommend executing `PROMPT X§22` (512-bit world keys) either immediately after `blake3` approval in Phase 1 (before long-lived saves accumulate) or prior to Phase 10 (`PROMPT X§21` World Composer), since `Universe` save format bumps cleanly at that point with an explicit `"incompatible save version"` message.

## Expansion Waves 1–4 Architecture Decisions (`X2`–`X23`)

6. **Locked `X23` Creative Defaults**
   - Mother's Room Zero line: `"Honey, dinner's ready! Come before it gets cold!"` (`vo_mom_001`), with `"Son, dinner's ready! Come before it gets cold!"` (`vo_mom_001_alt`) retained in `assets/strings/en.ron` and `assets/data/voice_lines.ron`.
   - Departure (`vo_boy_001`): quiet, calm certainty (`vo_boy_001_loud` retained as alternate), followed by `vo_mom_002` at `+20 s` and distant muffled `"...Honey?"` (`vo_mom_003`) cut mid-tail by permanent `SealCut`.
   - Empty cities with environmental traces of presence (`street.rs` shops, benches, clutter, parked vehicles, lit vending machines), `allow_scares = false`, rare Room Zero callbacks (`#88` empty wardrobe, `#157` distant bedroom screen, `1-in-400` Room Zero painting).

7. **Pure-Rust `#![forbid(unsafe_code)]` Physics (`X18` Without Unapproved External Crates)**
   - Implemented deterministic 60 Hz 2-substep rigid-body physics in `crates/uf_physics/src/bodies.rs` (`BodyWorld`, sleeping stacks, 15 m bubble, tier caps `200/400/600`, `MX-13` Voronoi shatter, `MX-28` multi-point buoyancy, `MX-30` material audio impact events) + `Walker` `EnvModifiers` (ledge mantling, ice slide, bounce floors, umbrella glide).
   - Root `Cargo.toml` remains unchanged pending user confirmation of `rapier3d`/`rapier2d` and `blake3`+`getrandom` proposals in `docs/AUDIT.md`.

8. **`Aabb::new(center, full_size)` Geometric Invariant**
   - Standardized across `gen_terrain::caves`, `gen_flat2d`, `gen_anomaly`, and `uf_physics` that `Aabb::new` accepts `(center, full_extents)` rather than `(min, max)` corners.

9. **Unified World Composer (`MX-29`) & Persistent Threshold Cache**
   - `Catalog::compose_next` evaluates 4 deterministic candidates (up to 9 if needed for `distance > 0.25`) optimizing `MX-29` recency-weighted variety `S` (`p=0.8` max-`S`, `p=0.2` runner-up) and caches selected worlds in `Universe::threshold_cache` alongside per-world `chalk_marks`.

## Expansion 2 Architecture Decisions (`X25 + X26–X66`)

10. **Zero-External-Crate Pure-Rust BLAKE3 & Physics (`#![forbid(unsafe_code)]`)**
    - Implemented pure-Rust BLAKE3 (`uf_core::blake3`, verified against official vectors + 10^6 key collision test) and pure-Rust deterministic physics (`bodies`, `water_sim`, `deformation`, `traversal`) so `Cargo.toml` requires zero unapproved external crates while hitting full `X25` 512-bit `WorldKey` and `X18/X32/X33/X36` targets.

11. **Split-Catalog Backward Compatibility (`families.ron` + `families_exp2.ron`)**
    - Added `Catalog::merge_exp2` (`gen_core/src/genome.rs`) and wired disk loading in `crates/unfound/src/main.rs` so both disk runs and embedded fallbacks deterministically load all 184 world families (`F-01..F-184`), while `Catalog::parse` continues validating standalone 64- or 184-family manifests.

12. **Clean Separation of Stock CC0 Assets (`docs/STOCK_MANIFEST.csv`) vs Optional Civic Tooling (`docs/earth/ODbL_OFFER.md`)**
    - `tools/stock_fetch.py` pulls only CC0 1K PBR sets from Poly Haven into `%LOCALAPPDATA%\UNFOUND-Expansion\assets\textures\stock\` (`36` files, zero proprietary assets). Expansion 2 materials `193..=255` are explicitly mapped onto PBR groups `1..=13` in `shaders/world.wgsl`, reserving group `14` strictly for `189..=192` abstract materials.
