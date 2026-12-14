import React, { useState } from 'react';
import { Flame, ScanText, Sparkles } from 'lucide-react';

interface MechanicHelpersProps {
  onScanOcr: () => void;
  ocrOffers: Array<[string, number | null]>;
}

export const MechanicHelpers: React.FC<MechanicHelpersProps> = ({ onScanOcr, ocrOffers }) => {
  const [tribute, setTribute] = useState(4200);
  const [rerollsLeft, setRerollsLeft] = useState(2);

  return (
    <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div className="flex items-center justify-between">
          <span className="inline-flex items-center gap-1.5 text-sm font-semibold text-rose-300">
            <Flame className="h-4 w-4" /> Ritual Tribute & OCR Scanner
          </span>
          <button
            onClick={onScanOcr}
            className="inline-flex items-center gap-1 rounded bg-rose-600/70 px-2.5 py-1 text-xs font-semibold text-white hover:bg-rose-500"
          >
            <ScanText className="h-3.5 w-3.5" /> OCR Window
          </button>
        </div>

        <div className="mt-3 flex gap-3 text-xs">
          <label className="flex-1 text-slate-400">
            Current Tribute
            <input
              type="number"
              value={tribute}
              onChange={(e) => setTribute(Number(e.target.value))}
              className="mt-1 w-full rounded border border-slate-700 bg-slate-900 px-2 py-1 text-slate-100"
            />
          </label>
          <label className="w-28 text-slate-400">
            Rerolls Left
            <input
              type="number"
              value={rerollsLeft}
              onChange={(e) => setRerollsLeft(Number(e.target.value))}
              className="mt-1 w-full rounded border border-slate-700 bg-slate-900 px-2 py-1 text-slate-100"
            />
          </label>
        </div>

        <div className="mt-3 space-y-1 text-xs">
          {ocrOffers.map(([label, cost], idx) => (
            <div
              key={idx}
              className="flex items-center justify-between rounded bg-slate-900 px-2.5 py-1.5"
            >
              <span className="text-slate-200">{label}</span>
              <span
                className={
                  cost !== null && cost <= tribute ? 'text-emerald-400' : 'text-amber-300'
                }
              >
                {cost !== null ? `${cost} Tribute` : 'Parsed'}
              </span>
            </div>
          ))}
        </div>
      </div>

      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div className="flex items-center gap-1.5 text-sm font-semibold text-sky-300">
          <Sparkles className="h-4 w-4" /> Expedition Priority Reference
        </div>
        <ul className="mt-3 space-y-1.5 text-xs text-slate-300">
          <li className="rounded bg-emerald-500/10 px-2.5 py-1.5 text-emerald-200">
            Tier S: 50% increased Quantity of Expedition Logbooks dropped by Runic Monsters
          </li>
          <li className="rounded bg-amber-500/10 px-2.5 py-1.5 text-amber-200">
            Tier A: 40% increased Quantity of Artifacts · +300% Item Rarity from Runic Monsters
          </li>
          <li className="rounded bg-slate-900 px-2.5 py-1.5">
            Priority Factions: Knights of the Sun (Dannig) &gt; Order of the Chalice (Rog) &gt; Druids (Gwennen)
          </li>
        </ul>
      </div>
    </div>
  );
};
