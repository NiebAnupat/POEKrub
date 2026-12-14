import React from 'react';
import { Bell, Copy, Handshake, LogOut, MessageSquare, UserPlus } from 'lucide-react';
import type { TradeWhisper } from '../types/poekrub';

interface TradeMacroBarProps {
  whisper: TradeWhisper | null;
  onSendMacro: (command: string) => void;
  onCopyItemName: (itemName: string) => void;
}

export const TradeMacroBar: React.FC<TradeMacroBarProps> = ({
  whisper,
  onSendMacro,
  onCopyItemName,
}) => {
  if (!whisper) {
    return (
      <div className="rounded-xl border border-slate-800 bg-poe-panel p-4 text-xs text-slate-400">
        Listening to <code className="text-slate-200">Client.txt</code> for incoming trade whispers...
      </div>
    );
  }

  return (
    <div className="rounded-xl border border-emerald-500/40 bg-poe-panel p-4 shadow-lg">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <Bell className="h-4 w-4 text-emerald-400" />
          <span className="font-semibold text-emerald-200">{whisper.player}</span>
          <span className="text-xs text-slate-400">wants</span>
          <button
            onClick={() => onCopyItemName(whisper.item_name)}
            className="inline-flex items-center gap-1 rounded bg-slate-800 px-2 py-0.5 text-xs font-medium text-amber-200 hover:bg-slate-700"
            title="Copy item name for stash search"
          >
            {whisper.item_name} <Copy className="h-3 w-3" />
          </button>
          <span className="rounded bg-amber-500/20 px-2 py-0.5 text-xs font-semibold text-amber-300">
            {whisper.price_amount} {whisper.price_currency}
          </span>
        </div>

        {whisper.stash_tab && (
          <div className="text-xs text-slate-300">
            Tab <span className="font-semibold text-sky-300">"{whisper.stash_tab}"</span> · (
            {whisper.grid_x ?? '?'}, {whisper.grid_y ?? '?'})
          </div>
        )}
      </div>

      <div className="mt-3 flex flex-wrap gap-2">
        <button
          onClick={() => onSendMacro(`/invite ${whisper.player}`)}
          className="inline-flex items-center gap-1 rounded-lg bg-emerald-600/80 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
        >
          <UserPlus className="h-3.5 w-3.5" /> Invite
        </button>
        <button
          onClick={() => onSendMacro(`/tradewith ${whisper.player}`)}
          className="inline-flex items-center gap-1 rounded-lg bg-sky-600/80 px-3 py-1.5 text-xs font-semibold text-white hover:bg-sky-500"
        >
          <Handshake className="h-3.5 w-3.5" /> Trade
        </button>
        <button
          onClick={() => onSendMacro(`@${whisper.player} 1 min / in map`)}
          className="inline-flex items-center gap-1 rounded-lg bg-amber-600/70 px-3 py-1.5 text-xs font-semibold text-white hover:bg-amber-500"
        >
          <MessageSquare className="h-3.5 w-3.5" /> 1 min / in map
        </button>
        <button
          onClick={() => onSendMacro(`@${whisper.player} thanks!`)}
          className="rounded-lg bg-slate-700 px-3 py-1.5 text-xs font-medium text-slate-200 hover:bg-slate-600"
        >
          Thanks
        </button>
        <button
          onClick={() => onSendMacro(`/kick ${whisper.player}`)}
          className="inline-flex items-center gap-1 rounded-lg bg-rose-700/80 px-3 py-1.5 text-xs font-semibold text-white hover:bg-rose-600"
        >
          <LogOut className="h-3.5 w-3.5" /> Kick
        </button>
      </div>
    </div>
  );
};
