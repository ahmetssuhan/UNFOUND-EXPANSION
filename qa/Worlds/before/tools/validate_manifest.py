#!/usr/bin/env python3
"""Validate assets/ASSET_MANIFEST.csv completeness, licences, and SHA-256 hashes."""

from __future__ import annotations

import csv
import hashlib
import pathlib
import sys

REQUIRED_COLUMNS = [
    "id",
    "kind",
    "path",
    "source",
    "author",
    "licence",
    "licence_url",
    "source_url",
    "downloaded_on",
    "sha256",
    "notes",
]

INTERNAL_SOURCES = (
    "original",
    "owner-generated",
    "nano banana",
    "google ai studio",
)


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    root = pathlib.Path(__file__).resolve().parent.parent
    assets_dir = root / "assets"
    manifest_path = assets_dir / "ASSET_MANIFEST.csv"

    if not manifest_path.is_file():
        print(f"ERROR: Missing manifest at {manifest_path}", file=sys.stderr)
        return 1

    errors: list[str] = []
    manifest_paths: set[str] = set()
    seen_ids: set[str] = set()

    with manifest_path.open("r", encoding="utf-8", newline="") as f:
        reader = csv.DictReader(f)
        if reader.fieldnames != REQUIRED_COLUMNS:
            print(
                f"ERROR: Manifest header mismatch.\nExpected: {REQUIRED_COLUMNS}\nGot:      {reader.fieldnames}",
                file=sys.stderr,
            )
            return 1

        for row_num, row in enumerate(reader, start=2):
            asset_id = (row.get("id") or "").strip()
            rel_path = (row.get("path") or "").strip().replace("\\", "/")
            source = (row.get("source") or "").strip()
            author = (row.get("author") or "").strip()
            licence = (row.get("licence") or "").strip()
            licence_url = (row.get("licence_url") or "").strip()
            source_url = (row.get("source_url") or "").strip()
            expected_sha = (row.get("sha256") or "").strip().lower()

            if not asset_id:
                errors.append(f"Row {row_num}: empty id")
            elif asset_id in seen_ids:
                errors.append(f"Row {row_num}: duplicate id '{asset_id}'")
            seen_ids.add(asset_id)

            if not rel_path:
                errors.append(f"Row {row_num} ({asset_id}): empty path")
                continue

            if rel_path in manifest_paths:
                errors.append(f"Row {row_num} ({asset_id}): duplicate path '{rel_path}'")
            manifest_paths.add(rel_path)

            if not source:
                errors.append(f"Row {row_num} ({asset_id}): empty source")
            if not author:
                errors.append(f"Row {row_num} ({asset_id}): empty author")
            if not licence:
                errors.append(f"Row {row_num} ({asset_id}): missing licence (forbidden)")

            is_internal = source.lower().startswith(INTERNAL_SOURCES)
            if not is_internal:
                if not licence_url:
                    errors.append(f"Row {row_num} ({asset_id}): external asset missing licence_url")
                if not source_url:
                    errors.append(f"Row {row_num} ({asset_id}): external asset missing source_url")

            disk_path = root / rel_path
            if not disk_path.is_file():
                errors.append(f"Row {row_num} ({asset_id}): file not found on disk: {rel_path}")
                continue

            actual_sha = sha256_file(disk_path)
            if actual_sha != expected_sha:
                errors.append(
                    f"Row {row_num} ({asset_id}): SHA-256 mismatch for {rel_path} "
                    f"(expected {expected_sha}, got {actual_sha})"
                )

    for disk_file in sorted(assets_dir.rglob("*")):
        if not disk_file.is_file() or disk_file == manifest_path:
            continue
        rel = disk_file.relative_to(root).as_posix()
        if rel not in manifest_paths:
            errors.append(f"Unregistered asset file under assets/: {rel}")

    if errors:
        print("ASSET MANIFEST VALIDATION FAILED:", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"ASSET MANIFEST OK: {len(manifest_paths)} files verified.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
