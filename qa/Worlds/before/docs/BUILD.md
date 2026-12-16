# UNFOUND — Build & Run Guide

## Toolchain & Hardware Environment (Observed)
- **Rust:** `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- **Linker (`.cargo/config.toml`):** `rust-lld.exe` on `x86_64-pc-windows-msvc` (`[build] jobs = 4`)
- **Utilities:** Python 3.13 (`PIL`, `numpy`, `scipy` installed), FFmpeg 9.0.2 (`ffmpeg`, `ffprobe`), Git
- **Hardware Detected:** Intel Core i7-10750H (6C/12T), 16 GB RAM, NVIDIA GeForce RTX 2070 with Max-Q Design (Vulkan), Intel UHD Graphics (DX12)

## Critical Environment Notes (Windows + OneDrive Pictures)
1. **Isolated Cargo Target Directory:**
   Windows Defender Controlled Folder Access (`EnableControlledFolderAccess = 1`) protects `C:\Users\ahmet\OneDrive\Resimler`, causing `cargo` and external binaries to fail with `os error 2` when writing into `target/` inside the workspace. Always set:
   ```powershell
   $env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\UNFOUND-Expansion\target"
   $env:UNFOUND_HOME = "$env:LOCALAPPDATA\UNFOUND-Expansion\profile"
   ```
   A convenience wrapper is provided at `tools/run_cargo.ps1`:
   ```powershell
   .\tools\run_cargo.ps1 test --workspace
   .\tools\run_cargo.ps1 build --release -p unfound
   ```
   *(Never point `UNFOUND_HOME` or `CARGO_TARGET_DIR` to `%LOCALAPPDATA%\UNFOUND\` so the original demo profile and saves remain untouched.)*
2. **Release GUI Subsystem Wait Behaviour in PowerShell:**
   `crates/unfound/src/main.rs` sets `#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]`. In PowerShell 5.1, invoke release CLI modes with `Start-Process -Wait -PassThru -NoNewWindow` (or pipe output) so the shell waits for completion.

## Build, Test & Lab Commands

### Debug & Unit Tests
```powershell
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\UNFOUND-Expansion\target"
$env:UNFOUND_HOME = "$env:LOCALAPPDATA\UNFOUND-Expansion\profile"

cargo test --workspace
cargo run -p unfound -- --demo --seed 161644 --tier 0
```

### Release Build
```powershell
cargo build --release -p unfound
# Output binary: %LOCALAPPDATA%\UNFOUND-Expansion\target\release\unfound.exe
```

### Headless Smoke, Sweep & Baseline Captures
```powershell
$exe = "$env:LOCALAPPDATA\UNFOUND-Expansion\target\release\unfound.exe"
$smoke = "$env:LOCALAPPDATA\UNFOUND-Expansion\lab-smoke"
$base  = "$env:LOCALAPPDATA\UNFOUND-Expansion\baseline"

# Asset manifest check
python tools/validate_manifest.py

# GPU PCG parity & window smoke test (60 frames)
Start-Process -FilePath $exe -ArgumentList @("--parity","--out",$smoke) -Wait -PassThru -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @("--window-smoke","60","--present","--devices") -Wait -PassThru -NoNewWindow

# 15-world portal traversal & 500-genome sweep
Start-Process -FilePath $exe -ArgumentList @("--traverse","15","--out",$smoke) -Wait -PassThru -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @("--sweep","500","--genomes-only","--out",$smoke) -Wait -PassThru -NoNewWindow

# 60-second Phase 0 baseline capture (LOW tier = 0, HIGH tier = 2)
Start-Process -FilePath $exe -ArgumentList @("--baseline","--tier","0","--seconds","60","--out",$base) -Wait -PassThru -NoNewWindow
Start-Process -FilePath $exe -ArgumentList @("--baseline","--tier","2","--seconds","60","--out",$base) -Wait -PassThru -NoNewWindow
```

## Measured Build Times (Observed in Phase 0)
- **Clean `cargo test --workspace` (dev profile + all dependencies):** ~6m 16s compile + ~6s test execution (`6m 53s` total).
- **Incremental `cargo test --workspace` (4 workspace crates modified):** `15.13s` compile (`27s` total).
- **Clean `cargo build --release -p unfound`:** `3m 34s` (`214.74s` total).
