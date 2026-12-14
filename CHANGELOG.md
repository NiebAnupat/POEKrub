# Changelog

All notable changes to **POEKrub (พีโออีครับ)** will be documented in this file.

## [0.1.0] - 2026-12-10

### Added
- Initial monorepo workspace (`core/`, `platform/`, `extensions/`, `ui/`, `data-pipeline/`, `src-tauri/`).
- Offline Python data pipeline generating `items.ndjson` and `stats.ndjson` with English (`en`) and Thai (`th`) localizations plus SHA-256 bundle manifest.
- Core Rust crates: `parser`, `matcher`, `trade-client` (with header-aware Token Bucket rate limiter and pseudo/weighted-sum query builder), `pricing`, `evaluation` (Waystone analyzer, Regex builder, PoB2 diffing, SQLite ledger), and `log-watcher`.
- Platform adapters for Linux (Wayland/GNOME, XDG Portals, `ydotool`/`wtype`, `wl-clipboard`, PipeWire capture, ONNX/Tesseract OCR), X11, and Windows, plus `extensions/gnome-shell-extension`.
- React 19 + TypeScript + Tailwind overlay UI covering all five pillars.
- GitHub Actions CI/CD workflows and `scripts/release.sh` dual-repo publisher via `gh` CLI.
