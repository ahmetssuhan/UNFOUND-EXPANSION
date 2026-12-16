# UNFOUND — Automated Nightly QA Gate (`--qa-nightly` & `--exp2-qa`)

## Command Usage
```powershell
$env:UNFOUND_HOME = "$env:LOCALAPPDATA\UNFOUND-Expansion\profile"
$exe = "$env:LOCALAPPDATA\UNFOUND-Expansion\target\release\unfound.exe"
Start-Process -FilePath $exe -ArgumentList @("--qa-nightly","--out","$env:LOCALAPPDATA\UNFOUND-Expansion\Lab") -Wait -PassThru -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @("--exp2-qa","--out","$env:LOCALAPPDATA\UNFOUND-Expansion\QA") -Wait -PassThru -NoNewWindow
```

## What `--qa-nightly` Verifies
1. Generates the starter `ORIGIN` tile across **all 184 world families (`F-01..F-184`)** and verifies `uf_game::simulation::arrival_route` connectivity (`0` unreachable spawn/gate paths).
2. Computes polygon & object counts across all **24 Parallel Earth megacities (`F-129..F-152`)** (`pe_24cities_tris`, `pe_24cities_objs`).
3. Exercises `uf_game::atlas2` (`spherical_anchor`, `relax_constellation`) over 200 world keys and verifies `EventCatalog` (`73` entries: `EV-001..EV-072 + EV-073 Quiet Window`) under both standard and `calm` modes.

## Latest Verified Output
```
NIGHTLY QA PASS in 1.05s
families_checked=184 bad_families=0
pe_24cities_tris=698872 pe_24cities_objs=90
atlas_nodes=200 events_catalog=73 active_norm=Some(59) active_calm=Some(59)
```
