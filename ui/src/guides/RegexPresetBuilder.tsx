import React, { useState } from 'react';
import { Copy, Send, Terminal } from 'lucide-react';

interface RegexPresetBuilderProps {
  onInjectRegex: (pattern: string) => void;
}

const DEFAULT_PRESETS = [
  {
    id: 'waystone-safe',
    label: 'Safe T15+ Juiced Waystones',
    pattern: '!"reflect|penetrates|no regen" "waystones found|rarity"',
  },
  {
    id: 'vendor-currency',
    label: 'Vendor Links / Movement Boots',
    pattern: '"movement speed|level of all|spirit"',
  },
  {
    id: 'stash-tablets',
    label: 'Breach & Delirium Tablets',
    pattern: '"breach|delirium" "precursor"',
  },
];

export const RegexPresetBuilder: React.FC<RegexPresetBuilderProps> = ({ onInjectRegex }) => {
  const [includeText, setIncludeText] = useState('waystones found, rarity');
  const [excludeText, setExcludeText] = useState('reflect, penetrates');

  const inc = includeText
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);
  const exc = excludeText
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);

  const compiled = [
    exc.length ? `!"${exc.join('|')}"` : '',
    inc.length ? `"${inc.join('|')}"` : '',
  ]
    .filter(Boolean)
    .join(' ');

  return (
    <div className="space-y-3 rounded-xl border border-slate-800 bg-poe-panel p-4">
      <div className="flex items-center gap-2 text-sm font-semibold text-slate-100">
        <Terminal className="h-4 w-4 text-poe-gold" /> Regex Preset Builder & Injector
      </div>

      <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <label className="text-xs text-slate-400">
          Include terms (comma-separated)
          <input
            value={includeText}
            onChange={(e) => setIncludeText(e.target.value)}
            className="mt-1 w-full rounded border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-slate-100"
          />
        </label>
        <label className="text-xs text-slate-400">
          Exclude terms (comma-separated)
          <input
            value={excludeText}
            onChange={(e) => setExcludeText(e.target.value)}
            className="mt-1 w-full rounded border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-slate-100"
          />
        </label>
      </div>

      <div className="flex items-center justify-between gap-2 rounded-lg bg-slate-900 p-2.5 font-mono text-xs text-amber-200">
        <span className="truncate">{compiled || '(empty)'}</span>
        <div className="flex shrink-0 gap-1.5">
          <span className={compiled.length <= 250 ? 'text-emerald-400' : 'text-rose-400'}>
            {compiled.length}/250
          </span>
          <button
            onClick={() => navigator.clipboard?.writeText(compiled)}
            className="rounded bg-slate-800 px-2 py-1 text-slate-200 hover:bg-slate-700"
            title="Copy regex"
          >
            <Copy className="h-3.5 w-3.5" />
          </button>
          <button
            onClick={() => onInjectRegex(compiled)}
            className="inline-flex items-center gap-1 rounded bg-amber-500/20 px-2.5 py-1 text-amber-200 hover:bg-amber-500/30"
          >
            <Send className="h-3.5 w-3.5" /> Inject
          </button>
        </div>
      </div>

      <div className="space-y-1.5">
        {DEFAULT_PRESETS.map((preset) => (
          <div
            key={preset.id}
            className="flex items-center justify-between rounded-lg border border-slate-800 bg-slate-900/50 px-3 py-1.5 text-xs"
          >
            <div>
              <div className="font-medium text-slate-200">{preset.label}</div>
              <div className="font-mono text-[11px] text-slate-400">{preset.pattern}</div>
            </div>
            <button
              onClick={() => onInjectRegex(preset.pattern)}
              className="rounded bg-slate-800 px-2.5 py-1 text-slate-200 hover:bg-slate-700"
            >
              Inject
            </button>
          </div>
        ))}
      </div>
    </div>
  );
};
