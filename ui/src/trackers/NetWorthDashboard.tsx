import React from 'react';
import { Coins, TrendingUp } from 'lucide-react';
import type { NetWorthSummary } from '../types/poekrub';

interface NetWorthDashboardProps {
  summary: NetWorthSummary;
}

export const NetWorthDashboard: React.FC<NetWorthDashboardProps> = ({ summary }) => {
  return (
    <div className="grid grid-cols-1 gap-3 sm:grid-cols-4">
      <div className="rounded-xl border border-amber-500/30 bg-poe-panel p-4">
        <div className="flex items-center justify-between text-xs text-slate-400">
          <span>Divine Total</span>
          <Coins className="h-4 w-4 text-poe-divine" />
        </div>
        <div className="mt-1 text-2xl font-bold text-poe-divine">
          {summary.total_divine.toFixed(2)} Div
        </div>
      </div>

      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div className="text-xs text-slate-400">Exalted Equivalent</div>
        <div className="mt-1 text-2xl font-bold text-amber-300">
          {summary.total_exalted.toFixed(1)} Ex
        </div>
      </div>

      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
        <div className="text-xs text-slate-400">Chaos Equivalent</div>
        <div className="mt-1 text-2xl font-bold text-slate-100">
          {summary.total_chaos.toFixed(0)} c
        </div>
      </div>

      <div className="rounded-xl border border-emerald-500/30 bg-poe-panel p-4">
        <div className="flex items-center justify-between text-xs text-slate-400">
          <span>Profit / Hour</span>
          <TrendingUp className="h-4 w-4 text-emerald-400" />
        </div>
        <div className="mt-1 text-2xl font-bold text-emerald-300">
          {summary.profit_per_hour_exalted.toFixed(1)} ex/hr
        </div>
        <div className="text-[11px] text-slate-500">{summary.trade_count} logged trades</div>
      </div>
    </div>
  );
};
