#!/usr/bin/env python3
"""Offline item dictionary generator for POEKrub (PoE 1 & PoE 2).

Produces newline-delimited JSON (`items.ndjson`) covering currencies, waystones,
precursor tablets, runes, soul cores, skill gems, and notable uniques with
English (`en`) and Thai (`th`) localizations.
"""

from __future__ import annotations

import argparse
import json
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Iterable


@dataclass(frozen=True)
class ItemEntry:
    id: str
    game: str  # "poe1" | "poe2" | "shared"
    category: str  # currency | waystone | tablet | rune | soul_core | gem | unique | base
    baseType: str
    name: str
    locales: dict[str, str]
    tags: list[str]
    tradeTag: str | None = None
    stackSize: int = 1


SEED_ITEMS: list[ItemEntry] = [
    # Currencies (PoE2 & PoE1)
    ItemEntry(
        id="currency.divine-orb",
        game="shared",
        category="currency",
        baseType="Divine Orb",
        name="Divine Orb",
        locales={"en": "Divine Orb", "th": "ลูกแก้วดิไวน์ (Divine Orb)"},
        tags=["currency", "high_value"],
        tradeTag="divine",
        stackSize=20,
    ),
    ItemEntry(
        id="currency.exalted-orb",
        game="shared",
        category="currency",
        baseType="Exalted Orb",
        name="Exalted Orb",
        locales={"en": "Exalted Orb", "th": "ลูกแก้วเอ็กซอลเต็ด (Exalted Orb)"},
        tags=["currency", "benchmark"],
        tradeTag="exalted",
        stackSize=20,
    ),
    ItemEntry(
        id="currency.chaos-orb",
        game="shared",
        category="currency",
        baseType="Chaos Orb",
        name="Chaos Orb",
        locales={"en": "Chaos Orb", "th": "ลูกแก้วเคออส (Chaos Orb)"},
        tags=["currency", "benchmark"],
        tradeTag="chaos",
        stackSize=20,
    ),
    ItemEntry(
        id="currency.mirror-of-kalandra",
        game="shared",
        category="currency",
        baseType="Mirror of Kalandra",
        name="Mirror of Kalandra",
        locales={"en": "Mirror of Kalandra", "th": "กระจกแห่งคาลันดรา (Mirror of Kalandra)"},
        tags=["currency", "mirror"],
        tradeTag="mirror",
        stackSize=10,
    ),
    ItemEntry(
        id="currency.orb-of-alchemy",
        game="shared",
        category="currency",
        baseType="Orb of Alchemy",
        name="Orb of Alchemy",
        locales={"en": "Orb of Alchemy", "th": "ลูกแก้วเล่นแร่แปรธาตุ (Orb of Alchemy)"},
        tags=["currency"],
        tradeTag="alch",
        stackSize=20,
    ),
    ItemEntry(
        id="currency.vaal-orb",
        game="shared",
        category="currency",
        baseType="Vaal Orb",
        name="Vaal Orb",
        locales={"en": "Vaal Orb", "th": "ลูกแก้ววาล (Vaal Orb)"},
        tags=["currency", "corruption"],
        tradeTag="vaal",
        stackSize=20,
    ),
    ItemEntry(
        id="currency.regal-orb",
        game="shared",
        category="currency",
        baseType="Regal Orb",
        name="Regal Orb",
        locales={"en": "Regal Orb", "th": "ลูกแก้วรีเกิล (Regal Orb)"},
        tags=["currency"],
        tradeTag="regal",
        stackSize=20,
    ),
    ItemEntry(
        id="currency.orb-of-chance",
        game="shared",
        category="currency",
        baseType="Orb of Chance",
        name="Orb of Chance",
        locales={"en": "Orb of Chance", "th": "ลูกแก้วแห่งโอกาส (Orb of Chance)"},
        tags=["currency"],
        tradeTag="chance",
        stackSize=20,
    ),
    # PoE2 Waystones & Tablets
    ItemEntry(
        id="waystone.tier-15",
        game="poe2",
        category="waystone",
        baseType="Waystone (Tier 15)",
        name="Waystone (Tier 15)",
        locales={"en": "Waystone (Tier 15)", "th": "เวย์สโตน ระดับ 15 (Waystone Tier 15)"},
        tags=["waystone", "endgame", "tier_15"],
        tradeTag="waystone-15",
    ),
    ItemEntry(
        id="waystone.tier-16",
        game="poe2",
        category="waystone",
        baseType="Waystone (Tier 16)",
        name="Waystone (Tier 16)",
        locales={"en": "Waystone (Tier 16)", "th": "เวย์สโตน ระดับ 16 (Waystone Tier 16)"},
        tags=["waystone", "endgame", "tier_16"],
        tradeTag="waystone-16",
    ),
    ItemEntry(
        id="tablet.breach-precursor",
        game="poe2",
        category="tablet",
        baseType="Breach Precursor Tablet",
        name="Breach Precursor Tablet",
        locales={"en": "Breach Precursor Tablet", "th": "ศิลาพรีเคอร์เซอร์บรีช (Breach Precursor Tablet)"},
        tags=["tablet", "breach", "endgame"],
        tradeTag="breach-precursor-tablet",
    ),
    ItemEntry(
        id="tablet.ritual-precursor",
        game="poe2",
        category="tablet",
        baseType="Ritual Precursor Tablet",
        name="Ritual Precursor Tablet",
        locales={"en": "Ritual Precursor Tablet", "th": "ศิลาพรีเคอร์เซอร์พิธีกรรม (Ritual Precursor Tablet)"},
        tags=["tablet", "ritual", "endgame"],
        tradeTag="ritual-precursor-tablet",
    ),
    ItemEntry(
        id="tablet.delirium-precursor",
        game="poe2",
        category="tablet",
        baseType="Delirium Precursor Tablet",
        name="Delirium Precursor Tablet",
        locales={"en": "Delirium Precursor Tablet", "th": "ศิลาพรีเคอร์เซอร์เดลิเรียม (Delirium Precursor Tablet)"},
        tags=["tablet", "delirium", "endgame"],
        tradeTag="delirium-precursor-tablet",
    ),
    ItemEntry(
        id="tablet.expedition-precursor",
        game="poe2",
        category="tablet",
        baseType="Expedition Precursor Tablet",
        name="Expedition Precursor Tablet",
        locales={"en": "Expedition Precursor Tablet", "th": "ศิลาพรีเคอร์เซอร์เอ็กซ์เพดิชัน (Expedition Precursor Tablet)"},
        tags=["tablet", "expedition", "endgame"],
        tradeTag="expedition-precursor-tablet",
    ),
    # PoE2 Runes & Soul Cores
    ItemEntry(
        id="rune.iron-rune",
        game="poe2",
        category="rune",
        baseType="Iron Rune",
        name="Iron Rune",
        locales={"en": "Iron Rune", "th": "รูนเหล็ก (Iron Rune)"},
        tags=["rune", "socketable"],
        tradeTag="iron-rune",
        stackSize=10,
    ),
    ItemEntry(
        id="rune.storm-rune",
        game="poe2",
        category="rune",
        baseType="Storm Rune",
        name="Storm Rune",
        locales={"en": "Storm Rune", "th": "รูนพายุ (Storm Rune)"},
        tags=["rune", "socketable", "lightning"],
        tradeTag="storm-rune",
        stackSize=10,
    ),
    ItemEntry(
        id="soul_core.azalotl",
        game="poe2",
        category="soul_core",
        baseType="Soul Core of Azcapa",
        name="Soul Core of Azcapa",
        locales={"en": "Soul Core of Azcapa", "th": "แก่นวิญญาณอัซคาปา (Soul Core of Azcapa)"},
        tags=["soul_core", "socketable", "rarity"],
        tradeTag="soul-core-of-azcapa",
        stackSize=10,
    ),
    ItemEntry(
        id="soul_core.citaqualotl",
        game="poe2",
        category="soul_core",
        baseType="Soul Core of Citaqualotl",
        name="Soul Core of Citaqualotl",
        locales={"en": "Soul Core of Citaqualotl", "th": "แก่นวิญญาณซิตาควาลอตล์ (Soul Core of Citaqualotl)"},
        tags=["soul_core", "socketable", "resistance"],
        tradeTag="soul-core-of-citaqualotl",
        stackSize=10,
    ),
    # Uniques & Skill Gems
    ItemEntry(
        id="unique.headhunter",
        game="shared",
        category="unique",
        baseType="Heavy Belt",
        name="Headhunter",
        locales={"en": "Headhunter", "th": "นักล่าค่าหัว (Headhunter)"},
        tags=["unique", "belt", "chase"],
        tradeTag="headhunter",
    ),
    ItemEntry(
        id="unique.ingenuity",
        game="poe2",
        category="unique",
        baseType="Utility Belt",
        name="Ingenuity",
        locales={"en": "Ingenuity", "th": "เข็มขัดอินเจนูอิตี (Ingenuity)"},
        tags=["unique", "belt", "chase"],
        tradeTag="ingenuity",
    ),
    ItemEntry(
        id="unique.astramentis",
        game="shared",
        category="unique",
        baseType="Stellar Amulet",
        name="Astramentis",
        locales={"en": "Astramentis", "th": "แอสทราเมนติส (Astramentis)"},
        tags=["unique", "amulet", "attributes"],
        tradeTag="astramentis",
    ),
    ItemEntry(
        id="gem.uncut-spirit-20",
        game="poe2",
        category="gem",
        baseType="Uncut Spirit Gem",
        name="Uncut Spirit Gem (Level 20)",
        locales={"en": "Uncut Spirit Gem (Level 20)", "th": "อัญมณีวิญญาณดิบ เลเวล 20"},
        tags=["gem", "spirit", "level_20"],
        tradeTag="uncut-spirit-gem-20",
    ),
    ItemEntry(
        id="gem.uncut-skill-20",
        game="poe2",
        category="gem",
        baseType="Uncut Skill Gem",
        name="Uncut Skill Gem (Level 20)",
        locales={"en": "Uncut Skill Gem (Level 20)", "th": "อัญมณีสกิลดิบ เลเวล 20"},
        tags=["gem", "skill", "level_20"],
        tradeTag="uncut-skill-gem-20",
    ),
]


def load_extra_items(source_path: Path | None) -> list[ItemEntry]:
    if source_path is None or not source_path.exists():
        return []
    raw = json.loads(source_path.read_text(encoding="utf-8"))
    return [ItemEntry(**entry) for entry in raw]


def write_items_ndjson(items: Iterable[ItemEntry], output_path: Path) -> int:
    output_path.parent.mkdir(parents=True, exist_ok=True)
    seen_ids: set[str] = set()
    count = 0
    with output_path.open("w", encoding="utf-8", newline="\n") as fh:
        for item in items:
            if item.id in seen_ids:
                continue
            seen_ids.add(item.id)
            fh.write(json.dumps(asdict(item), ensure_ascii=False) + "\n")
            count += 1
    return count


def main() -> None:
    parser = argparse.ArgumentParser(description="Generate POEKrub items.ndjson")
    parser.add_argument(
        "--output",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "data" / "items.ndjson",
    )
    parser.add_argument("--extra", type=Path, default=None)
    args = parser.parse_args()

    items = [*SEED_ITEMS, *load_extra_items(args.extra)]
    count = write_items_ndjson(items, args.output)
    print(f"Wrote {count} items to {args.output}")


if __name__ == "__main__":
    main()
