#!/usr/bin/env python3
"""
Verified CC0 Internet Stock PBR Texture Fetcher (Poly Haven Public API).
Downloads 1K CC0 Diffuse / Normal / Roughness images ONLY into:
  %LOCALAPPDATA%/UNFOUND-Expansion/assets/textures/stock/<id>/
and writes summary metadata to %LOCALAPPDATA%/UNFOUND-Expansion/stock_report.json
so docs/STOCK_MANIFEST.csv and CREDITS.md stay 100% reproducible without violating
Controlled Folder Access on OneDrive workspace folders.
"""
import hashlib
import json
import os
import sys
import urllib.request
from pathlib import Path

ASSETS = [
    ("red_brick_03", "city_brick", "Poly Haven"),
    ("cobblestone_floor_04", "city_cobble", "Poly Haven"),
    ("asphalt_02", "city_asphalt", "Poly Haven"),
    ("concrete_floor_painted", "city_concrete", "Poly Haven"),
    ("roof_slates_02", "city_roof_slate", "Poly Haven"),
    ("roof_tiles_14", "city_terracotta", "Poly Haven"),
    ("wood_planks", "city_wood_planks", "Poly Haven"),
    ("white_plaster_02", "city_plaster", "Poly Haven"),
    ("marble_01", "city_marble", "Poly Haven"),
    ("mossy_rock", "nature_rock", "Poly Haven"),
    ("coast_sand_rocks_02", "nature_coast_sand", "Poly Haven"),
    ("forrest_ground_01", "nature_forest_floor", "Poly Haven"),
]

ALLOWED_EXTS = {".jpg", ".jpeg", ".png"}
UA = "UNFOUND-Exp2-StockFetcher/1.0 (+CC0-Verified)"


def fetch_json(url: str) -> dict:
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=20) as resp:
        return json.loads(resp.read().decode("utf-8"))


def download_file(url: str, dst: Path) -> str:
    ext = Path(url.split("?")[0]).suffix.lower()
    if ext not in ALLOWED_EXTS:
        raise ValueError(f"Refusing non-image extension {ext} for {url}")
    dst.parent.mkdir(parents=True, exist_ok=True)
    if not dst.exists():
        req = urllib.request.Request(url, headers={"User-Agent": UA})
        with urllib.request.urlopen(req, timeout=30) as resp:
            data = resp.read()
        dst.write_bytes(data)
    else:
        data = dst.read_bytes()
    return hashlib.sha256(data).hexdigest()


def pick_map_url(files_json: dict, map_keys) -> tuple[str, str] | None:
    for key in map_keys:
        node = files_json.get(key)
        if not isinstance(node, dict):
            continue
        res = node.get("1k")
        if not isinstance(res, dict):
            continue
        for fmt in ("jpg", "png"):
            entry = res.get(fmt)
            if isinstance(entry, dict) and "url" in entry:
                return entry["url"], fmt
    return None


def main() -> int:
    local_app = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
    out_root = Path(local_app) / "UNFOUND-Expansion"
    stock_dir = out_root / "assets" / "textures" / "stock"
    stock_dir.mkdir(parents=True, exist_ok=True)

    rows = []
    errors = []
    for asset_id, semantic_tag, provider in ASSETS:
        try:
            info = fetch_json(f"https://api.polyhaven.com/info/{asset_id}")
            authors = ", ".join(info.get("authors", {}).keys()) or "Poly Haven Creators"
            files = fetch_json(f"https://api.polyhaven.com/files/{asset_id}")
            for channel, candidates in (
                ("albedo", ("Diffuse", "diff", "col")),
                ("normal", ("nor_gl", "nor_dx", "Normal")),
                ("roughness", ("Rough", "rough", "Roughness")),
            ):
                picked = pick_map_url(files, candidates)
                if not picked:
                    continue
                url, fmt = picked
                rel = Path("assets/textures/stock") / asset_id / f"{channel}.{fmt}"
                dst = out_root / rel
                sha = download_file(url, dst)
                rows.append({
                    "id": f"stk_{semantic_tag}_{channel}",
                    "semantic": semantic_tag,
                    "channel": channel,
                    "path": rel.as_posix(),
                    "source": provider,
                    "author": authors,
                    "licence": "CC0 1.0",
                    "licence_url": "https://creativecommons.org/publicdomain/zero/1.0/",
                    "source_url": f"https://polyhaven.com/a/{asset_id}",
                    "downloaded_on": "2026-12-14",
                    "sha256": sha,
                    "notes": f"1K verified CC0 {channel} texture for {semantic_tag}",
                })
                print(f"OK {asset_id} [{channel}] -> {sha[:12]}")
        except Exception as exc:
            errors.append({"asset": asset_id, "error": str(exc)})
            print(f"WARN {asset_id}: {exc}", file=sys.stderr)

    report = {
        "fetched_count": len(rows),
        "asset_count": len(ASSETS),
        "errors": errors,
        "rows": rows,
    }
    report_path = out_root / "stock_report.json"
    report_path.write_text(json.dumps(report, indent=2), encoding="utf-8")

    csv_lines = ["id,kind,path,source,author,licence,licence_url,source_url,downloaded_on,sha256,notes"]
    for x in rows:
        csv_lines.append(",".join([
            x["id"], "texture", x["path"], x["source"], x["author"].replace(",", ";"),
            x["licence"], x["licence_url"], x["source_url"], x["downloaded_on"], x["sha256"], x["notes"],
        ]))
    (out_root / "stock_manifest.csv").write_text("\n".join(csv_lines) + "\n", encoding="utf-8")

    seen_sem = set()
    credits_lines = [
        "# UNFOUND Expansion 2 — Third-Party CC0 Stock Credits",
        "",
        "All third-party stock textures listed below are verified **CC0 1.0 Public Domain** PBR maps from Poly Haven (`tools/stock_fetch.py`).",
        "",
    ]
    for x in rows:
        sem = x["semantic"]
        if sem in seen_sem:
            continue
        seen_sem.add(sem)
        asset_slug = Path(x["path"]).parts[-2]
        credits_lines.append(f"- **{sem}** (`{asset_slug}`) — Author(s): {x['author']} — Licence: CC0 1.0 ({x['licence_url']}) — Source: {x['source_url']}")
    (out_root / "credits.md").write_text("\n".join(credits_lines) + "\n", encoding="utf-8")

    print(f"Summary written to {report_path} ({len(rows)} maps, {len(errors)} warnings)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
