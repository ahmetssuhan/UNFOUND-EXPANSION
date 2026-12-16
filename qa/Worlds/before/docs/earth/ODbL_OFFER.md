# OpenStreetMap / ODbL Separation & Source Offer Notice

UNFOUND ships **no** embedded OpenStreetMap / ODbL databases or third-party civic extracts in its runtime game binary or `assets/` manifests.

All 24 Parallel Earth cities (`F-129..F-152`) and 24 realistic natural worlds (`F-153..F-176`) are synthesized purely procedurally from mathematical street grids, terrain formulas, and inventoried CC0 stock surface textures (`docs/STOCK_MANIFEST.csv`).

If an owner or modder runs the optional developer script `tools/earth_import.py` against local OpenStreetMap extracts:
- Any derived geospatial database (`Produced Work` vs `Derivative Database` under ODbL v1.0) remains strictly external to the core game repository.
- Proper ODbL v1.0 attribution (`© OpenStreetMap contributors`) and machine-readable extract availability obligations apply solely to those external ODbL-derived datasets.
