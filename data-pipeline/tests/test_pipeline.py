import json
import sys
import tempfile
import unittest
from pathlib import Path

PIPELINE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(PIPELINE_DIR))

from build_bundle import build_bundle, sha256_file  # noqa: E402
from extract_items import SEED_ITEMS, write_items_ndjson  # noqa: E402
from extract_stats import SEED_STATS, write_stats_ndjson  # noqa: E402


class PipelineTests(unittest.TestCase):
    def test_items_ndjson_has_en_and_th_locales(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "items.ndjson"
            count = write_items_ndjson(SEED_ITEMS, out)
            self.assertEqual(count, len(SEED_ITEMS))
            lines = out.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(lines), len(SEED_ITEMS))
            for line in lines:
                obj = json.loads(line)
                self.assertIn("id", obj)
                self.assertIn("baseType", obj)
                self.assertIn("en", obj["locales"])
                self.assertIn("th", obj["locales"])

    def test_stats_ndjson_contains_pseudo_and_waystone(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "stats.ndjson"
            count = write_stats_ndjson(SEED_STATS, out)
            self.assertEqual(count, len(SEED_STATS))
            rows = [json.loads(line) for line in out.read_text(encoding="utf-8").splitlines()]
            types = {r["type"] for r in rows}
            self.assertIn("pseudo", types)
            self.assertIn("waystone", types)
            self.assertIn("desecrated", types)
            for row in rows:
                self.assertIn("en", row["locales"])
                self.assertIn("th", row["locales"])

    def test_build_bundle_creates_manifest_and_checksums(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            data_dir = Path(tmp) / "data"
            bundle_dir = data_dir / "bundle"
            manifest = build_bundle(data_dir, bundle_dir, version="0.1.0")
            self.assertEqual(manifest["itemsCount"], len(SEED_ITEMS))
            self.assertEqual(manifest["statsCount"], len(SEED_STATS))
            self.assertTrue((bundle_dir / "SHA256SUMS.txt").exists())
            self.assertTrue((bundle_dir / "manifest.json").exists())
            self.assertEqual(
                manifest["checksums"]["items.ndjson"],
                sha256_file(bundle_dir / "items.ndjson"),
            )
            self.assertEqual(
                manifest["checksums"]["stats.ndjson"],
                sha256_file(bundle_dir / "stats.ndjson"),
            )


if __name__ == "__main__":
    unittest.main()
