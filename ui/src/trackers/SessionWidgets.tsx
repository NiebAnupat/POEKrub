import React, { useEffect, useState } from 'react';
import { Gauge, Play, RotateCcw, Square, Timer } from 'lucide-react';

interface SessionWidgetsProps {
  currentZone: string;
  xpPerHourMillions: number;
}

export const SessionWidgets: React.FC<SessionWidgetsProps> = ({
  currentZone,
  xpPerHourMillions,
}) => {
  const [seconds, setSeconds] = useState(0);
  const [running, setRunning] = useState(false);

  useEffect(() => {
    if (!running) return;
    const handle = window.setInterval(() => setSeconds((s) => s + 1), 1000);
    return () => window.clearInterval(handle);
  }, [running]);

  const mins = String(Math.floor(seconds / 60)).padStart(2, '0');
  const secs = String(seconds % 60).padStart(2, '0');

  return (
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
      <div className="flex items-center justify-between rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div>
          <div className="flex items-center gap-1.5 text-xs text-slate-400">
            <Timer className="h-4 w-4 text-sky-400" /> Session Stopwatch
          </div>
          <div className="mt-1 font-mono text-2xl font-bold text-slate-100">
            {mins}:{secs}
          </div>
          <div className="text-[11px] text-slate-500">Zone: {currentZone}</div>
        </div>
        <div className="flex gap-1.5">
          <button
            onClick={() => setRunning((r) => !r)}
            className="rounded-lg bg-sky-600/80 p-2 text-white hover:bg-sky-500"
            title={running ? 'Pause' : 'Start'}
          >
            {running ? <Square className="h-4 w-4" /> : <Play className="h-4 w-4" />}
          </button>
          <button
            onClick={() => {
              setRunning(false);
              setSeconds(0);
            }}
            className="rounded-lg bg-slate-800 p-2 text-slate-300 hover:bg-slate-700"
            title="Reset"
          >
            <RotateCcw className="h-4 w-4" />
          </button>
        </div>
      </div>

      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div className="flex items-center gap-1.5 text-xs text-slate-400">
          <Gauge className="h-4 w-4 text-emerald-400" /> XP / Hour Tracker
        </div>
        <div className="mt-1 font-mono text-2xl font-bold text-emerald-300">
          {xpPerHourMillions.toFixed(2)}M XP/hr
        </div>
        <div className="text-[11px] text-slate-500">Tracked from Client.txt area & level events</div>
      </div>
    </div>
  );
};
