import React from 'react';
import { AlertTriangle, CheckCircle2, Compass, ShieldAlert } from 'lucide-react';
import type { WaystoneReport } from '../types/poekrub';

interface WaystoneAnalyzerProps {
  report: WaystoneReport;
}

export const WaystoneAnalyzer: React.FC<WaystoneAnalyzerProps> = ({ report }) => {
  const badgeColor =
    report.overall_risk === 'lethal'
      ? 'border-rose-500/60 bg-rose-500/15 text-rose-200'
      : report.overall_risk === 'caution'
        ? 'border-amber-500/50 bg-amber-500/15 text-amber-200'
        : 'border-emerald-500/40 bg-emerald-500/10 text-emerald-200';

  return (
    <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
      <div className="flex items-center justify-between">
        <div>
          <h3 className="text-sm font-semibold text-poe-gold">
            Waystone Tier {report.tier} Analyzer
          </h3>
          <p className="text-xs text-slate-400">
            Drop Bonus +{report.drop_bonus_pct}% · Yield Score {report.yield_score}
          </p>
        </div>
        <span className={`rounded-full border px-3 py-1 text-xs font-bold uppercase ${badgeColor}`}>
          {report.overall_risk}
        </span>
      </div>

      <div className="mt-3 space-y-2">
        {report.flags.length === 0 ? (
          <div className="flex items-center gap-2 rounded-lg bg-emerald-500/10 px-3 py-2 text-xs text-emerald-200">
            <CheckCircle2 className="h-4 w-4" /> No lethal or bricking Waystone modifiers detected.
          </div>
        ) : (
          report.flags.map((flag, i) => (
            <div
              key={i}
              className="flex items-start gap-2 rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-xs"
            >
              {flag.severity === 'lethal' ? (
                <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0 text-rose-400" />
              ) : (
                <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-amber-400" />
              )}
              <div>
                <div className="font-semibold text-slate-100">{flag.mod_text}</div>
                <div className="text-slate-300">{flag.reason}</div>
              </div>
            </div>
          ))
        )}
      </div>

      <div className="mt-3 border-t border-slate-800 pt-3">
        <div className="mb-1.5 flex items-center gap-1.5 text-xs font-semibold text-slate-300">
          <Compass className="h-3.5 w-3.5 text-sky-400" /> Recommended Precursor Tablets
        </div>
        <ul className="list-disc space-y-1 pl-5 text-xs text-slate-300">
          {report.recommended_tablets.map((tab) => (
            <li key={tab}>{tab}</li>
          ))}
        </ul>
      </div>
    </div>
  );
};
