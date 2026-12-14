#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <version>  (e.g. $0 0.1.0 or $0 v0.1.0)"
  exit 1
fi

RAW_VER="$1"
VERSION="${RAW_VER#v}"
TAG="v${VERSION}"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Error: working tree is not clean. Commit or stash changes before releasing." >&2
  exit 1
fi

echo "==> Bumping version to ${VERSION} across workspace manifests..."
python3 - "$VERSION" <<'PY'
import json
import pathlib
import re
import sys

version = sys.argv[1]
root = pathlib.Path(".")

# 1. Root Cargo.toml workspace version
cargo = root / "Cargo.toml"
cargo_text = cargo.read_text(encoding="utf-8")
cargo_text = re.sub(r'(?m)^version = "[^"]+"', f'version = "{version}"', cargo_text, count=1)
cargo.write_text(cargo_text, encoding="utf-8")

# 2. ui/package.json
pkg_path = root / "ui" / "package.json"
pkg = json.loads(pkg_path.read_text(encoding="utf-8"))
pkg["version"] = version
pkg_path.write_text(json.dumps(pkg, indent=2) + "\n", encoding="utf-8")

# 3. src-tauri/tauri.conf.json
tauri_path = root / "src-tauri" / "tauri.conf.json"
tauri = json.loads(tauri_path.read_text(encoding="utf-8"))
tauri["version"] = version
tauri_path.write_text(json.dumps(tauri, indent=2) + "\n", encoding="utf-8")

# 4. extensions/gnome-shell-extension/metadata.json
ext_path = root / "extensions" / "gnome-shell-extension" / "metadata.json"
ext = json.loads(ext_path.read_text(encoding="utf-8"))
ext["version-name"] = version
ext["version"] = int(ext.get("version", 1)) + 1
ext_path.write_text(json.dumps(ext, indent=2) + "\n", encoding="utf-8")
PY

echo "==> Running Python data pipeline tests and bundle build..."
python3 -m unittest discover -s data-pipeline/tests -v
python3 data-pipeline/build_bundle.py --version "$VERSION"

if command -v cargo >/dev/null 2>&1; then
  echo "==> Running Rust workspace tests..."
  cargo test --workspace --exclude poekrub-app
fi

if command -v npm >/dev/null 2>&1; then
  echo "==> Running UI build check..."
  npm --prefix ui ci
  npm --prefix ui run build
fi

git add Cargo.toml ui/package.json src-tauri/tauri.conf.json extensions/gnome-shell-extension/metadata.json data/
git commit -m "chore(release): bump version to ${TAG}"
git tag -a "$TAG" -m "Release ${TAG}"
git push origin HEAD "$TAG"

if command -v gh >/dev/null 2>&1; then
  echo "==> Watching GitHub Actions release workflow for ${TAG}..."
  gh run watch --exit-status
fi
