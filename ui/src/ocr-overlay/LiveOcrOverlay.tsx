import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  BellRing,
  Crosshair,
  Eye,
  Minimize2,
  MousePointerClick,
  Play,
  RefreshCw,
  ScanText,
  Square,
  Volume2,
  X,
} from 'lucide-react';
import type { CaptureRegion, OcrPricedItem } from '../types/poekrub';

interface LiveOcrOverlayProps {
  locale: 'en' | 'th';
  league: string;
  hudActive: boolean;
  onHudActiveChange: (active: boolean) => void;
}

const REGION_STORAGE_KEY = 'poekrub.ocr.region.v1';

const DEFAULT_REGION: CaptureRegion = {
  x: 240,
  y: 160,
  width: 680,
  height: 460,
};

const SAMPLE_LINES = [
  '20x Chaos Orb',
  '12x Exalted Orb',
  'Divine Orb 3,450',
  'Uncut Spirit Gem (Level 20)',
  'Soul Core of Azcapa',
];

function playHighValueChime() {
  try {
    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;
    const ctx = new AudioCtx();
    const now = ctx.currentTime;
    [659.25, 880, 1174.66].forEach((freq, i) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(freq, now + i * 0.08);
      gain.gain.setValueAtTime(0.08, now + i * 0.08);
      gain.gain.exponentialRampToValueAtTime(0.001, now + i * 0.08 + 0.25);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now + i * 0.08);
      osc.stop(now + i * 0.08 + 0.26);
    });
  } catch {
    // Ignore audio errors if blocked
  }
}

export const LiveOcrOverlay: React.FC<LiveOcrOverlayProps> = ({
  locale,
  league,
  hudActive,
  onHudActiveChange,
}) => {
  const [region, setRegion] = useState<CaptureRegion>(() => {
    try {
      const raw = localStorage.getItem(REGION_STORAGE_KEY);
      if (raw) return JSON.parse(raw) as CaptureRegion;
    } catch {
      // ignore
    }
    return DEFAULT_REGION;
  });
  const [calibratingOnGame, setCalibratingOnGame] = useState(false);
  const [clickThrough, setClickThrough] = useState(false);
  const [dragStart, setDragStart] = useState<{ x: number; y: number } | null>(null);
  const [dragCurrent, setDragCurrent] = useState<{ x: number; y: number } | null>(null);
  const [autoScan, setAutoScan] = useState(false);
  const [chimeEnabled, setChimeEnabled] = useState(true);
  const [thresholdEx, setThresholdEx] = useState(50);
  const [statusMsg, setStatusMsg] = useState(
    'Ready — Click "Calibrate on Game" to draw a box over PoE, then "Launch Overlay HUD"',
  );
  const [items, setItems] = useState<OcrPricedItem[]>([
    {
      raw_text: '20x Chaos Orb',
      matched_name: 'Chaos Orb',
      localized_name_th: 'ลูกแก้วเคออส (Chaos Orb)',
      stack_count: 20,
      unit_exalted: 1.5,
      total_exalted: 30,
      total_divine: 0.25,
      is_high_value: false,
      source: 'seeded-baseline',
    },
    {
      raw_text: 'Divine Orb 3,450',
      matched_name: 'Divine Orb',
      localized_name_th: 'ลูกแก้วดิไวน์ (Divine Orb)',
      stack_count: 1,
      unit_exalted: 120,
      total_exalted: 120,
      total_divine: 1.0,
      is_high_value: true,
      tribute_cost: 3450,
      source: 'seeded-baseline',
    },
  ]);

  useEffect(() => {
    try {
      localStorage.setItem(REGION_STORAGE_KEY, JSON.stringify(region));
    } catch {
      // ignore
    }
  }, [region]);

  const setWindowOverlay = async (enabled: boolean, passThrough: boolean) => {
    try {
      await invoke('set_overlay_hud_mode', {
        enabled,
        clickThrough: passThrough,
      });
    } catch {
      // Ignore in browser preview
    }
  };

  const enterCalibration = async () => {
    setCalibratingOnGame(true);
    onHudActiveChange(true);
    setClickThrough(false);
    await setWindowOverlay(true, false);
  };

  const exitOverlay = async () => {
    setCalibratingOnGame(false);
    setClickThrough(false);
    onHudActiveChange(false);
    await setWindowOverlay(false, false);
  };

  const launchHud = async () => {
    setCalibratingOnGame(false);
    onHudActiveChange(true);
    await setWindowOverlay(true, clickThrough);
  };

  const toggleClickThrough = async () => {
    const next = !clickThrough;
    setClickThrough(next);
    await setWindowOverlay(true, next);
  };

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && (hudActive || calibratingOnGame)) {
        void exitOverlay();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  });

  const applyScannedResults = (results: OcrPricedItem[]) => {
    setItems(results);
    if (chimeEnabled && results.some((r) => r.is_high_value)) {
      playHighValueChime();
    }
  };

  const handleSyncPrices = async () => {
    setStatusMsg('Syncing live snapshots from poe2scout / poe.ninja...');
    try {
      const count = await invoke<number>('refresh_price_snapshots', { league });
      setStatusMsg(`Synced ${count} price entries for ${league}`);
    } catch {
      setStatusMsg('Snapshot sync running in offline preview mode');
    }
  };

  const handleScanNow = async () => {
    try {
      const results = await invoke<OcrPricedItem[]>('scan_live_ocr_prices', {
        region,
        league,
        highValueThresholdEx: thresholdEx,
      });
      applyScannedResults(results);
      setStatusMsg(`Scanned ${results.length} rows at (${region.x}, ${region.y})`);
    } catch (err) {
      setStatusMsg(`Capture/OCR: ${String(err)}`);
    }
  };

  const handleTestSample = async () => {
    try {
      const results = await invoke<OcrPricedItem[]>('price_ocr_lines', {
        lines: SAMPLE_LINES,
        league,
        highValueThresholdEx: thresholdEx,
      });
      applyScannedResults(results);
      setStatusMsg(`Priced ${results.length} sample OCR rows`);
    } catch {
      setStatusMsg('Preview sample loaded');
    }
  };

  useEffect(() => {
    if (!autoScan) return;
    const id = window.setInterval(() => {
      void handleScanNow();
    }, 2500);
    return () => window.clearInterval(id);
  });

  // 1. Fullscreen Transparent On-Game Calibration Mode
  if (calibratingOnGame) {
    return (
      <div
        onMouseDown={(e) => {
          const pt = { x: Math.round(e.clientX), y: Math.round(e.clientY) };
          setDragStart(pt);
          setDragCurrent(pt);
        }}
        onMouseMove={(e) => {
          if (!dragStart) return;
          setDragCurrent({ x: Math.round(e.clientX), y: Math.round(e.clientY) });
        }}
        onMouseUp={() => {
          if (!dragStart || !dragCurrent) return;
          const x = Math.min(dragStart.x, dragCurrent.x);
          const y = Math.min(dragStart.y, dragCurrent.y);
          const width = Math.max(80, Math.abs(dragCurrent.x - dragStart.x));
          const height = Math.max(80, Math.abs(dragCurrent.y - dragStart.y));
          setRegion({ x, y, width, height });
          setDragStart(null);
          setDragCurrent(null);
          setCalibratingOnGame(false);
          setStatusMsg(`Saved game region (${x}, ${y}, ${width}x${height})`);
        }}
        className="fixed inset-0 z-50 cursor-crosshair select-none bg-black/15"
      >
        <div className="pointer-events-none fixed left-1/2 top-6 -translate-x-1/2 rounded-full border border-amber-400/70 bg-slate-950/90 px-4 py-2 text-xs font-semibold text-amber-200 shadow-2xl">
          Drag a box over the in-game Currency Exchange / Ritual list (Press ESC to cancel)
        </div>
        <button
          onClick={(e) => {
            e.stopPropagation();
            void exitOverlay();
          }}
          className="fixed right-6 top-6 inline-flex items-center gap-1 rounded-lg bg-rose-600/90 px-3 py-1.5 text-xs font-semibold text-white"
        >
          <X className="h-3.5 w-3.5" /> Cancel
        </button>

        {dragStart && dragCurrent && (
          <div
            className="pointer-events-none fixed border-2 border-emerald-400 bg-emerald-400/15"
            style={{
              left: Math.min(dragStart.x, dragCurrent.x),
              top: Math.min(dragStart.y, dragCurrent.y),
              width: Math.abs(dragCurrent.x - dragStart.x),
              height: Math.abs(dragCurrent.y - dragStart.y),
            }}
          />
        )}
      </div>
    );
  }

  // 2. Transparent Overlay HUD Mode (Floating directly over the game)
  if (hudActive) {
    const panelLeft = Math.min(
      Math.max(16, region.x + region.width + 14),
      Math.max(16, window.innerWidth - 360),
    );
    const panelTop = Math.max(16, Math.min(region.y, window.innerHeight - 360));

    return (
      <div className="fixed inset-0 pointer-events-none">
        {/* Calibrated box outline */}
        <div
          className="fixed rounded border border-dashed border-amber-400/45"
          style={{
            left: region.x,
            top: region.y,
            width: region.width,
            height: region.height,
          }}
        />

        {/* Floating Control Pill */}
        <div className="pointer-events-auto fixed left-4 top-4 flex flex-wrap items-center gap-1.5 rounded-full border border-amber-500/40 bg-slate-950/85 px-3 py-1.5 text-xs shadow-2xl backdrop-blur">
          <span className="font-bold text-poe-gold">POEKrub HUD</span>
          <button
            onClick={handleScanNow}
            className="rounded-full bg-emerald-600/80 px-2.5 py-0.5 font-semibold text-white hover:bg-emerald-500"
          >
            Scan
          </button>
          <button
            onClick={() => setAutoScan((v) => !v)}
            className={`rounded-full px-2.5 py-0.5 font-semibold ${
              autoScan ? 'bg-rose-600 text-white' : 'bg-slate-800 text-slate-200'
            }`}
          >
            {autoScan ? 'Stop' : 'Auto'}
          </button>
          <button
            onClick={enterCalibration}
            className="rounded-full bg-slate-800 px-2.5 py-0.5 text-amber-200 hover:bg-slate-700"
          >
            Recalibrate
          </button>
          <button
            onClick={toggleClickThrough}
            className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 ${
              clickThrough ? 'bg-indigo-600 text-white' : 'bg-slate-800 text-slate-300'
            }`}
            title="Enable click-through so mouse clicks hit PoE underneath (Esc exits HUD)"
          >
            <MousePointerClick className="h-3 w-3" />
            {clickThrough ? 'Pass-Through ON' : 'Pass-Through OFF'}
          </button>
          <button
            onClick={exitOverlay}
            className="inline-flex items-center gap-1 rounded-full bg-rose-700/80 px-2.5 py-0.5 text-white hover:bg-rose-600"
          >
            <Minimize2 className="h-3 w-3" /> Dashboard
          </button>
        </div>

        {/* Floating Price Badges docked beside the calibrated game panel */}
        <div
          className="pointer-events-auto fixed w-80 space-y-1.5 rounded-xl border border-amber-500/35 bg-slate-950/85 p-2.5 shadow-2xl backdrop-blur"
          style={{ left: panelLeft, top: panelTop }}
        >
          <div className="flex items-center justify-between text-[11px] text-slate-400">
            <span>Live Prices ({items.length})</span>
            <span className="truncate max-w-[180px]">{statusMsg}</span>
          </div>
          {items.map((item, idx) => {
            const label =
              locale === 'th' && item.localized_name_th
                ? item.localized_name_th
                : item.matched_name;
            return (
              <div
                key={`${item.raw_text}-${idx}`}
                className={`flex items-center justify-between rounded-lg border px-2.5 py-1.5 text-xs ${
                  item.is_high_value
                    ? 'border-amber-400/70 bg-amber-500/20'
                    : 'border-slate-800 bg-slate-900/80'
                }`}
              >
                <div className="truncate pr-2">
                  <span className="mr-1.5 font-mono text-[11px] text-slate-300">
                    {item.stack_count}x
                  </span>
                  <span className="font-semibold text-slate-100">{label}</span>
                </div>
                <div className="shrink-0 text-right font-bold text-poe-divine">
                  {item.total_exalted.toFixed(1)} Ex
                  {item.stack_count > 1 && (
                    <span className="ml-1 text-[10px] font-normal text-slate-400">
                      ({item.unit_exalted.toFixed(1)})
                    </span>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>
    );
  }

  // 3. Normal Dashboard Config View
  return (
    <div className="space-y-4">
      <div className="rounded-xl border border-amber-500/30 bg-poe-panel p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 className="flex items-center gap-2 text-sm font-bold text-poe-gold">
              <ScanText className="h-4 w-4" /> Live OCR Price Overlay (Non-Intrusive Mode)
            </h2>
            <p className="text-xs text-slate-400">
              1) Calibrate on Game → 2) Launch Overlay HUD → 3) Scan / Auto Live over PoE
            </p>
          </div>

          <div className="flex flex-wrap gap-2">
            <button
              onClick={handleSyncPrices}
              className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs font-medium text-sky-300 hover:bg-slate-800"
            >
              <RefreshCw className="h-3.5 w-3.5" /> Sync Prices
            </button>
            <button
              onClick={enterCalibration}
              className="inline-flex items-center gap-1 rounded-lg border border-amber-500/40 bg-amber-500/15 px-3 py-1.5 text-xs font-semibold text-amber-200 hover:bg-amber-500/25"
            >
              <Crosshair className="h-3.5 w-3.5" /> Calibrate on Game
            </button>
            <button
              onClick={launchHud}
              className="inline-flex items-center gap-1 rounded-lg bg-amber-500 px-3 py-1.5 text-xs font-bold text-black hover:bg-amber-400"
            >
              <Eye className="h-3.5 w-3.5" /> Launch Overlay HUD
            </button>
            <button
              onClick={handleScanNow}
              className="inline-flex items-center gap-1 rounded-lg bg-emerald-600/80 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
            >
              <ScanText className="h-3.5 w-3.5" /> Scan Now
            </button>
            <button
              onClick={() => setAutoScan((v) => !v)}
              className={`inline-flex items-center gap-1 rounded-lg px-3 py-1.5 text-xs font-semibold ${
                autoScan
                  ? 'bg-rose-600 text-white'
                  : 'bg-slate-800 text-slate-200 hover:bg-slate-700'
              }`}
            >
              {autoScan ? <Square className="h-3.5 w-3.5" /> : <Play className="h-3.5 w-3.5" />}
              {autoScan ? 'Stop Live' : 'Auto Live'}
            </button>
            <button
              onClick={handleTestSample}
              className="rounded-lg bg-slate-800 px-3 py-1.5 text-xs text-slate-300 hover:bg-slate-700"
            >
              Test Sample OCR
            </button>
          </div>
        </div>

        <div className="mt-3 grid grid-cols-2 gap-2 text-xs sm:grid-cols-6">
          {(['x', 'y', 'width', 'height'] as const).map((field) => (
            <label key={field} className="text-slate-400">
              {field.toUpperCase()}
              <input
                type="number"
                value={region[field]}
                onChange={(e) =>
                  setRegion((r) => ({ ...r, [field]: Math.max(0, Number(e.target.value)) }))
                }
                className="mt-1 w-full rounded border border-slate-700 bg-slate-900 px-2 py-1 text-slate-100"
              />
            </label>
          ))}
          <label className="text-slate-400">
            Chime ≥ (Ex)
            <input
              type="number"
              value={thresholdEx}
              onChange={(e) => setThresholdEx(Math.max(1, Number(e.target.value)))}
              className="mt-1 w-full rounded border border-slate-700 bg-slate-900 px-2 py-1 text-slate-100"
            />
          </label>
          <div className="flex items-end">
            <button
              onClick={() => {
                setChimeEnabled((c) => !c);
                if (!chimeEnabled) playHighValueChime();
              }}
              className={`inline-flex w-full items-center justify-center gap-1 rounded border px-2 py-1.5 font-medium ${
                chimeEnabled
                  ? 'border-amber-500/40 bg-amber-500/15 text-amber-200'
                  : 'border-slate-700 bg-slate-900 text-slate-400'
              }`}
            >
              <Volume2 className="h-3.5 w-3.5" /> {chimeEnabled ? 'Chime On' : 'Muted'}
            </button>
          </div>
        </div>

        <div className="mt-2 text-[11px] text-slate-400">{statusMsg}</div>
      </div>

      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div className="mb-2 flex items-center justify-between text-xs text-slate-400">
          <span>Detected Items ({items.length})</span>
          <span>Stack-aware · {league}</span>
        </div>

        <div className="space-y-2">
          {items.map((item, idx) => {
            const label =
              locale === 'th' && item.localized_name_th
                ? item.localized_name_th
                : item.matched_name;
            return (
              <div
                key={`${item.raw_text}-${idx}`}
                className={`flex flex-wrap items-center justify-between gap-2 rounded-lg border px-3 py-2 text-xs ${
                  item.is_high_value
                    ? 'border-amber-400/60 bg-amber-500/10'
                    : 'border-slate-800 bg-slate-900/60'
                }`}
              >
                <div className="flex items-center gap-2">
                  {item.is_high_value && <BellRing className="h-4 w-4 text-amber-300" />}
                  <span className="rounded bg-slate-800 px-1.5 py-0.5 font-mono text-[11px] text-slate-200">
                    {item.stack_count}x
                  </span>
                  <span className="font-semibold text-slate-100">{label}</span>
                  {item.gem_level && (
                    <span className="rounded bg-indigo-500/20 px-1.5 py-0.5 text-[10px] text-indigo-200">
                      Lv.{item.gem_level}
                    </span>
                  )}
                  {item.tribute_cost && (
                    <span className="rounded bg-rose-500/20 px-1.5 py-0.5 text-[10px] text-rose-200">
                      {item.tribute_cost.toLocaleString()} Tribute
                    </span>
                  )}
                </div>

                <div className="text-right">
                  <span className="font-bold text-poe-divine">
                    {item.total_exalted.toFixed(1)} Ex
                  </span>
                  {item.stack_count > 1 && (
                    <span className="ml-1.5 text-[11px] text-slate-400">
                      ({item.unit_exalted.toFixed(2)} each)
                    </span>
                  )}
                  <span className="ml-2 text-[11px] text-slate-400">
                    · {item.total_divine.toFixed(2)} Div
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
};
