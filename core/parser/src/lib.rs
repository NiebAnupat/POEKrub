use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("clipboard text is empty")]
    EmptyInput,
    #[error("missing item rarity or base type")]
    MissingHeader,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameVersion {
    Poe1,
    Poe2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemRarity {
    Normal,
    Magic,
    Rare,
    Unique,
    Currency,
    Gem,
    DivinationCard,
    Quest,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModKind {
    Implicit,
    Explicit,
    Desecrated,
    Enchant,
    Fractured,
    Crafted,
    Rune,
    SoulCore,
    Waystone,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemMod {
    pub kind: ModKind,
    pub text: String,
    pub tier: Option<String>,
    pub values: Vec<f64>,
    pub roll_range: Option<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedItem {
    pub game: GameVersion,
    pub item_class: String,
    pub rarity: ItemRarity,
    pub name: String,
    pub base_type: String,
    pub item_level: Option<u32>,
    pub quality: Option<u32>,
    pub stack_size: Option<(u32, u32)>,
    pub sockets: Option<String>,
    pub runes: Vec<String>,
    pub soul_cores: Vec<String>,
    pub waystone_tier: Option<u32>,
    pub waystone_drop_bonus: Option<u32>,
    pub corrupted: bool,
    pub mirrored: bool,
    pub unidentified: bool,
    pub mods: Vec<ItemMod>,
    pub raw_text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhisperDirection {
    Incoming,
    Outgoing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeWhisper {
    pub timestamp: Option<String>,
    pub direction: WhisperDirection,
    pub player: String,
    pub league: String,
    pub item_name: String,
    pub price_amount: f64,
    pub price_currency: String,
    pub stash_tab: Option<String>,
    pub grid_x: Option<u32>,
    pub grid_y: Option<u32>,
    pub raw_line: String,
}

fn num_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[-+]?\d+(?:\.\d+)?").expect("valid number regex"))
}

fn roll_range_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"\((\d+(?:\.\d+)?)\s*-\s*(\d+(?:\.\d+)?)\)").expect("valid range regex")
    })
}

fn whisper_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r#"^(?:(?P<ts>\d{4}/\d{2}/\d{2}\s+\d{2}:\d{2}:\d{2}).*?)?@(?P<dir>From|To)\s+(?:<[^>]+>\s+)?(?P<player>[^:]+):\s+Hi,\s+I\s+(?:would\s+like|want)\s+to\s+buy\s+your\s+(?P<item>.+?)\s+listed\s+for\s+(?P<amount>\d+(?:\.\d+)?)\s+(?P<currency>.+?)\s+in\s+(?P<league>[^(]+?)(?:\s+\(stash\s+tab\s+"(?P<tab>[^"]+)";\s+position:\s+left\s+(?P<x>\d+),\s+top\s+(?P<y>\d+)\))?\.?$"#,
        )
        .expect("valid whisper regex")
    })
}

fn extract_numbers(text: &str) -> Vec<f64> {
    num_regex()
        .find_iter(text)
        .filter_map(|m| m.as_str().parse::<f64>().ok())
        .collect()
}

fn extract_roll_range(text: &str) -> Option<(f64, f64)> {
    let caps = roll_range_regex().captures(text)?;
    let min = caps.get(1)?.as_str().parse::<f64>().ok()?;
    let max = caps.get(2)?.as_str().parse::<f64>().ok()?;
    Some((min, max))
}

fn strip_mod_annotations(line: &str) -> (String, Option<ModKind>, Option<String>) {
    let mut cleaned = line.trim().to_string();
    let mut explicit_kind = None;
    let mut tier = None;

    if let Some(stripped) = cleaned.strip_suffix("(implicit)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::Implicit);
    } else if let Some(stripped) = cleaned.strip_suffix("(desecrated)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::Desecrated);
    } else if let Some(stripped) = cleaned.strip_suffix("(enchant)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::Enchant);
    } else if let Some(stripped) = cleaned.strip_suffix("(fractured)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::Fractured);
    } else if let Some(stripped) = cleaned.strip_suffix("(crafted)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::Crafted);
    } else if let Some(stripped) = cleaned.strip_suffix("(rune)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::Rune);
    } else if let Some(stripped) = cleaned.strip_suffix("(soul core)") {
        cleaned = stripped.trim().to_string();
        explicit_kind = Some(ModKind::SoulCore);
    }

    if let Some(idx) = cleaned.find(" [Tier ") {
        let end = cleaned[idx..].find(']').map(|e| idx + e + 1);
        if let Some(end_idx) = end {
            tier = Some(cleaned[idx + 2..end_idx - 1].to_string());
            cleaned = cleaned[..idx].trim().to_string();
        }
    }

    (cleaned, explicit_kind, tier)
}

fn parse_rarity(raw: &str) -> ItemRarity {
    match raw.trim().to_ascii_lowercase().as_str() {
        "normal" => ItemRarity::Normal,
        "magic" => ItemRarity::Magic,
        "rare" => ItemRarity::Rare,
        "unique" => ItemRarity::Unique,
        "currency" => ItemRarity::Currency,
        "gem" | "skill gem" | "support gem" => ItemRarity::Gem,
        "divination card" => ItemRarity::DivinationCard,
        "quest" => ItemRarity::Quest,
        _ => ItemRarity::Unknown,
    }
}

fn is_metadata_line(line: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "Item Class:",
        "Rarity:",
        "Item Level:",
        "Quality:",
        "Stack Size:",
        "Sockets:",
        "Waystone Tier:",
        "Waystone Drop Chance:",
        "Area Level:",
        "Armour:",
        "Evasion Rating:",
        "Energy Shield:",
        "Block:",
        "Physical Damage:",
        "Elemental Damage:",
        "Critical Hit Chance:",
        "Attacks per Second:",
        "Requires:",
        "Level:",
        "Spirit:",
        "Note:",
    ];
    PREFIXES.iter().any(|p| line.starts_with(p))
        || line.starts_with('{')
        || line == "Corrupted"
        || line == "Mirrored"
        || line == "Unidentified"
        || line.starts_with("Place into ")
        || line.starts_with("Right click ")
}

/// Parses PoE 1 & PoE 2 `Ctrl+C` or `Ctrl+Alt+C` clipboard text into `ParsedItem`.
pub fn parse_clipboard_item(raw: &str) -> Result<ParsedItem, ParseError> {
    let normalized = raw.replace("\r\n", "\n");
    let trimmed = normalized.trim();
    if trimmed.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    let sections: Vec<Vec<&str>> = trimmed
        .split("\n--------\n")
        .map(|block| {
            block
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect()
        })
        .filter(|lines: &Vec<&str>| !lines.is_empty())
        .collect();

    if sections.is_empty() {
        return Err(ParseError::MissingHeader);
    }

    let header = &sections[0];
    let mut item_class = String::new();
    let mut rarity = ItemRarity::Unknown;
    let mut header_names: Vec<String> = Vec::new();

    for line in header {
        if let Some(rest) = line.strip_prefix("Item Class:") {
            item_class = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("Rarity:") {
            rarity = parse_rarity(rest);
        } else {
            header_names.push((*line).to_string());
        }
    }

    if header_names.is_empty() || rarity == ItemRarity::Unknown {
        return Err(ParseError::MissingHeader);
    }

    let (name, base_type) = if header_names.len() >= 2 {
        (header_names[0].clone(), header_names[1].clone())
    } else {
        (header_names[0].clone(), header_names[0].clone())
    };

    let is_waystone = item_class.to_ascii_lowercase().contains("waystone")
        || base_type.to_ascii_lowercase().contains("waystone");
    let game = if is_waystone
        || item_class.to_ascii_lowercase().contains("tablet")
        || normalized.contains("(desecrated)")
        || normalized.contains("(rune)")
        || normalized.contains("(soul core)")
        || normalized.contains("Spirit:")
    {
        GameVersion::Poe2
    } else {
        GameVersion::Poe1
    };

    let mut item_level = None;
    let mut quality = None;
    let mut stack_size = None;
    let mut sockets = None;
    let mut runes = Vec::new();
    let mut soul_cores = Vec::new();
    let mut waystone_tier = None;
    let mut waystone_drop_bonus = None;
    let mut corrupted = false;
    let mut mirrored = false;
    let mut unidentified = false;
    let mut mods = Vec::new();
    let mut pending_tier: Option<String> = None;
    let mut pending_kind: Option<ModKind> = None;

    for section in sections.iter().skip(1) {
        let section_has_implicit = section.iter().any(|l| l.ends_with("(implicit)"));
        for &line in section {
            if line.starts_with("{ ") && line.ends_with('}') {
                if line.contains("Implicit Modifier") {
                    pending_kind = Some(ModKind::Implicit);
                } else if line.contains("Desecrated Modifier") {
                    pending_kind = Some(ModKind::Desecrated);
                } else if line.contains("Crafted Modifier") {
                    pending_kind = Some(ModKind::Crafted);
                } else if line.contains("Fractured Modifier") {
                    pending_kind = Some(ModKind::Fractured);
                } else {
                    pending_kind = Some(ModKind::Explicit);
                }
                pending_tier = line
                    .split('"')
                    .nth(1)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                continue;
            }

            if let Some(rest) = line.strip_prefix("Item Level:") {
                item_level = rest.trim().parse::<u32>().ok();
                continue;
            }
            if let Some(rest) = line.strip_prefix("Quality:") {
                let digits: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
                quality = digits.parse::<u32>().ok();
                continue;
            }
            if let Some(rest) = line.strip_prefix("Stack Size:") {
                let parts: Vec<u32> = rest
                    .split('/')
                    .filter_map(|p| {
                        p.chars()
                            .filter(|c| c.is_ascii_digit())
                            .collect::<String>()
                            .parse::<u32>()
                            .ok()
                    })
                    .collect();
                if parts.len() == 2 {
                    stack_size = Some((parts[0], parts[1]));
                }
                continue;
            }
            if let Some(rest) = line.strip_prefix("Sockets:") {
                sockets = Some(rest.trim().to_string());
                continue;
            }
            if let Some(rest) = line.strip_prefix("Waystone Tier:") {
                waystone_tier = rest.trim().parse::<u32>().ok();
                continue;
            }
            if let Some(rest) = line.strip_prefix("Waystone Drop Chance:") {
                let digits: String = rest.chars().filter(|c| c.is_ascii_digit()).collect();
                waystone_drop_bonus = digits.parse::<u32>().ok();
                continue;
            }
            if line == "Corrupted" {
                corrupted = true;
                continue;
            }
            if line == "Mirrored" {
                mirrored = true;
                continue;
            }
            if line == "Unidentified" {
                unidentified = true;
                continue;
            }
            if is_metadata_line(line) {
                continue;
            }

            let (cleaned, explicit_kind, inline_tier) = strip_mod_annotations(line);
            if cleaned.is_empty() {
                continue;
            }

            let kind = explicit_kind.or(pending_kind).unwrap_or_else(|| {
                if is_waystone {
                    ModKind::Waystone
                } else if section_has_implicit {
                    ModKind::Implicit
                } else {
                    ModKind::Explicit
                }
            });

            if kind == ModKind::Rune {
                runes.push(cleaned.clone());
            } else if kind == ModKind::SoulCore {
                soul_cores.push(cleaned.clone());
            }

            let roll_range = extract_roll_range(&cleaned);
            let values = extract_numbers(&cleaned);
            let tier = inline_tier.or_else(|| pending_tier.take());
            pending_kind = None;

            mods.push(ItemMod {
                kind,
                text: cleaned,
                tier,
                values,
                roll_range,
            });
        }
    }

    Ok(ParsedItem {
        game,
        item_class,
        rarity,
        name,
        base_type,
        item_level,
        quality,
        stack_size,
        sockets,
        runes,
        soul_cores,
        waystone_tier,
        waystone_drop_bonus,
        corrupted,
        mirrored,
        unidentified,
        mods,
        raw_text: normalized,
    })
}

/// Parses an incoming or outgoing PoE `Client.txt` trade whisper line.
pub fn parse_trade_whisper(line: &str) -> Option<TradeWhisper> {
    let trimmed = line.trim();
    let caps = whisper_regex().captures(trimmed)?;
    let direction = match caps.name("dir")?.as_str() {
        "From" => WhisperDirection::Incoming,
        "To" => WhisperDirection::Outgoing,
        _ => return None,
    };

    Some(TradeWhisper {
        timestamp: caps.name("ts").map(|m| m.as_str().to_string()),
        direction,
        player: caps.name("player")?.as_str().trim().to_string(),
        league: caps.name("league")?.as_str().trim().to_string(),
        item_name: caps.name("item")?.as_str().trim().to_string(),
        price_amount: caps.name("amount")?.as_str().parse::<f64>().ok()?,
        price_currency: caps.name("currency")?.as_str().trim().to_string(),
        stash_tab: caps.name("tab").map(|m| m.as_str().to_string()),
        grid_x: caps
            .name("x")
            .and_then(|m| m.as_str().parse::<u32>().ok()),
        grid_y: caps
            .name("y")
            .and_then(|m| m.as_str().parse::<u32>().ok()),
        raw_line: trimmed.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_poe2_rare_item_with_desecrated_and_rune_mods() {
        let sample = "\
Item Class: Boots
Rarity: Rare
Storm Stride
Steeltoe Boots
--------
Quality: +20% (augmented)
Armour: 245 (augmented)
--------
Requires: Level 65, 92 Str
--------
Sockets: S S
--------
Item Level: 81
--------
+18% to all Elemental Resistances (implicit)
--------
+45% to Fire Resistance (rune)
--------
+88 to maximum Life
30% increased Movement Speed
+41% to Cold Resistance
+35% increased Energy Shield (desecrated)
--------
Corrupted";

        let item = parse_clipboard_item(sample).expect("should parse rare boots");
        assert_eq!(item.game, GameVersion::Poe2);
        assert_eq!(item.rarity, ItemRarity::Rare);
        assert_eq!(item.name, "Storm Stride");
        assert_eq!(item.base_type, "Steeltoe Boots");
        assert_eq!(item.item_level, Some(81));
        assert_eq!(item.quality, Some(20));
        assert_eq!(item.runes, vec!["+45% to Fire Resistance"]);
        assert!(item.corrupted);

        assert_eq!(item.mods[0].kind, ModKind::Implicit);
        assert_eq!(item.mods[1].kind, ModKind::Rune);
        assert_eq!(item.mods[5].kind, ModKind::Desecrated);
        assert_eq!(item.mods[2].values, vec![88.0]);
    }

    #[test]
    fn parses_poe2_waystone_with_tier_and_danger_mods() {
        let sample = "\
Item Class: Waystones
Rarity: Rare
Blighted Path
Waystone (Tier 15)
--------
Waystone Tier: 15
Waystone Drop Chance: +220% (augmented)
--------
Item Level: 80
--------
Monsters reflect 18% of Elemental Damage
Monster Damage Penetrates 12% Elemental Resistances
65% increased Waystones found in Area";

        let item = parse_clipboard_item(sample).expect("should parse waystone");
        assert_eq!(item.game, GameVersion::Poe2);
        assert_eq!(item.waystone_tier, Some(15));
        assert_eq!(item.waystone_drop_bonus, Some(220));
        assert_eq!(item.mods.len(), 3);
        assert_eq!(item.mods[0].kind, ModKind::Waystone);
    }

    #[test]
    fn parses_incoming_trade_whisper_with_stash_coordinates() {
        let line = r#"2026/12/10 13:10:02 12345 [INFO Client 999] @From <GUILD> ExileBuyer: Hi, I would like to buy your Ingenuity Utility Belt listed for 12 divine in Dawn of the Hunt (stash tab "Sell"; position: left 4, top 7)"#;
        let whisper = parse_trade_whisper(line).expect("should parse whisper");
        assert_eq!(whisper.direction, WhisperDirection::Incoming);
        assert_eq!(whisper.player, "ExileBuyer");
        assert_eq!(whisper.item_name, "Ingenuity Utility Belt");
        assert_eq!(whisper.price_amount, 12.0);
        assert_eq!(whisper.price_currency, "divine");
        assert_eq!(whisper.league, "Dawn of the Hunt");
        assert_eq!(whisper.stash_tab.as_deref(), Some("Sell"));
        assert_eq!(whisper.grid_x, Some(4));
        assert_eq!(whisper.grid_y, Some(7));
    }
}
