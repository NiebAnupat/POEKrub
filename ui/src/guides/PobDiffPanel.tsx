import React, { useState } from 'react';
import { Activity } from 'lucide-react';
import type { PobItemDiff } from '../types/poekrub';

interface PobDiffPanelProps {
  diff: PobItemDiff | null;
  onEvaluatePob: (pobCode: string) => void;
}

export const PobDiffPanel: React.FC<PobDiffPanelProps> = ({ diff, onEvaluatePob }) => {
  const [pobCode, setPobCode] = useState('');

  return (
    <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
      <div className="flex items-center gap-2 text-sm font-semibold text-slate-100">
        <Activity className="h-4 w-4 text-indigo-400" /> Path of Building (PoB2) Item Diff
      </div>

      <div className="mt-3 flex gap-2">
        <input
          type="text"
          value={pobCode}
          onChange={(e) => setPobCode(e.target.value)}
          placeholder="Paste PoB2 Base64 build export code..."
          className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-xs text-slate-100 outline-none focus:border-indigo-400"
        />
        <button
          onClick={() => onEvaluatePob(pobCode)}
          className="rounded-lg bg-indigo-600/80 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
        >
          Compute Diff
        </button>
      </div>

      {diff && (
        <div className="mt-3 grid grid-cols-2 gap-3 text-xs">
          <div className="rounded-lg bg-slate-900 p-3">
            <div className="text-slate-400">DPS Impact</div>
            <div
              className={`mt-1 text-lg font-bold ${
                diff.dps_delta_pct >= 0 ? 'text-emerald-400' : 'text-rose-400'
              }`}
            >
              {diff.dps_delta_pct >= 0 ? '+' : ''}
              {diff.dps_delta_pct.toFixed(2)}%
            </div>
            <div className="text-[11px] text-slate-500">
              {Math.round(diff.baseline_dps).toLocaleString()} →{' '}
              {Math.round(diff.projected_dps).toLocaleString()}
            </div>
          </div>

          <div className="rounded-lg bg-slate-900 p-3">
            <div className="text-slate-400">Effective HP Impact</div>
            <div
              className={`mt-1 text-lg font-bold ${
                diff.ehp_delta_pct >= 0 ? 'text-emerald-400' : 'text-rose-400'
              }`}
            >
              {diff.ehp_delta_pct >= 0 ? '+' : ''}
              {diff.ehp_delta_pct.toFixed(2)}%
            </div>
            <div className="text-[11px] text-slate-500">
              {Math.round(diff.baseline_ehp).toLocaleString()} →{' '}
              {Math.round(diff.projected_ehp).toLocaleString()}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
