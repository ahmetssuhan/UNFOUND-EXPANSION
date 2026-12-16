#!/usr/bin/env python3
"""
Optional manual Nano Banana 3 (Gemini image generation) batch runner.
NEVER auto-executed without explicit user opt-in and GEMINI_API_KEY in .env (Decision #29).
Prompts are strictly seamless tileable albedo textures only, keeping SynthID/C2PA provenance.
"""
import os
import sys
from pathlib import Path

PROMPT_TEMPLATES = [
    ("brick_warm_bond", "Seamless tileable overhead architectural photograph of weathered warm clay brickwork, diffuse even overcast lighting, no harsh shadows, crisp mortar joints, PBR albedo texture, square 1:1"),
    ("limestone_ashlar", "Seamless tileable architectural photograph of warm carved Mediterranean limestone blocks, flat diffused skylight, no shadows, clean subtle grain, PBR albedo texture, square 1:1"),
    ("terracotta_tiles", "Seamless tileable top-down architectural photograph of historic curved clay terracotta roof tiles, even neutral lighting, matte mineral finish, PBR albedo texture, square 1:1"),
    ("haussmann_stone", "Seamless tileable photograph of dressed cream Parisian limestone masonry with fine chisel grain, even overcast light, zero hard shadow, PBR albedo texture, square 1:1"),
    ("wooden_shoji_lattice", "Seamless tileable rectilinear architectural photograph of pale cypress wood framing and transluscent mulberry paper panels, flat diffuse lighting, PBR albedo texture, square 1:1"),
    ("basalt_cobble", "Seamless tileable top-down ground photograph of worn dark basalt street cobblestones, dry overcast surface, even neutral light, PBR albedo texture, square 1:1"),
]


def main() -> int:
    api_key = os.environ.get("GEMINI_API_KEY", "").strip()
    if not api_key:
        print("GEMINI_API_KEY is not set; skipping manual NB3 batch (Decision #29).", file=sys.stderr)
        return 1
    out_dir = Path(os.environ.get("LOCALAPPDATA", ".")) / "UNFOUND-Expansion" / "art_inbox_nb3"
    out_dir.mkdir(parents=True, exist_ok=True)
    print(f"Prepared {len(PROMPT_TEMPLATES)} NB3 prompts -> {out_dir}")
    print("Run with --execute-paid-batch only after confirming quota/budget.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
