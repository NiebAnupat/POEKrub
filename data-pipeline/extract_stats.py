#!/usr/bin/env python3
"""Offline stat/affix dictionary generator for POEKrub (PoE 1 & PoE 2).

Produces newline-delimited JSON (`stats.ndjson`) mapping explicit, implicit,
desecrated, rune/soul-core, and pseudo/weighted-sum stats to Trade API stat IDs
with English (`en`) and Thai (`th`) localizations.
"""

from __future__ import annotations

import argparse
import json
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Iterable


@dataclass(frozen=True)
class StatEntry:
    id: str
    game: str  # "poe1" | "poe2" | "shared"
    type: str  # explicit | implicit | desecrated | fractured | crafted | rune | pseudo | waystone
    text: str
    regex: str
    locales: dict[str, str]
    tags: list[str]
    pseudoGroup: str | None = None
    weight: float = 1.0


SEED_STATS: list[StatEntry] = [
    StatEntry(
        id="explicit.stat_3299347043",
        game="shared",
        type="explicit",
        text="+# to maximum Life",
        regex=r"^\+(\d+(?:\.\d+)?) to maximum Life$",
        locales={"en": "+# to maximum Life", "th": "+# พลังชีวิตสูงสุด"},
        tags=["life", "defence"],
        pseudoGroup="pseudo.pseudo_total_life",
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_1050105434",
        game="shared",
        type="explicit",
        text="+# to maximum Mana",
        regex=r"^\+(\d+(?:\.\d+)?) to maximum Mana$",
        locales={"en": "+# to maximum Mana", "th": "+# มานาสูงสุด"},
        tags=["mana"],
        pseudoGroup="pseudo.pseudo_total_mana",
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_3372524247",
        game="shared",
        type="explicit",
        text="+#% to Fire Resistance",
        regex=r"^\+(\d+(?:\.\d+)?)% to Fire Resistance$",
        locales={"en": "+#% to Fire Resistance", "th": "+#% ต้านทานธาตุไฟ"},
        tags=["resistance", "elemental", "fire"],
        pseudoGroup="pseudo.pseudo_total_elemental_resistance",
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_4220027924",
        game="shared",
        type="explicit",
        text="+#% to Cold Resistance",
        regex=r"^\+(\d+(?:\.\d+)?)% to Cold Resistance$",
        locales={"en": "+#% to Cold Resistance", "th": "+#% ต้านทานธาตุน้ำแข็ง"},
        tags=["resistance", "elemental", "cold"],
        pseudoGroup="pseudo.pseudo_total_elemental_resistance",
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_1671376347",
        game="shared",
        type="explicit",
        text="+#% to Lightning Resistance",
        regex=r"^\+(\d+(?:\.\d+)?)% to Lightning Resistance$",
        locales={"en": "+#% to Lightning Resistance", "th": "+#% ต้านทานธาตุสายฟ้า"},
        tags=["resistance", "elemental", "lightning"],
        pseudoGroup="pseudo.pseudo_total_elemental_resistance",
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_2901986750",
        game="shared",
        type="explicit",
        text="+#% to all Elemental Resistances",
        regex=r"^\+(\d+(?:\.\d+)?)% to all Elemental Resistances$",
        locales={"en": "+#% to all Elemental Resistances", "th": "+#% ต้านทานทุกธาตุ"},
        tags=["resistance", "elemental"],
        pseudoGroup="pseudo.pseudo_total_elemental_resistance",
        weight=3.0,
    ),
    StatEntry(
        id="explicit.stat_2923486259",
        game="shared",
        type="explicit",
        text="+#% to Chaos Resistance",
        regex=r"^\+(\d+(?:\.\d+)?)% to Chaos Resistance$",
        locales={"en": "+#% to Chaos Resistance", "th": "+#% ต้านทานเคออส"},
        tags=["resistance", "chaos"],
        pseudoGroup="pseudo.pseudo_total_chaos_resistance",
        weight=1.0,
    ),
    StatEntry(
        id="implicit.stat_2901986750",
        game="shared",
        type="implicit",
        text="+#% to all Elemental Resistances",
        regex=r"^\+(\d+(?:\.\d+)?)% to all Elemental Resistances$",
        locales={"en": "+#% to all Elemental Resistances", "th": "+#% ต้านทานทุกธาตุ (อิมพลิซิต)"},
        tags=["resistance", "elemental", "implicit"],
        pseudoGroup="pseudo.pseudo_total_elemental_resistance",
        weight=3.0,
    ),
    StatEntry(
        id="explicit.stat_2250533757",
        game="shared",
        type="explicit",
        text="#% increased Movement Speed",
        regex=r"^(\d+(?:\.\d+)?)% increased Movement Speed$",
        locales={"en": "#% increased Movement Speed", "th": "ความเร็วในการเคลื่อนที่เพิ่มขึ้น #%"},
        tags=["speed", "boots"],
        pseudoGroup=None,
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_3981240776",
        game="poe2",
        type="explicit",
        text="+# to Spirit",
        regex=r"^\+(\d+(?:\.\d+)?) to Spirit$",
        locales={"en": "+# to Spirit", "th": "+# สปิริต (Spirit)"},
        tags=["spirit", "poe2"],
        pseudoGroup="pseudo.pseudo_total_spirit",
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_124131830",
        game="poe2",
        type="explicit",
        text="+# to Level of all Skill Gems",
        regex=r"^\+(\d+(?:\.\d+)?) to Level of all Skill Gems$",
        locales={"en": "+# to Level of all Skill Gems", "th": "+# เลเวลสกิลเจมทั้งหมด"},
        tags=["gem_level", "offence"],
        pseudoGroup=None,
        weight=1.0,
    ),
    StatEntry(
        id="desecrated.stat_4015621042",
        game="poe2",
        type="desecrated",
        text="#% increased Energy Shield",
        regex=r"^(\d+(?:\.\d+)?)% increased Energy Shield$",
        locales={"en": "#% increased Energy Shield", "th": "โล่พลังงานเพิ่มขึ้น #% (Desecrated)"},
        tags=["defence", "energy_shield", "desecrated"],
        pseudoGroup=None,
        weight=1.0,
    ),
    StatEntry(
        id="explicit.stat_3917489142",
        game="shared",
        type="explicit",
        text="#% increased Rarity of Items found",
        regex=r"^(\d+(?:\.\d+)?)% increased Rarity of Items found$",
        locales={"en": "#% increased Rarity of Items found", "th": "เพิ่มความหายากของไอเทม #%"},
        tags=["rarity", "mf"],
        pseudoGroup="pseudo.pseudo_total_rarity",
        weight=1.0,
    ),
    # Pseudo / Weighted-Sum Stats
    StatEntry(
        id="pseudo.pseudo_total_elemental_resistance",
        game="shared",
        type="pseudo",
        text="+#% total Elemental Resistance",
        regex=r"^\+(\d+(?:\.\d+)?)% total Elemental Resistance$",
        locales={"en": "+#% total Elemental Resistance", "th": "+#% ต้านทานธาตุรวม"},
        tags=["pseudo", "resistance", "elemental"],
        pseudoGroup="pseudo.pseudo_total_elemental_resistance",
        weight=1.0,
    ),
    StatEntry(
        id="pseudo.pseudo_total_life",
        game="shared",
        type="pseudo",
        text="+# total maximum Life",
        regex=r"^\+(\d+(?:\.\d+)?) total maximum Life$",
        locales={"en": "+# total maximum Life", "th": "+# พลังชีวิตสูงสุดรวม"},
        tags=["pseudo", "life"],
        pseudoGroup="pseudo.pseudo_total_life",
        weight=1.0,
    ),
    # Waystone Danger & Yield Stats
    StatEntry(
        id="waystone.stat_reflect_ele",
        game="poe2",
        type="waystone",
        text="Monsters reflect #% of Elemental Damage",
        regex=r"^Monsters reflect (\d+(?:\.\d+)?)% of Elemental Damage$",
        locales={"en": "Monsters reflect #% of Elemental Damage", "th": "มอนสเตอร์สะท้อนความเสียหายธาตุ #%"},
        tags=["waystone", "danger", "reflect"],
    ),
    StatEntry(
        id="waystone.stat_reflect_phys",
        game="poe2",
        type="waystone",
        text="Monsters reflect #% of Physical Damage",
        regex=r"^Monsters reflect (\d+(?:\.\d+)?)% of Physical Damage$",
        locales={"en": "Monsters reflect #% of Physical Damage", "th": "มอนสเตอร์สะท้อนความเสียหายกายภาพ #%"},
        tags=["waystone", "danger", "reflect"],
    ),
    StatEntry(
        id="waystone.stat_ele_pen",
        game="poe2",
        type="waystone",
        text="Monster Damage Penetrates #% Elemental Resistances",
        regex=r"^Monster Damage Penetrates (\d+(?:\.\d+)?)% Elemental Resistances$",
        locales={"en": "Monster Damage Penetrates #% Elemental Resistances", "th": "มอนสเตอร์เจาะเกราะธาตุ #%"},
        tags=["waystone", "danger", "penetration"],
    ),
    StatEntry(
        id="waystone.stat_waystone_drop_chance",
        game="poe2",
        type="waystone",
        text="#% increased Waystones found in Area",
        regex=r"^(\d+(?:\.\d+)?)% increased Waystones found in Area$",
        locales={"en": "#% increased Waystones found in Area", "th": "โอกาสพบเวย์สโตนในพื้นที่เพิ่มขึ้น #%"},
        tags=["waystone", "yield"],
    ),
]


def load_extra_stats(source_path: Path | None) -> list[StatEntry]:
    if source_path is None or not source_path.exists():
        return []
    raw = json.loads(source_path.read_text(encoding="utf-8"))
    return [StatEntry(**entry) for entry in raw]


def write_stats_ndjson(stats: Iterable[StatEntry], output_path: Path) -> int:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    seen_ids: set[str] = set()
    count = 0
    with output_path.open("w", encoding="utf-8", newline="\n") as fh:
        for stat in stats:
            if stat.id in seen_ids:
                continue
            seen_ids.add(stat.id)
            fh.write(json.dumps(asdict(stat), ensure_ascii=False) + "\n")
            count += 1
    return count


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate POEKrub stats.ndjson")
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "data" / "stats.ndjson",
    )
    parser.add_argument("--extra", type=Path, default=None)
    args = parser.parse_args()

    stats = [*SEED_STATS, *load_extra_stats(args.extra)]
    count = write_stats_ndjson(stats, args.output)
    print(f"Wrote {count} stats to {args.output}")


if __name__ == "__main__":
    main()
