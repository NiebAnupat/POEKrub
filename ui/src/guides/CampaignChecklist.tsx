import React, { useState } from 'react';
import { BookOpenCheck, ChevronDown, ChevronRight } from 'lucide-react';

interface QuestStep {
  id: string;
  label: string;
  reward: string;
  permanent: boolean;
}

const CAMPAIGN_ACTS: Array<{ act: string; steps: QuestStep[] }> = [
  {
    act: 'Act 1 — Ogham & Clearfell',
    steps: [
      { id: 'a1-beira', label: 'Beira of the Rotten Pack (Clearfell)', reward: '+10% Cold Resistance', permanent: true },
      { id: 'a1-king', label: 'The King in the Mists (Freythorn)', reward: '+30 Spirit', permanent: true },
      { id: 'a1-candlemass', label: 'Candlemass (Ogham Manor)', reward: '+20 Maximum Life', permanent: true },
    ],
  },
  {
    act: 'Act 2 — Vastiri Desert',
    steps: [
      { id: 'a2-kabala', label: 'Kabala, Constrictor Queen (Keth)', reward: '+2 Passive Skill Points', permanent: true },
      { id: 'a2-sisters', label: 'Sisters of Garukhan (Spires of Deshar)', reward: '+10% Lightning Resistance', permanent: true },
    ],
  },
  {
    act: 'Act 3 — Utzaal & Aggorat',
    steps: [
      { id: 'a3-azarian', label: 'Ignagduk, the Bog Witch (Azak Bog)', reward: '+30 Spirit', permanent: true },
      { id: 'a3-venom', label: 'Venom Crypts Draught', reward: '+10% Chaos Resistance / Stun / Ailment', permanent: true },
      { id: 'a3-sacrificial', label: 'Sacrificial Heart (Aggorat)', reward: '+2 Passive Skill Points', permanent: true },
    ],
  },
];

export const CampaignChecklist: React.FC = () => {
  const [openAct, setOpenAct] = useState<string>(CAMPAIGN_ACTS[0].act);
  const [done, setDone] = useState<Record<string, boolean>>({});

  return (
    <div className="space-y-3 rounded-xl border border-slate-800 bg-poe-panel p-4">
      <div className="flex items-center gap-2 text-sm font-semibold text-slate-100">
        <BookOpenCheck className="h-4 w-4 text-poe-gold" /> Campaign Permanent Rewards & Cheat Sheet
      </div>

      {CAMPAIGN_ACTS.map((group) => {
        const isOpen = openAct === group.act;
        return (
          <div key={group.act} className="rounded-lg border border-slate-800 bg-slate-900/50">
            <button
              onClick={() => setOpenAct(isOpen ? '' : group.act)}
              className="flex w-full items-center justify-between px-3 py-2 text-left text-xs font-semibold text-slate-200"
            >
              <span>{group.act}</span>
              {isOpen ? <ChevronDown className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
            </button>
            {isOpen && (
              <div className="space-y-1.5 border-t border-slate-800 px-3 py-2">
                {group.steps.map((step) => (
                  <label
                    key={step.id}
                    className="flex cursor-pointer items-center justify-between text-xs"
                  >
                    <span className="flex items-center gap-2">
                      <input
                        type="checkbox"
                        checked={Boolean(done[step.id])}
                        onChange={() => setDone((d) => ({ ...d, [step.id]: !d[step.id] }))}
                        className="accent-amber-400"
                      />
                      <span className={done[step.id] ? 'text-slate-500 line-through' : 'text-slate-200'}>
                        {step.label}
                      </span>
                    </span>
                    <span className="rounded bg-amber-500/15 px-2 py-0.5 text-[11px] font-medium text-amber-200">
                      {step.reward}
                    </span>
                  </label>
                ))}
              </div>
            )}
          </div>
        );
      })}
    </div>
  );
};
