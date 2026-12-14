use poekrub_parser::{ItemMod, ModKind};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MatchError {
    #[error("failed to parse NDJSON record: {0}")]
    InvalidNdjson(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemDictionaryEntry {
    pub id: String,
    pub game: String,
    pub category: String,
    pub base_type: String,
    pub name: String,
    pub locales: HashMap<String, String>,
    pub tags: Vec<String>,
    pub trade_tag: Option<String>,
    pub stack_size: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatDictionaryEntry {
    pub id: String,
    pub game: String,
    #[serde(rename = "type")]
    pub stat_type: String,
    pub text: String,
    pub regex: String,
    pub locales: HashMap<String, String>,
    pub tags: Vec<String>,
    pub pseudo_group: Option<String>,
    pub weight: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchedStat {
    pub stat_id: String,
    pub mod_kind: ModKind,
    pub normalized_text: String,
    pub localized_th: Option<String>,
    pub value: Option<f64>,
    pub pseudo_group: Option<String>,
    pub weight: f64,
    pub confidence: f64,
}

#[derive(Debug, Default)]
pub struct MatcherIndex {
    items: Vec<ItemDictionaryEntry>,
    stats: Vec<(StatDictionaryEntry, Option<Regex>)>,
}

impl MatcherIndex {
    pub fn from_ndjson(items_ndjson: &str, stats_ndjson: &str) -> Result<Self, MatchError> {
        let mut items = Vec::new();
        for line in items_ndjson.lines().map(str::trim).filter(|l| !l.is_empty()) {
            items.push(serde_json::from_str::<ItemDictionaryEntry>(line)?);
        }

        let mut stats = Vec::new();
        for line in stats_ndjson.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let entry = serde_json::from_str::<StatDictionaryEntry>(line)?;
            let compiled = Regex::new(&entry.regex).ok();
            stats.push((entry, compiled));
        }

        Ok(Self { items, stats })
    }

    pub fn items_len(&self) -> usize {
        self.items.len()
    }

    pub fn stats_len(&self) -> usize {
        self.stats.len()
    }

    /// Finds the closest item entry across `en`/`th` names and `baseType` using exact + Levenshtein matching.
    pub fn match_item(&self, query: &str) -> Option<(ItemDictionaryEntry, f64)> {
        let norm_query = normalize_text(query);
        if norm_query.is_empty() {
            return None;
        }

        let mut best: Option<(ItemDictionaryEntry, f64)> = None;
        for entry in &self.items {
            let mut candidates = vec![entry.name.as_str(), entry.base_type.as_str()];
            for loc in entry.locales.values() {
                candidates.push(loc.as_str());
            }

            let score = candidates
                .into_iter()
                .map(|cand| similarity(&norm_query, &normalize_text(cand)))
                .fold(0.0_f64, f64::max);

            if score >= 0.72 && best.as_ref().is_none_or(|(_, b)| score > *b) {
                best = Some((entry.clone(), score));
            }
        }
        best
    }

    /// Matches a parsed `ItemMod` to a `stats.ndjson` entry, preferring regex capture then fuzzy similarity.
    pub fn match_mod(&self, item_mod: &ItemMod) -> Option<MatchedStat> {
        let target_type = match item_mod.kind {
            ModKind::Implicit => "implicit",
            ModKind::Desecrated => "desecrated",
            ModKind::Waystone => "waystone",
            _ => "explicit",
        };

        let mut best: Option<MatchedStat> = None;

        for (entry, regex_opt) in &self.stats {
            if let Some(re) = regex_opt {
                if let Some(caps) = re.captures(item_mod.text.trim()) {
                    let value = caps
                        .get(1)
                        .and_then(|m| m.as_str().parse::<f64>().ok())
                        .or_else(|| item_mod.values.first().copied());
                    let type_bonus = if entry.stat_type == target_type { 1.0 } else { 0.94 };
                    if best.as_ref().is_none_or(|b| type_bonus > b.confidence) {
                        best = Some(MatchedStat {
                            stat_id: entry.id.clone(),
                            mod_kind: item_mod.kind,
                            normalized_text: entry.text.clone(),
                            localized_th: entry.locales.get("th").cloned(),
                            value,
                            pseudo_group: entry.pseudo_group.clone(),
                            weight: entry.weight.unwrap_or(1.0),
                            confidence: type_bonus,
                        });
                    }
                }
            }
        }

        if best.is_some() {
            return best;
        }

        let norm_mod = normalize_template(&item_mod.text);
        for (entry, _) in &self.stats {
            let sim = similarity(&norm_mod, &normalize_template(&entry.text));
            if sim >= 0.78 && best.as_ref().is_none_or(|b| sim > b.confidence) {
                best = Some(MatchedStat {
                    stat_id: entry.id.clone(),
                    mod_kind: item_mod.kind,
                    normalized_text: entry.text.clone(),
                    localized_th: entry.locales.get("th").cloned(),
                    value: item_mod.values.first().copied(),
                    pseudo_group: entry.pseudo_group.clone(),
                    weight: entry.weight.unwrap_or(1.0),
                    confidence: sim,
                });
            }
        }
        best
    }

    pub fn translate_item_name(&self, name: &str, locale: &str) -> Option<String> {
        let (entry, _) = self.match_item(name)?;
        entry.locales.get(locale).cloned()
    }
}

pub fn normalize_text(input: &str) -> String {
    input
        .trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn normalize_template(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_num = false;
    for ch in input.trim().chars() {
        if ch.is_ascii_digit() || ch == '.' {
            if !in_num {
                out.push('#');
                in_num = true;
            }
        } else {
            in_num = false;
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

pub fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    if a_chars.is_empty() {
        return b_chars.len();
    }
    if b_chars.is_empty() {
        return a_chars.len();
    }

    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];

    for (i, &ca) in a_chars.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1)
                .min(curr[j] + 1)
                .min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

pub fn similarity(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let max_len = a.chars().count().max(b.chars().count());
    if max_len == 0 {
        return 1.0;
    }
    let dist = levenshtein(a, b);
    1.0 - (dist as f64 / max_len as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_ITEMS: &str = r#"{"id":"currency.divine-orb","game":"shared","category":"currency","baseType":"Divine Orb","name":"Divine Orb","locales":{"en":"Divine Orb","th":"ลูกแก้วดิไวน์ (Divine Orb)"},"tags":["currency"],"tradeTag":"divine","stackSize":20}
{"id":"unique.ingenuity","game":"poe2","category":"unique","baseType":"Utility Belt","name":"Ingenuity","locales":{"en":"Ingenuity","th":"เข็มขัดอินเจนูอิตี (Ingenuity)"},"tags":["unique"],"tradeTag":"ingenuity","stackSize":1}"#;

    const SAMPLE_STATS: &str = r#"{"id":"explicit.stat_3299347043","game":"shared","type":"explicit","text":"+# to maximum Life","regex":"^\\+(\\d+(?:\\.\\d+)?) to maximum Life$","locales":{"en":"+# to maximum Life","th":"+# พลังชีวิตสูงสุด"},"tags":["life"],"pseudoGroup":"pseudo.pseudo_total_life","weight":1.0}
{"id":"explicit.stat_2901986750","game":"shared","type":"explicit","text":"+#% to all Elemental Resistances","regex":"^\\+(\\d+(?:\\.\\d+)?)% to all Elemental Resistances$","locales":{"en":"+#% to all Elemental Resistances","th":"+#% ต้านทานทุกธาตุ"},"tags":["resistance"],"pseudoGroup":"pseudo.pseudo_total_elemental_resistance","weight":3.0}"#;

    #[test]
    fn matches_item_with_fuzzy_typo_and_translates_to_thai() {
        let index = MatcherIndex::from_ndjson(SAMPLE_ITEMS, SAMPLE_STATS).unwrap();
        let (matched, score) = index.match_item("Divne Orb").expect("fuzzy match");
        assert_eq!(matched.id, "currency.divine-orb");
        assert!(score > 0.8);
        assert_eq!(
            index.translate_item_name("Ingenuity", "th").as_deref(),
            Some("เข็มขัดอินเจนูอิตี (Ingenuity)")
        );
    }

    #[test]
    fn matches_stat_and_extracts_pseudo_weight() {
        let index = MatcherIndex::from_ndjson(SAMPLE_ITEMS, SAMPLE_STATS).unwrap();
        let item_mod = ItemMod {
            kind: ModKind::Explicit,
            text: "+18% to all Elemental Resistances".to_string(),
            tier: None,
            values: vec![18.0],
            roll_range: None,
        };
        let stat = index.match_mod(&item_mod).expect("stat match");
        assert_eq!(stat.stat_id, "explicit.stat_2901986750");
        assert_eq!(stat.value, Some(18.0));
        assert_eq!(stat.weight, 3.0);
        assert_eq!(
            stat.pseudo_group.as_deref(),
            Some("pseudo.pseudo_total_elemental_resistance")
        );
    }
}
