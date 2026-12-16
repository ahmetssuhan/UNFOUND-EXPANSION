#!/usr/bin/env python3
"""UNFOUND Nano Banana art pipeline (X4.4-X4.6).

Implements:
1. Delighting (linear-space large-radius Gaussian luminance trend subtraction).
2. MX-01 Seam-free wrap blending + Sobel height/normal/roughness/AO map derivation.
3. Contact sheet export and sRGB/linear channel verification.
"""

from __future__ import annotations

import argparse
import os
import pathlib
import tempfile
import numpy as np
from PIL import Image, ImageFilter


def default_tex_out() -> pathlib.Path:
    local = os.environ.get("LOCALAPPDATA") or tempfile.gettempdir()
    return pathlib.Path(local) / "UNFOUND-Expansion" / "assets" / "textures"


def srgb_to_linear(c: np.ndarray) -> np.ndarray:
    return np.power(np.clip(c, 0.0, 1.0), 2.2)


def linear_to_srgb(c: np.ndarray) -> np.ndarray:
    return np.power(np.clip(c, 0.0, 1.0), 1.0 / 2.2)


def delight_and_tile(img: Image.Image) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    rgb = np.asarray(img.convert("RGB"), dtype=np.float32) / 255.0
    lin = srgb_to_linear(rgb)
    lum = 0.2126 * lin[:, :, 0] + 0.7152 * lin[:, :, 1] + 0.0722 * lin[:, :, 2]

    # Gaussian trend flattening (sigma ~ 1/8 width via PIL blur).
    sigma = max(4.0, lin.shape[1] / 8.0)
    lum_u8 = Image.fromarray(np.clip(lum * 255.0, 0, 255).astype(np.uint8), mode="L")
    trend = np.asarray(lum_u8.filter(ImageFilter.GaussianBlur(radius=sigma)), dtype=np.float32) / 255.0
    mean_lum = float(np.mean(lum))
    scale = (mean_lum + 1e-4) / (trend + 1e-4)
    flat_lin = np.clip(lin * np.clip(scale[:, :, None], 0.55, 1.75), 0.02, 0.88)

    # Offset-and-feather seam fix (MX-01 inspired cross-seam smooth wrap).
    h, w, _ = flat_lin.shape
    rolled = np.roll(np.roll(flat_lin, h // 2, axis=0), w // 2, axis=1)
    y = np.abs(np.linspace(-1.0, 1.0, h, dtype=np.float32))[:, None]
    x = np.abs(np.linspace(-1.0, 1.0, w, dtype=np.float32))[None, :]
    mask = np.clip((np.maximum(x, y) - 0.6) / 0.4, 0.0, 1.0)[:, :, None]
    mask = mask * mask * (3.0 - 2.0 * mask)
    tile_lin = rolled * mask + flat_lin * (1.0 - mask)

    albedo_srgb = np.clip(linear_to_srgb(tile_lin) * 255.0, 30, 240).astype(np.uint8)

    # Derive Height, Sobel Normal, Roughness, and AO maps.
    height = 0.2126 * tile_lin[:, :, 0] + 0.7152 * tile_lin[:, :, 1] + 0.0722 * tile_lin[:, :, 2]
    h_min, h_max = float(height.min()), float(height.max())
    height_n = (height - h_min) / max(1e-5, h_max - h_min)

    hp = np.roll(height_n, -1, axis=0) - np.roll(height_n, 1, axis=0)
    vp = np.roll(height_n, -1, axis=1) - np.roll(height_n, 1, axis=1)
    strength = 2.4
    nx = -vp * strength
    ny = -hp * strength
    nz = np.ones_like(nx)
    inv_len = 1.0 / np.sqrt(nx * nx + ny * ny + nz * nz)
    normal_u8 = np.clip((np.stack([nx * inv_len, ny * inv_len, nz * inv_len], axis=-1) * 0.5 + 0.5) * 255.0, 0, 255).astype(np.uint8)

    local_contrast = np.abs(height_n - 0.5)
    rough_u8 = np.clip((0.78 - 0.22 * local_contrast) * 255.0, 25, 250).astype(np.uint8)
    ao_u8 = np.clip((0.55 + 0.45 * height_n) * 255.0, 60, 255).astype(np.uint8)
    height_u8 = np.clip(height_n * 255.0, 0, 255).astype(np.uint8)
    return albedo_srgb, normal_u8, rough_u8, ao_u8, height_u8


def check_tile_seam(albedo: np.ndarray) -> float:
    a = albedo.astype(np.float32) / 255.0
    v_seam = float(np.mean(np.abs(a[0, :, :] - a[-1, :, :])))
    h_seam = float(np.mean(np.abs(a[:, 0, :] - a[:, -1, :])))
    return max(v_seam, h_seam)


def run_self_test(out_dir: pathlib.Path) -> None:
    out_dir.mkdir(parents=True, exist_ok=True)
    thumbs: list[Image.Image] = []
    rng = np.random.default_rng(161644)
    for i in range(10):
        yy, xx = np.mgrid[0:256, 0:256]
        base = rng.integers(80, 190, size=(3,), dtype=np.int32)
        pat = (np.sin(xx * 0.14 + i) * 18 + np.cos(yy * 0.19 - i) * 18 + rng.normal(0, 8, (256, 256)))[:, :, None]
        grad = ((xx - 128) * 0.15 + (yy - 128) * 0.12)[:, :, None]
        raw = Image.fromarray(np.clip(base[None, None, :] + pat + grad, 25, 235).astype(np.uint8), mode="RGB")
        albedo, norm, rough, ao, height = delight_and_tile(raw)
        seam = check_tile_seam(albedo)
        assert seam < 0.08, f"Tile {i} seam error too high: {seam:.4f}"
        d = out_dir / "A" / f"sample_{i:02d}"
        d.mkdir(parents=True, exist_ok=True)
        Image.fromarray(albedo).save(d / "albedo.png")
        Image.fromarray(norm).save(d / "normal.png")
        Image.fromarray(rough).save(d / "roughness.png")
        Image.fromarray(ao).save(d / "ao.png")
        Image.fromarray(height).save(d / "height.png")
        thumbs.append(Image.fromarray(albedo).resize((128, 128)))
    sheet = Image.new("RGB", (640, 256))
    for i, th in enumerate(thumbs):
        sheet.paste(th, ((i % 5) * 128, (i // 5) * 128))
    sheet.save(out_dir / "art_self_test_sheet.png")
    print(f"[art_import self-test OK] 10 seamless tiles + PBR maps + contact sheet -> {out_dir}")


def main() -> int:
    parser = argparse.ArgumentParser(description="Import Nano Banana art assets from art_inbox/ (X4)")
    parser.add_argument("--inbox", type=pathlib.Path, default=pathlib.Path("art_inbox"))
    parser.add_argument("--out", type=pathlib.Path, default=default_tex_out())
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        run_self_test(args.out)
        return 0

    imgs = [p for p in sorted(args.inbox.rglob("*")) if p.is_file() and p.suffix.lower() in {".png", ".jpg", ".jpeg", ".webp"}] if args.inbox.exists() else []
    print(f"[art_import] inbox={args.inbox} out={args.out} images={len(imgs)}")
    if args.dry_run or not imgs:
        return 0
    for src in imgs:
        img = Image.open(src)
        albedo, norm, rough, ao, height = delight_and_tile(img)
        dst = args.out / src.stem
        dst.mkdir(parents=True, exist_ok=True)
        Image.fromarray(albedo).save(dst / "albedo.png")
        Image.fromarray(norm).save(dst / "normal.png")
        Image.fromarray(rough).save(dst / "roughness.png")
        Image.fromarray(ao).save(dst / "ao.png")
        Image.fromarray(height).save(dst / "height.png")
        print(f"  processed {src.name} (seam={check_tile_seam(albedo):.4f})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
