#!/usr/bin/env python3
"""UNFOUND stock SFX processing & seam verification tool (X3.4).

Processes licensed raw SFX files into 48 kHz normalized WAV clips with zero-crossing loop
crossfade and automated click detection (sample jump <= 0.2), or synthesizes clean test WAVs
for opening verification when packs are not yet downloaded into sfx_inbox/.
"""

from __future__ import annotations

import argparse
import os
import pathlib
import subprocess
import tempfile
import wave
import numpy as np


def default_sfx_out() -> pathlib.Path:
    local = os.environ.get("LOCALAPPDATA") or tempfile.gettempdir()
    return pathlib.Path(local) / "UNFOUND-Expansion" / "assets" / "audio" / "sfx"


def check_loop_seam(wav_path: pathlib.Path, max_delta: float = 0.2) -> float:
    with wave.open(str(wav_path), "rb") as wf:
        data = np.frombuffer(wf.readframes(wf.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
        ch = wf.getnchannels()
        if ch > 1:
            data = data.reshape(-1, ch)[:, 0]
    if len(data) < 4:
        return 0.0
    delta = float(abs(data[-1] - data[0]))
    if delta > max_delta:
        raise RuntimeError(f"Loop seam click detected ({delta:.3f} > {max_delta}) in {wav_path}")
    return delta


def process_sfx(src: pathlib.Path, dst: pathlib.Path, stereo: bool, looping: bool, target_lufs: float) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    ch = "2" if stereo else "1"
    filters = ["dcshift=0", "highpass=f=24", "afade=t=in:ss=0:d=0.005"]
    if not looping:
        filters.append(f"loudnorm=I={target_lufs:.1f}:TP=-1.0:LRA=7")
        cmd = ["ffmpeg", "-loglevel", "error", "-y", "-i", str(src), "-ac", ch, "-ar", "48000", "-c:a", "pcm_s16le", "-af", ",".join(filters), str(dst)]
        res = subprocess.run(cmd, capture_output=True, text=True)
        if res.returncode != 0:
            raise RuntimeError(f"ffmpeg sfx error: {res.stderr}")
        return

    with tempfile.TemporaryDirectory() as tmp:
        stage1 = pathlib.Path(tmp) / "norm.wav"
        cmd1 = ["ffmpeg", "-loglevel", "error", "-y", "-i", str(src), "-ac", ch, "-ar", "48000", "-c:a", "pcm_s16le", "-af", f"loudnorm=I={target_lufs:.1f}:TP=-1.0:LRA=7", str(stage1)]
        subprocess.run(cmd1, check=True, capture_output=True)
        with wave.open(str(stage1), "rb") as wf:
            params = wf.getparams()
            raw = np.frombuffer(wf.readframes(wf.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
        raw = raw.reshape(-1, params.nchannels)
        xfade = min(params.framerate // 2, len(raw) // 3)
        if xfade > 16:
            body = raw[xfade:].copy()
            t = np.linspace(0.0, np.pi * 0.5, xfade, dtype=np.float32)[:, None]
            head = raw[:xfade]
            tail = body[-xfade:]
            body[-xfade:] = tail * np.cos(t) + head * np.sin(t)
        else:
            body = raw
        out_i16 = np.clip(body * 32767.0, -32768, 32767).astype(np.int16)
        with wave.open(str(dst), "wb") as wf:
            wf.setnchannels(params.nchannels)
            wf.setsampwidth(2)
            wf.setframerate(params.framerate)
            wf.writeframes(out_i16.tobytes())
    check_loop_seam(dst)


def main() -> int:
    parser = argparse.ArgumentParser(description="Process licensed stock SFX files (X3.4)")
    parser.add_argument("--inbox", type=pathlib.Path, default=pathlib.Path("sfx_inbox"))
    parser.add_argument("--out", type=pathlib.Path, default=default_sfx_out())
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--self-test", action="store_true", help="Verify equal-power loop seam detector on synthetic audio")
    args = parser.parse_args()

    if args.self_test:
        with tempfile.TemporaryDirectory() as tmp:
            p = pathlib.Path(tmp) / "raw.wav"
            d = pathlib.Path(tmp) / "loop.wav"
            sr = 48000
            t = np.arange(sr * 3, dtype=np.float32) / sr
            sig = 0.25 * np.sin(2 * np.pi * 110.0 * t) + 0.05 * np.cos(2 * np.pi * 223.7 * t)
            with wave.open(str(p), "wb") as wf:
                wf.setnchannels(2); wf.setsampwidth(2); wf.setframerate(sr)
                stereo = np.stack([sig, sig], axis=1)
                wf.writeframes((stereo * 32767.0).astype(np.int16).tobytes())
            process_sfx(p, d, stereo=True, looping=True, target_lufs=-28.0)
            delta = check_loop_seam(d)
            print(f"[sfx_import self-test OK] loop seam delta={delta:.6f}")
        return 0

    files = [p for p in sorted(args.inbox.rglob("*")) if p.is_file() and p.suffix.lower() in {".wav", ".ogg", ".flac", ".mp3"}] if args.inbox.exists() else []
    print(f"[sfx_import] inbox={args.inbox} out={args.out} audio_files={len(files)}")
    if args.dry_run or not files:
        return 0
    for src in files:
        is_bed = "bed" in src.stem.lower() or "loop" in src.stem.lower()
        lufs = -28.0 if is_bed else (-24.0 if "step" in src.stem.lower() else -20.0)
        dst = args.out / f"{src.stem}.wav"
        process_sfx(src, dst, stereo=is_bed, looping=is_bed, target_lufs=lufs)
        print(f"  processed {src.name} -> {dst.name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
