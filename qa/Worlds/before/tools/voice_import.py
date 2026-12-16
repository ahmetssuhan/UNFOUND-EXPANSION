#!/usr/bin/env python3
"""UNFOUND AI Studio voice import + placeholder spoken English generator (X2.5).

Usage:
  python tools/voice_import.py --generate-placeholders
  python tools/voice_import.py --inbox voice_inbox --out "%LOCALAPPDATA%\\UNFOUND-Expansion\\assets\\audio\\vo"
"""

from __future__ import annotations

import argparse
import os
import pathlib
import subprocess
import sys
import tempfile
import wave
import numpy as np

VO_LINES = [
    ("vo_mom_001", "female", "Honey, dinner's ready! Come before it gets cold!", 0),
    ("vo_mom_001_alt", "female", "Son, dinner's ready! Come before it gets cold!", 0),
    ("vo_mom_002", "female", "Did you hear me? It's getting cold!", 1),
    ("vo_mom_003", "female", "Honey?", -2),
    ("vo_boy_001", "male", "Those I love, and those I don't, will never find me.", -1),
    ("vo_boy_001_loud", "male", "Those I love, and those I don't, will never find me.", 1),
    ("vo_boy_001_alt1", "male", "The ones I love, and the ones I don't, none of them will ever find me.", -1),
    ("vo_boy_001_alt2", "male", "Not the people I love. Not the people I don't. No one will ever find me.", -1),
]


def default_vo_out() -> pathlib.Path:
    local = os.environ.get("LOCALAPPDATA") or tempfile.gettempdir()
    return pathlib.Path(local) / "UNFOUND-Expansion" / "assets" / "audio" / "vo"


def process_wav(src: pathlib.Path, dst: pathlib.Path, pitch_semitones: float = 0.0, lufs: float = -20.0) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(src), "rb") as wf:
        dur = wf.getnframes() / max(1, wf.getframerate())
        if dur < 0.25:
            raise RuntimeError(f"Clip too short ({dur:.2f}s): {src}")

    filters = [
        "silenceremove=start_periods=1:start_threshold=-50dB:start_silence=0.08",
        "areverse",
        "silenceremove=start_periods=1:start_threshold=-50dB:start_silence=0.25",
        "areverse",
        "afade=t=in:ss=0:d=0.01",
    ]
    if abs(pitch_semitones) > 0.05:
        factor = 2.0 ** (pitch_semitones / 12.0)
        filters.append(f"asetrate=48000*{factor:.5f},aresample=48000")
    filters.append(f"loudnorm=I={lufs:.1f}:TP=-1.0:LRA=7")
    cmd = [
        "ffmpeg", "-loglevel", "error", "-y", "-i", str(src),
        "-ac", "1", "-ar", "48000", "-c:a", "pcm_s16le",
        "-af", ",".join(filters), str(dst),
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(f"ffmpeg failed on {src}: {res.stderr}")


def verify_peak_dbfs(wav_path: pathlib.Path) -> tuple[float, float]:
    with wave.open(str(wav_path), "rb") as wf:
        frames = np.frombuffer(wf.readframes(wf.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
        rate = wf.getframerate()
    peak = float(np.max(np.abs(frames))) if len(frames) else 0.0
    rms = float(np.sqrt(np.mean(frames * frames))) if len(frames) else 0.0
    peak_db = 20.0 * np.log10(max(peak, 1e-7))
    rms_db = 20.0 * np.log10(max(rms, 1e-7))
    dur = len(frames) / max(1, rate)
    if peak_db > -0.9:
        raise RuntimeError(f"Peak limit exceeded ({peak_db:.2f} dBFS) in {wav_path}")
    return dur, peak_db


def generate_sapi_wav(text: str, voice_hint: str, rate_delta: int, raw_out: pathlib.Path) -> None:
    raw_out.parent.mkdir(parents=True, exist_ok=True)
    escaped = text.replace("'", "''")
    ps = (
        "Add-Type -AssemblyName System.Speech; "
        "$s = New-Object System.Speech.Synthesis.SpeechSynthesizer; "
        f"$v = ($s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Name -like '*{voice_hint}*' }} | Select-Object -First 1); "
        "if ($v) { $s.SelectVoice($v.VoiceInfo.Name); } "
        f"$s.Rate = {rate_delta}; "
        f"$s.SetOutputToWaveFile('{raw_out}'); "
        f"$s.Speak('{escaped}'); "
        "$s.Dispose();"
    )
    res = subprocess.run(["powershell", "-NoProfile", "-Command", ps], capture_output=True, text=True)
    if res.returncode != 0 or not raw_out.is_file():
        raise RuntimeError(f"SAPI5 generation failed: {res.stderr}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Import AI Studio voice takes or generate spoken English placeholders")
    parser.add_argument("--inbox", type=pathlib.Path, default=pathlib.Path("voice_inbox"))
    parser.add_argument("--out", type=pathlib.Path, default=default_vo_out())
    parser.add_argument("--generate-placeholders", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    out_dir: pathlib.Path = args.out
    takes_dir = out_dir / "takes"
    out_dir.mkdir(parents=True, exist_ok=True)
    takes_dir.mkdir(parents=True, exist_ok=True)

    if args.generate_placeholders:
        with tempfile.TemporaryDirectory() as tmp:
            tmp_dir = pathlib.Path(tmp)
            for vid, gender, text, rate_delta in VO_LINES:
                raw = tmp_dir / f"{vid}_raw.wav"
                hint = "Zira" if gender == "female" else "David"
                generate_sapi_wav(text, hint, rate_delta, raw)
                pitch = -1.0 if vid == "vo_mom_003" else (2.5 if vid.startswith("vo_boy") else 0.0)
                dst = out_dir / f"{vid}.wav"
                process_wav(raw, dst, pitch_semitones=pitch)
                dur, peak_db = verify_peak_dbfs(dst)
                take1 = takes_dir / f"{vid}_take01.wav"
                process_wav(raw, take1, pitch_semitones=pitch)
                print(f"[PLACEHOLDER VO] {vid}: dur={dur:.2f}s peak={peak_db:.2f}dBFS -> {dst}")
        (out_dir / ".placeholder").write_text("SAPI5 spoken English placeholders; replace via voice_inbox/REQUEST.md\n", encoding="utf-8")
        return 0

    wavs = sorted(args.inbox.glob("*.wav")) if args.inbox.exists() else []
    if not wavs:
        print(f"[voice_import] No WAV files in {args.inbox}. Use --generate-placeholders for temporary SAPI5 VO.")
        return 0
    if args.dry_run:
        print(f"[voice_import dry-run] Found {len(wavs)} WAV files.")
        return 0

    placeholder_marker = out_dir / ".placeholder"
    if placeholder_marker.exists():
        placeholder_marker.unlink()

    imported = 0
    for src in wavs:
        stem = src.stem
        pitch = -1.0 if "vo_mom_003" in stem else 0.0
        if "_take" in stem:
            dst = takes_dir / src.name
            process_wav(src, dst, pitch_semitones=pitch)
            dur, peak_db = verify_peak_dbfs(dst)
            base_id = stem.split("_take")[0]
            primary = out_dir / f"{base_id}.wav"
            if stem.endswith("_take01") or not primary.exists():
                process_wav(src, primary, pitch_semitones=pitch)
        else:
            dst = out_dir / src.name
            process_wav(src, dst, pitch_semitones=pitch)
            dur, peak_db = verify_peak_dbfs(dst)
        print(f"[IMPORTED VO] {src.name}: dur={dur:.2f}s peak={peak_db:.2f}dBFS")
        imported += 1

    print(f"Imported {imported} AI Studio voice files into {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
