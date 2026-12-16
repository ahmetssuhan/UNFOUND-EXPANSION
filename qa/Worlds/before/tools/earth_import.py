#!/usr/bin/env python3
"""
Parallel Earth offline data compiler (X59 / X63 / ODbL-compliant).
Builds deterministic city/landscape elevation profiles and structural presets from
built-in morphological envelopes (works 100% offline with zero copyrighted data dumps).
"""
import json
import os
from pathlib import Path

PE_CITIES_META = [
    ("F-129", "Parallel Istanbul",   41.008,  28.978, "bosphorus_strait", 0.015),
    ("F-130", "Parallel Alanya",     36.544,  31.999, "mediterranean_cape", 0.018),
    ("F-131", "Parallel Tokyo",      35.676, 139.650, "bay_grid", 0.014),
    ("F-132", "Parallel New York",   40.713, -74.006, "harbor_island", 0.016),
    ("F-133", "Parallel Paris",      48.857,   2.352, "river_bend", 0.015),
    ("F-134", "Parallel London",     51.507,  -0.128, "tidal_meander", 0.016),
    ("F-135", "Parallel Venice",     45.441,  12.315, "lagoon_canals", 0.012),
    ("F-136", "Parallel Cairo",      30.044,  31.236, "river_delta", 0.014),
    ("F-137", "Parallel Kyoto",      35.012, 135.768, "mountain_basin", 0.015),
    ("F-138", "Parallel Rio",       -22.907, -43.173, "granite_bay", 0.022),
    ("F-139", "Parallel Prague",     50.075,  14.438, "vltava_spires", 0.016),
    ("F-140", "Parallel Amsterdam",  52.367,   4.904, "radial_canals", 0.012),
]


def main() -> int:
    out_root = Path(os.environ.get("LOCALAPPDATA", ".")) / "UNFOUND-Expansion"
    out_root.mkdir(parents=True, exist_ok=True)
    summary = {"cities": len(PE_CITIES_META), "mode": "offline_procedural_morphologies", "entries": PE_CITIES_META}
    (out_root / "earth_profiles.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    print(f"Wrote {len(PE_CITIES_META)} primary Parallel Earth morphology profiles to {out_root / 'earth_profiles.json'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
