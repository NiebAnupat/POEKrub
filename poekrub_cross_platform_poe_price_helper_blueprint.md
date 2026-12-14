# Project Blueprint: POEKrub (พีโออีครับ) — Cross-Platform PoE Price Check & Helper Overlay

## 1. Project Vision & Goal
Build **POEKrub (พีโออีครับ)**, a modular, cross-platform desktop companion application for Path of Exile (1 & 2) with **first-class Linux (Wayland/GNOME) support** alongside Windows/macOS. **POEKrub** unifies the complete five-pillar overlay feature set—hover-to-price-check (`Alt+E` simulated copy), trade whisper automation, endgame Waystone/Tablet evaluation, stash net-worth tracking, and PoB2 stat diffing—plus screen-scanning OCR helpers for non-copyable UIs into a decoupled, maintainable architecture.

---

## 2. Core Features Specification (Five Functional Pillars + OCR)

### Pillar 1: Item Parsing & Price Checking (Core Hover Workflow)
1. **Hover-to-Price-Check Loop (`Alt+E` / `Ctrl+D`):**
   - Intercepts global hotkey while hovering over an item in-game.
   - Injects a simulated `Ctrl+C` (or `Ctrl+Alt+C` for advanced mod tiers) and reads the structured item text from the system clipboard.
   - Parses Base Type, Rarity, Item Level, Quality, Sockets/Runes/Soul Cores, Implicit/Explicit/Desecrated Mods, and Waystone/Map modifiers.
2. **Dual Pricing Backends:**
   - **Tier 1 — Bulk/Static Snapshot Cache:** Queries `poe.ninja` / `poe2scout` snapshots stored in an embedded local database (`PriceRepository`) for currency, waystones, tablets, uniques, runes, and skill gems in milliseconds without hitting official trade rate limits. Includes text normalization, multi-language translation mapping (`items.ndjson`), and fuzzy string matching.
   - **Tier 2 — Live Official Trade API & Mod Filtering:** Translates parsed affixes via `stats.ndjson` into dynamic JSON queries against `pathofexile.com/api/trade2/...` (and PoE1 trade). Supports toggling individual affixes, scroll-to-filter min/max roll sliders (e.g., 80% tolerance), and **Pseudo / Weighted-Sum Searches** (e.g., total elemental resistances across implicit and explicit slots).
   - **Rate Limiter & Outlier Filtering:** Enforces a Token Bucket limiter that parses `X-Rate-Limit-Ip` / `X-Rate-Limit-Account` headers to prevent HTTP 429 lockouts, normalizes currencies, and filters out stale/price-fixed listings.
3. **Modifier Value & Tier Attribution:**
   - Highlights which specific affixes drive or brick an item's value and displays roll ranges/tiers directly in the overlay tooltip.
4. **Screen Capture & OCR Fallback (For Non-Copyable UIs):**
   - Captures and OCR-scans panels where `Ctrl+C` is unavailable (e.g., Ritual tribute windows, Expedition vendors, Currency exchange grids) using calibrated regions, scroll tracking, and image pre-processing.

### Pillar 2: Trade Automation & Whisper Management
1. **Real-Time `Client.txt` Log Tailer:**
   - Watches PoE's `Client.txt` log file to detect incoming/outgoing trade whispers, zone transitions, and party join/leave events.
2. **One-Click Trade Macro Bar:**
   - Spawns a compact floating action bar when a trade whisper arrives with one-click macros for `/invite`, `/tradewith`, busy replies (`"1 min / in map"`), `/kick`, and `"thanks"`.
3. **Stash Tab & Slot Highlighting:**
   - Parses stash tab names and `(x, y)` grid coordinates from incoming whispers to highlight the exact slot on-screen and auto-copy the item name for stash searching.
4. **In-Overlay Market Browser & Live Sniper:**
   - Embeds saved trade searches, live search audio/visual alerts, and price-fixer blacklisting without requiring Alt+Tab to an external browser.

### Pillar 3: Endgame, Map & Waystone Evaluation
1. **Waystone & Tablet Analyzer:**
   - Evaluates hovered Waystones and Precursor Tablets to flag lethal/bricking modifier combinations (e.g., reflect, penetration, ailment thresholds), estimate juice/yield value, and suggest optimal Atlas Master/Tablet pairings.
2. **Regex Preset Builder & Injector:**
   - Stores reusable regex strings for vendor, stash, and Waystone rolling (filtering out bad mods or highlighting high-value items) and injects them directly into the in-game search bar via hotkeys.
3. **Mechanic Helpers (Ritual & Expedition):**
   - Tracks Ritual tribute/rerolls/deferrals with audio chimes for high-value rewards, and highlights valuable Expedition remnants, logbook factions, and vendor offers.

### Pillar 4: Stash Valuation & Economy Tracking
1. **Net Worth & Session Drop Tracker:**
   - Scans stash tabs via the PoE API (or tracks session deltas) to calculate total Divine/Exalted/Chaos net worth across currency, fragments, and high-value drops.
2. **Trade Ledger & Market History:**
   - Logs completed trades to track session profit per hour alongside historical price and supply trends.

### Pillar 5: Progression, Build & QoL Utilities
1. **Path of Building (PoB2) Stat Diffs:**
   - Compares a hovered or trade-listed item against an imported PoB2 build code to display exact DPS and Effective HP (EHP) percentage changes.
2. **Campaign Checklists, Cheat Sheets & Widgets:**
   - Collapsible act-by-act campaign routing checklists (highlighting permanent stat/spirit quest rewards), quick-reference cheat sheets (crafting odds, omen/essence outcomes, vendor recipes), XP/hour tracker, and session stopwatch.

---

## 3. Recommended Tech Stack & Linux/Wayland Architecture

| Layer | Technology | Rationale & Linux/Wayland Strategy |
| :--- | :--- | :--- |
| **Desktop Shell & Backend** | **Tauri v2 (Rust)** *or* **.NET 8+ (C#) + Photino/Webview** | Lightweight memory footprint, native OS bindings, clean packaging (`AppImage`/`.deb`/Flatpak and Windows `.msi`/`.exe`). |
| **Frontend / Overlay UI** | **React 19 + TypeScript + Tailwind CSS + Vite** | Reactive UI for price tooltips, mod sliders, trade whisper bar, net-worth charts, and cheat sheets. |
| **Global Hotkeys & Input Injection (Linux)** | **XDG GlobalShortcuts Portal** + **`ydotool` / `wtype` / RemoteDesktop Portal** | Solves Wayland's restriction against apps injecting `Ctrl+C` (`SendInput` equivalent) or listening to global keys over fullscreen/gamescope games. |
| **Clipboard Access** | **Wayland Clipboard API (`wl-clipboard`) / X11 / Win32** | Fast, zero-latency read of structured item text immediately after simulated `Ctrl+C`. |
| **Window Positioning & Overlay (Linux)** | **GNOME Shell Companion Extension** + **Docked/Second-Monitor Mode** | Because Wayland blocks client apps from reading cursor coordinates or self-positioning over fullscreen windows, a lightweight **GNOME Shell Extension** reads `global.get_pointer()` on hotkey trigger and positions the overlay window directly at the cursor (with a `--no-overlay` / second-monitor companion mode as a zero-extension fallback). |
| **Screen Capture & OCR (Fallback)** | **XDG Desktop Portal + PipeWire** & **PaddleOCR/RapidOCR (ONNX) / Tesseract** | Used strictly for non-copyable UIs (Ritual/Expedition grids) where clipboard copy is unavailable. |
| **Local Storage & Cache** | **SQLite** + **NDJSON** static dictionaries | Stores `poe.ninja`/`poe2scout` snapshots, trade ledger history, item bases (`items.ndjson`), and stat definitions (`stats.ndjson`). |
| **Offline Data Pipeline** | **Python 3.12+** | Extracts game client strings, trade schemas, and multi-language locales (including Thai `th`) into compact `.ndjson` bundles. |
| **CI/CD & Release Automation** | **GitHub Actions + `gh` CLI** | Dual-repo split (`POEKrub-Source` for private/active development -> `POEKrub` for public releases, binaries, docs, and auto-updater feeds). |

---

## 4. Clean Architecture & Module Boundaries

```text
poekrub/
├── .github/
│   └── workflows/
│       ├── ci.yml                # Unit/integration tests & lint on PR/push
│       └── release.yml           # Cross-platform build & `gh release create` to POEKrub
├── scripts/
│   └── release.sh                # Local/CI release orchestrator using `gh` CLI
├── core/                         # Platform-agnostic domain logic
│   ├── parser/                   # Ctrl+C item text, mod tiers, Waystone & whisper parsers
│   ├── pricing/                  # Two-tier pricing engine (Snapshot + Live Trade + Pseudo mods)
│   ├── trade-client/             # Official trade/trade2 API client + Header-aware Rate Limiter
│   ├── matcher/                  # Normalizer, i18n translator, Fuzzy matcher
│   ├── evaluation/               # Waystone danger rules, PoB2 stat diff calculator, Stash net-worth
│   └── log-watcher/              # Client.txt tailer (whispers, stash coords, XP/zone events)
├── platform/                     # OS-specific adapters (Linux Wayland/GNOME, X11, Windows)
│   ├── input/                    # IInputInjector (ydotool, wtype, RemoteDesktop Portal, Win32)
│   ├── hotkeys/                  # IHotkeyProvider (GlobalShortcuts Portal, GNOME Extension, Win32)
│   ├── clipboard/                # IClipboardProvider (wl-clipboard, xclip, Win32)
│   ├── windowing/                # IOverlayPresenter (GNOME pointer-anchored popup, Second-monitor)
│   ├── capture/                  # IScreenCaptureProvider (PipeWire Portal, X11, WGC)
│   └── ocr/                      # IOcrProvider (ONNX/PaddleOCR, Tesseract)
├── extensions/                   # Optional DE integrations
│   └── gnome-shell-extension/    # Wayland cursor coordinate & window placement bridge
├── ui/                           # React + TypeScript + Tailwind frontend
│   ├── price-overlay/            # Hover tooltip, affix toggles, roll sliders, tier badges
│   ├── trade-bar/                # Whisper macro bar, stash slot highlighter, live sniper
│   ├── trackers/                 # Net worth dashboard, trade ledger, XP/stopwatch widgets
│   └── guides/                   # Waystone/Regex presets, campaign checklist, cheat sheets
└── data-pipeline/                # Python scripts generating items.ndjson & stats.ndjson
```

---

## 5. Dual-Repository Release Pipeline (`POEKrub-Source` -> `POEKrub` via `gh` CLI)

### Repository Topology
1. **`POEKrub-Source` (Development / Source Repo):**
   - Houses full source code, unit/integration tests, `data-pipeline/`, GNOME extension source, and CI/CD workflows.
   - All feature branches, PR checks, and version tags (`v*.*.*`) originate here.
2. **`POEKrub` (Public Distribution / Release Repo):**
   - Serves as the clean public-facing storefront for end users: hosts pre-built binaries, SHA256 checksums, auto-updater manifest (`latest.json`), `README.md`, `CHANGELOG.md`, and issue tracker.

### Automated Release Flow (GitHub Actions + `gh` CLI)
1. **Trigger:** Pushing a semantic version tag (`git tag v0.1.0 && git push origin v0.1.0`) or running `./scripts/release.sh v0.1.0` in `POEKrub-Source`.
2. **Build Matrix (`release.yml`):**
   - **Linux (`ubuntu-latest`):** Builds `POEKrub_<ver>_amd64.AppImage`, `POEKrub_<ver>_amd64.deb`, and packages `poekrub-gnome-extension-<ver>.zip`.
   - **Windows (`windows-latest`):** Builds `POEKrub_<ver>_x64-setup.exe` / `.msi` and portable `.zip`.
   - **Data Bundle:** Packages verified `items.ndjson` + `stats.ndjson` dictionary archive and generates `SHA256SUMS.txt` + auto-updater manifest (`latest.json`).
3. **Cross-Repo Publishing with `gh` CLI:**
   - Authenticates via `GH_TOKEN` (fine-grained PAT with `contents: write` on `POEKrub`).
   - Generates structured release notes via `gh api repos/$SOURCE_REPO/releases/generate-notes`.
   - Syncs public documentation (`README.md`, `CHANGELOG.md`, `docs/`) to `POEKrub` and publishes the release artifacts directly to `POEKrub`:
     ```bash
     gh release create "$VERSION" ./dist/* \
       --repo "<owner>/POEKrub" \
       --title "POEKrub (พีโออีครับ) $VERSION" \
       --notes-file RELEASE_NOTES.md \
       --verify-tag=false
     ```
4. **Local Trigger Helper (`scripts/release.sh`):**
   - Validates clean git working tree, bumps version numbers in sync (`package.json` / `.csproj` / `Cargo.toml` / `metadata.json`), runs local test suite, creates annotated tag, and monitors workflow progress via `gh run watch`.

---

## 6. Phased Implementation Plan (For AI Agent Execution)

### Phase 1: Foundation & Hover Price Check (`Alt+E` -> `Ctrl+C` Loop)
- Set up the `poekrub/` monorepo structure (`core/`, `platform/`, `extensions/`, `ui/`, `data-pipeline/`).
- Build `data-pipeline` to generate English + multi-language (`th`, etc.) `items.ndjson` and `stats.ndjson`.
- Implement `core/parser` (handling PoE2 implicit, explicit, desecrated, rune/soul core blocks) and `core/pricing` (Tier 1 snapshot cache + Tier 2 Trade API with pseudo/weighted-sum queries and strict rate limiting).
- Implement `platform/input`, `platform/clipboard`, `platform/hotkeys`, and `extensions/gnome-shell-extension` so pressing `Alt+E` over an item copies text, queries price, and positions the overlay at the cursor on GNOME/Wayland (plus second-monitor mode).

### Phase 2: Trade Automation & Stash Highlighting
- Implement `core/log-watcher` to tail `Client.txt` for incoming trade whispers and zone changes.
- Build the floating **One-Click Trade Macro Bar** (`/invite`, `/tradewith`, busy reply, `/kick`, `"thanks"`) and visual stash tab `(x, y)` slot highlighter.
- Add in-overlay saved searches, live sniper notifications, and price-fixer blacklisting.

### Phase 3: Endgame Evaluation, Net Worth & PoB2 Integration
- Implement the **Waystone & Precursor Tablet Analyzer** and **Regex Preset Injector**.
- Add **Stash Net-Worth Valuation** and **Trade Ledger / Profit-per-Hour** tracking backed by SQLite.
- Integrate **PoB2 Build Code Import** to compute DPS and EHP percentage diffs on hovered/searched items, alongside collapsible campaign checklists and cheat sheets.

### Phase 4: OCR Fallback, Packaging & Dual-Repo Release Pipeline (`gh` CLI)
- Implement `IScreenCaptureProvider` (PipeWire Portal) and `IOcrProvider` (ONNX/Tesseract) for non-copyable UIs (Ritual, Expedition).
- Add comprehensive unit/integration tests for item parsing, pseudo-stat queries, rate-limiter backoff, and whisper parsing.
- Implement `.github/workflows/ci.yml`, `.github/workflows/release.yml`, and `scripts/release.sh` using `gh` CLI to build Linux (`AppImage`, `.deb`, GNOME extension) + Windows installers and publish releases from `POEKrub-Source` to `POEKrub`.

---

## 7. Prompt Instructions for Your AI Agent
> **Copy and paste this directive when initializing your coding agent:**
> "Read `PROJECT_BLUEPRINT.md` thoroughly. You are building **POEKrub (พีโออีครับ)**, a cross-platform Path of Exile 1 & 2 overlay with first-class Linux (GNOME/Wayland) support, hosted in `POEKrub-Source` and released to `POEKrub` via `gh` CLI. Act as a Senior Systems & Full-Stack Architect. Follow the phased implementation plan strictly, starting with **Phase 1**. Enforce strict separation between `core/` (pure, testable business logic) and `platform/` + `extensions/` (Wayland input injection, clipboard, GlobalShortcuts, and GNOME Shell cursor-anchored window positioning). Before writing code for each phase, propose the exact folder tree, data schemas (`items.ndjson`, `stats.ndjson`, `ParsedItem`, `PriceResult`), and interface contracts (`IInputInjector`, `IClipboardProvider`, `IOverlayPresenter`, `ITradeClient`), then implement with comprehensive unit tests and the `gh` CLI dual-repo release pipeline."