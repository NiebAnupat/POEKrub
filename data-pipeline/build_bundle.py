#!/usr/bin/env python3
"""Builds the verified POEKrub NDJSON dictionary bundle and SHA256SUMS.txt."""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
from datetime import datetime, timezone
from pathlib import Path

from extract_items import SEED_ITEMS, write_items_ndjson
from extract_stats import SEED_STATS, write_stats_ndjson


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def build_bundle(data_dir: Path, bundle_dir: Path, version: str = "0.1.0") -> dict[str, object]:
    items_path = data_dir / "items.ndjson"
    stats_path = data_dir / "stats.ndjson"

    items_count = write_items_ndjson(SEED_ITEMS, items_path)
    stats_count = write_stats_ndjson(SEED_STATS, stats_path)

    bundle_dir.mkdir(parents=True, exist_ok=True)
    shutil.copy2(items_path, bundle_dir / "items.ndjson")
    shutil.copy2(stats_path, bundle_dir / "stats.ndjson")

    files = ["items.ndjson", "stats.ndjson"]
    checksums: dict[str, str] = {}
    checksum_lines: list[str] = []
    for name in files:
        digest = sha256_file(bundle_dir / name)
        checksums[name] = digest
        checksum_lines.append(f"{digest}  {name}")

    (bundle_dir / "SHA256SUMS.txt").write_text("\n".join(checksum_lines) + "\n", encoding="utf-8")

    manifest = {
        "version": version,
        "generatedAt": datetime.now(timezone.utc).isoformat(),
        "itemsCount": items_count,
        "statsCount": stats_count,
        "locales": ["en", "th"],
        "checksums": checksums,
    }
    (bundle_dir / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    return manifest


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    parser = argparse.ArgumentParser(description="Build POEKrub data bundle")
    parser.add_argument("--data-dir", type=Path, default=root / "data")
    parser.add_argument("--bundle-dir", type=Path, default=root / "data" / "bundle")
    parser.add_argument("--version", type=str, default="0.1.0")
    args = parser.parse_args()

    manifest = build_bundle(args.data_dir, args.bundle_dir, args.version)
    print(json.dumps(manifest, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
