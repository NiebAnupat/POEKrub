import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Compass, Coins, Layers, MessageCircle, ScanText, ShieldCheck } from 'lucide-react';
import { PriceOverlay } from './price-overlay/PriceOverlay';
import { LiveOcrOverlay } from './ocr-overlay/LiveOcrOverlay';
import { TradeMacroBar } from './trade-bar/TradeMacroBar';
import { StashSlotHighlighter } from './trade-bar/StashSlotHighlighter';
import { LiveSniperPanel } from './trade-bar/LiveSniperPanel';
import { NetWorthDashboard } from './trackers/NetWorthDashboard';
import { TradeLedger, type TradeLogRow } from './trackers/TradeLedger';
import { SessionWidgets } from './trackers/SessionWidgets';
import { WaystoneAnalyzer } from './guides/WaystoneAnalyzer';
import { RegexPresetBuilder } from './guides/RegexPresetBuilder';
import { MechanicHelpers } from './guides/MechanicHelpers';
import { PobDiffPanel } from './guides/PobDiffPanel';
import { CampaignChecklist } from './guides/CampaignChecklist';
import type {
  NetWorthSummary,
  PobItemDiff,
  PriceResult,
  SavedSearchAlert,
  TradeWhisper,
  WaystoneReport,
} from './types/poekrub';

type TabId = 'price' | 'ocr' | 'trade' | 'endgame' | 'economy' | 'progression';

const INITIAL_PRICE_RESULT: PriceResult = {
  item_name: 'Storm Stride',
  base_type: 'Steeltoe Boots',
  localized_name_th: 'รองเท้าบูทเหล็ก',
  source: 'live_trade_api',
  min_exalted: 42.0,
  median_exalted: 65.0,
  max_exalted: 120.0,
  divine_equivalent: 0.54,
  chaos_equivalent: 43.3,
  listing_count: 28,
  outlier_filtered_count: 3,
  trade_url: 'https://www.pathofexile.com/trade2/search/Standard/demo',
  attributions: [
    {
      stat_id: 'explicit.stat_2250533757',
      text: '30% increased Movement Speed',
      localized_th: 'ความเร็วในการเคลื่อนที่เพิ่มขึ้น 30%',
      value: 30,
      tier: 'Tier 1',
      impact: 'high_value',
    },
    {
      stat_id: 'explicit.stat_3299347043',
      text: '+88 to maximum Life',
      localized_th: '+88 พลังชีวิตสูงสุด',
      value: 88,
      tier: 'Tier 2',
      impact: 'high_value',
    },
    {
      stat_id: 'explicit.stat_4220027924',
      text: '+41% to Cold Resistance',
      localized_th: '+41% ต้านทานธาตุน้ำแข็ง',
      value: 41,
      tier: 'Tier 2',
      impact: 'helpful',
    },
  ],
  matched_stats: [
    {
      stat_id: 'explicit.stat_4220027924',
      mod_kind: 'explicit',
      normalized_text: '+#% to Cold Resistance',
      value: 41,
      pseudo_group: 'pseudo.pseudo_total_elemental_resistance',
      weight: 1,
      confidence: 1,
    },
  ],
};

const INITIAL_WHISPER: TradeWhisper = {
  direction: 'incoming',
  player: 'ExileBuyer',
  league: 'Dawn of the Hunt',
  item_name: 'Ingenuity Utility Belt',
  price_amount: 12,
  price_currency: 'divine',
  stash_tab: 'Sell',
  grid_x: 4,
  grid_y: 7,
  raw_line: '@From ExileBuyer: Hi, I would like to buy your Ingenuity Utility Belt listed for 12 divine',
};

const INITIAL_WAYSTONE: WaystoneReport = {
  tier: 16,
  drop_bonus_pct: 220,
  overall_risk: 'lethal',
  yield_score: 101,
  flags: [
    {
      mod_text: 'Monsters reflect 18% of Elemental Damage',
      severity: 'lethal',
      reason: 'Damage reflection can instantly kill non-immune builds',
    },
  ],
  recommended_tablets: [
    'Breach Precursor Tablet (+Monster Density)',
    'Delirium Precursor Tablet (Simulacrum Splinters)',
  ],
};

export default function App() {
  const [tab, setTab] = useState<TabId>('price');
  const [hudActive, setHudActive] = useState(false);
  const [locale, setLocale] = useState<'en' | 'th'>('en');
  const [rollTolerance, setRollTolerance] = useState(80);
  const [priceResult, setPriceResult] = useState<PriceResult>(INITIAL_PRICE_RESULT);
  const [whisper] = useState<TradeWhisper | null>(INITIAL_WHISPER);
  const [blacklist, setBlacklist] = useState<string[]>(['PriceFixerBot']);
  const [searches, setSearches] = useState<SavedSearchAlert[]>([
    {
      id: 's1',
      label: 'Ingenuity >70% Belt',
      league: 'Dawn of the Hunt',
      maxPriceExalted: 1200,
      lastHit: '2m ago (9.5 Div)',
      enabled: true,
    },
    {
      id: 's2',
      label: 'Spirit +30 Amulet (+2 Gems)',
      league: 'Dawn of the Hunt',
      maxPriceExalted: 350,
      enabled: false,
    },
  ]);
  const [ledgerRows, setLedgerRows] = useState<TradeLogRow[]>([
    {
      id: 1,
      itemName: 'Ingenuity Utility Belt',
      counterparty: 'ExileBuyer',
      direction: 'sell',
      exalted: 1440,
      timestamp: new Date().toISOString(),
    },
  ]);
  const [netWorth, setNetWorth] = useState<NetWorthSummary>({
    total_exalted: 1440,
    total_divine: 12.0,
    total_chaos: 960,
    profit_per_hour_exalted: 720,
    trade_count: 1,
  });
  const [pobDiff, setPobDiff] = useState<PobItemDiff | null>(null);
  const [ocrOffers, setOcrOffers] = useState<Array<[string, number | null]>>([
    ['Divine Orb', 3450],
    ['Audience with the King', 5100],
  ]);

  const handleSendMacro = async (command: string) => {
    try {
      await invoke('send_trade_macro', { command });
    } catch {
      await navigator.clipboard?.writeText(command);
    }
  };

  const handleInjectRegex = async (pattern: string) => {
    try {
      await invoke('inject_search_regex', { pattern });
    } catch {
      await navigator.clipboard?.writeText(pattern);
    }
  };

  const handleRequery = async () => {
    try {
      const result = await invoke<PriceResult>('trigger_hover_price_check', {
        league: 'Dawn of the Hunt',
        rollTolerancePct: rollTolerance,
        advancedTiers: false,
      });
      setPriceResult(result);
    } catch {
      // Running in browser preview without Tauri backend
    }
  };

  const handleScanOcr = async () => {
    try {
      const offers = await invoke<Array<[string, number | null]>>('scan_ocr_region', {
        region: { x: 240, y: 160, width: 800, height: 520 },
      });
      if (offers.length > 0) setOcrOffers(offers);
    } catch {
      // Browser preview fallback
    }
  };

  const handleEvaluatePob = async (pobCode: string) => {
    if (!pobCode.trim()) return;
    try {
      const diff = await invoke<PobItemDiff>('compute_pob_item_diff', {
        pobCode,
        rawItemText: 'Item Class: Boots\nRarity: Rare\nStorm Stride\nSteeltoe Boots',
      });
      setPobDiff(diff);
    } catch {
      setPobDiff({
        baseline_dps: 250000,
        projected_dps: 274500,
        dps_delta_pct: 9.8,
        baseline_ehp: 42000,
        projected_ehp: 45100,
        ehp_delta_pct: 7.38,
      });
    }
  };

  const handleLogTrade = (row: Omit<TradeLogRow, 'id' | 'timestamp'>) => {
    const nextRow: TradeLogRow = {
      ...row,
      id: Date.now(),
      timestamp: new Date().toISOString(),
    };
    setLedgerRows((prev) => [nextRow, ...prev]);
    const delta = row.direction === 'buy' ? -row.exalted : row.exalted;
    setNetWorth((prev) => {
      const totalEx = prev.total_exalted + delta;
      return {
        total_exalted: totalEx,
        total_divine: totalEx / 120,
        total_chaos: totalEx / 1.5,
        profit_per_hour_exalted: totalEx / 2,
        trade_count: prev.trade_count + 1,
      };
    });
  };

  const tabs: Array<{ id: TabId; label: string; icon: React.ReactNode }> = [
    { id: 'price', label: 'Price Check', icon: <ShieldCheck className="h-4 w-4" /> },
    { id: 'ocr', label: 'Live OCR', icon: <ScanText className="h-4 w-4" /> },
    { id: 'trade', label: 'Trade & Stash', icon: <MessageCircle className="h-4 w-4" /> },
    { id: 'endgame', label: 'Waystone & OCR', icon: <Compass className="h-4 w-4" /> },
    { id: 'economy', label: 'Net Worth', icon: <Coins className="h-4 w-4" /> },
    { id: 'progression', label: 'PoB2 & Guides', icon: <Layers className="h-4 w-4" /> },
  ];

  if (hudActive) {
    return (
      <LiveOcrOverlay
        locale={locale}
        league="Dawn of the Hunt"
        hudActive={hudActive}
        onHudActiveChange={setHudActive}
      />
    );
  }

  return (
    <div className="min-h-screen bg-poe-bg p-4 text-slate-100">
      <header className="mx-auto mb-4 flex max-w-5xl flex-wrap items-center justify-between gap-3 rounded-xl border border-amber-500/20 bg-poe-panel px-4 py-3">
        <div>
          <h1 className="text-base font-bold tracking-tight text-poe-gold">
            POEKrub (พีโออีครับ)
          </h1>
          <p className="text-[11px] text-slate-400">
            Wayland/GNOME · X11 · Windows Companion Overlay (Alt+E / Ctrl+D)
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => setLocale((l) => (l === 'en' ? 'th' : 'en'))}
            className="rounded-lg border border-slate-700 bg-slate-900 px-3 py-1 text-xs font-medium text-amber-200 hover:bg-slate-800"
          >
            Locale: {locale.toUpperCase()}
          </button>
        </div>
      </header>

      <nav className="mx-auto mb-4 flex max-w-5xl flex-wrap gap-2">
        {tabs.map((t) => (
          <button
            key={t.id}
            onClick={() => setTab(t.id)}
            className={`inline-flex items-center gap-1.5 rounded-lg px-3 py-2 text-xs font-semibold transition ${
              tab === t.id
                ? 'bg-amber-500/20 text-poe-gold ring-1 ring-amber-500/40'
                : 'bg-poe-panel text-slate-400 hover:text-slate-200'
            }`}
          >
            {t.icon} {t.label}
          </button>
        ))}
      </nav>

      <main className="mx-auto max-w-5xl space-y-4">
        {tab === 'price' && (
          <PriceOverlay
            result={priceResult}
            locale={locale}
            rollTolerance={rollTolerance}
            onToleranceChange={setRollTolerance}
            onRequery={handleRequery}
          />
        )}

        {tab === 'ocr' && (
          <LiveOcrOverlay
            locale={locale}
            league="Dawn of the Hunt"
            hudActive={hudActive}
            onHudActiveChange={setHudActive}
          />
        )}

        {tab === 'trade' && (
          <div className="space-y-4">
            <TradeMacroBar
              whisper={whisper}
              onSendMacro={handleSendMacro}
              onCopyItemName={(name) => navigator.clipboard?.writeText(name)}
            />
            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
              <StashSlotHighlighter
                stashTab={whisper?.stash_tab}
                gridX={whisper?.grid_x}
                gridY={whisper?.grid_y}
              />
              <LiveSniperPanel
                searches={searches}
                blacklist={blacklist}
                onToggleSearch={(id) =>
                  setSearches((prev) =>
                    prev.map((s) => (s.id === id ? { ...s, enabled: !s.enabled } : s)),
                  )
                }
                onAddBlacklist={(acc) => setBlacklist((prev) => [...prev, acc])}
              />
            </div>
          </div>
        )}

        {tab === 'endgame' && (
          <div className="space-y-4">
            <WaystoneAnalyzer report={INITIAL_WAYSTONE} />
            <RegexPresetBuilder onInjectRegex={handleInjectRegex} />
            <MechanicHelpers onScanOcr={handleScanOcr} ocrOffers={ocrOffers} />
          </div>
        )}

        {tab === 'economy' && (
          <div className="space-y-4">
            <NetWorthDashboard summary={netWorth} />
            <SessionWidgets currentZone="The Ziggurat Encampment" xpPerHourMillions={48.6} />
            <TradeLedger rows={ledgerRows} onLogTrade={handleLogTrade} />
          </div>
        )}

        {tab === 'progression' && (
          <div className="space-y-4">
            <PobDiffPanel diff={pobDiff} onEvaluatePob={handleEvaluatePob} />
            <CampaignChecklist />
          </div>
        )}
      </main>
    </div>
  );
}
