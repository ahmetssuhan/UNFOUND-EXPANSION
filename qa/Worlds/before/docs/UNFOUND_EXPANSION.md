# UNFOUND — Expansion Prompt Pack (Reference Index + Section X25)

> **Verbatim full copy (153,580 bytes, SHA-256 `78f407040fc0cbf57ec811042c2b00d955384b951566dbb620a95e0caa6a8519`):**
> Stored locally at `%LOCALAPPDATA%\UNFOUND-Expansion\docs\UNFOUND_EXPANSION.md` (already includes Section X25 appended verbatim).
>
> **Note on Windows Controlled Folder Access:** `C:\Users\ahmet\OneDrive\Resimler` is protected by Windows Defender Controlled Folder Access (`EnableControlledFolderAccess = 1`), which prevents external CLI processes from copying files into this workspace directly. Once the workspace is moved outside `OneDrive\Resimler` (e.g. `C:\Dev\UNFOUND`), copy the full verbatim file with:
> `Copy-Item "$env:LOCALAPPDATA\UNFOUND-Expansion\docs\UNFOUND_EXPANSION.md" "docs\UNFOUND_EXPANSION.md" -Force`

## Contents Summary (Sections X0–X25, Prompts X§1–X§22, Math MX-01..MX-30)
- **X0–X1:** Antigravity setup (`AGENTS.md`, 8 `.agents/skills/`), 10-phase roadmap (`P0`–`P10`), expansion rules, and Phase 0 audit & baseline capture (`PROMPT X§1`).
- **X2:** Opening expansion — Mother's voice lines (`VO_MOM_001`..`003`) & Departure line (`VO_BOY_001`) via Google AI Studio TTS, acoustic door/wardrobe occlusion, and `voice_inbox/` import pipeline (`PROMPT X§2`).
- **X3–X4:** Licensed stock SFX sourcing & processing (`PROMPT X§3`, `MX-30`, `ASSET_MANIFEST.csv`, `CREDITS.md`) and Nano Banana art pipeline (`PROMPT X§4`, `MX-01`..`MX-03`).
- **X5–X8:** 160-concept style-aware material library (`PROMPT X§5`, `MX-04`..`MX-07`), 20+ render styles with in-world spatial/gaze transitions (`PROMPT X§6`, `MX-08`, `MX-09`, `MX-15`), lighting & realism stack (`PROMPT X§7`, `MX-16`), and parametric high-poly kits (`PROMPT X§8`, `MX-17`, `MX-18`).
- **X9–X14:** GPU-driven object density & clutter (`PROMPT X§9`, `MX-10`, `MX-11`), 24 portal transition types (`PROMPT X§10`, `MX-12`), non-monotonous 64-archetype cities (`PROMPT X§11`, `MX-14`, `MX-19`..`MX-21`), 56 unique shop interiors (`PROMPT X§12`, `MX-22`), annealing furniture & salon painting placement (`PROMPT X§13`, `MX-23`, `MX-24`), and 120-effect VFX library (`PROMPT X§14`, `MX-13`).
- **X15–X18:** 160 3D anomalies & cross-world leaks (`PROMPT X§15`), enterable caves & 8 opening events (`PROMPT X§16`, `MX-25`, `MX-26`), 2D worlds & 64 2D anomalies (`PROMPT X§17`, `MX-27`), and Rapier-backed physics & mechanics (`PROMPT X§18`, `MX-28`).
- **X19–X24:** Performance budgets (`PROMPT X§19`), testing & release (`PROMPT X§20`), World Composer (`PROMPT X§21`, `MX-29`), folder layout, owner decisions (`X23 #1`–`#12`), and `MX`/`SX` indices.

---

## X25 — 512-bit world keys

Goal: the game must be able to address more unique worlds than atoms in the observable
universe (~10^80, needs ≥ 266 bits). Upgrade world identity from 64-bit to 512-bit.

1. First append this design to docs/UNFOUND_EXPANSION.md as section "X25 — 512-bit world keys".
2. WorldKey = 64 bytes. Room Zero key = 64 zero bytes.
   child_key(parent, label, index) = BLAKE3(parent || len(label) || label || index_le), 64-byte XOF output.
3. New Game: universe key = BLAKE3(utf8(seed_text)) XOF 64 bytes if the player typed a seed,
   else 64 random bytes from the OS CSPRNG.
4. Threshold destination = child_key(world_key, "threshold", threshold_index).
   Composer candidates (X21, MX-29) = child_key(threshold_key, "candidate", c).
5. Bridge to the existing seed tree: world_seed64(key, label) = first 8 bytes (little-endian)
   of BLAKE3(key || "seed64" || label). Everything INSIDE a world (chunks, elements, PCG32,
   M-04 child_seed) stays 64-bit and unchanged. Only world identity and world-to-world
   derivation become 512-bit.
6. Save files store keys as 128 hex characters. The UI shows a short "world code"
   (first 10 Crockford base32 chars), for display only, never used as identity.
7. Dependency: use the official BLAKE3 implementation (Rust crate "blake3", or a well-known
   BLAKE3 package if the demo is not Rust). If it is not already in the project, write the
   proposal in AUDIT.md and wait for my yes before adding it.
8. Update determinism tests: new golden vectors for child_key and world_seed64, a test that
   the same seed text gives the same first 20 worlds, and a property test of 10^6 derived
   keys with no collisions. Old saves get a clear "incompatible save version" message.
9. Debug overlay: show the world code and the full key on demand.

ACCEPTANCE: all tests pass; walking through the same Threshold twice reaches the same world;
no measurable frame-time change (BLAKE3 runs once per world/Threshold, not per frame).
