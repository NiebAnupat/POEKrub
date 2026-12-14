# POEKrub (พีโออีครับ)

Cross-platform companion overlay and price-check suite for **Path of Exile 1 & 2** with **first-class Linux (Wayland/GNOME) support**, Windows, and macOS.

## Features (Five Pillars + OCR)

1. **Pillar 1 — Hover Price Check & Dual Pricing (`Alt+E` / `Ctrl+D`)**
   - Simulated `Ctrl+C` / `Ctrl+Alt+C` item capture across Wayland (`ydotool`, `wtype`, XDG RemoteDesktop Portal), X11, and Win32.
   - Full PoE 1 & 2 parser: Base Type, Rarity, Item Level, Quality, Sockets, Runes, Soul Cores, Implicit/Explicit/Desecrated/Fractured/Crafted mods, and Waystones.
   - Tier 1 embedded SQLite cache (`poe.ninja` / `poe2scout`) + Tier 2 live official Trade API (`trade` / `trade2`) with header-aware Token Bucket rate limiting (`X-Rate-Limit-Ip` / `X-Rate-Limit-Account`), pseudo/weighted-sum queries, and stale/price-fixer filtering.
2. **Pillar 2 — Trade Automation & Stash Highlighting**
   - Real-time `Client.txt` log tailer for incoming/outgoing trade whispers, zone transitions, and party/XP events.
   - One-click floating Trade Macro Bar (`/invite`, `/tradewith`, busy reply, `/kick`, `thanks`), `(x, y)` stash slot highlighter, and live sniper panel.
3. **Pillar 3 — Endgame, Waystone & Mechanic Evaluation**
   - Waystone & Precursor Tablet danger/yield analyzer (reflect, penetration, ailment thresholds, optimal Atlas/Tablet pairings).
   - Regex Preset Builder & in-game search bar injector, plus Ritual tribute/reroll & Expedition remnant helpers.
4. **Pillar 4 — Stash Net Worth & Trade Ledger**
   - SQLite-backed Divine/Exalted/Chaos stash valuation, session drop tracking, and profit-per-hour trade ledger.
5. **Pillar 5 — Progression, PoB2 Diffs & QoL**
   - Path of Building (PoB2) build code import (`Base64 + zlib XML`) with DPS/EHP percentage diffs.
   - Collapsible act-by-act campaign checklists (permanent stat/spirit quest rewards) and crafting/vendor cheat sheets.
6. **OCR Fallback (Non-Copyable UIs)**
   - XDG Desktop Portal + PipeWire screen capture and ONNX/PaddleOCR/Tesseract providers for Ritual tribute windows, Expedition vendors, and currency grids.

## Architecture

- `core/` — Pure, platform-agnostic Rust domain crates (`parser`, `matcher`, `trade-client`, `pricing`, `evaluation`, `log-watcher`).
- `platform/` — OS-specific trait adapters (`input`, `hotkeys`, `clipboard`, `windowing`, `capture`, `ocr`).
- `extensions/gnome-shell-extension/` — Wayland cursor coordinate (`global.get_pointer()`) and window placement D-Bus bridge (`org.poekrub.OverlayBridge`).
- `ui/` — React 19 + TypeScript + Tailwind CSS + Vite overlay frontend.
- `data-pipeline/` — Python 3.12+ offline dictionary pipeline producing `data/items.ndjson` and `data/stats.ndjson` (including `en` & `th` locales).
- `src-tauri/` — Tauri v2 desktop shell wiring `core/`, `platform/`, and `ui/`.

## Quick Verification

```bash
# Build data dictionaries & verify Python tests
python3 -m unittest discover -s data-pipeline/tests -v
python3 data-pipeline/build_bundle.py

# Run Rust workspace tests
cargo test --workspace

# Build UI
cd ui && npm ci && npm run build
```

## Release Pipeline (`POEKrub-Source` -> `POEKrub`)

Releases are built via `.github/workflows/release.yml` or triggered locally via `./scripts/release.sh <version>` using `gh` CLI.
