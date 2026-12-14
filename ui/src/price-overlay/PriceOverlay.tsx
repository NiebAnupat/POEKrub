import React, { useMemo, useState } from 'react';
import { ExternalLink, ShieldAlert, Sparkles, SlidersHorizontal } from 'lucide-react';
import type { ModImpact, PriceResult } from '../types/poekrub';

interface PriceOverlayProps {
  result: PriceResult;
  locale: 'en' | 'th';
  rollTolerance: number;
  onToleranceChange: (pct: number) => void;
  onRequery: (enabledStatIds: string[]) => void;
}

const IMPACT_STYLES: Record<ModImpact, string> = {
  high_value: 'border-amber-400/50 bg-amber-500/10 text-amber-200',
  helpful: 'border-emerald-400/40 bg-emerald-500/10 text-emerald-200',
  neutral: 'border-slate-700 bg-slate-800/60 text-slate-300',
  brick_risk: 'border-rose-500/60 bg-rose-500/15 text-rose-200',
};

export const PriceOverlay: React.FC<PriceOverlayProps> = ({
  result,
  locale,
  rollTolerance,
  onToleranceChange,
  onRequery,
}) => {
  const [selectedIds, setSelectedIds] = useState<Record<string, boolean>>(() => {
    const initial: Record<string, boolean> = {};
    for (const attr of result.attributions) {
      initial[attr.stat_id] = attr.impact !== 'neutral';
    }
    return initial;
  });

  const pseudoGroups = useMemo(() => {
    const groups = new Map<string, number>();
    for (const stat of result.matched_stats) {
      if (stat.pseudo_group && typeof stat.value === 'number') {
        groups.set(
          stat.pseudo_group,
          (groups.get(stat.pseudo_group) ?? 0) + stat.value * stat.weight,
        );
      }
    }
    return Array.from(groups.entries());
  }, [result.matched_stats]);

  const toggleStat = (statId: string) => {
    const next = { ...selectedIds, [statId]: !selectedIds[statId] };
    setSelectedIds(next);
  };

  const activeIds = Object.entries(selectedIds)
    .filter(([, on]) => on)
    .map(([id]) => id);

  return (
    <div className="rounded-xl border border-amber-500/30 bg-poe-panel p-4 shadow-2xl">
      <div className="flex items-start justify-between gap-4 border-b border-slate-800 pb-3">
        <div>
          <div className="flex items-center gap-2">
            <h2 className="text-lg font-bold text-poe-gold">{result.item_name}</h2>
            <span className="rounded bg-slate-800 px-2 py-0.5 text-xs uppercase tracking-wide text-slate-300">
              {result.source.replace(/_/g, ' ')}
            </span>
          </div>
          <p className="text-xs text-slate-400">
            {result.base_type}
            {locale === 'th' && result.localized_name_th ? ` · ${result.localized_name_th}` : ''}
          </p>
        </div>

        <div className="text-right">
          <div className="text-xl font-extrabold text-poe-divine">
            {result.median_exalted.toFixed(1)} Exalted
          </div>
          <div className="text-xs text-slate-400">
            ≈ {result.divine_equivalent.toFixed(2)} Div · {result.chaos_equivalent.toFixed(0)} Chaos
          </div>
          <div className="mt-0.5 text-[11px] text-slate-500">
            Range {result.min_exalted.toFixed(1)}–{result.max_exalted.toFixed(1)} ex ·{' '}
            {result.listing_count} listings
            {result.outlier_filtered_count > 0 && (
              <span className="ml-1 text-amber-400">
                ({result.outlier_filtered_count} outliers hidden)
              </span>
            )}
          </div>
        </div>
      </div>

      {/* Pseudo / Weighted-Sum Chips */}
      {pseudoGroups.length > 0 && (
        <div className="mt-3 flex flex-wrap gap-2">
          {pseudoGroups.map(([group, total]) => (
            <span
              key={group}
              className="inline-flex items-center gap-1 rounded-full border border-indigo-500/40 bg-indigo-500/10 px-2.5 py-0.5 text-xs text-indigo-200"
            >
              <Sparkles className="h-3 w-3" />
              {group.replace('pseudo.pseudo_', '')}: {Math.round(total * (rollTolerance / 100))}+
            </span>
          ))}
        </div>
      )}

      {/* Roll Tolerance Slider */}
      <div className="mt-3 flex items-center gap-3 rounded-lg bg-slate-900/70 px-3 py-2">
        <SlidersHorizontal className="h-4 w-4 text-poe-gold" />
        <span className="text-xs text-slate-300">Roll tolerance: {rollTolerance}%</span>
        <input
          type="range"
          min={50}
          max={100}
          step={5}
          value={rollTolerance}
          onChange={(e) => onToleranceChange(Number(e.target.value))}
          className="h-1.5 flex-1 accent-amber-400"
        />
        <button
          onClick={() => onRequery(activeIds)}
          className="rounded bg-amber-500/20 px-2.5 py-1 text-xs font-medium text-amber-200 hover:bg-amber-500/30"
        >
          Re-query ({activeIds.length})
        </button>
      </div>

      {/* Affix Toggles & Value/Tier Attribution */}
      <div className="mt-3 space-y-1.5">
        {result.attributions.map((attr, idx) => {
          const checked = Boolean(selectedIds[attr.stat_id]);
          const displayText =
            locale === 'th' && attr.localized_th ? attr.localized_th : attr.text;
          return (
            <label
              key={`${attr.stat_id}-${idx}`}
              className={`flex cursor-pointer items-center justify-between rounded-lg border px-3 py-1.5 text-xs transition ${IMPACT_STYLES[attr.impact]}`}
            >
              <div className="flex items-center gap-2">
                <input
                  type="checkbox"
                  checked={checked}
                  onChange={() => toggleStat(attr.stat_id)}
                  className="accent-amber-400"
                />
                <span>{displayText}</span>
              </div>
              <div className="flex items-center gap-2">
                {attr.tier && (
                  <span className="rounded bg-black/30 px-1.5 py-0.5 font-mono text-[10px]">
                    {attr.tier}
                  </span>
                )}
                <span className="text-[10px] uppercase opacity-80">
                  {attr.impact === 'brick_risk' && <ShieldAlert className="mr-1 inline h-3 w-3" />}
                  {attr.impact.replace('_', ' ')}
                </span>
              </div>
            </label>
          );
        })}
      </div>

      {result.trade_url && (
        <div className="mt-3 flex justify-end">
          <a
            href={result.trade_url}
            target="_blank"
            rel="noreferrer"
            className="inline-flex items-center gap-1 text-xs text-sky-300 hover:underline"
          >
            Open in Official Trade <ExternalLink className="h-3 w-3" />
          </a>
        </div>
      )}
    </div>
  );
};
