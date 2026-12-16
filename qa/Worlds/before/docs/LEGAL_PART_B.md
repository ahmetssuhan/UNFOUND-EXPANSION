# UNFOUND Expansion 2 — Legal, Licence & Attribution Notice (Part B)

## 1. Verified CC0 Stock PBR Textures (`tools/stock_fetch.py`)
- All 36 downloaded 1K PBR map files (12 Poly Haven sets: albedo diffuse, normal OpenGL, roughness/ARM) carry verified **CC0 1.0 Universal (Public Domain)** status via Poly Haven's JSON metadata API.
- Full per-file URLs, Poly Haven slugs, download dates, and SHA-256 digests are recorded in [`docs/STOCK_MANIFEST.csv`](../STOCK_MANIFEST.csv) and credited in [`CREDITS.md`](../CREDITS.md).
- Because Windows Defender Controlled Folder Access (`EnableControlledFolderAccess = 1`) blocks external CLI writes into `OneDrive\Resimler`, fetched stock binaries reside cleanly in `%LOCALAPPDATA%\UNFOUND-Expansion\assets\textures\stock\` and are indexed at runtime by `uf_render::stock::StockTextureIndex::scan_default()`.

## 2. Clean-Room & Trademark Policy
- **Parallel Earth Cities & Places (`F-129..F-176`):** All parallel cities (`Parallel Istanbul`, `Parallel Alanya`, `Parallel Tokyo`, `Parallel New York`, `Parallel Paris`, etc.) and realistic biomes are procedurally synthesized using public civic motifs and invented street/shop names.
- **Zero Commercial Trademarks:** No real corporate brand names, commercial signage, copyrighted logos, or real-person names appear in any world, crowd agent, vehicle, UI string, or texture.
- **Invented Crowd Names:** `gen_city::crowd` enforces an explicit blocklist against real/famous names when generating procedural pedestrian identifiers.

## 3. Nano Banana 3 & External Media Tooling (`tools/nb3_batch.py`)
- `tools/nb3_batch.py`, `tools/texture_factory.py`, `art_inbox/nb3/REQUESTS.md`, `art_inbox/REQUEST_2.md`, `voice_inbox/REQUEST_2.md`, and `sfx_inbox/REQUEST_2.md` are prepared for optional manual owner asset drops.
- No generative API keys are stored in the repository; all Expansion 2 shipping behavior runs 100% deterministically in offline clean Rust + verified CC0 stock assets.

## 4. OpenStreetMap / ODbL Separation Policy (`docs/earth/ODbL_OFFER.md`)
- `tools/earth_import.py` is strictly optional tooling for custom user civic footprint experiments; core UNFOUND world generation uses zero embedded ODbL map databases.
