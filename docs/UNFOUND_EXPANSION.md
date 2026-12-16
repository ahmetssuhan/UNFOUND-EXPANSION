# UNFOUND — EXPANSION PROMPT PACK (for Google Antigravity)
### Turning the existing demo into a dense, high-fidelity, anomaly-filled multiverse

> Document version: 1.0 — 14 December 2026.
> Companion to: `UNFOUND_master_prompt.md` (the master design bible, Parts 0–32, math appendix M-01…M-99). This file **extends** it; it does not replace it.
> Audience: the coding agent running inside Google Antigravity (the owner will use the "Neon orchestrator" agent setting at its highest effort), working on a **copy** of an existing playable demo that another agent built from the master file.
> Art inputs: the owner generates concept images and texture source images with **Nano Banana** (Google's Gemini image models) and voice lines with **Google AI Studio** text-to-speech. This file tells the agent exactly what to ask the owner for, in what format, and how to integrate it.
> Language of the game: **English.** Language of this file: English.

---

## X0 — HOW TO USE THIS FILE IN ANTIGRAVITY (read first, agent)

### X0.1 What this file is
The demo already exists. Your job is **expansion**, not a rewrite:
* richer **portal transitions**,
* **realistic lighting and environments**,
* **high-poly geometry and materials**,
* **very large numbers of objects** and **very large numbers of anomalies** (in 3D *and* 2D worlds, including anomalies that leak from one world into another),
* a **wide material and texture library** in which every texture is shaped by the **render style** of the world (and styles can change *inside* a world),
* **VFX**, **caves**, **varied high-poly cities** with many building types, **unique shop interiors**, furniture and paintings that are placed differently in every building,
* **more physics and more mechanics**,
* the new **opening sequence** with the mother's voice and the departure line, voiced with AI Studio TTS,
* **sound effects sourced from licensed stock libraries** on the internet.

### X0.2 Structure of every section
Each section `X<n>` has:
1. **Intent** — what the owner wants, in his words where possible, marked **[OWNER]**.
2. **Specification** — exact behaviour, data, numbers, algorithms. Items marked **[SUGGESTION]** are the spec author's ideas; implement them behind config flags after the owner's requirements work.
3. **PROMPT X§n** — a fenced, ready-to-paste task block. When the owner says "do PROMPT X§n", you execute that block inside the rules of X1.

Math references `M-xx` point to Part 30 of `UNFOUND_master_prompt.md`. New math in this file is numbered `MX-xx` and defined where it is first used (index in X24).

### X0.3 Antigravity setup (do this in Phase 0)
Antigravity loads persistent instructions from rule files and on-demand procedures from skills. Facts verified from the Antigravity docs on 14 Dec 2026 [SX-01, SX-02]:
* Workspace rules: `AGENTS.md` or `GEMINI.md` at the workspace root, or `.agents/rules/*.md` (each rule file needs YAML frontmatter with a `trigger`: `always_on`, `model_decision`, `glob` or `manual`; a missing or invalid trigger silently discards the rule).
* Rule files are truncated beyond **24,000 bytes**; always-on and global rules share a **20,000-token** budget.
* Skills: `.agents/skills/<name>/SKILL.md` with frontmatter `name` and `description` (required). The agent sees each skill's name and description every turn and reads the body when relevant. Bodies are truncated at 24,000 bytes when preloaded; a single file read is capped at about 800 lines / 46 KB.

Consequences for this project:
1. **This expansion file is far too large to be a rule.** Put it in the repository as `docs/UNFOUND_EXPANSION.md` (and the master file as `docs/UNFOUND_MASTER.md`). Read it in parts when a prompt references a section.
2. Create a **short** always-on rule (`AGENTS.md`, under 6 KB) with the non-negotiables (X0.4 gives the exact text).
3. Create **skills** for repeating procedures (X0.5 gives the list and their bodies). Skills keep the always-on budget small.
4. Use Planning mode for every PROMPT X§n: produce an implementation plan artifact first, wait for the owner's approval when the plan touches more than 10 files or changes a public data format, then execute.

### X0.4 `AGENTS.md` (create exactly this, adjust only the stack line after the audit)

```markdown
# UNFOUND — agent rules (always on)

Project: UNFOUND, an infinite procedural multiverse exploration game in first-person view. English game.
Design bible: docs/UNFOUND_MASTER.md (Parts 0–32, math M-01..M-99).
Expansion spec: docs/UNFOUND_EXPANSION.md (sections X0..X24, prompts X§n, math MX-xx).
Stack: <filled in by the Phase 0 audit, e.g. "Rust + wgpu custom engine" or "TypeScript + three.js">.

Non-negotiables
1. Extend the existing demo. Never rewrite a working system from scratch unless a prompt says so.
2. The game must build and run after every task. Run the build and the smoke test before you say a task is done.
3. Determinism: all world content comes from seeds (docs/UNFOUND_MASTER.md Part 4). No wall-clock time or
   unseeded randomness in generation. The same seed must give the same world on every machine.
4. Performance: the LOW tier must hold 60 fps target / 30 fps floor at 1080p with 67–75% internal
   resolution on an integrated GPU laptop. Every new feature has a LOW-tier fallback or an off switch.
5. Room Zero is never reachable after the Departure. There is no way home.
6. Player-facing text is English and comes from the string table, never hard-coded.
7. Assets: every external file (texture, sound, model, voice) is listed in assets/ASSET_MANIFEST.csv with
   source, author, licence, URL, date and SHA-256. No licence = not in the build.
8. Never commit secrets (API keys go in .env, which is git-ignored).
9. Never download or run executables from asset sites. Download only audio, image and model data files.
10. Write a short CHANGELOG entry per task: what changed, how to test it, known limits.
```

### X0.5 Skills to create (one folder each under `.agents/skills/`)

| Skill folder | Description line (frontmatter `description`) | Body content (write it from this file) |
|---|---|---|
| `add-material` | "Use when adding or changing a material or texture: how to define it once and make it render correctly in every render style." | X5.2 data schema, X5.3 style rules, X5.6 checklist |
| `add-anomaly` | "Use when adding an anomaly to 3D or 2D worlds, or a cross-world anomaly." | X15.2 schema, X15.7 safety rules, X15.8 checklist |
| `add-building-archetype` | "Use when adding a building type or facade style for cities." | X11.3 schema, X11.6 checklist |
| `add-shop-type` | "Use when adding a shop or interior type, its fixtures, goods and materials." | X12.2 schema, X12.7 checklist |
| `import-art` | "Use when the owner drops Nano Banana images into art_inbox/: validate, make tileable, derive PBR maps, register." | X4 pipeline |
| `import-voice` | "Use when the owner drops AI Studio voice files into voice_inbox/." | X2.5 pipeline |
| `source-sfx` | "Use when a sound effect is needed: find it in a licensed library, download, process, register in the manifest." | X3 rules, licence table |
| `perf-check` | "Use before finishing any task that adds objects, lights, shaders or particles." | X19 budgets and capture steps |

### X0.6 Phase order (the owner runs these prompts in this order)

| Phase | Prompts | Result the owner can see |
|---|---|---|
| P0 Audit & setup | X§1 | AUDIT.md, AGENTS.md, skills, asset manifest, baseline performance numbers |
| P1 Opening | X§2, X§3 (opening sounds only) | Room Zero with the mother's call, the Departure line voiced, the seal |
| P2 Asset pipelines | X§3, X§4 | stock SFX library with manifest; Nano Banana import pipeline |
| P3 Materials & styles | X§5, X§6, X§7 | 160 materials that look right in every style; realistic lighting |
| P4 Density & fidelity | X§8, X§9 | high-poly kits, 5–20× more objects at the same frame rate |
| P5 Transitions & VFX | X§10, X§14 | 24 portal transition types, 120-effect VFX library, in-world style shifts |
| P6 Cities & interiors | X§11, X§12, X§13 | non-uniform cities, unique shops, varied furniture and paintings |
| P7 Caves | X§16 | enterable cave systems in many families |
| P8 Anomalies | X§15, X§17 | 160 3D anomalies, 64 2D anomalies, cross-world leaks |
| P9 Physics & mechanics | X§18 | physics objects, tools, traversal, 2D mechanics |
| P10 Composer & hardening | X§21, X§19, X§20 | world composer (never-the-same sequence), performance pass, test sweeps, release checklist |

You may reorder only when a dependency forces it; write the reason in `docs/DECISIONS.md`.

---

## X1 — MASTER EXPANSION RULES AND THE PHASE 0 AUDIT

### X1.1 Master rules (apply to every prompt in this file)
1. **Audit before change.** Read the relevant existing code first. Prefer extending existing modules; if a module must be replaced, write a migration note and keep the old path behind a flag for one phase.
2. **Data over code.** New materials, anomalies, building archetypes, shop types, props, VFX and SFX are **data entries** (RON/JSON/TOML, matching the demo's existing data format) read by generic systems. Adding a new anomaly must not require touching the renderer.
3. **Everything is seeded.** Use the demo's seed tree (or create one matching Master Part 4 / M-04). Each new system gets its own labelled child seed: `"materials"`, `"anomaly"`, `"shop"`, `"painting"`, `"cave"`, `"vfx"`, `"style_zone"`, `"physics_spawn"`.
4. **Budgets are part of the spec.** Every section lists LOW/MEDIUM/HIGH budgets. A feature that breaks the LOW budget is not done.
5. **Variety must be measurable.** Sections X9–X15 define variety metrics (MX-10, MX-14, MX-22, MX-29). Tests compute them over seed sweeps; regressions fail the build.
6. **No placeholder shipping.** Grey boxes are allowed during a task, never at its end. If an asset is missing, use the procedural fallback defined in the section and log `MISSING_ASSET` in the debug overlay.
7. **Licences are real.** See X3. When in doubt, do not use the file.
8. **The owner's art comes from Nano Banana; the owner's voices come from AI Studio.** You prepare exact request lists (prompts, filenames, sizes); the owner generates the files and drops them into `art_inbox/` and `voice_inbox/`. If the owner provides a Gemini API key in `.env`, you may instead call the API yourself through a script, with a spending cap set by the owner (ask him for the cap; never assume one).
9. **Ask, don't guess, for creative identity.** Any decision that changes what the game *is* (story, the boy's character, the departure line, removing a family) needs the owner's answer. Technical choices are yours; record them in `docs/DECISIONS.md`.
10. **Report.** At the end of each prompt, produce a walkthrough artifact: what changed, screenshots or a short capture from 3 seeds, performance numbers before/after on LOW, and the next prompt to run.

### X1.2 The audit (what the agent must find out)
The demo was built by another agent from the master file. You do not know how faithfully. Find out:

| Question | Where to look | Write in AUDIT.md |
|---|---|---|
| Language, engine/framework, build commands, target platforms | build files (Cargo.toml / package.json / CMake / project files) | "Stack" section, exact versions |
| Which master Parts exist and how complete (0–100%) | code + run the demo | table Part → status → files |
| Seed tree and determinism | search for RNG use, `rand`, `Math.random`, time-based seeds | list every unseeded random call |
| World families implemented | family registry/data | list with status |
| Render styles implemented | shaders, style ids | list |
| Chunk streaming, LOD, culling | world/render modules | radii, budgets, missing pieces |
| Portals/thresholds | transition code | how preview and crossing work |
| Audio system | audio module | mixer buses, spatialisation, formats supported |
| Physics | controller, collision | what collides, any physics library |
| Data formats | assets/data | file formats and loaders, hot reload |
| Performance | run with profiler/overlay on 3 seeds | frame time CPU/GPU, draw calls, triangles, memory |
| Bugs and crashes | run 30 minutes through 15 worlds | list with repro steps |

### X1.3 Baseline capture
Record three **baseline seeds** (one city, one forest, one 2D world) with a fixed camera path of 60 s each. Store screenshots at t = 0, 20, 40 s and a CSV of frame times. Every later phase compares against this baseline.

### PROMPT X§1 — Audit, setup, baseline

```text
TASK: Phase 0 of the UNFOUND expansion. Do not change gameplay yet.

1. Copy docs: place UNFOUND_master_prompt.md as docs/UNFOUND_MASTER.md and this file as
   docs/UNFOUND_EXPANSION.md (if not already there).
2. Run the existing demo. Build it in debug and release. Record exact commands in docs/BUILD.md.
3. Write AUDIT.md with every row of the table in X1.2. Be concrete: file paths, function names,
   numbers. Mark each master Part as Missing / Partial / Done.
4. List every source of non-determinism (unseeded RNG, time, iteration over hash maps with random
   order, parallel race on shared output). Fix the trivial ones now; list the rest as tasks.
5. Create AGENTS.md exactly as in X0.4 (fill the Stack line). Create the eight skills in X0.5 with
   frontmatter name + description and bodies copied/condensed from the referenced sections
   (each body under 400 lines).
6. Create assets/ASSET_MANIFEST.csv with header:
   id,kind,path,source,author,licence,licence_url,source_url,downloaded_on,sha256,notes
   and register every existing external asset in the demo. Remove or flag any asset whose licence
   cannot be established.
7. Create art_inbox/, voice_inbox/, sfx_inbox/ (git-ignored raw drop folders) and the import
   scripts' stubs (X2.5, X3.4, X4.6).
8. Add a debug overlay if missing: fps, CPU/GPU ms, draw calls, triangles, instances, active
   anomalies, active lights, memory, current world id, family, style, seed.
9. Capture the baseline (X1.3) and save it under tests/baseline/.
10. Produce a walkthrough artifact: audit summary, top 10 risks, recommended order adjustments.

ACCEPTANCE: demo still runs; AUDIT.md complete; baseline saved; manifest valid (script checks
that every file under assets/ that is not generated code appears in the manifest).
```

---

## X2 — THE OPENING: THE MOTHER'S CALL, THE DEPARTURE LINE, VOICE ACTING WITH AI STUDIO

### X2.1 Intent [OWNER]
> "The character's introduction will be: *Those I love and those I don't will never find me!* — in English. While the character is leaving his room, his mother calls to the boy from the other room: *Son, dinner is ready, come before it gets cold.* I want to make the voices in AI Studio and have them integrated."

This confirms the protagonist is a **boy** (the master file's protagonist note can now be closed: update `docs/UNFOUND_MASTER.md` Part 1 note to "confirmed: a boy").

### X2.2 The lines (string table + voice IDs)

| ID | Speaker | Text (English, final unless the owner changes it) | When |
|---|---|---|---|
| `VO_MOM_001` | Mother | **"Honey, dinner's ready! Come before it gets cold!"** | when the wardrobe doors finish opening the first time |
| `VO_MOM_001_ALT` | Mother | "Son, dinner's ready! Come before it gets cold!" (closest to the owner's Turkish "oğlum") | owner picks one of the two; the other stays in data as an alternate |
| `VO_MOM_002` | Mother | "Did you hear me? It's getting cold!" | once, if the player has not entered the wardrobe 20 s after `VO_MOM_001` |
| `VO_MOM_003` | Mother | "…Honey?" | once, 1.5 s after the wardrobe doors close behind him; extremely muffled, far away [SUGGESTION] |
| `VO_BOY_001` | The boy | **"Those I love, and those I don't, will never find me."** | the Departure (Master 7.2) |
| `VO_BOY_001_ALT1` | The boy | "The ones I love, and the ones I don't — none of them will ever find me." | alternate |
| `VO_BOY_001_ALT2` | The boy | "Not the people I love. Not the people I don't. No one will ever find me." | alternate |

The owner wrote the departure line with an exclamation mark in Turkish. The default English delivery is **quiet and certain**, not shouted: the contrast with the mother's ordinary, warm call is the emotional point. [SUGGESTION] Keep one shouted take (`VO_BOY_001_take_loud`) so the owner can compare.

Subtitle style for `VO_MOM_*` when captions are on: `MOM (from the kitchen): Honey, dinner's ready! Come before it gets cold!` The departure line is **always** shown (owner requirement), with no speaker label, exactly as in Master 7.2 (fade-in 0.6 s, hold 4.5 s, fade-out 1.2 s).

### X2.3 Staging and timeline
The mother is never seen. She is in the kitchen at the end of the hallway behind the bedroom door, which does not open (Master 7.1). The scene says everything without explanation: an ordinary evening, a warm call, and the boy leaves anyway.

```text
Room Zero world positions (Room Zero local space, metres; door on the +X wall):
  MOM_EMITTER   = hallway/kitchen point 6.5 m beyond the door, 1.6 m height
  DOOR_PORTAL   = the closed bedroom door (occluder with "door, closed" acoustic material)
  KITCHEN_BED   = kitchen ambience emitter (dishes, a pan, a TV murmur) at MOM_EMITTER, −30 dB under VO

t = 0      Player opens the wardrobe (Master 7.1). Doors creak (SFX_WARDROBE_OPEN).
t = 0.8 s  VO_MOM_001 plays from MOM_EMITTER through the door (occlusion chain X2.4).
           The kitchen bed rises by 6 dB for 4 s (a pan lid, a plate set down) then returns.
           [SUGGESTION] A thin strip of warm light under the bedroom door brightens slightly
           (the kitchen light) — the only "visual" of her.
           The player is free. Nothing forces the camera.
t = +20 s  If the player has not crossed the wardrobe's inner threshold: VO_MOM_002, once.
Hallway door: if the player tries the handle after the call, the handle turns and the door
           does not move (SFX_DOOR_HANDLE_STUCK). No voice responds. Keep it ambiguous.
Departure: When the player passes the coat line (Master 7.2):
  d0        Room ambience ducks −12 dB over 1.5 s; the kitchen bed low-passes to 400 Hz.
  d0        Subtitle "Those I love, and those I don't, will never find me." fades in (0.6 s).
  d0 + 0.3  VO_BOY_001 starts (dry, close, centred — it is his own voice, inside his head
            or whispered; no room reverb, just a tiny 0.25 s plate at −24 dB).
  d0 + 6.3  Subtitle fade-out ends. Wardrobe doors close behind him (SFX_WARDROBE_CLOSE_FAR).
  close+1.5 VO_MOM_003 "…Honey?" — through two occluders (door + wardrobe), −20 dB, low-passed
            at 700 Hz, slightly slowed (pitch −1 semitone), with a long reverb tail that is
            then cut to absolute silence by the seal (SFX_SEAL_SUCK, a soft reversed swell).
  seal      room_zero_sealed = true, saved immediately (Master 7.2 step 5).
```

**Time loop [SUGGESTION, config `opening.loop_call = true`]:** Room Zero loops (Master 7.1: the clock goes 16:44 → 16:45 → 16:44). If the player waits ≥ 3 minutes without opening the wardrobe, the loop resets with the light flicker, and when he later opens the wardrobe the call plays **identically** — same take, same timing. If he opens and closes the wardrobe repeatedly, the call plays only on the first opening of each loop. The sameness of the call is part of the trap.

### X2.4 Audio treatment (all values are starting points; expose them in data)

| Line | Chain |
|---|---|
| `VO_MOM_001/002` | source → high-pass 120 Hz → occlusion low-pass 1.8 kHz (door closed) → −8 dB occlusion gain → hallway early reflections (small room, RT60 0.45 s, M-86) → 3D panner at MOM_EMITTER (HRTF-lite on MEDIUM+, M-85) → dialogue bus |
| `VO_MOM_003` | as above + second occluder (wardrobe) low-pass 700 Hz, −12 dB more, pitch −1 semitone (offline-rendered take, not real-time pitch shift on LOW), long tail RT60 2.5 s, hard cut at seal |
| `VO_BOY_001` | source → high-pass 80 Hz → gentle de-esser → compressor 2:1 → 2D centred (not spatialised) → dialogue bus; optional tiny plate reverb −24 dB |

Loudness targets for the **source files** after import: dialogue −20 LUFS integrated, true peak ≤ −1 dBTP; the mixer then places them. The departure line must be intelligible on laptop speakers: verify with a 300 Hz–3.4 kHz band-limited listening test (the line must still be understandable).

### X2.5 Making the voices in Google AI Studio (instructions for the owner, and how the agent prepares them)

**What the AI Studio / Gemini API text-to-speech offers** (Gemini API speech-generation docs, read 14 Dec 2026 [SX-03]):
* Text in, audio out. Default unary output: **WAV, 24 kHz, mono, 16-bit PCM**.
* 30 prebuilt voices with descriptors (e.g. *Sulafat — Warm, Vindemiatrix — Gentle, Achernar — Soft, Aoede — Breezy, Leda — Youthful, Puck — Upbeat, Enceladus — Breathy, Algenib — Gravelly*), plus a larger voice library and **voice design** for a stable custom character voice.
* Style is controlled with a natural-language **style** instruction (emotion, pace, prosody) and a few inline tags such as `<sigh>`, `<short pause>`, `<long pause>`. The text field is spoken verbatim, so stage directions go into the style, not into the text.
* The docs advise **not** to put age, gender or a permanent accent into the style instruction; choose a voice (or design one) for that instead.

**Voice casting [SUGGESTION — the owner decides]:**

| Character | First choices to audition | Why |
|---|---|---|
| Mother | Sulafat (Warm), Vindemiatrix (Gentle), Achernar (Soft) | warm, ordinary, loving — not dramatic |
| The boy | a **designed voice** (young, soft, slightly hoarse) if voice design is available to the owner; otherwise Leda (Youthful) or Enceladus (Breathy) | he must sound young and quiet; an adult announcer voice would break the scene |

**Style instructions to paste into AI Studio:**
* Mother, `VO_MOM_001`: *"Calling out loudly and warmly from another room down the hall, a little busy, affectionate, everyday tone, not worried, not angry. Natural pace."*
* Mother, `VO_MOM_002`: *"Calling again from another room, slightly louder, gently impatient but still loving, as if stirring a pot."*
* Mother, `VO_MOM_003`: *"Softly, uncertain, as if she just noticed the house is too quiet. Short."*
* Boy, `VO_BOY_001`: *"Very quiet, close to the microphone, almost a whisper, calm and certain, a little sad. Slow, with a small pause after 'love'."* Text: `Those I love, <short pause> and those I don't, will never find me.`
* Boy, loud take: *"Determined, raised voice, but holding back tears."*

**Takes and file names** (the owner generates ≥ 4 takes per line and drops them in `voice_inbox/`):
```text
vo_mom_001_take01.wav … take04.wav
vo_mom_001_alt_take01.wav …
vo_mom_002_take01.wav …
vo_mom_003_take01.wav …
vo_boy_001_take01.wav … take06.wav
vo_boy_001_loud_take01.wav …
vo_boy_001_alt1_take01.wav, vo_boy_001_alt2_take01.wav
```
Plus a text file `voice_inbox/voices.txt` noting the voice name/ID and the style text used for each file (so lines can be regenerated consistently later).

**Optional API path:** if the owner puts `GEMINI_API_KEY` in `.env`, the agent writes `tools/tts_generate.(py|ts)` that reads `assets/data/voice_lines.(ron|json)` (text, voice, style, takes) and writes the same files into `voice_inbox/`. The agent runs it only after the owner says yes and confirms the spend cap.

**Import pipeline (`import-voice` skill):**
1. Validate: WAV, mono, 16-bit, 24 kHz (accept 44.1/48 kHz too). Reject clipping (> −0.1 dBFS peaks) and files shorter than 0.5 s.
2. Trim leading/trailing silence below −50 dBFS, keep 80 ms head and 250 ms tail; 10 ms fade-in, 50 ms fade-out.
3. Resample to the engine's mixer rate (48 kHz) with a high-quality resampler; keep mono.
4. Loudness-normalise to −20 LUFS integrated, limit true peak to −1 dBTP (EBU R128 / ITU-R BS.1770 measurement [SX-09]).
5. Encode: keep WAV for VO (small files), or Ogg Vorbis q6 if the demo already uses Ogg.
6. Write `assets/audio/vo/<id>.wav` (the chosen take) and keep all takes under `assets/audio/vo/takes/` for A/B in a debug menu (`F9` cycles takes in Room Zero).
7. Register in `ASSET_MANIFEST.csv` (`source = Google AI Studio TTS`, `author = owner`, `licence = owner-generated`, note the voice and style).
8. Add subtitles and timing to `assets/strings/en.*` and `assets/data/opening_timeline.*`.

> Licence note for the owner: generated speech is subject to Google's terms for the service he uses; he should keep his own copy of those terms for a commercial release. The agent records the generation date and service in the manifest.

### X2.6 Kitchen ambience and opening SFX (sourced per X3)
`SFX_WARDROBE_OPEN`, `SFX_WARDROBE_CLOSE_FAR`, `SFX_DOOR_HANDLE_STUCK`, `SFX_KITCHEN_BED` (loop: fridge hum, quiet TV voices without intelligible words, occasional plate/cutlery), `SFX_PAN_LID`, `SFX_PLATE_SET`, `SFX_SEAL_SUCK`, `SFX_CLOCK_TICK_ROOM`, `SFX_BIRD_PASS_WINDOW`, `SFX_COATS_RUSTLE`, `SFX_WIND_IMPOSSIBLE` (the draft inside the wardrobe), `SFX_FOOTSTEP_FLOORBOARD` (×8 variations), `SFX_FOOTSTEP_WARDROBE_FLOOR` (×6).

### PROMPT X§2 — Opening sequence with the mother's call and voiced Departure

```text
TASK: Implement the opening per X2 on top of the existing Room Zero.

1. Data: assets/data/voice_lines.* (all IDs in X2.2 with text, speaker, voice, style, takes),
   assets/data/opening_timeline.* (all timings in X2.3 as editable numbers),
   string table entries for every line and subtitle.
2. Audio: dialogue bus; occlusion (low-pass + gain) per emitter with a door/wardrobe occluder
   model; HRTF-lite if available (M-85) else equal-power pan; offline pitch for VO_MOM_003.
3. Logic: the wardrobe-open trigger, the 20 s follow-up, the hallway-door handle, the Departure
   sequence, the seal. Respect Master 7.2 (seal saved immediately; never reachable again).
   Time-loop repeat behaviour behind config opening.loop_call (default true).
4. Kitchen light strip under the door [SUGGESTION] behind config opening.kitchen_light.
5. Import pipeline (import-voice skill) as in X2.5 steps 1–8, including the F9 take cycler in
   a debug build.
6. Until the owner's files arrive: generate a temporary placeholder with the platform's
   built-in TTS or a beep pattern, clearly marked PLACEHOLDER in the manifest and overlay.
7. Write voice_inbox/REQUEST.md for the owner: a checklist of every file to generate, the
   voice suggestions and the exact style text from X2.5, ready to copy into AI Studio.

ACCEPTANCE:
- A new game plays: wardrobe opens → mother calls through the door → (optional second call)
  → Departure line subtitle + voice → doors close → distant "...Honey?" → silence → Parallel Room.
- Captions on: speaker labels shown for the mother; the departure line always shown.
- No path returns to Room Zero (automated test tries every Threshold in the first 3 worlds).
- Loudness of imported files verified by the import script's report.
```

---

## X3 — SOUND EFFECTS FROM LICENSED STOCK LIBRARIES

### X3.1 Intent [OWNER]
"Let it take the sound effects from stock sources on the internet." The agent sources real recorded SFX instead of only synthesising them, **legally**, and keeps procedural synthesis (Master Part 24) as the fallback and for infinite variation.

### X3.2 Allowed sources and their licence terms
Summarised on 14 Dec 2026 from a 2026 guide to free game audio [SX-04]; the agent must re-read each source's current licence page before the first download and save a copy (PDF or HTML) in `docs/licences/`.

| Source | Licence summary | Use in UNFOUND | Attribution |
|---|---|---|---|
| **Kenney** (kenney.nl audio packs) | CC0 | yes — UI, impacts, footsteps, sci-fi | not required (credit anyway in CREDITS.md) |
| **Sonniss "GameAudioGDC" bundles** | royalty-free bundle licence: commercial use and modification allowed, no attribution; **no redistribution as a sound library** (raw or modified), **no AI training** | yes — the main high-quality source (large WAV downloads, the owner downloads once) | not required |
| **Freesound** | per-sound: CC0, CC BY, CC BY-NC, Sampling+ | **only CC0 and CC BY**; never CC BY-NC or Sampling+ | CC BY: author + title + link + licence in CREDITS.md |
| **Pixabay sound effects** | Pixabay Content License: free use without required attribution; standalone redistribution not allowed | yes | not required |
| **OpenGameArt** | per item (CC0, OGA-BY, CC BY, CC BY-SA, GPL …) | CC0 / OGA-BY / CC BY only; skip SA and GPL unless the owner approves | as the licence says |
| **ZapSplat** | Standard licence covers games; free tier requires crediting ZapSplat; account needed | only if the owner has an account and downloads himself | per tier |
| **Mixkit** | separate licences for SFX and music; its free **music** may not be used in video games | SFX only, after checking the item's licence | as stated |
| **BBC Sound Effects (RemArc)** | restricted purposes; commercial use needs separate licensing | **no** | — |

Hard rules:
1. A sound without a verifiable licence never enters `assets/`.
2. Keep the original file's licence text/URL and page snapshot reference in the manifest row.
3. The repository must not become a redistributable sound library: only the sounds the game uses go into `assets/audio/sfx/`; raw packs stay in `sfx_inbox/` (git-ignored).
4. Do not upload stock sounds to any AI service.
5. If a site requires login, a captcha or payment, the agent stops and adds the item to `sfx_inbox/OWNER_DOWNLOADS.md` (name, URL, why this one). The owner downloads it.
6. Never download executables, installers or "download manager" files.

### X3.3 The SFX request list (what the game needs)
The agent maintains `assets/data/sfx_catalogue.*` — one entry per *event*, each with 3–12 variations. Below is the starting catalogue (≈ 230 events). The left column is the event family; the right lists events. Search terms in brackets are suggestions for library search.

| Family | Events |
|---|---|
| Room Zero & opening | wardrobe open/close, wardrobe close far, coats rustle, door handle stuck, floorboard steps ×8, wardrobe floor steps ×6, clock tick, digital clock beep, bird pass, blinds tap in wind, kitchen bed loop (fridge hum + distant TV + cutlery), pan lid, plate set, chair scrape (far), seal swell |
| Footsteps (×8 variations each, walk/run/land) | wood, carpet, tile, concrete, asphalt wet, metal grate, metal sheet, glass, gravel, sand, snow, ice, mud, shallow water, deep water wade, grass, leaves dry, moss, mushroom flesh (squish), paper, cardboard, rubber, marble, brass/steampunk deck, coral, salt crust, crystal, bone, ash, pixel (8-bit blip family), void (soft sub thump) |
| Body | jump, land soft/hard, slide, climb ledge, breath light/heavy, clothes rustle, swim stroke, underwater ambience, heartbeat (low) |
| Doors & mechanisms | wooden door open/close/creak, metal door, sliding door, shop bell, automatic glass door, elevator ding, elevator motor, escalator loop, turnstile, gate chain, drawer open/close, cabinet, safe dial, switch click, lever, valve wheel, steam vent, gear train loop, clock mechanism, conveyor loop, hydraulic press |
| Physics impacts (by material × size small/medium/large) | wood, metal hollow, metal solid, glass (and shatter), ceramic (and break), stone, plastic, cardboard, paper, cloth, rubber, bottle roll, can kick, ball bounce, book drop, chair topple, crate break, rope creak, chain rattle |
| Nature beds (loops 30–120 s) | forest day, forest night, rain light/heavy on leaves, rain on roof, rain on metal, thunder ×6, wind soft/strong/gusts, wind in canyon, river, stream, waterfall, ocean shore, lake lap, marsh frogs, insects buzz, cicadas, crickets, birds dawn chorus (non-identifiable species mix), owls, seagulls, cave drips, cave wind, lava bubbling, ice creak, snow wind, sand wind |
| City beds | traffic distant, traffic close, rain city, neon buzz, crowd murmur (non-intelligible), market crowd, subway rumble, train pass, tram bell, sirens distant (sparse), construction distant, air conditioner hum, rooftop wind, alley drip, steam pipes, factory hum, clock tower bells, fountain |
| Interiors | shop ambience (fridge hum, soft music bed handled separately), café (cups, espresso machine), bookstore (pages), arcade bleeps, workshop tools, laundromat machines, pharmacy fridge, clock shop ticking (many clocks), aquarium bubbles, greenhouse misting, library hush, office printer, server room hum |
| Space & sci-fi | station hum, airlock cycle, servo, console beeps, holo hum, force field, hull creak, thruster puff, distant radio static, beacon pulse, ship pass whoosh, teleporter charge |
| Portals & transitions | threshold hum (per type), portal open, portal close, crossing whoosh, reality tear, glass ripple, paper fold, pixel dissolve, ink spread, mirror chime, low-frequency rumble, pressure change "ear pop", reversed swell |
| Anomalies | time stop "freeze" hit, time rewind, gravity flip, stretching/creaking geometry, glitch bursts (digital), echo voices (non-intelligible), whisper texture, music box (detuned), choir pad (abstract), heartbeat world, static bursts, impossible birdsong (pitched), magnetic hum |
| 2D / pixel | jump, land, coin-like pickup (but no coins as currency — use "spark"), bump, spring, door, switch, warp pipe-like whoosh (original), 8-bit footsteps, chiptune hits (keep procedural synth for these) |
| VFX layers | fire small/large loop, torch, candle flicker, sparks, electric arc, explosion distant (soft), smoke whoosh, magic shimmer, crystal ring, energy hum, dust swirl, leaves gust, snow flurry, bubbles |
| UI | atlas page turn, photo shutter, menu move/select/back, notification soft |

### X3.4 Processing chain (`source-sfx` skill)
1. Convert to 48 kHz; mono for point sources, stereo for beds.
2. Trim; remove DC offset; 5 ms fades on one-shots; for loops, find zero-crossing loop points and apply a 0.5–2 s equal-power crossfade so the loop is seamless; verify by playing the loop 3× and checking the seam with an automated click detector (sample-to-sample jump > 0.2 at the seam = fail).
3. Loudness per category (integrated LUFS, short files measured by momentary max): footsteps −24, impacts −20, UI −22, beds −28, portals −18, anomalies −20. True peak ≤ −1 dBTP.
4. Denoise only if the library file has audible hiss (spectral gate at −60 dB), never on beds.
5. Encode Ogg Vorbis q5 for beds and long files; WAV/PCM for short one-shots under 1 s (or Ogg if the engine needs it).
6. Variation metadata: `pitch_jitter` (±3–8%), `gain_jitter` (±1.5 dB), `no_repeat_last_n` (2), `max_instances`, `cooldown`.
7. Register in the manifest; add CC BY credits to `CREDITS.md` automatically from the manifest.
8. Material → sound mapping: every material (X5) has `footstep_family` and `impact_family`; physics impacts select by material pair and impulse (MX-30).

### X3.5 Hybrid audio: stock + procedural
* Use stock recordings for realism (footsteps, impacts, doors, nature, city).
* Use procedural synthesis (Master Part 24) for the impossible: anomaly drones, world music, pixel blips, and to **layer** variety on top of stock beds (random gusts, distant events).
* Each world's ambience = 1–2 stock beds + 0–2 procedural layers + Poisson one-shots (M-88).

### MX-30 Impact sound selection
```text
on contact with impulse J (N·s) between materials a, b:
  if J < J_min(a,b) (≈ 0.05·mass): ignore
  size class from max(mass_a, mass_b): small < 2 kg, medium < 30 kg, large ≥ 30 kg
  event = impact[material_hard(a,b)][size]  (the harder material defines the sound; soft materials attenuate)
  gain_db = clamp(20·log10(J / J_ref), −24, 0) − softness(a,b)·6
  cooldown per body pair 80 ms; per body 40 ms; global max 24 impact voices (LOW 12)
  rolling/sliding: loop event with gain ∝ tangential speed, pitch ∝ angular speed (clamped)
```

### PROMPT X§3 — Stock SFX library and integration

```text
TASK: Build the licensed stock SFX pipeline and fill the catalogue per X3.

1. docs/licences/: save the current licence page of each allowed source you will use
   (Kenney, Sonniss GDC bundles, Freesound CC0/CC BY, Pixabay, OpenGameArt). Summarise each
   in docs/licences/README.md with the date read.
2. assets/data/sfx_catalogue.*: every event of X3.3 with variations, category, loop flag,
   search terms, preferred source, and processing parameters.
3. Sourcing: download from sources that need no login (Kenney packs, CC0/CC BY items that
   allow direct download). Everything that needs an account, a captcha or a large bundle
   download goes into sfx_inbox/OWNER_DOWNLOADS.md with exact names and links (the owner
   downloads; you index what lands in sfx_inbox/).
4. tools/sfx_import: the processing chain X3.4 (resample, trim, loop crossfade + click test,
   loudness, encode, metadata), manifest rows, CREDITS.md generation.
5. Engine: event-based playback (event id → variation pool, jitter, no-repeat, cooldowns,
   voice limits), material-driven footsteps and impacts (MX-30), bed layering (X3.5).
6. Replace every placeholder/synth sound in the demo that has a better stock equivalent,
   keep the synth version as fallback (config audio.prefer_stock = true).

ACCEPTANCE: ≥ 150 events filled with real files; zero manifest rows without licence; all CC BY
items appear in CREDITS.md; loops pass the click test; a 10-minute walk through 5 worlds has no
repeated footstep sample twice in a row and no clipping on the master bus (peak ≤ −1 dBFS).
```

---

## X4 — NANO BANANA ART PIPELINE (OWNER-GENERATED IMAGES → GAME TEXTURES)

### X4.1 Intent [OWNER]
"I will use Nano Banana for design and visual textures." The owner generates images with Google's image model (Nano Banana Pro, model id `gemini-3-pro-image` at the time of writing [SX-05]). The agent's job is to (a) tell him exactly what to generate, (b) turn what he drops into `art_inbox/` into correct, tileable, mip-mapped, PBR-ready game textures, and (c) never let a generated image become a visible seam, a wrong colour space, or an inconsistent style.

Facts to respect:
* Outputs are photographic-quality RGB images, typically 1K/2K/4K; they are **not** tileable by default and carry no PBR maps.
* Every generated image carries an invisible SynthID watermark; this does not affect use as a texture but the manifest must record `source = Nano Banana (Google)`.
* Image models drift between requests; consistency comes from **reference images** (up to 14 inputs for Nano Banana Pro) and fixed prompt templates.

### X4.2 What the owner generates (the request list)
The agent writes `art_inbox/REQUEST.md` grouped by priority. Each entry: ID, purpose, prompt (copy-paste ready), aspect ratio, resolution, reference images to attach, acceptance notes.

| Group | Count (first pass) | Used for |
|---|---|---|
| A. Albedo source tiles for hero materials | 120 | X5 materials (realistic, stylised, painterly families) |
| B. Style reference boards | 24 (one per render style in X6) | anchoring look per style, colour grading LUT extraction |
| C. Paintings & posters | 200 | X13 procedural paintings pool (in-world art), shop posters |
| D. Signage & shop logos (text-free or with fictional names) | 150 | X12 storefronts |
| E. Decals | 120 | dirt, graffiti (fictional words only), cracks, stains, labels |
| F. Skyboxes / backplates | 32 | far backgrounds per biome (equirectangular 2:1) |
| G. Concept sheets (not shipped) | 40 | building archetypes, shop interiors, anomalies — guides for the agent's procedural generators |
| H. Pixel/2D sprite sheets | 60 | 2D worlds (X17): tiles, flora, insects, background parallax layers |

### X4.3 Prompt templates
Owner pastes these; `{…}` are filled by the agent per entry.

**A. Seamless material tile**
```text
Seamless tileable texture, top-down orthographic view, perfectly flat even lighting,
no shadows, no highlights, no perspective, no vignette, no text, no objects on top.
Material: {material description, e.g. "weathered red clay bricks with grey lime mortar,
slightly chipped edges, subtle colour variation brick to brick"}.
Scale: {real-world size covered, e.g. "1.0 x 1.0 metres"}.
Style: {render style tag from X6, e.g. "photographic realism" | "hand-painted stylised" |
"gouache illustration" | "flat vector"}. Square 1:1, 2K.
```
**B. Style board**
```text
A mood board for a video game world rendered in the style "{style name}": {style rules
from X6, 2–3 sentences}. Show 6 panels: a street, an interior, a close-up material,
a plant, a sky, a character silhouette. Consistent palette: {Oklab palette hint}.
No text, no logos.
```
**C. In-world painting**
```text
An original {medium: oil painting | watercolour | ink drawing | poster print | children's
drawing | icon | abstract canvas} of {subject drawn by the agent from X13 subject grammar},
{era/style hint}, framed edge to edge with no frame visible, no signature, no text.
Aspect {ratio}.
```
**D. Shop sign (no real brands)**
```text
A shop sign for a fictional shop called "{invented name}" selling {goods}, style {style},
material {painted wood | neon tubes | brass letters | enamel | LED matrix}, front view,
isolated on a plain {black|white} background, no other text.
```
**E. Decal (alpha-friendly)**
```text
{decal subject, e.g. "a dried coffee ring stain" | "spray-painted abstract symbol, invented,
no letters"}, isolated on pure white background, top-down, flat light, high contrast edges.
```
**F. Skybox backplate**
```text
Equirectangular 360-degree panorama, 2:1, of {sky description}, horizon exactly at the
vertical centre, no ground objects above the horizon line, seamless left-right edges.
```
**H. Pixel tiles**
```text
Pixel art tileset, {16|32} pixel grid, {palette size} colour palette, {biome}, includes
ground tile, edge tiles, corner tiles, 3 flower variations, 2 grass tufts, 1 rock, on a
magenta #FF00FF background, crisp pixels, no anti-aliasing.
```

Rules the agent writes into every request: **no real brand names, logos or trademarks; no real people; no text except invented names the agent supplies**; keep a list of invented names in `assets/data/invented_names.*` so nothing collides with real companies (the agent does a quick web search for each candidate shop name and drops names that belong to a real business).

### X4.4 Making images tileable and usable
For each A-group image:
1. **Delight/flatten**: subtract a large-radius Gaussian (σ = 1/8 of width) luminance trend from the image in linear space, then restore mean — removes baked lighting gradients.
2. **Seam fix**: offset by half (wrap) and blend the cross seam with a feathered mask; if seams persist, use **histogram-preserving blending** (Heitz & Neyret 2018 [SX-06]) by building a tile from 3 randomly-offset patches with Gaussianised histograms (MX-01 below).
3. **Anti-repetition at runtime**: stochastic texturing or tile rotation per cell (MX-02), plus macro variation (low-frequency noise modulating hue/roughness).
4. **Derive maps** (procedural, since generated images give only colour):
   * Height: luminance → high-pass → normalise (per-material sign and contrast in the material file).
   * Normal: Sobel on height (strength per material).
   * Roughness: base value + k·(1 − local contrast) + material noise.
   * AO: from height via a small horizon-based cavity pass.
   * Metallic: from material class (0 or 1, masks for mixed materials).
5. **Colour space**: albedo stored sRGB; normal/roughness/AO/height linear. Albedo clamped to physically plausible range: sRGB luminance 30–240 (charcoal ≈ 0.04, fresh snow ≈ 0.85 linear) for the realistic style.
6. **Compression**: BC7 (albedo), BC5 (normal), BC4 (single channels) on desktop; mips generated with a Kaiser filter; normal mips renormalised.
7. **Texel density**: 512 px per metre for hero surfaces, 256 for general, 128 for distant/background (MX-03).

### MX-01 Histogram-preserving blend (sketch)
```text
G(x) = Φ⁻¹(F(x))  (transform each channel to Gaussian via its CDF F)
blend 3 patches with barycentric weights w_i of a triangle grid:
  g = Σ w_i (G_i − μ) / sqrt(Σ w_i²) + μ        (variance-preserving)
output = F⁻¹(Φ(g))  (back to the original histogram via a lookup table)
```
### MX-02 Per-cell rotation tiling
```text
cell = floor(uv); r = hash(cell, seed) ; θ = (r & 3)·90° (only for isotropic materials)
uv' = rotate(fract(uv) − 0.5, θ) + 0.5; blend 4 neighbouring cells with smoothstep weights
over a 0.1 border to hide edges.
```
### MX-03 Texel density
`density = texture_px / (uv_span_in_metres)`; the asset checker flags any mesh whose density on screen deviates > 2× from the target for its tier.

### X4.5 Paintings, posters and signs as textures
Paintings (C) go into an atlas array `paintings[N]` with metadata (orientation, dominant palette in Oklab, subject tags, "mood"). X13 picks by world palette distance and subject relevance; the frame is procedural geometry. Signs (D) are cut out (background removed by luminance/chroma key), then become emissive (neon) or albedo (painted) decals.

### X4.6 Import pipeline (`import-art` skill)
```text
art_inbox/<group>/<id>.(png|jpg|webp)
  → validate (dimensions ≥ requested, RGB, no alpha unless decal)
  → group-specific processing (X4.4 for A, cut-out for D/E, horizon check for F,
    palette quantise + magenta key for H)
  → write assets/textures/<group>/<id>/{albedo,normal,orm,height}.* (+ ktx2/dds)
  → write assets/data/materials/<id>.* stub if group A (see X5.2)
  → manifest row (source = Nano Banana (Google), author = owner, licence = owner-generated,
    notes = prompt text hash + reference ids)
  → contact sheet docs/art_review/<group>_<date>.png for the owner to approve
```
Optional API path: `tools/image_generate.*` reads `art_inbox/REQUEST.md` entries and calls the Gemini image API with the key from `.env`; runs only after the owner's yes and with the owner's spending cap configured.

### PROMPT X§4 — Art pipeline
```text
TASK: Build the owner-art pipeline per X4.
1. art_inbox/REQUEST.md with groups A–H; first pass counts from X4.2; every prompt filled from
   X4.3 templates and the material/style data; invented names checked against real businesses.
2. tools/art_import per X4.4–X4.6 (delight, seam fix + MX-01/MX-02, map derivation, colour
   space, compression, texel density checks MX-03, contact sheets).
3. Runtime: stochastic/rotated tiling option per material; macro variation.
4. Until images arrive, every material uses its procedural generator (X5) — never a pink
   missing texture. When an owner image arrives, the material can blend procedural detail on
   top (material flag `detail_from_procedural`).
ACCEPTANCE: 10 sample images (owner-provided or test images) import with no visible seams at
4×4 tiling in the test scene; colour space and compression verified by a unit test that
samples known pixels; contact sheets produced.
```

---

## X5 — THE MATERIAL & TEXTURE LIBRARY (EVERY TEXTURE SHAPED BY ITS RENDER STYLE)

### X5.1 Intent [OWNER]
"Write a broad material/texture prompt; let every texture be shaped by its own render style." So a material is **not one texture**: it is a *material concept* (e.g. "brick") with a definition per render style (realistic brick, painterly brick, pixel brick, ink brick, toon brick, blueprint brick …). When a world or zone uses style S, every material resolves to its S-variant. Unique materials per shop/building come from **seeded parameter variation** of these definitions (X5.5).

### X5.2 Material schema (data file per material concept)
```ron
// assets/data/materials/brick_clay.ron  (JSON/TOML equivalent if the demo uses another format)
Material(
  id: "brick_clay",
  class: Masonry,                      // drives physics, footsteps, impact sounds
  physics: (density: 1900, friction: 0.7, restitution: 0.1),
  audio: (footstep: "concrete", impact: "stone"),
  scale_m: 1.0,                        // world size of one tile
  params: {                            // ranges the seed picks from (MX-04)
    "hue_shift": (-0.04, 0.04), "brick_w": (0.19, 0.24), "brick_h": (0.055, 0.075),
    "mortar_w": (0.008, 0.015), "wear": (0.0, 0.8), "moss": (0.0, 0.5), "soot": (0.0, 0.4),
    "bond": ["stretcher","flemish","english","herringbone","stack"],
  },
  styles: {
    "realistic":   (source: Hybrid(albedo:"A_brick_clay_01", procedural_detail:true),
                    roughness:(0.75,0.95), normal_strength:1.0, height:0.012, pom:true),
    "painterly":   (source: Procedural("brick", strokes:true), palette:"warm_earth",
                    brush_scale:0.6, edge_wobble:0.3, normal_strength:0.4),
    "toon":        (source: Procedural("brick"), bands:3, outline:true, normal_strength:0.2),
    "pixel":       (source: PixelTile("brick", px_per_m:16), palette:"pico_like_24"),
    "ink":         (source: Procedural("brick_hatch"), hatch_density:(4,9), paper:"cream"),
    "lowpoly":     (source: VertexColour, facet:true),
    "blueprint":   (source: Lines("brick", line_px:1.5), colour:"cyan_on_navy"),
    "voxel":       (source: VoxelPalette("brick"), voxel_m:0.125),
    "noir":        (inherit:"realistic", grade:"noir"),
    "dream":       (inherit:"painterly", grade:"pastel_bloom"),
  },
  lod: (far_flat_colour_after_m: 120),
)
```
Rules: every material concept MUST define the 6 core styles (`realistic`, `painterly`, `toon`, `pixel`, `ink`, `lowpoly`); other styles may `inherit` with a grade. A material without a style variant falls back by the style's `fallback` chain in X6.2 — never to a missing texture.

### X5.3 Per-render-style rules for textures

| Style | Albedo | Normals/height | Roughness/spec | Filtering | Lighting model hook |
|---|---|---|---|---|---|
| realistic | photo/owner image + procedural detail; physically plausible albedo | full, POM on hero walls/floors | PBR GGX | anisotropic 16×, trilinear | full PBR (Master Part 9) |
| painterly | procedural with brush-stroke noise (oriented by surface curvature), limited palette per world | 30–50% | broad, low spec | trilinear, slight blur | wrapped diffuse, Kuwahara-like post on MEDIUM+ |
| toon | flat fills, 2–4 colour bands, shadow colour from palette not black | weak; used only for outline detection | spec as a hard highlight | point/bilinear | quantised N·L (MX-05) + outlines |
| pixel | low-res texel grid (8–32 px/m) from palette ≤ 32 colours | none | none | **point**, no mips beyond 2 levels | flat or 2-band; ordered dithering for gradients |
| ink | paper texture + cross-hatching driven by light (tonal art maps) | used for hatching direction | none | bilinear | luminance → hatch density (MX-06) |
| lowpoly | per-face vertex colour, no texture | flat face normals | constant | n/a | flat Lambert + soft ambient |
| watercolour | pigment granulation + edge darkening + paper | weak | none | bilinear | wet-edge post, colour bleeding |
| voxel | palette lookup per voxel | cube normals | constant | point | AO per voxel corner |
| blueprint / wireframe | lines on dark field | none | none | none | unlit |
| noir | realistic, then grade | full | full | full | high-contrast grade, rare colour accents |
| dream / pastel | painterly + bloom | weak | soft | bilinear | high ambient, bloom, low contrast |
| ps1-era retro | low-res, affine-warped textures (optional), vertex snapping | none | none | point | vertex lighting |
| stained-glass | segmented cells with lead lines | none | none | bilinear | transmission/emissive |
| claymation | soft noise, fingerprints, rounded | medium | high roughness | trilinear | subsurface approx (wrap) |
| holographic | iridescent fresnel bands | none | n/a | n/a | additive, scanlines |

### MX-05 Toon banding
`b = floor(saturate(N·L·0.5+0.5)·bands)/(bands−1)`; colour = mix(shadow_palette, lit_palette, b); outline from depth/normal discontinuities (Sobel on depth & normals, thickness 1–2 px scaled by resolution).
### MX-06 Tonal art maps for ink [SX-14]
Pre-generate 6 hatch textures with increasing stroke counts (nested: every stroke in level k exists in k+1); choose two levels by luminance L and blend: `level = (1−L)·5`.

### MX-04 Seeded material variants
For a placement with key K (building id, shop id, room id): `rng = child(world_seed, "materials", K, material_id)`; each param p draws from its range with `p = lerp(min,max, rng.f32())` (or choice for lists). Store `(material_id, variant_hash)`; equal hash ⇒ shared GPU material instance (bounded unique count, MX-07).
### MX-07 Variant budget
Unique material instances per chunk ≤ 48 (HIGH), 24 (LOW). Beyond that, variants are expressed per-instance via a small parameter buffer (hue shift, wear, dirt mask offset) instead of new textures.

### X5.4 The catalogue (material concepts, first release target: 160)
Each line: id — description — classes of use. All get the 6 core styles.

**Masonry & stone (18):** brick_clay — red/brown clay brick, bonds; brick_glazed — glazed coloured brick; brick_painted — painted, peeling; stone_ashlar — cut limestone blocks; stone_rubble — irregular field stone; granite_polished; marble_veined (white/green/black variants); travertine; sandstone_layered; slate_tiles; cobblestone; basalt_columns; terrazzo; concrete_cast (formwork marks); concrete_brutalist (board-marked); concrete_cracked; cinder_block; plaster_stucco.

**Wood (16):** oak_planks; pine_boards; parquet_herringbone; walnut_veneer; teak_deck; plywood; osb_board; bamboo; driftwood; charred_shou_sugi_ban; painted_wood_chipped; rattan_weave; wicker; cork; burl_wood; lacquered_red_wood.

**Metal (16):** steel_brushed; steel_rusted; corrugated_iron; galvanised_sheet; cast_iron_ornate; copper_new; copper_verdigris; brass_polished; brass_tarnished; bronze_patina; chrome; aluminium_anodised (colours); titanium_heat_tint; gold_leaf; diamond_plate; perforated_metal.

**Glass & transparent (8):** glass_clear; glass_frosted; glass_stained; glass_wired; glass_dirty; acrylic_tinted; glass_block; crystal_cut.

**Ceramics & tiles (10):** subway_tile; hex_tile; zellige_tile; iznik_tile (original patterns inspired by Ottoman ceramic motifs, no copies); terracotta_tile; porcelain_white; mosaic_glass; checker_tile; encaustic_cement_tile; roof_tile_clay.

**Fabrics & soft (14):** wool_knit; velvet; denim; linen; leather_aged; leather_quilted; carpet_persian_style (procedural motifs); carpet_office; felt; silk; canvas_tarp; burlap; fur_faux; upholstery_pattern.

**Paper & print (8):** paper_cream; cardboard_corrugated; newsprint (invented text glyphs); wallpaper_floral; wallpaper_damask; wallpaper_geometric; book_cloth; parchment.

**Synthetic (12):** plastic_glossy; plastic_matte; rubber; vinyl_floor; linoleum_pattern; foam; carbon_fibre; epoxy_floor; formica_retro; neon_tube_glass; LED_panel; holographic_film.

**Natural ground (20):** grass_short; grass_long; moss; leaf_litter; forest_floor; mud_wet; mud_cracked_dry; sand_dune; sand_wet; beach_pebbles; gravel; snow_fresh; snow_packed; ice_clear; ice_blue; lava_rock; lava_molten (emissive); salt_flat; ash_volcanic; tundra_lichen.

**Organic & surreal (16):** bark_oak; bark_birch; bark_giant_redwood; mushroom_cap; mushroom_gills; coral; shell_nacre; bone; flesh_wall (non-gory, abstract, for anomaly worlds only); honeycomb_wax; amber; crystal_geode; slime_glossy; chitin_iridescent; petal_giant; spore_dust.

**Industrial & sci-fi (12):** asphalt; asphalt_wet; road_markings; tarmac_patched; grating; cable_bundle; circuit_board; server_panel; hull_plating; panel_lines_sci_fi; hazard_stripes; solar_panel.

**Steampunk & antique (6):** riveted_boiler_plate; brass_gearwork; oiled_leather_strap; enamel_sign_surface; mahogany_panelling; patinated_copper_pipe.

**Abstract / anomaly-only (4):** void_black (absorbs light, slight starfield parallax); mirror_infinite (recursive reflection, limited depth); static_noise (animated); impossible_checker (non-Euclidean UV, scales with distance).

### X5.5 Uniqueness per building/shop
* Every building picks a **material set** (facade primary, facade secondary, trim, roof, window frame, door, ground) from its archetype's allowed classes (X11.3), then MX-04 variants.
* Every shop picks an **interior material set** (floor, walls, ceiling, counter, shelving, accent) from its shop type (X12.2) + a "quirk" material (1 in 3 shops) from the full catalogue that fits the palette.
* A building's style override zone (X6.4) re-resolves all its materials to the new style automatically.

### X5.6 Checklist for adding a material (`add-material` skill)
1. Data file with all 6 core styles; param ranges; physics; audio families.
2. Procedural generator for each core style (shared generator code where possible).
3. Optional owner image request appended to `art_inbox/REQUEST.md`.
4. Material ball scene renders: 6 styles × 3 lighting setups → `docs/materials/<id>.png`.
5. Tests: albedo range (realistic), tiling seam test, mip/compression test, variant count stability for 3 seeds.
6. Manifest rows for every external input.

### PROMPT X§5 — Material library
```text
TASK: Implement the material system and the 160-concept catalogue per X5.
1. Schema X5.2 (adapt format to the demo's data format), loader, hot reload.
2. Style resolution (X5.3, with fallback chain from X6.2), seeded variants (MX-04),
   variant budget (MX-07), per-instance parameter buffer.
3. Procedural generators: write a library of shared functions (brick/tile/plank/stone/noise/
   stroke/hatch/pixel/vertex-colour) so 160 concepts × 6 styles do not mean 960 bespoke
   generators. Group generators by family.
4. Material ball gallery scene + docs/materials contact sheets.
5. Physics and audio mapping from material class.
ACCEPTANCE: all 160 concepts load and render in all 6 core styles in the gallery with no
fallback warnings; frame time of the gallery at 1080p ≤ 8 ms on the reference GPU;
two different seeds give visibly different variants (automated perceptual difference
ΔE_ok > 0.03 average for ≥ 80% of concepts).
```

---

## X6 — RENDER STYLES AND STYLE SWITCHING INSIDE WORLDS

### X6.1 Intent [OWNER]
"No single colour or render style" (Master) and now: "**render styles should change in between**." Styles change not only per world but **inside** a world: a street that becomes a watercolour, a shop rendered as pixel art, a room in ink. These style shifts are deliberate, beautiful, and readable — not random flicker.

### X6.2 Style registry
Each style = shader permutation set + post-process chain + grade LUT + texture resolution policy + geometry policy (outline, flat normals, vertex snapping) + fallback chain.

| Style id | Fallback chain | Post chain (in order) |
|---|---|---|
| realistic | — | TAA, DOF, bloom, exposure, tonemap (AgX/ACES-fit), grade |
| painterly | realistic | Kuwahara(anisotropic, r=4–8), paper overlay, grade |
| toon | painterly → realistic | outline, band posterise, grade |
| pixel | toon → realistic | downsample to N px (240/320/480 lines), palette quantise (Oklab nearest), ordered dither (Bayer 4×4), integer upscale |
| ink | toon → realistic | hatching (MX-06), edge ink lines, paper, sepia/mono grade |
| lowpoly | toon | flat shading, fog bands |
| watercolour | painterly | edge darkening, pigment granulation, paper, bleed |
| voxel | lowpoly | — |
| blueprint | ink | edge lines only, grid overlay |
| noir | realistic | high-contrast grade, film grain, vignette |
| dream | painterly | bloom heavy, chromatic soft, pastel grade |
| ps1 | lowpoly | vertex snap (MX-08), affine UV, 320×240 upscale, dither |
| stained_glass | toon | Voronoi segmentation of screen (cells ~24 px), lead lines |
| claymation | realistic | lower frame rate for animated objects only (12 fps stepping), soft DOF |
| holographic | blueprint | scanlines, additive, flicker |
| thermal | realistic | luminance→heat palette (for anomaly zones) |
| negative | any | invert in Oklab L, keep hue |
| ascii | pixel | glyph mapping by luminance (8×12 px cells) |
| sketch_paper | ink | pencil strokes, eraser smudges |
| oil_impasto | painterly | strong normal from strokes, specular on paint ridges |
| sumi_e | ink | ink wash, large white space, single red accent |
| risograph | toon | 2–3 spot colours, misregistration offset, grain |
| synthwave | toon | grid floor, magenta/cyan grade, sun gradient |
| ultrarealistic_macro | realistic | strong DOF, high detail; used in giant-flora worlds |

### X6.3 Where styles come from
* **World style** (Master genome): primary style + 0–3 secondary styles with weights.
* **Zones**: Voronoi cells over the world (cell size 60–400 m by world type) with seeded style assignment from the world's secondary styles; a "frontier" between zones is a transition band (X6.5).
* **Objects/rooms**: a building, shop interior or single object can carry `style_override` (X11, X12) — e.g. "the toy shop is always toon", "the old library interior is ink".
* **Anomaly-driven**: anomalies (X15) can push a temporary style bubble (radius r, duration t).
* **Cross-world leak**: a leaked object from another world keeps **its home style** (X15.6) — a pixel-art tree standing in a realistic city.

### X6.4 Implementation: style IDs in the G-buffer / per-pixel
Render each pixel's style id into a small 8-bit buffer (`style_id` + `blend` 0–255). Materials output both a base result and enough info for each style's post pass. Post passes run as **one uber post shader** that branches by style id per tile (16×16 tile classification: list the style ids present in each tile; run only needed passes per tile — MX-09). For pixel/ps1 styles inside a non-pixel frame, render the affected objects into a low-res offscreen target and composite with depth test (cheaper than downsampling the whole frame).

### MX-08 Vertex snapping (ps1)
`clip.xy = round(clip.xy / clip.w · res/2) / (res/2) · clip.w` with res = (320,240).
### MX-09 Tile classification
Per 16×16 tile, compute a bitmask of style ids (atomic OR in compute); dispatch indirect per style with the tile list; cost scales with area per style, not with style count.

### X6.5 Transitions between styles (the "in-between" changes)
Transition types (seeded per frontier, data-driven):
1. **Dissolve by noise**: blend factor from 3D world-space noise around the frontier; animated slowly.
2. **Paint wipe**: brush-stroke mask sweeping along the frontier.
3. **Pixel crumble**: blocks of increasing size from the pixel side.
4. **Ink bleed**: ink spreads into realistic side from cracks.
5. **Paper tear**: a jagged torn edge with a shadow; behind it the other style.
6. **Scanline**: horizontal lines reveal the new style, top to bottom, as the player crosses.
7. **Depth slice**: style A near, style B beyond a depth threshold that follows the player (strange, beautiful at dusk).
8. **Object-by-object**: each object flips individually with a tiny pop VFX (X14) when the player looks away (gaze-based: only flip objects outside the view cone, MX-15) — the "did that just change?" effect.

Rules: no transition may flash full-screen high-contrast more than 3 times per second (photosensitivity guideline; see X15.7). Style changes are **spatial** by default; time-based global changes happen only at portal crossings or rare anomalies.

### MX-15 Gaze-based change
An object may change when `dot(view_dir, normalize(obj − cam)) < cos(fov/2 + 10°)` for ≥ 0.4 s, or it is occluded (Hi-Z test). Changes queue and apply only under that condition.

### PROMPT X§6 — Style system and in-world switching
```text
TASK: Implement X6: style registry with ≥ 20 styles from X6.2 (all 6 core styles first),
per-pixel style id, tile classification (MX-09), offscreen low-res compositing for pixel/ps1,
zone assignment (Voronoi), object/room overrides, the 8 transition types (X6.5), gaze-based
changes (MX-15), and a debug view coloring style ids.
ACCEPTANCE: a test world with 6 zones in 6 styles at 1080p runs ≤ 16.6 ms on the reference GPU
(HIGH); walking across each frontier shows its transition; no tile runs post passes for
styles it does not contain (counter check in debug overlay).
```

---

## X7 — LIGHTING AND ENVIRONMENT REALISM

### X7.1 Intent [OWNER]
"Realism of the environment, lighting." Even in stylised worlds, light must feel physically right in direction, softness, colour temperature and bounce. Realistic worlds must reach a "photographic" bar at dusk, night (neon), overcast and interior lamplight.

### X7.2 Lighting stack (upgrade of Master Part 9 — implement what the demo lacks)
| Feature | Requirement | Fallback |
|---|---|---|
| Physical units | lux/candela/EV100; sun 100 000 lx noon, overcast 10 000, interior 300–500, street 10–30, moonlight 0.1–0.3 | — |
| Exposure | auto exposure from log-luminance histogram (ignore 5% darkest/brightest), adaptation speed 1.5/3 EV per s up/down | fixed EV per world |
| Sky | physical sky (Hillaire 2020-style LUTs [SX-10]) with time of day; style worlds use painted gradient skies | gradient |
| Sun shadows | cascaded shadow maps (4 cascades HIGH), PCSS soft shadows for sun angle size 0.53° | PCF 3×3 |
| Local lights | clustered/Forward+ with ≥ 2048 lights in view (neon cities), shadowed ≤ 16 spot/point via atlas | unshadowed |
| Area lights | LTC (linearly transformed cosines [SX-11]) for neon tubes, windows, TV screens | point approx |
| Indirect | per-world irradiance volume (L1 SH probes, 2–4 m grid near player, cascades outward) baked at chunk generation on GPU (MX-16) | constant ambient + AO |
| Reflections | screen-space reflections + per-room box-projected cube probes (interiors) + sky fallback | probes only |
| AO | GTAO [SX-12] half-res + temporal | SSAO |
| Volumetrics | froxel fog (160×90×64) with light scattering, god rays through windows/trees, local fog volumes (caves, alleys) | height fog |
| Emissive | emissive materials contribute to probes; neon signs flicker per data | — |
| Contact shadows | short screen-space ray (16 steps) for small props | — |
| Transmission | leaves, paper, lampshades (thin translucency) | wrap diffuse |
| Water | planar/SSR reflection, refraction, caustics projection in shallow water | — |
| Night | Purkinje shift (blue-shifted desaturation at low luminance) in realistic worlds | — |

### MX-16 GPU probe baking per chunk
```text
for each probe p in chunk (grid g, skip probes inside geometry via SDF/voxel test):
  shoot N=64 rays (HIGH: 128) in a spherical Fibonacci pattern, rotated per frame (temporal)
  trace against the chunk's coarse SDF or voxelised mip (no full ray tracing required)
  radiance = sky(dir) if miss; else albedo·direct_light(hit) + emissive(hit) (1 bounce)
  project to L1 SH; exponential moving average α=0.1 over frames until stable
budget: ≤ 1.0 ms/frame GPU for probe updates; probes near player first.
```

### X7.3 Lighting presets ("light recipes") per world type
At least 40 recipes, each = sun/moon angle and colour temperature, sky, fog density and colour, exposure bias, local light palette, shadow softness, grade. Examples:
1. **Golden hour suburb** — sun 6° elevation, 3200 K, long shadows, warm fog 0.002, windows 2700 K.
2. **Overcast Istanbul-like hillside** — no direct sun, sky 6500 K, soft AO-dominant, wet asphalt reflections.
3. **Neon rain city** — night, 10–20 cd/m² signage in magenta/cyan/amber, rain puddles SSR, volumetric haze 0.02.
4. **Cyber noon smog** — sun through brown haze, low contrast, high fog scattering.
5. **Post-apocalyptic dust** — orange sun disc, strong forward scattering, dust particles.
6. **Steampunk gaslight** — 1900 K gas lamps, warm brass reflections, smoke volumes.
7. **Giant-flora pixel day** — saturated, high ambient, strong rim light, cel shadows.
8. **Isekai forest dawn** — mist, god rays through canopy, 4500 K → 5500 K gradient.
9. **Bioluminescent night forest** — near-dark ambient (0.02 lx), cyan/green emissive fungi, insects as moving lights.
10. **Infinite skyscraper void** — light from below, upside-down sky, endless window grid lights.
11. **Underwater** — wavelength-dependent attenuation (red lost first), caustics, shafts.
12. **Space station** — hard single light, black shadows, coloured status LEDs.
13. **Nebula space** — emission nebula backdrop, starlight only, bloom on stars.
14. **Desert noon** — 100k lx, harsh, heat shimmer (screen distortion near ground).
15. **Snowfield blue hour** — 8000 K sky fill, warm windows contrast.
16. **Cathedral light** — stained glass coloured shafts moving with time.
17. **Shopping mall interior** — 4000 K fluorescent troffers, glossy floors.
18. **Old library** — dust in shafts, warm lamps, deep shadows.
19. **Liminal hotel corridor** — 3500 K, slightly too even, buzzing.
20. **Underground cave with sunhole** — single shaft, huge dynamic range.
…(the agent adds 20 more, one per Master world family lacking a recipe).

### X7.4 Environment realism details (realistic worlds)
* **Wetness system**: rain sets a wetness value per surface (darken albedo by 20–40% for porous, roughness → 0.1–0.2, puddles via height map threshold), dries over time.
* **Dirt & weathering**: world-space masks for grime in cavities (AO-driven), streaks below windows (vertical noise), moss on north faces (normal·north), soot near chimneys.
* **Vegetation interaction**: grass bends from player/objects (displacement texture), wind field (Master) drives everything coherently.
* **Atmospheric perspective**: distant objects shift towards sky colour; style worlds use stylised fog bands.
* **Micro-detail**: decals (X4 E group), clutter (X9) and edge wear on all hero props.
* **Imperfection**: nothing perfectly aligned — buildings ±0.3° lean (seeded), window blinds at different heights, lights with slightly different temperatures (±150 K).

### PROMPT X§7 — Lighting and realism
```text
TASK: Upgrade the lighting stack to X7.2 (implement missing features, keep existing ones),
add GPU probe baking (MX-16), 40 light recipes (X7.3) as data, and the realism systems of
X7.4. Provide a "photo mode" debug view (free camera, time-of-day slider, recipe picker).
ACCEPTANCE: the 20 listed recipes render recognisably in the test worlds; HIGH preset meets
the frame budgets of X19; screenshots of each recipe saved to docs/lighting/ for the owner.
```

---

## X8 — HIGH-POLY GEOMETRY AND KITS

### X8.1 Intent [OWNER]
"High-poly materials", "different high-poly buildings, define all of them." The owner wants geometry that looks rich up close: moulded cornices, carved doors, ornate railings, real window depth, bevelled edges — not flat boxes with textures.

### X8.2 How to get high-poly detail procedurally without art teams
1. **Modular kits generated in code**: every kit piece (window, door, cornice, column, balcony, railing, roof edge, chimney, sign frame, shelf, counter) is a parametric mesh generator with bevels, insets and profile sweeps (MX-17), producing 2–40k triangles per hero piece.
2. **Profile sweeps** for mouldings: a 2D profile (cornice, skirting board, picture rail, door casing) swept along a path with mitred corners.
3. **Lathe/revolve** for balusters, columns, lamps, vases, bottles, table legs.
4. **Subdivision** (Catmull–Clark, 1–2 levels) on low-control cages for organic furniture (sofas, chairs, mushrooms, tree roots).
5. **Displacement baking**: generate high-res height from material (X5) → bake into actual geometry for hero surfaces near the player (tessellate 1 m wall into 64×64 quads within 8 m; MX-18).
6. **Instanced detail meshes**: bolts, rivets, bricks protruding, roof tiles as real geometry on HIGH within 20 m.
7. **Mesh shaders / meshlets** where available (wgpu does not expose mesh shaders on all backends at the time of writing: use compute-driven meshlet culling + indirect draws) [SUGGESTION].
8. **Automatic LOD** for every generated mesh: QEM simplification (Master M-xx) to 4 levels + impostor (octahedral) for far.

### MX-17 Profile sweep with mitre
```text
for each path vertex P_i with incoming dir a and outgoing dir b:
  bisector n = normalize(a + b); mitre scale s = 1 / max(dot(perp(a), perp(n)), 0.3)
  place profile points q_k in the plane ⟂ n, scaled by s along the bisector normal
stitch rings i and i+1 into quads; cap ends; generate UVs: u = arc length / tile_m, v = profile length
```
### MX-18 Distance-based tessellation density
`subdiv = clamp(floor(log2(k / max(d, 0.5))), 0, 6)` with k tuned so that projected edge ≈ 8 px; stitch cracks with transition strips.

### X8.3 Polygon budgets (per frame, on-screen after culling; reference GPU, HIGH)
| Category | Budget |
|---|---|
| Total visible triangles | 12–25 M (meshlets) / 6–10 M without meshlets |
| Hero building within 30 m | ≤ 2 M |
| Shop interior full room | ≤ 1.5 M |
| One hero prop | 5–80 k |
| Clutter instance | 50–3 k |
| Vegetation (per tree close) | 30–150 k with LOD |
LOW preset: divide by 4–6; impostors from 60 m.

### X8.4 Kit catalogue (parametric generators to implement)
Windows (24 types: sash, casement, bay, oriel, arched, round, lancet, rose, shopfront, curtain-wall unit, ribbon, porthole, louvred, dormer, skylight, shuttered, barred, stained, broken, boarded, cyber slit, steampunk riveted, pixel-cube, organic pore); doors (20: panel, glazed, double, revolving, rolling shutter, sliding glass, barn, vault, hatch, shoji, beaded curtain, round hobbit-like, arched carved, bronze studded, airlock, garage, turnstile gate, wardrobe (reuse Room Zero design), trap door, invisible frame for anomalies); cornices & mouldings (18 profiles); columns (12: doric/ionic/corinthian-inspired, square, cast iron, concrete pilotis, twisted, organic trunk, pipe cluster, neon tube, crystal); balconies (10); railings (14 patterns, cast iron ornate via 2D curve rasterisation → mesh); roofs (16: gable, hip, mansard, flat with parapet, sawtooth, dome, onion dome, pagoda, barrel vault, green roof, solar, antenna farm, water tank roof, glass pyramid, thatched, chaotic shanty); chimneys & vents (10); signage frames (12); stairs (12: straight, L, U, spiral, fire escape, escalator, ladder, ramp, grand imperial, floating, Penrose-like (anomaly), rope); street furniture (24: benches, lamps ×6 eras, bins, hydrants, bollards, kiosks, bus shelters, phone booths (invented design), mailboxes (invented), planters, fountains, statues (procedural abstract), signposts, traffic lights, cable poles, bike racks, vending machines (invented brands), newspaper stands, clocks).

### PROMPT X§8 — High-poly kits
```text
TASK: Implement the parametric kit generators of X8.4 with the techniques of X8.2 (profile
sweeps MX-17, lathe, subdivision, near-player tessellation MX-18, instanced micro-detail,
auto LOD + impostors) and the budgets of X8.3. Gallery scene for all kit pieces
(docs/kits/ contact sheets). Every piece takes a seed and the material set (X5.5).
ACCEPTANCE: gallery shows ≥ 200 distinct kit pieces; no LOD popping visible at walking speed
(LOD crossfade with dithering over 0.5 s); budgets met in the city benchmark (X19).
```

---

## X9 — MASSIVE OBJECT DENSITY ("AN ENORMOUS NUMBER OF OBJECTS")

### X9.1 Intent [OWNER]
"An enormous number of objects." Rooms full of things, streets full of things, forests full of life. The challenge is to place hundreds of thousands of objects **coherently** (they make sense where they are) and **fast**.

### X9.2 Rendering strategy
* GPU-driven rendering: per-chunk instance buffers; compute culling (frustum + Hi-Z occlusion + distance + small-on-screen cull < 1.5 px); indirect multi-draw by mesh/material bucket.
* Instancing everything that repeats; per-instance data: transform (3×4), material variant params (MX-07), colour tint, wear, animation phase.
* Impostors for far clutter; dithered LOD fades.
* Target counts (HIGH, visible after culling): city street 150k–400k instances (incl. small clutter), interior room 2k–15k, forest 300k–1M (grass is a separate system: 2–10M blades via compute, not instances).
* Physics: only objects within 15 m have active rigid bodies (sleeping by default); farther ones are static colliders or none (X18.3).

### X9.3 Placement: "density with sense"
Three placement tiers:
1. **Structural** (buildings, roads, trees, rooms) — Master generators.
2. **Functional** (furniture, shelves, counters, street furniture) — rule-based on surfaces with clearances (X13).
3. **Clutter** (small items) — **surface scattering with semantic tables**: each surface type (desk, shelf, floor near wall, kitchen counter, shop shelf, pavement edge, windowsill, forest floor) has a clutter table of (item, weight, count range, spacing, orientation rule, stacking allowed).

Example clutter table — `desk_home`:
| item | weight | count | rule |
|---|---|---|---|
| pencil | 3 | 0–4 | random yaw, on top |
| notebook | 2 | 0–3 | stack ≤ 4, align ±8° |
| mug | 2 | 0–2 | near edge 5–15 cm |
| lamp | 1 | 0–1 | back corner |
| plant_small | 1 | 0–1 | corner |
| papers | 3 | 0–10 | overlapping, ±25° |
| headphones | 0.5 | 0–1 | — |
| crumbs/coins/paperclips | 4 | 0–20 | tiny, contact with surface |

The agent authors ≥ 60 such tables (home: desk, bed, kitchen counter, fridge top, bathroom shelf, kid's floor, bookshelf, garage; shop: each shop type's shelves; office: desk, meeting table; street: pavement, gutter, café terrace, market stall, alley; nature: forest floor, beach, riverbank, cave floor; sci-fi: lab bench, server aisle; steampunk: workshop bench; pixel world: ground tiles…).

### MX-10 Clutter density and spacing
Poisson-disk sampling on each surface with radius r_item; count drawn from range scaled by `messiness` (world genome 0–1) and `wealth` (district) — `n = round(lerp(min, max, messiness^0.7))`; reject placements whose bounding box overlaps a clearance volume (doorways, walkways ≥ 0.9 m, chair pull-out zones).

### X9.4 Prop catalogue (generators, first target 1,200 distinct props)
Props are parametric too: a "bottle" generator yields wine/medicine/soda/perfume/potion variants by lathe profile + label decal + liquid fill. Families and target counts:
* Kitchen & food (120): pots, pans, plates, cups, cutlery, jars, fruit (procedural shapes), bread, cans (invented labels), bottles, spices, kettles, toasters.
* Home (180): books (spines with invented titles, covers from X4), lamps, clocks, frames, cushions, blankets, toys, shoes, clothes on hangers, laundry, plants, vases, remote controls, cables, boxes, suitcases.
* Office/tech (100): monitors, keyboards, mice, printers, phones (invented), cables, servers, routers, whiteboards, sticky notes.
* Shop goods (300): by shop type (X12) — instruments, watches, fabrics, toys, flowers, fish tanks, books, shoes, potions, maps, spices, tools, electronics, records, candles, hats, lanterns, masks, rugs.
* Street (120): see X8.4 street furniture + litter, leaves, puddles, cones, barriers, crates, pallets, bikes, scooters, parked cars (procedural car bodies, invented designs, ≥ 30 shape families).
* Nature (200): rocks (procedural, many sizes), logs, stumps, mushrooms, flowers (petal-count/shape generator, ≥ 80 species-like variants), ferns, bushes, insects as props (dead beetles, shells), bones, feathers, crystals.
* Sci-fi/steampunk (100): consoles, pipes, valves, gauges, gears, cogs, crates, tanks, cables, holo-emitters.
* Surreal/anomaly props (80): melting clocks (original), doors standing alone, stairs to nowhere, floating spheres, impossible cubes, giant keys, mirrors showing other rooms, TV sets showing other worlds (render-to-texture from a cheap scene).

### X9.5 Living objects (ambient life)
Birds, insects, fish, small critters as GPU boids (MX-11), with LOD to particles; cities have pedestrians only if the owner wants them (Master leaves cities mostly empty for loneliness — default: **no people**, but "traces of people": warm cups, running TVs, swinging doors) [OWNER decision needed].

### MX-11 Boids for ambient fauna [SX-13]
`v += w_s·sep + w_a·align + w_c·coh + w_g·goal + w_o·avoid(SDF)`; neighbour search via spatial hash grid on GPU (cell = perception radius); speed clamp; species parameters in data (insects: jittery noise, high turn rate; birds: banked turns, flocks 20–400; fish: schools with predator avoidance from the player).

### PROMPT X§9 — Object density
```text
TASK: Implement GPU-driven instancing and culling (X9.2), three-tier placement with ≥ 60
clutter tables (X9.3, MX-10), the parametric prop generators towards 1,200 distinct props
(X9.4; first milestone 400), and ambient fauna boids (MX-11). Ask the owner whether cities
have people (default none).
ACCEPTANCE: city street ≥ 150k visible instances and a furnished apartment ≥ 5k objects at
HIGH within the frame budget (X19); no clutter intersecting walls or blocking doors (automated
overlap test over 1,000 generated rooms: 0 failures).
```

---

## X10 — PORTAL TRANSITIONS ("BETTER PORTAL TRANSITIONS")

### X10.1 Intent [OWNER]
Better portal transitions. The Master defined Thresholds (doors, wardrobes, holes, mirrors…) with seamless see-through rendering. Now they must feel **spectacular and varied**: every crossing a small event, sometimes subtle, sometimes overwhelming.

### X10.2 Rendering requirements (confirm/upgrade in the demo)
* See-through portals rendered with the destination's camera (oblique near-plane clipping, recursion depth 1 HIGH / 0 LOW with a cached texture), destination preloaded (its chunks around the exit generated in background before the player is within 6 m).
* **No frame hitch on crossing**: crossing swaps the active world pointer only; all generation happened earlier. Hitch target: frame time spike ≤ 2 ms on crossing.
* Destination style, lighting and audio are visible/audible **through** the portal (audio leaks through the opening with occlusion by angle).
* Player state (velocity, look direction) is transformed through the portal matrix (no snap).

### X10.3 Transition types (at least 24, data-driven, seeded per Threshold)
| # | Name | What the player experiences |
|---|---|---|
| 1 | Clean doorway | plain see-through door; only sound changes — the ordinary horror |
| 2 | Wardrobe coats | coats brush the camera (cloth sim), darkness, then light from the other side |
| 3 | Mirror step | the mirror surface ripples like liquid as the camera passes (refraction distortion) |
| 4 | Paper tear | the world tears like paper along the frame; the other world behind (style transition X6.5-5) |
| 5 | Pixel cascade | your current world collapses into pixels that fall away revealing the next |
| 6 | Ink flood | ink spreads from the frame edges and drains to reveal the new world |
| 7 | Fold | space folds like origami around the player (vertex shader fold along an axis) |
| 8 | Tunnel stretch | FOV stretch + radial blur + star streaks for 0.6 s (vection, keep short) |
| 9 | Underwater gasp | you fall into water, bubbles, surface into the new world (audio: muffled → open) |
| 10 | Fall through floor | the floor becomes a hole; 2 s free fall through clouds into the new world (soft landing, no damage) |
| 11 | Elevator | lift doors close, floor indicator shows impossible numbers, doors open elsewhere |
| 12 | Train window | sitting in a train, landscapes change outside the window faster and faster |
| 13 | Snow globe | camera pulls out into a snow globe held by nothing; then into another globe |
| 14 | Painting entry | you step into a painting on a wall (X13) — style becomes the painting's style |
| 15 | TV static | a CRT TV fills the view; static; you are on the other side of the screen |
| 16 | Book page | pages flip around you like walls |
| 17 | Glitch | datamosh-like smear (motion-vector reuse) for 0.4 s, then clean |
| 18 | Slow fade with sound bridge | 1.5 s to black with the destination's ambience fading in first |
| 19 | Shadow door | walk into your own shadow on a wall |
| 20 | Rotating room | the room rotates 90°; the wall becomes the floor of the new world |
| 21 | Fog wall | dense fog; shapes change inside; fog clears onto the new world |
| 22 | Light bloom | white-out bloom with exposure adaptation into the new world |
| 23 | Kaleidoscope | screen mirrored in 6-fold symmetry briefly |
| 24 | Breathing wall | the wall breathes, a slit opens like an eye, you pass through |
Also: **2D portals** (X17): a 3D→2D crossing flattens the camera into side view (orthographic morph: interpolate projection matrix with a perspective-to-ortho blend over 1 s, MX-12); 2D→3D the reverse.

### MX-12 Perspective ↔ orthographic morph
Use a dolly-zoom: keep the subject plane size constant while increasing camera distance d(t) and reducing FOV θ(t) with `d·tan(θ/2) = const`; at θ ≤ 1° switch to a true orthographic matrix with matching extent (avoids precision issues).

### X10.4 Comfort and accessibility
* Options: "reduce transition intensity" (replaces 7, 8, 10, 17, 20, 23 by 18 or 22), "no camera roll", "no flashing".
* Max duration of control loss: 2.5 s (falls, elevator); the player can skip with input after 0.5 s.
* Every transition has an audio signature (X3 portal family + procedural layer).

### X10.5 Portal selection rules
Each Threshold gets a transition from its type and the pair (source family, destination family): e.g. into pixel worlds prefer 5/14/15; into water worlds 9; into space 10/13/22; liminal worlds 1/11/18. 15% chance of a "wrong" mismatched transition for surprise. Never the same transition twice in a row.

### PROMPT X§10 — Portal transitions
```text
TASK: Verify/upgrade portal rendering per X10.2 (preloading, no hitch, audio through portals,
state transform). Implement the 24 transitions of X10.3 + 2D morph MX-12, comfort options
X10.4 and selection rules X10.5, each with its SFX set. Debug key cycles transitions at a test
portal.
ACCEPTANCE: crossing spike ≤ 2 ms frame-time over baseline in 20 random crossings; each
transition plays correctly in both directions (if reversible); reduced-intensity mode
verified.
```

---

## X14 — VISUAL EFFECTS (VFX) CATALOGUE

### X14.1 Intent [OWNER]
"Let there be VFX." Effects make worlds feel alive and make anomalies and style shifts read clearly.

### X14.2 Systems
* GPU particle system (compute): emitters with spawn rate/burst, shapes (point, sphere, box, mesh surface, SDF surface, line, ring), forces (gravity, drag, curl noise, vortex, attractor, SDF collision, depth-buffer collision), rendering modes (billboard, stretched, mesh, ribbon/trail, light-emitting particles that feed the clustered light list with a cap), sub-emitters on death/collision.
* Flipbook textures generated procedurally (smoke, fire, sparks) or from the owner's art (X4).
* Ribbons/trails, decals (projected, fading), screen-space effects (distortion, chromatic aberration pulses, heat haze), volumetric effects (local fog volumes, light shafts), mesh effects (dissolve by noise with edge glow, vertex wobble, shatter into Voronoi chunks — MX-13).
* Every VFX has a **style variant** (realistic smoke vs painterly smoke strokes vs pixel smoke blocks vs ink smoke curls) via the same style resolution as materials.

### MX-13 Voronoi shatter
Pick k seeds inside the mesh's bounding box (k = 8–40), clip the mesh against each Voronoi cell (half-space clipping of convex cells), cap faces with an inner material, spawn rigid bodies with initial velocity from impact point; precompute fractures for frequently shattered props.

### X14.3 VFX catalogue (first release: 120 effects)
* **Weather (16):** rain (3 intensities), drizzle, storm with lightning, snow (3), blizzard, hail, fog banks, sandstorm, ash fall, pollen drift, leaf fall, petal storm, aurora.
* **Fire & heat (10):** candle, torch, campfire, burning building windows, embers, heat haze, lava splash, gas flame, sparks from welding, smoke stacks.
* **Water (10):** splashes, ripples, waterfalls mist, drips, puddle rain rings, foam, underwater bubbles, caustics, fountain jets, steam.
* **Light & energy (14):** neon flicker, light shafts with dust, fireflies, bioluminescent spores, electric arcs, holograms, force fields, beam pillars, lens flares (style-aware), sparkles on crystals, glowing runes (invented), laser grids, orbiting motes, light trails.
* **Nature life (10):** butterflies, moths around lamps, bees, dragonflies, bird flocks, fish schools, falling seeds, drifting dandelion fluff, jellyfish lights, swarms (harmless).
* **Destruction & physics (12):** dust burst on impact, debris, glass shatter, wood splinters, paper burst, crumbling stone, collapsing wall (pre-fractured), rubble slide, cloth tear, liquid spill (SPH-lite, small), sand pour, snow puff.
* **Portal & transition (14):** matching X10.3 types (ripple, tear, pixel collapse, ink, fold edge glow, static, glitch smear, bloom, fog swirl…).
* **Anomaly (24):** time freeze shimmer, rewind trails (ghost copies), gravity flip dust, object duplication flash, reality crack (glowing seams), void holes (black discs with lensing), echo silhouettes, colour drain (desaturation sphere), mirror shards floating, floating text in invented glyphs, impossible shadows, style bubble edge (X6), pixel leak, ink leak, painted strokes appearing on realistic walls, rain falling upwards, snow that hangs still, light from nowhere, moving stars, breathing walls, eyes in wood grain (subtle), melting edges, fractal growth, "blink" teleport puffs.
* **Ambient atmosphere (10):** dust motes in sunlight, drifting smoke, steam from vents, cigarette-like haze in noir bars (no cigarettes shown), floating paper, gentle snow indoors (anomaly), glints on water, falling leaves in streets, flickering TV light on walls, shimmering heat over roads.

### X14.4 VFX budgets
GPU particles ≤ 1.5 M simulated (HIGH), ≤ 300 k (LOW); overdraw: soft particles at half resolution with bilateral upsample; light-emitting particles ≤ 256 lights; each effect declares its cost class (S/M/L) and the VFX manager enforces a per-frame cost budget with priority by screen size and distance.

### PROMPT X§14 — VFX
```text
TASK: Build/upgrade the GPU particle system and effect types of X14.2 (incl. MX-13 shatter),
implement the 120-effect catalogue of X14.3 as data + shaders with style variants for the 6
core styles, enforce budgets X14.4. VFX gallery scene with every effect.
ACCEPTANCE: gallery runs all effects (one at a time) within budget; 10 effects in 6 styles
each verified by screenshots in docs/vfx/.
```

---

## X11 — CITIES THAT ARE NEVER MONOTONOUS

### X11.1 Intent [OWNER]
"Cities must not be uniform; there must be different buildings, high-poly — define all of them." The demo likely repeats a few box buildings. The target: every street readable as a place with history, mixed eras, mixed heights, mixed functions, and **every building archetype defined in data** with its own massing rules, kit pieces, materials and interior hooks.

### X11.2 City generation layers (upgrade, keep Master's tensor-field streets and CGA grammar)
1. **City genome**: era mix (weights over eras), wealth gradient, density gradient (centre → edge), terrain influence (hills, rivers, coast), climate, culture palette (invented, see X11.5), dominant style (X6), anomaly level.
2. **Districts** (Voronoi on the street graph, 6–30 per city): each district has a type (old town, financial core, market, residential low-rise, residential towers, industrial, harbour, campus, park, slum/shanty, entertainment/neon, temple quarter, ruins, construction zone, floating/impossible district) and its own archetype weights.
3. **Blocks → lots**: lot subdivision by straight skeleton / OBB recursive split with min frontage per archetype; corner lots get corner archetypes.
4. **Buildings**: archetype chosen by district weights × lot shape compatibility × neighbour rule (MX-14), then massing grammar → facade grammar → kit pieces (X8) → materials (X5.5) → decals/clutter (X9) → interior hooks (X12/X13).
5. **Street dressing**: street furniture by district, trees by climate, signage density by district, parked vehicles, litter, puddles.
6. **Skyline control**: height field per district with noise + landmark spikes (1–5 landmarks per city: a tower, a dome, a bridge, a giant statue, an impossible structure).

### MX-14 Anti-monotony metric and neighbour rule
```text
For each new lot L with neighbours N (shared street frontage within 60 m):
  penalty(a) = Σ_n∈N  w_same·[arch(n)=a] + w_h·[|h(n) − h_a| < 2 m] + w_mat·[facade_mat(n)=mat_a]
  choose archetype a ∝ district_weight(a) · exp(−penalty(a) / T)   (T = 0.6)
City variety score V (reported by the debug overlay over any 200 m × 200 m window):
  V = 0.4·H(archetypes)/log(K) + 0.3·H(heights in 4 m bins)/log(bins) + 0.3·H(facade materials)/log(M)
  (H = Shannon entropy). Target V ≥ 0.65 everywhere except intentionally uniform districts
  (e.g. "identical-houses anomaly suburb", flagged as such).
```

### X11.3 Building archetype schema
```ron
Archetype(
  id: "ottoman_konak_like",
  display: "Timber mansion with overhanging upper floors",
  eras: ["pre_industrial"], districts: {"old_town": 1.0, "temple_quarter": 0.4},
  lot: (frontage_m: (8, 18), depth_m: (10, 20), corner_ok: true),
  massing: (floors: (2, 3), floor_h: (3.0, 3.4), overhang_per_floor_m: (0.4, 0.9),
            roof: ["hip_wide_eaves"], footprint: ["rect", "L"]),
  facade: (bays: (3, 6), window_kit: ["sash_tall","bay_wood"], door_kit: ["panel_carved"],
           ornaments: ["bracket_wood","eave_soffit"], symmetry: 0.6),
  materials: (primary: ["painted_wood_chipped","plaster_stucco"], trim: ["oak_planks"],
              roof: ["roof_tile_clay"], base: ["stone_rubble"]),
  colour_palette: "muted_pastels",
  interior: (enterable: 0.5, room_program: "house_traditional"),
  style_override: None,
  poly_class: Hero,
  anomaly_affinity: ["time_loop_room","window_other_world"],
)
```

### X11.4 The archetype catalogue (64 archetypes — all must exist in data)
Names are descriptive and original; any resemblance to real architecture is by style only.

**Residential (16)**
1. Row houses with stoops — brick, 3–4 floors, bay windows, iron railings.
2. Timber mansion with overhanging floors (X11.3 example).
3. Whitewashed cube houses on a slope — flat roofs, blue doors, stairs between.
4. Brutalist housing slab — 12–20 floors, balconies grid, board-marked concrete.
5. Pastel apartment block with laundry lines and AC units.
6. Glass residential tower — slim, balcony glass fins.
7. Suburban detached house — gable roof, garage, picket fence, lawn.
8. Victorian-like painted house — turrets, gingerbread trim, wraparound porch.
9. Japanese-inspired machiya-like townhouse — wooden lattice, narrow deep plan (original design).
10. Mediterranean courtyard house — stucco, terracotta, arcade.
11. Stilt houses over water — wooden piles, walkways.
12. Shanty stack — corrugated iron, mixed materials, organic growth, ladders.
13. Cyber capsule tower — stacked pods, neon edges.
14. Steampunk tenement — riveted iron bays, exposed pipes, gas lamps.
15. Treehouse cluster (in giant-flora cities) — platforms on giant trunks.
16. Houseboat row — moored barges with gardens.

**Commercial & civic (16)**
17. Shopfront terrace — ground-floor shops (X12) with 2–3 floors of flats above.
18. Covered bazaar hall — domes, vaults, rows of stalls.
19. Department store — 1900s cast-iron and glass, atrium.
20. Shopping mall — big box, parking, skylights.
21. Corporate skyscraper — curtain wall, setbacks, crown lighting.
22. Twisted tower — rotating floor plates (MX-19).
23. Diagrid tower — diagonal structural grid.
24. Art deco tower — stepped crown, vertical fins, gold accents.
25. Town hall with clock tower.
26. Library — classical columns or modern glass box (two variants).
27. Museum — sculptural roof, blank walls.
28. Train station — great arched shed, clock.
29. Hospital-like block (no medical horror; clean, empty, lit).
30. School/campus building — courtyards, fields.
31. Fire-station-like garage building with tower (invented emblem).
32. Post office — invented emblem, counters (enterable).

**Religious & monumental (8, invented faiths/architectures — no real religious sites copied)**
33. Domed sanctuary with slender towers (original design, generic).
34. Pointed-arch cathedral-like hall with rose window (original).
35. Tiered pagoda-like tower (original).
36. Stepped pyramid platform.
37. Monolith plaza — giant abstract monoliths.
38. Colossal statue (abstract figure, invented).
39. Aqueduct/arcade bridge.
40. Lighthouse.

**Industrial & infrastructure (10)**
41. Factory with sawtooth roof and chimneys.
42. Warehouse with loading docks.
43. Gasometer frame.
44. Power station (brick, cathedral-like turbine hall).
45. Container stacks yard.
46. Water tower.
47. Cooling tower.
48. Elevated rail/monorail with stations.
49. Highway interchange (multi-level, procedural ramps).
50. Cable car pylons and station.

**Genre & surreal (14)**
51. Neon pachinko-like arcade facade (invented, no gambling mechanics).
52. Megastructure block — city-in-a-building, interior streets.
53. Arcology pyramid.
54. Cyber spire with holographic billboards.
55. Post-apocalyptic ruin — collapsed floors, overgrowth, rebar.
56. Bunker complex — half buried.
57. Steampunk clockwork tower — visible gears, moving.
58. Airship dock — mooring masts.
59. Floating island buildings (anti-gravity rocks).
60. Upside-down building hanging from sky.
61. Infinite skyscraper (Master family) — repeating floors with drift (MX-20).
62. Escher-like stair house (anomaly; walkable impossible loops via portals).
63. Giant furniture building — a house built inside a giant chair/table.
64. Pixel cube building (for pixel-style districts) — voxel facades.

### MX-19 Twisted tower
Floor k footprint = rotate(base_poly, k·Δθ) with Δθ ∈ [1°, 4°]; scale s_k = 1 − τ·(k/N)²; facade panels as quads between consecutive floor outlines (non-planar → split into triangles; mullions follow edges).
### MX-20 Infinite skyscraper drift
Floor k = floor_template( hash(k div 7) ) with small per-floor mutations (1–3 bays swapped, light states); every 97th floor an "event floor" (garden, flooded, missing walls, anomaly). Rendering: only floors within ±40 of the player are full geometry; beyond that a repeating impostor column with noise shifting.

### X11.5 Invented cultures and signage
Each city gets an **invented script** (glyph generator: stroke-based, 24–60 glyphs, consistent ductus) for signs, plus English for important text. Signs use invented shop names in English + invented script. No real brands, no real languages pretending to be fake.

### X11.6 Checklist for adding an archetype (`add-building-archetype` skill)
1. Data file per X11.3 with all fields.
2. Massing + facade grammar rules; kit pieces exist (X8) or are added.
3. Material sets valid (X5 classes) in 6 core styles.
4. Interior hook (room program) or `enterable: 0` with fake interiors (interior mapping shader for windows: MX-21).
5. LOD chain + impostor; poly class budget respected.
6. Gallery render: 3 seeds × 3 styles → `docs/buildings/<id>.png`.
7. Variety test: inclusion does not reduce city V score below target in test cities.

### MX-21 Interior mapping (fake rooms behind windows) [SX-15]
Ray from camera into a virtual box behind the window (room depth 3–6 m): intersect with box planes in tangent space, sample a room atlas (floor/ceiling/walls/furniture cards) chosen by hash; add curtains and light state; parallax gives convincing interiors for thousands of non-enterable windows.

### PROMPT X§11 — Cities
```text
TASK: Upgrade city generation to X11.2 with all 64 archetypes of X11.4 as data + grammar,
MX-14 anti-monotony, landmarks, invented scripts (X11.5), interior mapping for windows
(MX-21), twisted towers (MX-19), infinite skyscraper drift (MX-20).
ACCEPTANCE: 3 test cities (seeds) each show ≥ 30 archetypes within 1 km²; V score ≥ 0.65 in
95% of sampled windows; flythrough video frames saved to docs/cities/; budgets of X19 met.
```

---

## X12 — UNIQUE SHOP INTERIORS

### X12.1 Intent [OWNER]
"The inside of shops must be designed uniquely; their materials designed uniquely." Every enterable shop is a small hand-crafted-feeling world: layout, fixtures, goods, lighting, sound, smell-suggesting details, and one strange thing.

### X12.2 Shop type schema
```ron
ShopType(
  id: "clock_shop",
  name_grammar: ["{Surname}'s Clocks", "The {Adjective} Hour", "Tick & {Noun}"],
  footprint_m2: (25, 90),
  layout_templates: ["counter_back","island_center","maze_shelves"],
  fixtures: ["wall_shelves_wood","glass_cabinet","workbench","grandfather_clock_row"],
  goods_tables: ["clocks_wall","clocks_table","pocket_watches","clock_parts"],
  materials: (floor: ["parquet_herringbone","oak_planks"], walls: ["wallpaper_damask","mahogany_panelling"],
              ceiling: ["plaster_stucco"], counter: ["walnut_veneer","brass_polished"],
              accent: ["glass_clear","brass_tarnished"]),
  lighting: (recipe: "old_shop_warm", lamps: ["green_banker_lamp","pendant_brass"], window_light: true),
  audio: (bed: "clock_shop_ticking", one_shots: ["chime_hour","cuckoo_far"]),
  quirk_pool: ["all_clocks_show_different_times","one_clock_runs_backwards","clock_face_with_eye"],
  style_bias: {"realistic": 0.6, "ink": 0.2, "painterly": 0.2},
)
```

### X12.3 Interior generation steps
1. Footprint from the building lot; storefront (glazing, door kit, sign — X4 D group or procedural neon).
2. Layout template → zones (entrance, browsing, counter, back room, display window).
3. Fixtures placed along walls and in zones (X13 rules) with aisles ≥ 0.9 m.
4. Goods placed on fixtures from goods tables (X9.3 clutter logic), with **merchandising rules**: facing out, grouped by colour or size, price tags (invented currency symbol), stock gaps 0–20%.
5. Materials: interior set from shop type + MX-04 variants + optional quirk material (1/3 chance).
6. Lighting recipe + practical lights (each lamp a real light) + display-window spotlights.
7. One **quirk** from the quirk pool (90%) or a cross-world anomaly (10%, X15.6).
8. Audio bed + one-shots, door bell on entry.
9. Back room (40%): storage, a desk with receipts, a kettle — "the owner just left".

### X12.4 Shop catalogue (56 shop types)
Bakery; patisserie; café; tea house; spice shop; butcher-free deli (cheeses, olives, preserved goods); greengrocer; fish-free aquarium shop (ornamental fish tanks); florist; plant nursery; bookshop; second-hand books maze; stationery & paper; art supplies; frame shop; antique shop; clock & watch shop; jeweller (invented gems); optician-like lens shop (spectacles, telescopes); camera & film shop; record & cassette shop; musical instruments; piano workshop; toy shop; model trains shop; game arcade; comic & zine shop; costume & mask shop; hat shop; tailor; fabric & haberdashery; shoe repair; umbrella shop; lamp & lighting shop; furniture showroom; carpet & rug shop; ceramics & pottery; glassblower; candle maker; perfumery (bottles, no claims); soap shop; barber (empty chairs, warm towels); laundromat; pharmacy-like apothecary (jars, invented herbs, no real medicines); hardware store; electronics repair; computer shop (retro); key cutter & locksmith; map & globe shop; travel agency (posters of worlds from other universes!); pet supplies (no animals in cages); hobby shop (miniatures); magic & curiosities; taxidermy-free natural history shop (minerals, shells, fossils casts); cyber implant clinic (sci-fi, sanitised, no gore); steampunk automaton workshop; potion shop (fantasy).

### X12.5 Uniqueness guarantees
* Shop signature = hash(type, layout, fixtures, material variants, quirk); the generator rejects a shop whose signature distance to the last 30 shops visited is below threshold (MX-22).
* At least one **hero piece** per shop: a unique object made by combining generators (e.g. a giant clock made of three clock generators, a book tower spiral, a chandelier of bottles).
* Travel agency posters always show **other worlds the player has not visited yet** (rendered from their seeds via a cheap thumbnail renderer) — a hint system.

### MX-22 Shop signature distance
`d = 0.3·[type≠] + 0.2·[layout≠] + 0.2·J(fixtures) + 0.2·ΔE_ok(palette)/0.2 + 0.1·[quirk≠]` (J = Jaccard distance); require d ≥ 0.35 vs every shop in the recent ring buffer, else reroll with child seed (max 4 rerolls).

### X12.6 Interiors beyond shops
The same system builds: apartments (room programs: studio, family flat, hoarder flat, minimalist, kid's room, elderly person's flat — all empty of people but lived-in), offices, cafés, libraries, hotel corridors and rooms, school classrooms, hospital-like wards (calm), museum galleries (procedural exhibits), cinemas, theatres, bathhouses (hamam-like domed rooms with light holes), stations.

### X12.7 Checklist for adding a shop type (`add-shop-type` skill)
1. ShopType data per X12.2 (all fields).
2. Fixtures and goods tables exist (X9.4 props) or are added.
3. Lighting recipe + audio bed sourced (X3) or procedural.
4. Quirk pool ≥ 3 entries.
5. 3 seeds × 2 styles screenshots in `docs/shops/<id>.png`.
6. Uniqueness test (MX-22) over 100 generated shops of this type: ≥ 90 pass without reroll.

### PROMPT X§12 — Shops and interiors
```text
TASK: Implement the interior system X12.3 for all 56 shop types (X12.4) and the interiors of
X12.6, with uniqueness rules (X12.5, MX-22), storefronts and signage, hero pieces, quirks,
lighting and audio per type.
ACCEPTANCE: walking along a 300 m shopping street with 30 enterable shops gives 30 visibly
distinct interiors (owner review via docs/shops/ contact sheet); each interior within the
interior budget (X8.3); entering a shop never hitches (pre-generate interiors within 25 m).
```

---

## X13 — FURNITURE, TABLES AND PAINTINGS: DIFFERENT PLACEMENT IN EVERY BUILDING

### X13.1 Intent [OWNER]
"The tables and paintings in every building must be placed differently." Placement must vary in a believable way, not by random jitter.

### X13.2 Furniture placement (constraint-based, per room)
1. Room analysis: walls, doors (with swing arcs), windows, radiators/vents, outlets; free wall segments; natural light direction.
2. Room program (bedroom, living room, kitchen, office, shop zone…) → required groups (e.g. "sleeping group": bed + 1–2 nightstands + lamp; "sitting group": sofa + coffee table + 1–2 chairs facing a focal point; "dining group": table + chairs).
3. Group templates with relational constraints: facing, distance ranges, alignment to wall, symmetry probability, clearances.
4. Solve by seeded **simulated annealing** over group poses (MX-23) with cost terms: overlaps, clearance violations, blocked doors/windows, walk path connectivity (grid flood fill), focal point alignment, wall-hugging preference, "conversation distance" (chairs 1.2–2.5 m apart).
5. Personality of the inhabitant (seed): tidy/messy, minimalist/hoarder, traditional/modern → changes group choice, angles (messy rooms have chairs pulled out ±30°), clutter density (MX-10).
6. Tables specifically: shape (round, square, rectangular, oval, folding, picnic, desk, workbench, café bistro, banquet, low tea table, kotatsu-like low heated table (invented look)), orientation rule (parallel to wall / centred under light / diagonal in 10% of rooms), chair count and arrangement (pushed in, pulled out, one fallen, stacked on table after closing — in cafés at night).

### MX-23 Annealing layout
```text
state = poses of groups; cost C = Σ w_i·term_i
T0 = 1.0, cooling 0.97 per 200 iterations, 3,000 iterations max per room (≤ 2 ms on a worker thread)
moves: translate (σ = 0.3 m), rotate (snap 90° with p = 0.7, else ±15°), swap two groups, flip to other wall
accept if ΔC < 0 or rand < exp(−ΔC/T); keep best; reject result if any hard constraint violated → reroll seed
```

### X13.3 Paintings and wall art
* **Where**: hang on free wall segments; centre height 1.45–1.6 m (eye level) in homes, higher in halls; above sofas/beds/sideboards centred on the furniture (60%) or off-centre gallery cluster (25%) or single small piece low (15%).
* **Arrangements**: single, pair, triptych, grid (2×2, 3×3), salon-style cluster (packing rectangles with gaps 5–10 cm along a common centre line or common top line, MX-24), leaning on floor/shelf (unhung, 15% in messy homes), crooked (tilt ±2–6°, 10%).
* **What**: chosen from the paintings pool (X4 C group) and from the **procedural painting generator** (always available): abstract compositions (Mondrian-like grids are fine only as generic geometric abstraction), landscapes rendered from a world seed through a painterly filter (paintings that depict other universes), portraits of no one (faceless silhouettes), still lifes rendered from props (X9.4), children's drawings (wobbly strokes), maps of the current city, family-photo frames with blurred photos (no faces).
* **Frames**: procedural profiles (MX-17) — gilt ornate, thin black, wood, none (canvas wrap), metal, ornate carved; glass reflection on framed prints.
* **Anomaly hooks**: a painting whose scene changes when not looked at (MX-15), a painting that shows the room you are in from behind you, a painting you can enter (X10 type 14), a painting of Room Zero (rare, 1 in ~400 worlds; it cannot be entered — the boy can never go home).

### MX-24 Salon cluster packing
Sort frames by area desc; place the largest centred on the anchor; iteratively place next frame at the candidate position (around the cluster's bounding outline at gap g) minimising distance to the anchor centre while keeping either top-lines or centre-lines aligned with an existing frame (probabilistic choice); stop when width exceeds 0.8 × furniture width or wall segment.

### PROMPT X§13 — Furniture and paintings
```text
TASK: Implement room analysis, group templates (≥ 40 groups) and annealing layout (MX-23)
with inhabitant personality; table/chair variation rules; wall art placement with
arrangements and the salon packing (MX-24); procedural painting generator; anomaly hooks.
ACCEPTANCE: 1,000 generated rooms: 0 blocked doors, 0 overlaps, paths connected; 50 living
rooms contact sheet shows clearly different layouts; painting heights within rules.
```

---

## X16 — CAVES THAT OPEN UP

### X16.1 Intent [OWNER]
"Let caves open." Caves appear in many world types: as cliff openings, sinkholes, basements that continue into rock, cracks that widen, crystal caverns, lava tubes, ice caves, and **caves that literally open** — a rock face splits and reveals a cave (an event).

### X16.2 Geometry
* Caves are SDF/density volumes inside chunked terrain: worm tunnels (MX-25), chambers (ellipsoids blended with smooth-min), sinkholes (vertical cylinders with noise), crystal geodes (Voronoi-faceted chambers), lava tubes (long smooth tunnels with flat floors), ice caves (translucent walls).
* Meshing: dual contouring or surface nets per chunk on GPU (Master voxel path) with LOD transition (Transvoxel-like stitching).
* Detail: stalactites/stalagmites as instanced procedural meshes placed where curvature and drip rules say (ceiling points with downward normal; matching floor stalagmite under 30% of them), flowstone, columns where they meet, puddles in floor minima, crystals on walls by normal direction.

### MX-25 Worm tunnels
Perlin-worm: start at seed point; direction updated by 3D noise (yaw/pitch deltas ≤ 8° per step), step 1.5–3 m, radius r(s) = r0·(1 + 0.4·noise(s)); carve SDF capsule segments; branch with p = 0.03 per step; stop after length L or on reaching a chamber.

### X16.3 Opening events (the "caves open" moments)
1. **Splitting cliff**: a pre-fractured rock face (MX-13) separates with rumble and dust, revealing a lit cave beyond (triggered when the player looks at it from < 30 m for 2 s).
2. **Collapsing floor**: ground cracks spread (decals + mesh), then drops into a sinkhole cave (player has time to step back; no damage).
3. **Breathing cave mouth**: an opening slowly widens and narrows (anomaly).
4. **Door in the mountain**: a perfectly ordinary apartment door in a cliff — opens to a cave.
5. **Receding water**: a lake drains revealing a cave entrance on its bed.
6. **Roots part**: giant roots (giant-flora worlds) untangle to reveal a tunnel.
7. **Pixel world cave**: in 2D worlds, terrain tiles crumble to reveal underground layers (X17).
8. **Glitch hole**: a black rectangle on a hillside that is a cave rendered in another style.

### X16.4 Cave lighting & atmosphere
Darkness by default; light sources: sunholes (shafts), glowing fungi/crystals, lava, the player's own light (Master decides if the player has a light; [SUGGESTION] a small hand-held lamp found in the first cave world). Exposure adapts slowly (eye adaptation 3–6 s). Drip sounds, reverb by chamber size (MX-26), wind at narrow passages, echoes.

### MX-26 Chamber reverb estimate [SX-16]
Estimate volume V and surface S by ray sampling around the listener (32 rays, average hit distance d̄): V ≈ (4/3)π d̄³, S ≈ 4π d̄²; Sabine RT60 = 0.161·V / (S·ᾱ) with ᾱ from cave materials (0.02–0.1); clamp 0.3–6 s; update every 0.5 s with smoothing.

### X16.5 Cave types catalogue (16)
Limestone karst; sea cave with tide; lava tube; ice cave (blue light through ice); crystal geode cathedral; mushroom cavern (bioluminescent); root cave; flooded cave (swim); abandoned mine (rails, timber supports); catacomb-like (bones absent; empty niches only); salt cave (pink/white); sandstone slot canyon; cave with an underground city; cave containing a sky (anomaly: a sky inside); cave of furniture (a room's furniture fossilised in rock); pixel underground (2D).

### PROMPT X§16 — Caves
```text
TASK: Implement cave volumes (MX-25 worms, chambers, sinkholes, geodes, lava tubes, ice),
GPU meshing with LOD stitching, speleothem placement, the 8 opening events (X16.3), cave
lighting/atmosphere and reverb (MX-26), and the 16 cave types (X16.5) as data.
ACCEPTANCE: each world family with caves enabled spawns ≥ 2 cave entrances within 500 m of
spawn; every opening event triggers and completes without hitch; caves are walkable end to
end (navmesh/flood test) with no player-trapping geometry.
```

---

## X15 — ANOMALIES: AN ENORMOUS NUMBER, AND ANOMALIES FROM OTHER WORLDS

### X15.1 Intent [OWNER]
"An enormous number of anomalies"; "in the worlds, there should also be anomalies of different worlds." The Master gave anomalies with full RNG and no relation to each other (multiverse theory). Now: a large, data-driven catalogue (≥ 160 anomalies 3D + ≥ 64 in 2D, X17) and **cross-world leaks**: objects, creatures (harmless), light, weather, physics or styles from one world appearing in another.

### X15.2 Anomaly schema
```ron
Anomaly(
  id: "rain_upwards",
  category: Weather,                     // see X15.3 categories
  scale: Local(radius_m: (8, 40)),       // Object | Local | Zone | World
  trigger: Proximity(m: 25),             // Always | Proximity | Gaze | Interact | Timer | Crossing
  duration: Persistent,                  // Persistent | Seconds(a,b) | UntilLeave
  effects: [Vfx("rain_reverse"), Audio("rain_reverse_bed"), Physics(GravityScale(-0.2, area))],
  styles_ok: ["*"],                      // style compatibility
  dims: [D3],                            // D3 | D2 | both
  rarity: 0.02,                          // base weight
  intensity: Calm,                       // Calm | Uncanny | Intense  (affects comfort filter)
  comfort: (flashing: false, camera_motion: false, loud: false),
  leak_ok: true,                         // can appear as a cross-world leak
  incompatible: ["time_freeze_zone"],
)
```
Placement: per chunk, Poisson process with world `anomaly_level` λ (0.2–6 per km² for Local, up to 40 per km² in anomaly-heavy worlds); per room, probability p_room = 0.02–0.25; objects can be anomalous individually (1–5% of hero props).

### X15.3 Categories
Space & geometry · Time · Gravity & physics · Light & colour · Sound · Objects · Architecture · Nature · Sky & celestial · Weather · Style & rendering · Reflection & mirrors · Scale · Duplication & echo · Information (text, screens, signs) · Liminal · Cross-world leak.

### X15.4 The 3D anomaly catalogue (160)

**Space & geometry (16)**
1. Corridor longer inside than outside (portal-based non-Euclidean).
2. Room bigger inside (TARDIS-like effect done with portals, original).
3. Door leading back into the same room, rotated.
4. Infinite staircase loop (Penrose-style via portals).
5. Window showing the room from outside.
6. Street that loops after 3 blocks.
7. Hallway that bends upward into the ceiling (gravity follows surface).
8. Fold line: walking past it mirrors the world left-right.
9. Room whose walls slowly move apart while you are inside.
10. Doorway smaller than it looks (you shrink passing through, X15.4 scale).
11. Non-Euclidean triangle courtyard (angles sum > 180°, 3 portals).
12. Hole in the air showing the sky of another world.
13. Pocket dimension cupboard (contains a whole field).
14. Ground that is the ceiling of another world below (see upside-down people-free streets).
15. Tessellated city block repeating to infinity in one direction.
16. Klein-bottle corridor (exit lands you inside the entrance in mirror).

**Time (14)**
17. Time freeze zone: rain drops hang, birds still, sound stops.
18. Time rewind loop: an object falls and rises forever.
19. Clock tower whose hands spin; light changes from dawn to dusk in 10 s inside its square.
20. Echo of your past movement: a translucent silhouette (no face) repeats your last 30 s.
21. Ageing room: walking in, furniture ages from new to ruin as you go deeper.
22. Day–night split: one half of the street at noon, the other at midnight.
23. Slow-motion fountain.
24. Seasons by building: each house in a different season.
25. Footprints appearing ahead of you, before you step.
26. Shadows lagging behind objects by 2 s.
27. Candle burning backwards.
28. A café where all cups are steaming, forever.
29. A broken window that reassembles when you look away.
30. Stopped car frozen mid-crash, debris hanging (no people).

**Gravity & physics (16)**
31. Gravity flip room (ceiling becomes floor).
32. Sideways gravity alley (walk on walls).
33. Low gravity park (jumps ×3, objects float).
34. Floating furniture orbiting a lamp.
35. Water flowing uphill in a stream.
36. Rain falling upwards.
37. Objects attracted to the player slowly (magnet, harmless).
38. Ball that never stops bouncing.
39. Bridge made of hovering rocks that align when you approach.
40. Sand that behaves like water (waves).
41. Water that behaves like jelly (wobbles, walkable).
42. Pendulum field: lamps swing in perfect sync.
43. Zero-friction ice square.
44. Bouncy floor.
45. Wind pushing from inside a wardrobe (echo of Room Zero).
46. Spiral gravity tower (gravity rotates as you climb).

**Light & colour (14)**
47. Colour drain sphere (inside: greyscale).
48. Light from nowhere: a sunbeam in a windowless room.
49. Shadows of objects that are not there.
50. Shadow of a tree that moves differently from the tree.
51. Inverted colour pond (reflection is negative).
52. Rainbow in a closed room.
53. Neon sign glowing without power, buzzing a melody.
54. Street lamps turn on one by one as you pass, then off behind you.
55. Black sun (bright sky, black disc).
56. Two suns with two shadows.
57. Aurora indoors.
58. Room lit only by moving reflections.
59. All lights in the city blink once, synchronised, every few minutes.
60. A building that has no shadow.

**Sound (10)**
61. Room with no sound at all (absolute silence).
62. Footsteps continuing after you stop (then stop too).
63. Music box melody audible only facing north.
64. Ocean sound inside a desert stone.
65. Radio playing the ambience of another world.
66. Echo answering with a delay of 10 s.
67. Wind sound without wind.
68. Distant church-like bells counting to an impossible number.
69. Phone booth ringing (answer: hear Room Zero's clock ticking).
70. Applause from an empty theatre.

**Objects (20)**
71. Duplicate objects: every chair in a room is the same chair in different ages.
72. Giant everyday object (a fork 30 m long) in a field.
73. Tiny city on a table (a world model you can look into).
74. Door standing alone in a field (Threshold or not).
75. Mirror showing a different room.
76. TV showing the view behind you.
77. Books whose text rearranges (invented glyphs) when looked at.
78. Melting furniture (original look).
79. Teacups stacked into a tower to the sky.
80. Shoes lined up across a city, pointing to a Threshold.
81. Toy that follows you (stops when looked at).
82. Umbrella floating open over a dry spot in rain.
83. Key hanging in the air.
84. Piano playing itself softly.
85. Bicycle leaning on nothing.
86. Fridge containing snowfall.
87. Lamp casting darkness (a cone of shadow).
88. Wardrobe identical to Room Zero's — empty, leads nowhere (heartbreaking callback; rare).
89. Map that shows the player's current position in another city.
90. Painting changes when not looked at (X13.3).

**Architecture (14)**
91. Building with windows on the inside facing in.
92. House growing like a plant (slow new rooms).
93. Stairs ending in the sky.
94. Building made entirely of doors.
95. Bridge to nowhere.
96. Tower that is upside down.
97. Building split vertically, halves offset by 2 m.
98. Elevator to floor "−∞".
99. Street of identical houses (intentional uniformity anomaly).
100. Building breathing (facade scales slightly).
101. Rooftop with a forest.
102. Subway entrance leading to a beach.
103. Shopping mall with no exits (but a Threshold).
104. Ruins that rebuild themselves at night.

**Nature (14)**
105. Trees growing upside down from a cloud.
106. Flowers following the player like sunflowers.
107. Giant insect resting (harmless, slow, beautiful).
108. Glowing river.
109. Grass that grows in patterns (spirals, invented glyphs).
110. Trees made of crystal.
111. Rain of petals.
112. Floating jellyfish in the air.
113. Fish swimming in the air above a street.
114. Forest where all trees lean towards one point.
115. Mushrooms ringing like bells when touched.
116. A tiny storm cloud over one tree.
117. Lake perfectly still reflecting a different sky.
118. Snow falling on one meadow in summer.

**Sky & celestial (10)**
119. Planet rising huge over the horizon.
120. Moon very close, craters visible.
121. Stars in daylight.
122. Sky cracked like glass.
123. Second horizon in the sky (an upside-down landscape).
124. Galaxy disc filling the night sky.
125. Moving constellations forming shapes.
126. Comet frozen in place.
127. Sky that is an ocean (waves above).
128. Sunset in all directions.

**Weather (6)**
129. Rain only on the player.
130. Snow made of ash and light.
131. Fog that forms rooms (walls of fog).
132. Lightning frozen as a sculpture.
133. Wind visible as ribbons.
134. Hail of tiny clocks (harmless, they vanish).

**Style & rendering (12)**
135. Style bubble (radius 10–30 m, another style inside — X6).
136. Pixel tree in a realistic city (cross-world leak style).
137. Ink-drawn building in a painted world.
138. A wireframe car.
139. Low-poly mountain in a realistic landscape.
140. Street where depth of field is extreme (tilt-shift miniature effect).
141. Object that renders only in reflections.
142. Object visible only in the corner of the eye (fades when centred).
143. Sky rendered as a watercolour while the ground is realistic.
144. Frame-rate anomaly: an object animates at 6 fps (stop motion).
145. Thermal-vision zone.
146. ASCII patch on a wall.

**Scale & duplication (8)**
147. Shrinking hallway (player scale changes ×0.2 gradually).
148. Giant room (furniture ×10).
149. A copy of the current building 1 km away, perfectly identical.
150. A small copy of the city in the park.
151. Infinite reflections between two mirrors you can walk into (depth 3).
152. Every bench in the city faces the player.
153. Clone moon (two identical moons).
154. Rooms that repeat with one detail different (spot-the-difference liminal).

**Information & liminal (6)**
155. Signs that say the player's in-game thoughts as short phrases (written in English, generic, e.g. "KEEP WALKING") — rare, subtle.
156. Billboard showing the departure subtitle (very rare).
157. Screens everywhere showing static except one showing Room Zero's window.
158. Empty pool rooms (liminal tiles, endless).
159. Fluorescent office maze (liminal, original layout).
160. Ticket machine printing tickets to worlds (seeds) — a hint.

### X15.5 Combination rules (full RNG with guardrails)
* Anomalies are independent (multiverse theory, Master) but **incompatibility pairs** are respected (e.g. time freeze vs bouncing ball).
* Max simultaneous active "Intense" anomalies in view: 2. Calm anomalies: unlimited within budget.
* Per world, 1 **signature anomaly** (strong, world-wide or zone-wide) with p = 0.35; the rest local.
* Each world logs its anomaly list to the debug overlay and the Atlas (Master) so the owner can review.

### X15.6 Cross-world leaks
* A leak copies an element from another world's seed: object (with its home style), plant, weather, sky patch, sound, physics rule, building fragment, a small piece of terrain (a cube of pixel grass in a cyber street), a light colour.
* Source world: a random world from the "neighbourhood" in the multiverse graph (Master seed tree) or a world the player **visited before** (p = 0.3) — the uncanny feeling of familiarity — or one he will visit later (p = 0.1, foreshadowing).
* Implementation: request a tiny "fragment generation" from the source seed (a single object or a 8–16 m chunk patch) with its own style id; composite with a boundary treatment (style frontier X6.5 or a hard cut with a thin glowing seam).
* Rate: 0–5 leaks per km² (world genome `leakiness`).
* Leaks never include Room Zero, never the mother's voice. (The only exception is the rare callbacks listed above: the wardrobe copy #88, the painting X13.3, the screen #157 — all non-interactive, never a way back.)

### X15.7 Safety and comfort rules for anomalies
* Photosensitivity: no full-screen flashes above 3 per second; no large high-contrast flicker (red saturated flashes forbidden); follow W3C WCAG 2.3.1 "Three Flashes or Below Threshold" as the design reference [SX-07].
* No gore, no body horror, no harm to animals, no real-world religious, political or tragic event imagery.
* Camera-motion anomalies (rotation, roll, tilt) respect the comfort settings (X10.4); "Intense" anomalies have reduced versions.
* Loud sounds capped at −10 dBFS short-term peak on the master; no sudden jump scares by default (owner may enable "scare" anomalies explicitly, config `anomalies.allow_scares = false`).
* Never trap the player: every anomaly zone has a guaranteed walkable exit; test with automated agents.

### X15.8 Checklist for adding an anomaly (`add-anomaly` skill)
1. Data file per X15.2; category; dims; comfort flags; incompatibilities.
2. Implementation as composition of existing effect types (VFX, audio, physics override, style bubble, portal, material swap, animation, spawn) — new code only if no composition works.
3. Reduced-intensity version if intensity ≠ Calm.
4. Test scene + automated "no trap" test + performance check.
5. Screenshot/clip into `docs/anomalies/<id>.png`.
6. If `leak_ok`, test as a leak in 3 different host styles.

### PROMPT X§15 — Anomalies and cross-world leaks
```text
TASK: Implement the anomaly framework (X15.2 schema, placement, triggers, effects as
composable modules), all 160 anomalies of X15.4 (first milestone 60: pick ≥ 4 per category),
combination rules X15.5, cross-world leaks X15.6, safety rules X15.7, and an anomaly debug
browser (spawn any anomaly at the cursor).
ACCEPTANCE: every implemented anomaly passes its no-trap test and budget check; 30-minute
random walk across 15 worlds meets X15.5 limits; leaks show their home style.
```

---

## X17 — 2D WORLDS: ANOMALIES AND MECHANICS

### X17.1 Intent [OWNER]
"Let's add anomalies to 2D worlds too." 2D worlds (Master: some worlds are 2D) get their own mechanics and a 2D anomaly catalogue, and they can leak into 3D and vice versa.

### X17.2 2D world kinds (data)
Side-scrolling pixel world (giant trees, saturated colours, flowers, insects, flyers — as the owner described), top-down pixel world, paper cut-out world (layered paper, parallax), ink sketch world (hand-drawn lines on paper), vector flat world, silhouette world (black shapes against gradient sky), stained-glass world, chalkboard world, LCD handheld world (4-tone green), CRT arcade world (scanlines), comic panel world (move between panels), shadow puppet world.

### X17.3 2D mechanics (player)
Walk, run, jump (variable height, coyote time 0.1 s, jump buffer 0.12 s), wall slide, ladder/vine climb, swim, glide with leaf/umbrella (found), push/pull blocks, one-way platforms, moving platforms, springs, wind zones, slopes, ice, water currents, pick up/throw small objects. No combat (the game is exploration) [Master]; danger is optional and soft (falling resets to last safe point).

### X17.4 2D procedural generation
Chunked horizontal (and vertical) generation with height maps + platform grammar, ensuring reachability (MX-27); background parallax layers (3–7), foreground occluders, weather particles in 2D, day/night tint, ambient life (insects, birds, fish) as sprites with boids.

### MX-27 Reachability for 2D platforms
Model the player's jump as a parabola set: max height h = v_j²/(2g), max horizontal reach at height Δy: x(Δy) = v_x·t where t solves Δy = v_j t − ½ g t² (larger root). Generate platforms sequentially; for each new platform, ensure some point lies inside the reachable region from the previous one (with a safety margin of 15%); verify the whole chunk with a BFS over a coarse grid of states (position, grounded) — reject/repair if the exit is unreachable.

### X17.5 2D anomaly catalogue (64)
1. Gravity flip strip (walk on ceiling). 2. Screen wrap (exit right, enter left). 3. Parallax layer becomes walkable. 4. Background layer swaps with foreground. 5. Pixel resolution drop zone (world becomes 8×8 px). 6. Palette swap zone. 7. Monochrome zone. 8. Tiles that disappear when looked at… in 2D: when the camera centre passes. 9. Mirror half (the right half of the screen mirrors the left). 10. Upside-down screen. 11. Time stop for everything but the player. 12. Rewind zone (world plays backwards). 13. Echo copy of the player one second behind (can press switches). 14. Giant flower opening to reveal a portal. 15. Insects forming invented glyphs. 16. Clouds you can stand on in a rhythm. 17. Water flowing up. 18. Sun walking across the sky in seconds. 19. Moon looking at you (just a circle that follows; no face). 20. Tree growing as you climb it. 21. Endless vine. 22. Rain stops in a column above you. 23. Ground made of letters (invented script). 24. A 3D object rendered inside the 2D world (leak). 25. Doors in the background that open to 3D views. 26. Character's shadow detaches and walks ahead. 27. Screen tearing line that is walkable. 28. Pixel glitch blocks that rearrange. 29. Wind that is visible as arrows. 30. Gravity wells (orbit small planets in 2D). 31. Bubble zone (float upwards). 32. Slow-motion bubbles. 33. Fish swimming through air. 34. Flowers that bloom where you walk. 35. Butterflies that form a bridge. 36. Silhouette swaps (black becomes walkable white). 37. Stained-glass panes you walk through to change colour (and physics). 38. Paper fold: the level folds, bringing distant platforms close. 39. Comic panel jump (panels are separate spaces). 40. Chalk lines that you can draw-walk on (scripted, not player drawing). 41. LCD ghosting trails. 42. CRT degauss wave (harmless). 43. Scanline elevator. 44. Sky that is the ground of another 2D world (flip transitions). 45. A second sun with a second shadow. 46. Raindrops that are tiny pixel people? — **no people** → raindrops that are tiny pixel stars. 47. Musical platforms (each plays a note). 48. Collapsing bridge that rebuilds backwards. 49. Snow piling on the camera frame. 50. Camera zooms out to reveal the world is on a tiny planet. 51. Camera rotates 90° and the level becomes vertical. 52. Dimension slip: player becomes 3D low-poly for 5 s while world stays 2D. 53. Layer peel: the world peels off like a sticker revealing another world below. 54. Infinite tree trunk (vertical loop). 55. Giant insect passing in background (calm). 56. Platform made of the departure subtitle letters (very rare, silent). 57. Light beam you can walk on. 58. Shadow world (only shadows collide). 59. Colour-coded gravity (red tiles pull left, blue right). 60. Hourglass sand platforms flowing. 61. Moving background mountains like waves. 62. Fireflies lighting hidden platforms. 63. Upside-down rain puddles in the sky. 64. A cave that opens (X16.3-7).

### X17.6 2D ↔ 3D crossings
Via portals with MX-12 morph; leaked 2D objects in 3D are rendered as camera-facing paper-thin sprites with correct depth (they turn edge-on when viewed from the side — an anomaly in itself); leaked 3D objects in 2D are rendered with an orthographic side camera into a sprite and pixelated to match.

### PROMPT X§17 — 2D worlds
```text
TASK: Implement/upgrade 2D worlds: the 12 kinds of X17.2 (first milestone 5), mechanics
X17.3, generation with reachability MX-27, parallax and life, 64 anomalies (first milestone
24), 2D↔3D crossings and leaks (X17.6).
ACCEPTANCE: 100 generated 2D chunks per kind pass the reachability test; every implemented
2D anomaly has a test level; frame time ≤ 4 ms for 2D worlds at 1080p.
```

---

## X18 — PHYSICS AND MECHANICS ("MUCH MORE PHYSICS AND MECHANICS")

### X18.1 Intent [OWNER]
More physics and more things the player can do — still an exploration game without combat.

### X18.2 Physics engine
* If the demo is Rust: use **Rapier** [SX-08] (rapier3d / rapier2d) if not already present — deterministic option available, CCD, joints, character controller; if web/TypeScript: rapier.js (WASM). Ask the owner before adding the dependency (AGENTS.md rule: adding packages listed in project files needs approval — here the agent proposes it in AUDIT.md first).
* Fixed timestep 60 Hz with interpolation; substeps 2 for fast objects.
* Simulation islands sleep; active body budget: 600 (HIGH), 200 (LOW); beyond 15 m from the player, bodies freeze into static props.

### X18.3 Physical interactions
1. Pick up, carry, rotate, drop, throw small/medium objects (≤ 25 kg); heavier pushed.
2. Doors (hinged joints, all interior doors physical), drawers (prismatic joints), cabinets, windows that open.
3. Cloth: curtains, coats in wardrobes, flags, laundry, tablecloths (position-based dynamics [SX-17], GPU for many).
4. Ropes and chains (PBD), hanging lamps swinging when bumped.
5. Destruction: pre-fractured glass, crates, vases, ceramics, thin walls in ruins (MX-13).
6. Fluids: small-scale SPH-lite for spills (cosmetic), buoyancy for floating objects in water (MX-28), water currents pushing the player.
7. Vehicles: optional bicycles/carts/boats the player can ride (simple raycast vehicle model) [SUGGESTION — owner decides].
8. Soft bodies: jelly anomaly, mattresses, cushions (shape-matching PBD).
9. Wind interaction: loose papers, leaves, cloth react to the wind field.
10. Footstep/impact audio from materials (MX-30).

### MX-28 Buoyancy
For a body sampled by k points with volumes V_i: `F_i = ρ_water·g·V_i·submerged_i(depth)` applied at the point; drag `−c_d·v_rel` and angular drag; waves from the water height function at each point.

### X18.4 Mechanics catalogue (exploration toolset)
* Climbing (ledges, ladders, vines, rock walls with handholds), mantling, crouch, crawl, swim (surface + underwater with breath meter that only resets you, no death [SUGGESTION]), glide (umbrella/leaf/cloak found in certain worlds), slide on slopes/ice, balance beams.
* Tools (found in worlds, kept forever in a small inventory of 4 slots): lamp (light), camera (photo mode + Atlas photos), umbrella (glide, rain), chalk (mark walls, persistent per world), compass that points to the nearest Threshold (or spins in anomalies), small magnet (pull metal objects), radio (tunes into other worlds' ambiences = hints).
* Environmental puzzles (optional, light): pressure plates, counterweights, water levels, light beams with mirrors, gears in steampunk worlds, music doors (play notes on objects), echo switches (2D anomaly 13).
* Traversal systems: elevators, escalators, zip lines, cable cars, boats, trains (ride along; the world streams), conveyor belts, moving platforms.
* Interactions with anomalies: some anomalies respond to tools (radio hears #65, lamp reveals #49 shadows, camera photo of #142 shows the hidden object).

### PROMPT X§18 — Physics and mechanics
```text
TASK: Propose the physics dependency in AUDIT.md (Rapier / rapier.js) and wait for the owner's
yes if it is not already in the demo. Then implement X18.2 setup, X18.3 interactions (first
milestone: 1, 2, 3, 5, 6, 10), buoyancy MX-28, and the mechanics catalogue X18.4 (first
milestone: climbing, crouch, swim, lamp, camera, chalk, compass, elevators, escalators).
ACCEPTANCE: physics sandbox scene with all interaction types; 600 active bodies at HIGH
within budget; character controller passes the movement test suite (steps ≤ 0.35 m, slopes
≤ 45°, no tunnelling at 20 m/s).
```

---

## X19 — PERFORMANCE BUDGETS FOR THE EXPANDED CONTENT

### X19.1 Targets
| Preset | Resolution | Target | CPU main | CPU workers | GPU |
|---|---|---|---|---|---|
| ULTRA | 1440p/4K upscaled | 60 fps | ≤ 6 ms | gen jobs ≤ 8 ms/frame | ≤ 14 ms |
| HIGH | 1080p | 60 fps | ≤ 6 ms | ≤ 6 ms | ≤ 14 ms |
| MEDIUM | 1080p (0.77 scale) | 60 fps | ≤ 6 ms | ≤ 5 ms | ≤ 14 ms |
| LOW | 720p | 30–60 fps | ≤ 8 ms | ≤ 4 ms | ≤ 25 ms |
Reference GPU: the owner's own machine (agent asks for the model in Phase 0) plus one older GPU class (e.g. a 4–6 GB VRAM card from ~2018) for LOW.

### X19.2 Per-system GPU budgets at HIGH (ms)
Geometry & visibility 4.0 · Shadows 2.0 · Lighting (clustered + probes + SSR + AO) 3.0 · Volumetrics 1.0 · Post & styles (incl. DOF, transitions) 2.0 · Particles/VFX 1.2 · Portals (extra view) 1.5 (only when visible; geometry budget scales down by 30% when a portal view is on screen) · Misc 0.3.

### X19.3 Memory budgets
VRAM: textures ≤ 3.5 GB HIGH (streaming with feedback), meshes ≤ 1.2 GB, buffers ≤ 0.8 GB. RAM ≤ 6 GB. Chunk cache LRU with predictive prefetch along the player's velocity (Master).

### X19.4 Generation budgets
No synchronous generation on the main thread; city block ≤ 25 ms on a worker; shop interior ≤ 15 ms; room layout ≤ 2 ms (MX-23); cave chunk mesh ≤ 6 ms GPU-async; anomaly fragment ≤ 10 ms. Back-pressure: if generation falls behind, reduce clutter density first, then decorative instances, never navigation-critical geometry.

### X19.5 Tooling (`perf-check` skill)
Built-in profiler overlay (CPU scopes, GPU timestamp queries per pass), automated benchmark walks (3 seeds × 5 world families × 60 s camera paths), CSV output to `tests/perf/`, regression alarm if any pass grows > 15% vs baseline, flamegraph capture on demand.

### PROMPT X§19 — Performance
```text
TASK: Implement budgets X19.1–X19.4 as runtime-enforced limits and the perf tooling X19.5.
Run benchmarks after every phase (X0.6) and write results into tests/perf/ and AUDIT.md.
ACCEPTANCE: HIGH preset meets 60 fps (p95 frame time ≤ 16.7 ms) in all benchmark walks on
the owner's machine; no frame > 50 ms during world crossings or generation bursts.
```

---

## X20 — TESTING, REVIEW AND RELEASE OF THE EXPANSION

### X20.1 Test types
* **Determinism**: same seed → same world (hash of generated content per chunk) across runs and machines (float-sensitive parts excluded and listed).
* **Generation fuzzing**: 10,000 random seeds through each generator headless; no panics, no NaN, budgets respected.
* **Navigation**: automated agents walk random routes in 100 worlds; stuck detection (no progress 10 s) → bug with seed and position.
* **Visual regression**: fixed camera screenshots per material/style/kit/shop/anomaly compared with perceptual diff (threshold) — changes require owner approval.
* **Audio**: loudness and clipping checks; missing event detection.
* **Licences**: manifest completeness check (every file under `assets/` has a row; every external row has a licence URL); CREDITS.md generated.
* **Comfort**: flash detector on captured video (luminance change frequency per region, X15.7).
* **Opening**: scripted test of X2 timeline.

### X20.2 Owner review loop
After each phase: a short report in `docs/reports/phase_<n>.md` with screenshots, a 30–60 s capture (if the platform can record), what changed, what is next, and **questions for the owner** (each a yes/no or a choice). The agent stops and waits for answers on questions marked BLOCKING; non-blocking questions use the default and continue.

### X20.3 Release checklist
Version bump; changelog; manifest + credits; licence folder; performance report; known issues; build for Windows (and macOS/Linux if supported); zip excluding inboxes and `.env`.

### PROMPT X§20 — Tests and release
```text
TASK: Implement the test suites X20.1 (CI-friendly, runnable with one command each), the
review loop X20.2 and the release checklist X20.3.
ACCEPTANCE: one command runs all fast tests (< 5 min); nightly-style command runs fuzz +
navigation + perf; a release build is produced with credits and licences included.
```

---

## X21 — THE WORLD COMPOSER: HOW EVERYTHING COMBINES

### X21.1 Purpose
All the new systems (materials, styles, lighting recipes, kits, archetypes, shops, caves, anomalies, leaks, VFX, SFX, physics, 2D) must be chosen **together** per world so that every world feels authored, and the stream of worlds never feels repetitive. The composer extends the Master's world genome.

### X21.2 Composer steps (per world, deterministic from the world seed)
1. Family (Master F-01..F-64) → allowed content sets.
2. Dimension: 3D / 2D / mixed (2D pockets inside 3D).
3. Style plan: primary style + secondary styles + zone size + transition types (X6).
4. Light recipe(s): 1 main + up to 2 zone recipes (X7.3) + time-of-day behaviour.
5. Material palette: allowed material classes, palette in Oklab, wear/wetness levels (X5).
6. Structure set: city archetype weights / interior programs / cave types / nature biomes.
7. Density levels: clutter `messiness`, `wealth`, prop families (X9).
8. Anomaly plan: `anomaly_level`, signature anomaly, `leakiness`, allowed categories, intensity cap from comfort settings (X15).
9. Audio plan: beds, one-shot pools, procedural layers, reverb profiles (X3, X16).
10. VFX plan: weather, ambient effects, signature effect.
11. Mechanics: tools that can be found here, traversal systems, physics rules (gravity scale, friction modifiers).
12. Threshold plan: number and types of exits and their transition types (X10).

### MX-29 Sequence variety score (the "never the same twice" check)
For the last W = 8 worlds the player visited, compute a feature vector per world:
`f = [family one-hot(64), style one-hot(24), recipe one-hot(40), dimension(3), mean palette Oklab(3), anomaly categories histogram(17), density(2)]`, normalised per block.
`S = mean over pairs (i, j) of cosine distance(f_i, f_j)` for the last W worlds.
When generating the next world, sample 4 candidate genomes from child seeds and pick the one that maximises `S` with the new world appended, with probability 0.8 (0.2: take the first candidate — keeps genuine randomness and occasional "rhymes"). Target S ≥ 0.45; the debug overlay shows S.

Determinism note: the candidate choice depends on the visit history, so the world behind a given Threshold is fixed **when the Threshold is first generated** (seed + history snapshot stored in the save file); revisiting shows the same world.

### PROMPT X§21 — World composer
```text
TASK: Implement the composer X21.2 as a single module that produces a WorldPlan from a seed
and the visit history, consumed by all generators; implement MX-29 with the persistence rule.
Add a "composer preview" debug screen listing the next 20 plans for a seed.
ACCEPTANCE: 1,000-world simulated walk keeps S ≥ 0.45 in ≥ 95% of windows; same save → same
worlds behind every already-generated Threshold.
```

---

## X22 — PROJECT LAYOUT FOR THE NEW CONTENT

Adapt names to the demo's conventions; keep the structure.
```text
docs/
  UNFOUND_MASTER.md            (copy of the master file)
  UNFOUND_EXPANSION.md         (this file)
  AUDIT.md  BUILD.md  CREDITS.md
  licences/                    (saved licence pages + README)
  reports/ materials/ buildings/ shops/ kits/ vfx/ anomalies/ lighting/ cities/ art_review/
assets/
  ASSET_MANIFEST.csv
  audio/vo/ (takes/)  audio/sfx/<family>/  audio/beds/
  textures/<group>/<id>/
  data/
    materials/  styles/  light_recipes/  kits/  archetypes/  shop_types/  clutter_tables/
    furniture_groups/  paintings/  caves/  anomalies/  anomalies_2d/  vfx/  sfx_catalogue.*
    voice_lines.*  opening_timeline.*  invented_names.*  scripts_glyphs/
  strings/en.*
art_inbox/  voice_inbox/  sfx_inbox/        (git-ignored; owner drops files here)
tools/  art_import  sfx_import  voice_import  tts_generate (optional)  image_generate (optional)
tests/  baseline/  perf/  determinism/  fuzz/  navigation/  visual/
.agents/rules/  .agents/skills/<name>/SKILL.md
AGENTS.md  .env (never committed)  .gitignore
```

---

## X23 — DECISIONS ONLY THE OWNER CAN MAKE (ASK, THEN RECORD IN AUDIT.md)

Ask these as short questions in the Phase 0 report; defaults apply until answered.

| # | Question | Default |
|---|---|---|
| 1 | Mother's line: "Honey, dinner's ready! Come before it gets cold!" or "Son, dinner's ready! …"? | "Honey…" |
| 2 | Departure line delivery: quiet/whispered or loud? | quiet |
| 3 | Play the second call ("Did you hear me?") and the distant "…Honey?" after the wardrobe closes? | yes / yes |
| 4 | Cities: completely empty of people, or rare distant silhouettes? | empty, traces only |
| 5 | Does the boy have a hand lamp (found in the first cave world)? | yes |
| 6 | Optional vehicles (bicycle, boat, cart)? | bicycle + boat |
| 7 | Allow "scare" anomalies? | no |
| 8 | Physics engine dependency (Rapier / rapier.js) if missing? | propose, wait for yes |
| 9 | Use the Gemini API from scripts (needs API key and the owner's spending cap) or manual AI Studio / Nano Banana only? | manual |
| 10 | Which GPU is the reference machine? | ask |
| 11 | Which rare callbacks to Room Zero are allowed (wardrobe copy, painting, screen)? | all three, very rare |
| 12 | Target platforms for release builds? | Windows first |

---

## X24 — INDEX OF NEW MATH (MX) AND SOURCES (SX)

### X24.1 MX index
| ID | Name | Section |
|---|---|---|
| MX-01 | Histogram-preserving blend | X4.4 |
| MX-02 | Per-cell rotation tiling | X4.4 |
| MX-03 | Texel density | X4.4 |
| MX-04 | Seeded material variants | X5.3 |
| MX-05 | Toon banding and outlines | X5.3 |
| MX-06 | Tonal art maps (ink hatching) | X5.3 |
| MX-07 | Material variant budget | X5.3 |
| MX-08 | PS1 vertex snapping | X6.4 |
| MX-09 | Style tile classification | X6.4 |
| MX-10 | Clutter density and spacing | X9.3 |
| MX-11 | Boids for ambient fauna | X9.5 |
| MX-12 | Perspective ↔ orthographic morph | X10.3 |
| MX-13 | Voronoi shatter | X14.2 |
| MX-14 | Anti-monotony neighbour rule and city variety score V | X11.2 |
| MX-15 | Gaze-based change | X6.5 |
| MX-16 | GPU probe baking per chunk | X7.2 |
| MX-17 | Profile sweep with mitre | X8.2 |
| MX-18 | Distance-based tessellation density | X8.2 |
| MX-19 | Twisted tower | X11.4 |
| MX-20 | Infinite skyscraper drift | X11.4 |
| MX-21 | Interior mapping | X11.6 |
| MX-22 | Shop signature distance | X12.5 |
| MX-23 | Annealing furniture layout | X13.2 |
| MX-24 | Salon cluster packing | X13.3 |
| MX-25 | Worm tunnels | X16.2 |
| MX-26 | Chamber reverb estimate (Sabine) | X16.4 |
| MX-27 | 2D platform reachability | X17.4 |
| MX-28 | Buoyancy | X18.3 |
| MX-29 | Sequence variety score | X21.2 |
| MX-30 | Impact sound selection | X3.5 |

### X24.2 Sources
[V] = read for this file on 14 Dec 2026. [R] = well-known reference, not re-read for this file; the agent should check the current version before relying on details.

| ID | Source | Used in |
|---|---|---|
| SX-01 [V] | Google Antigravity documentation — Rules: https://antigravity.google/docs/rules.md | X0.3, X0.4 |
| SX-02 [V] | Google Antigravity documentation — Skills: https://antigravity.google/docs/skills | X0.3, X0.5 |
| SX-03 [V] | Gemini API — Speech generation (text-to-speech): https://ai.google.dev/gemini-api/docs/speech-generation | X2.5 |
| SX-04 [V] | Cinevva, "Free Sound Effects and Music for Games (2026)": https://app.cinevva.com/guides/free-sound-effects-music | X3.2 |
| SX-05 [V] | Google, "Introducing Nano Banana Pro": https://blog.google/technology/ai/nano-banana-pro/ and "Build with Nano Banana Pro, our Gemini 3 Pro Image model": https://blog.google/technology/developers/gemini-3-pro-image-developers/ | X4.1 |
| SX-06 [R] | E. Heitz, F. Neyret, "High-Performance By-Example Noise using a Histogram-Preserving Blending Operator", Proc. ACM Comput. Graph. Interact. Tech. 1(2), 2018. https://doi.org/10.1145/3233304 | X4.4, MX-01 |
| SX-07 [R] | W3C, WCAG 2.1 Understanding 2.3.1 "Three Flashes or Below Threshold": https://www.w3.org/WAI/WCAG21/Understanding/three-flashes-or-below-threshold.html | X6.5, X15.7 |
| SX-08 [R] | Rapier physics engine (Dimforge): https://rapier.rs | X18.2 |
| SX-09 [R] | EBU R 128 loudness recommendation and ITU-R BS.1770 measurement: https://tech.ebu.ch/publications/r128 | X2.4, X2.5, X3.4 |
| SX-10 [R] | S. Hillaire, "A Scalable and Production Ready Sky and Atmosphere Rendering Technique", Computer Graphics Forum 39(4), 2020 | X7.2 |
| SX-11 [R] | E. Heitz, J. Dupuy, S. Hill, D. Neubelt, "Real-Time Polygonal-Light Shading with Linearly Transformed Cosines", ACM TOG 35(4), 2016 | X7.2 |
| SX-12 [R] | J. Jimenez et al., "Practical Real-Time Strategies for Accurate Indirect Occlusion" (GTAO), SIGGRAPH 2016 course | X7.2 |
| SX-13 [R] | C. Reynolds, "Flocks, Herds, and Schools: A Distributed Behavioral Model", SIGGRAPH 1987 | MX-11 |
| SX-14 [R] | E. Praun, H. Hoppe, M. Webb, A. Finkelstein, "Real-Time Hatching", SIGGRAPH 2001 (tonal art maps) | MX-06 |
| SX-15 [R] | J. van Dongen, "Interior Mapping", CGI 2008 poster | MX-21 |
| SX-16 [R] | W. C. Sabine, reverberation formula (RT60 = 0.161 V / A) | MX-26 |
| SX-17 [R] | M. Müller et al., "Position Based Dynamics", 2007 | X18.3 |

New sources added by the agent get IDs ≥ SX-50 and a line in this table.

---

*End of the expansion pack. Start with PROMPT X§1.*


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
