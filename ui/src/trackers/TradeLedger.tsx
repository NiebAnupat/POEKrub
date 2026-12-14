import React, { useState } from 'react';
import { PlusCircle } from 'lucide-react';

export interface TradeLogRow {
  id: number;
  itemName: string;
  counterparty: string;
  direction: 'sell' | 'buy';
  exalted: number;
  timestamp: string;
}

interface TradeLedgerProps {
  rows: TradeLogRow[];
  onLogTrade: (row: Omit<TradeLogRow, 'id' | 'timestamp'>) => void;
}

export const TradeLedger: React.FC<TradeLedgerProps> = ({ rows, onLogTrade }) => {
  const [itemName, setItemName] = useState('');
  const [counterparty, setCounterparty] = useState('');
  const [exalted, setExalted] = useState('45');
  const [direction, setDirection] = useState<'sell' | 'buy'>('sell');

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!itemName.trim()) return;
    onLogTrade({
      itemName: itemName.trim(),
      counterparty: counterparty.trim() || 'ExileTrader',
      direction,
      exalted: Number(exalted) || 0,
    });
    setItemName('');
    setCounterparty('');
  };

  return (
    <div className="rounded-xl border border-slate-800 bg-poe-panel p-4">
      <h3 className="text-sm font-semibold text-slate-100">Trade Ledger</h3>

      <form onSubmit={submit} className="mt-3 grid grid-cols-1 gap-2 sm:grid-cols-5">
        <input
          value={itemName}
          onChange={(e) => setItemName(e.target.value)}
          placeholder="Item name"
          className="rounded border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs sm:col-span-2"
        />
        <input
          value={counterparty}
          onChange={(e) => setCounterparty(e.target.value)}
          placeholder="Player"
          className="rounded border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs"
        />
        <div className="flex gap-1">
          <select
            value={direction}
            onChange={(e) => setDirection(e.target.value as 'sell' | 'buy')}
            className="rounded border border-slate-700 bg-slate-900 px-2 py-1.5 text-xs"
          >
            <option value="sell">Sell</option>
            <option value="buy">Buy</option>
          </select>
          <input
            type="number"
            value={exalted}
            onChange={(e) => setExalted(e.target.value)}
            className="w-20 rounded border border-slate-700 bg-slate-900 px-2 py-1.5 text-xs"
          />
        </div>
        <button
          type="submit"
          className="inline-flex items-center justify-center gap-1 rounded bg-amber-500/20 px-3 py-1.5 text-xs font-semibold text-amber-200 hover:bg-amber-500/30"
        >
          <PlusCircle className="h-3.5 w-3.5" /> Log
        </button>
      </form>

      <div className="mt-3 max-h-56 overflow-auto">
        <table className="w-full text-left text-xs">
          <thead className="border-b border-slate-800 text-slate-400">
            <tr>
              <th className="py-1.5">Item</th>
              <th className="py-1.5">Player</th>
              <th className="py-1.5">Type</th>
              <th className="py-1.5 text-right">Exalted</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.id} className="border-b border-slate-900 text-slate-200">
                <td className="py-1.5">{r.itemName}</td>
                <td className="py-1.5 text-slate-400">{r.counterparty}</td>
                <td className="py-1.5">
                  <span
                    className={`rounded px-1.5 py-0.5 text-[10px] uppercase ${
                      r.direction === 'sell'
                        ? 'bg-emerald-500/20 text-emerald-300'
                        : 'bg-rose-500/20 text-rose-300'
                    }`}
                  >
                    {r.direction}
                  </span>
                </td>
                <td className="py-1.5 text-right font-mono">{r.exalted.toFixed(1)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
