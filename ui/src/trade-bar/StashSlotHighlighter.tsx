import React from 'react';
import { Grid } from 'lucide-react';

interface StashSlotHighlighterProps {
  stashTab?: string;
  gridX?: number;
  gridY?: number;
  quadTab?: boolean;
}

export const StashSlotHighlighter: React.FC<StashSlotHighlighterProps> = ({
  stashTab,
  gridX,
  gridY,
  quadTab = false,
}) => {
  const size = quadTab ? 24 : 12;
  const cells = Array.from({ length: size * size }, (_, idx) => {
    const x = (idx % size) + 1;
    const y = Math.floor(idx / size) + 1;
    const active = x === gridX && y === gridY;
    return { x, y, active };
  });

  return (
    <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
      <div className="mb-2 flex items-center justify-between text-xs">
        <span className="inline-flex items-center gap-1.5 font-semibold text-slate-200">
          <Grid className="h-4 w-4 text-poe-gold" />
          Stash Slot Highlighter {stashTab ? `— "${stashTab}"` : ''}
        </span>
        <span className="text-slate-400">
          {gridX && gridY ? `Left ${gridX}, Top ${gridY}` : 'No slot selected'}
        </span>
      </div>

      <div
        className="grid gap-0.5 rounded bg-black/50 p-1.5"
        style={{ gridTemplateColumns: `repeat(${size}, minmax(0, 1fr))` }}
      >
        {cells.map((cell) => (
          <div
            key={`${cell.x}-${cell.y}`}
            className={`aspect-square rounded-[2px] border ${
              cell.active
                ? 'animate-pulse border-amber-300 bg-amber-400/80 shadow-[0_0_8px_rgba(251,191,36,0.9)]'
                : 'border-slate-800/80 bg-slate-900/50'
            }`}
            title={`(${cell.x}, ${cell.y})`}
          />
        ))}
      </div>
    </div>
  );
};
