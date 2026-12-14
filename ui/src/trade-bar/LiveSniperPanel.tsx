import React, { useState } from 'react';
import { Ban, Radio, Volume2 } from 'lucide-react';
import type { SavedSearchAlert } from '../types/poekrub';

interface LiveSniperPanelProps {
  searches: SavedSearchAlert[];
  blacklist: string[];
  onToggleSearch: (id: string) => void;
  onAddBlacklist: (account: string) => void;
}

export const LiveSniperPanel: React.FC<LiveSniperPanelProps> = ({
  searches,
  blacklist,
  onToggleSearch,
  onAddBlacklist,
}) => {
  const [accountInput, setAccountInput] = useState('');

  const submitBlacklist = (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = accountInput.trim();
    if (!trimmed) return;
    onAddBlacklist(trimmed);
    setAccountInput('');
  };

  return (
    <div className="space-y-3 rounded-xl border border-slate-800 bg-poe-panel p-4">
      <div className="flex items-center justify-between">
        <span className="inline-flex items-center gap-2 text-sm font-semibold text-slate-100">
          <Radio className="h-4 w-4 text-rose-400" /> Saved Searches & Live Sniper
        </span>
        <Volume2 className="h-4 w-4 text-slate-400" />
      </div>

      <div className="space-y-2">
        {searches.map((s) => (
          <div
            key={s.id}
            className="flex items-center justify-between rounded-lg border border-slate-800 bg-slate-900/60 px-3 py-2 text-xs"
          >
            <div>
              <div className="font-medium text-slate-200">{s.label}</div>
              <div className="text-[11px] text-slate-400">
                {s.league} · Max {s.maxPriceExalted} ex
                {s.lastHit ? ` · Last hit: ${s.lastHit}` : ''}
              </div>
            </div>
            <button
              onClick={() => onToggleSearch(s.id)}
              className={`rounded px-2.5 py-1 font-semibold ${
                s.enabled
                  ? 'bg-emerald-500/20 text-emerald-300'
                  : 'bg-slate-800 text-slate-400'
              }`}
            >
              {s.enabled ? 'Live' : 'Paused'}
            </button>
          </div>
        ))}
      </div>

      <form onSubmit={submitBlacklist} className="flex gap-2 pt-1">
        <input
          type="text"
          value={accountInput}
          onChange={(e) => setAccountInput(e.target.value)}
          placeholder="Blacklist price-fixer account..."
          className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs text-slate-100 outline-none focus:border-amber-400"
        />
        <button
          type="submit"
          className="inline-flex items-center gap-1 rounded-lg bg-rose-600/80 px-3 py-1.5 text-xs font-semibold text-white hover:bg-rose-500"
        >
          <Ban className="h-3.5 w-3.5" /> Block
        </button>
      </form>

      {blacklist.length > 0 && (
        <div className="flex flex-wrap gap-1.5 text-[11px]">
          {blacklist.map((acc) => (
            <span key={acc} className="rounded bg-rose-950/70 px-2 py-0.5 text-rose-300">
              {acc}
            </span>
          ))}
        </div>
      )}
    </div>
  );
};
