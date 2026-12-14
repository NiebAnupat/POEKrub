use chrono::{DateTime, Utc};
use poekrub_matcher::{MatchedStat, MatcherIndex};
use poekrub_parser::{ItemRarity, ParsedItem};
use poekrub_trade_client::{
    build_filters_from_matched_stats, filter_outliers, ITradeClient, TradeError,
    TradeSearchRequest,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Mutex;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PricingError {
    #[error("SQLite repository error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("trade client error: {0}")]
    Trade(#[from] TradeError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceSource {
    SnapshotCache,
    LiveTradeApi,
    Hybrid,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnapshotEntry {
    pub item_key: String,
    pub league: String,
    pub source_name: String, // "poe.ninja" | "poe2scout"
    pub chaos_value: f64,
    pub exalted_value: f64,
    pub divine_value: f64,
    pub confidence: f64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModAttribution {
    pub stat_id: String,
    pub text: String,
    pub localized_th: Option<String>,
    pub value: Option<f64>,
    pub tier: Option<String>,
    pub impact: ModImpact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModImpact {
    HighValue,
    Helpful,
    Neutral,
    BrickRisk,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PriceResult {
    pub item_name: String,
    pub base_type: String,
    pub localized_name_th: Option<String>,
    pub source: PriceSource,
    pub min_exalted: f64,
    pub median_exalted: f64,
    pub max_exalted: f64,
    pub divine_equivalent: f64,
    pub chaos_equivalent: f64,
    pub listing_count: usize,
    pub outlier_filtered_count: usize,
    pub trade_url: Option<String>,
    pub attributions: Vec<ModAttribution>,
    pub matched_stats: Vec<MatchedStat>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcrPricedItem {
    pub raw_text: String,
    pub matched_name: String,
    pub localized_name_th: Option<String>,
    pub stack_count: u32,
    pub gem_level: Option<u32>,
    pub unit_exalted: f64,
    pub total_exalted: f64,
    pub total_divine: f64,
    pub is_high_value: bool,
    pub tribute_cost: Option<u32>,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct CurrencyRates {
    pub divine_in_exalted: f64,
    pub chaos_in_exalted: f64,
}

impl Default for CurrencyRates {
    fn default() -> Self {
        Self {
            divine_in_exalted: 120.0,
            chaos_in_exalted: 1.5,
        }
    }
}

impl CurrencyRates {
    pub fn to_exalted(&self, amount: f64, currency: &str) -> f64 {
        let norm = currency.trim().to_ascii_lowercase();
        if norm.contains("divine") {
            amount * self.divine_in_exalted
        } else if norm.contains("chaos") {
            amount * self.chaos_in_exalted
        } else if norm.contains("mirror") {
            amount * self.divine_in_exalted * 650.0
        } else {
            amount
        }
    }
}

pub struct PriceRepository {
    conn: Mutex<Connection>,
}

impl PriceRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, PricingError> {
        let conn = Connection::open(path)?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init_schema()?;
        Ok(repo)
    }

    pub fn open_in_memory() -> Result<Self, PricingError> {
        let conn = Connection::open_in_memory()?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init_schema()?;
        Ok(repo)
    }

    fn init_schema(&self) -> Result<(), PricingError> {
        let conn = self.conn.lock().expect("db lock");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS price_snapshots (
                item_key TEXT NOT NULL,
                league TEXT NOT NULL,
                source_name TEXT NOT NULL,
                chaos_value REAL NOT NULL,
                exalted_value REAL NOT NULL,
                divine_value REAL NOT NULL,
                confidence REAL NOT NULL,
                updated_at TEXT NOT NULL,
                PRIMARY KEY (item_key, league)
            );",
        )?;
        Ok(())
    }

    pub fn upsert_snapshot(&self, entry: &SnapshotEntry) -> Result<(), PricingError> {
        let conn = self.conn.lock().expect("db lock");
        conn.execute(
            "INSERT INTO price_snapshots (item_key, league, source_name, chaos_value, exalted_value, divine_value, confidence, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(item_key, league) DO UPDATE SET
               source_name = excluded.source_name,
               chaos_value = excluded.chaos_value,
               exalted_value = excluded.exalted_value,
               divine_value = excluded.divine_value,
               confidence = excluded.confidence,
               updated_at = excluded.updated_at;",
            params![
                entry.item_key.to_ascii_lowercase(),
                entry.league,
                entry.source_name,
                entry.chaos_value,
                entry.exalted_value,
                entry.divine_value,
                entry.confidence,
                entry.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_snapshot(
        &self,
        item_key: &str,
        league: &str,
    ) -> Result<Option<SnapshotEntry>, PricingError> {
        let conn = self.conn.lock().expect("db lock");
        let row = conn
            .query_row(
                "SELECT item_key, league, source_name, chaos_value, exalted_value, divine_value, confidence, updated_at
                 FROM price_snapshots WHERE item_key = ?1 AND league = ?2",
                params![item_key.to_ascii_lowercase(), league],
                |r| {
                    let ts_str: String = r.get(7)?;
                    let updated_at = DateTime::parse_from_rfc3339(&ts_str)
                        .map(|dt| dt.with_timezone(&Utc))
                        .unwrap_or_else(|_| Utc::now());
                    Ok(SnapshotEntry {
                        item_key: r.get(0)?,
                        league: r.get(1)?,
                        source_name: r.get(2)?,
                        chaos_value: r.get(3)?,
                        exalted_value: r.get(4)?,
                        divine_value: r.get(5)?,
                        confidence: r.get(6)?,
                        updated_at,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }
}

pub fn attribute_mods(item: &ParsedItem, matched_stats: &[MatchedStat]) -> Vec<ModAttribution> {
    let mut stat_by_text: HashMap<String, &MatchedStat> = HashMap::new();
    for m in matched_stats {
        stat_by_text.insert(m.normalized_text.clone(), m);
    }

    item.mods
        .iter()
        .map(|m| {
            let lower = m.text.to_ascii_lowercase();
            let impact = if lower.contains("reflect") || lower.contains("penetrates") {
                ModImpact::BrickRisk
            } else if lower.contains("level of all skill gems")
                || lower.contains("movement speed")
                || lower.contains("to spirit")
                || (lower.contains("maximum life") && m.values.first().copied().unwrap_or(0.0) >= 75.0)
                || (lower.contains("rarity of items") && m.values.first().copied().unwrap_or(0.0) >= 20.0)
            {
                ModImpact::HighValue
            } else if lower.contains("resistance") || lower.contains("energy shield") {
                ModImpact::Helpful
            } else {
                ModImpact::Neutral
            };

            let matched = matched_stats.iter().find(|s| {
                s.value == m.values.first().copied() && s.mod_kind == m.kind
            });

            ModAttribution {
                stat_id: matched
                    .map(|s| s.stat_id.clone())
                    .unwrap_or_else(|| "unknown".into()),
                text: m.text.clone(),
                localized_th: matched.and_then(|s| s.localized_th.clone()),
                value: m.values.first().copied(),
                tier: m.tier.clone(),
                impact,
            }
        })
        .collect()
}

pub struct PricingEngine<T: ITradeClient> {
    repo: PriceRepository,
    matcher: MatcherIndex,
    trade_client: T,
    rates: CurrencyRates,
    blacklist: HashSet<String>,
}

impl<T: ITradeClient> PricingEngine<T> {
    pub fn new(
        repo: PriceRepository,
        matcher: MatcherIndex,
        trade_client: T,
        rates: CurrencyRates,
    ) -> Self {
        Self {
            repo,
            matcher,
            trade_client,
            rates,
            blacklist: HashSet::new(),
        }
    }

    pub fn add_blacklisted_account(&mut self, account: impl Into<String>) {
        self.blacklist.insert(account.into());
    }

    /// Seeds embedded baseline prices for currencies, gems, tablets, and chase uniques.
    pub fn seed_default_snapshots(&self, league: &str) -> Result<usize, PricingError> {
        let now = Utc::now();
        let seeds: &[(&str, f64, f64, f64)] = &[
            ("Divine Orb", 80.0, 120.0, 1.0),
            ("Exalted Orb", 0.67, 1.0, 0.0083),
            ("Chaos Orb", 1.0, 1.5, 0.0125),
            ("Mirror of Kalandra", 52000.0, 78000.0, 650.0),
            ("Orb of Alchemy", 0.2, 0.3, 0.0025),
            ("Vaal Orb", 1.2, 1.8, 0.015),
            ("Regal Orb", 0.4, 0.6, 0.005),
            ("Orb of Chance", 0.8, 1.2, 0.01),
            ("Waystone (Tier 15)", 3.0, 4.5, 0.0375),
            ("Waystone (Tier 16)", 10.0, 15.0, 0.125),
            ("Breach Precursor Tablet", 12.0, 18.0, 0.15),
            ("Ritual Precursor Tablet", 16.0, 24.0, 0.2),
            ("Delirium Precursor Tablet", 10.0, 15.0, 0.125),
            ("Expedition Precursor Tablet", 8.0, 12.0, 0.1),
            ("Iron Rune", 0.5, 0.75, 0.006),
            ("Storm Rune", 1.5, 2.25, 0.019),
            ("Soul Core of Azcapa", 95.0, 142.0, 1.18),
            ("Soul Core of Citaqualotl", 18.0, 27.0, 0.225),
            ("Uncut Spirit Gem (Level 20)", 220.0, 330.0, 2.75),
            ("Uncut Skill Gem (Level 20)", 180.0, 270.0, 2.25),
            ("Headhunter", 1800.0, 2700.0, 22.5),
            ("Ingenuity", 960.0, 1440.0, 12.0),
            ("Astramentis", 6400.0, 9600.0, 80.0),
            ("Audience with the King", 240.0, 360.0, 3.0),
        ];

        for (name, chaos, exalted, divine) in seeds {
            self.repo.upsert_snapshot(&SnapshotEntry {
                item_key: (*name).to_string(),
                league: league.to_string(),
                source_name: "seeded-baseline".to_string(),
                chaos_value: *chaos,
                exalted_value: *exalted,
                divine_value: *divine,
                confidence: 0.9,
                updated_at: now,
            })?;
        }
        Ok(seeds.len())
    }

    /// Fetches live currency snapshots from poe2scout / poe.ninja into SQLite, keeping seeded fallback on network error.
    pub async fn sync_live_snapshots(&self, league: &str) -> Result<usize, PricingError> {
        let seeded = self.seed_default_snapshots(league)?;
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(6))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        let mut updated = 0usize;
        let encoded_league = urlencoding::encode(league);
        let poe2scout_url = format!(
            "https://poe2scout.com/api/items/currency/currency?league={encoded_league}"
        );

        if let Ok(resp) = client
            .get(&poe2scout_url)
            .header("User-Agent", "POEKrub/0.1.0")
            .send()
            .await
        {
            if let Ok(json) = resp.json::<serde_json::Value>().await {
                if let Some(items) = json.get("items").and_then(|v| v.as_array()) {
                    let now = Utc::now();
                    for item in items {
                        let name = item.get("text").and_then(|v| v.as_str()).unwrap_or("");
                        let ex_val = item
                            .get("currentPrice")
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0);
                        if !name.is_empty() && ex_val > 0.0 {
                            let _ = self.repo.upsert_snapshot(&SnapshotEntry {
                                item_key: name.to_string(),
                                league: league.to_string(),
                                source_name: "poe2scout".to_string(),
                                chaos_value: ex_val / self.rates.chaos_in_exalted,
                                exalted_value: ex_val,
                                divine_value: ex_val / self.rates.divine_in_exalted,
                                confidence: 0.95,
                                updated_at: now,
                            });
                            updated += 1;
                        }
                    }
                }
            }
        }

        if updated == 0 {
            let ninja_url = format!(
                "https://poe.ninja/api/data/currencyoverview?league={encoded_league}&type=Currency"
            );
            if let Ok(resp) = client
                .get(&ninja_url)
                .header("User-Agent", "POEKrub/0.1.0")
                .send()
                .await
            {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(lines) = json.get("lines").and_then(|v| v.as_array()) {
                        let now = Utc::now();
                        for line in lines {
                            let name = line
                                .get("currencyTypeName")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let chaos_val = line
                                .get("chaosEquivalent")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0);
                            if !name.is_empty() && chaos_val > 0.0 {
                                let ex_val = chaos_val * self.rates.chaos_in_exalted;
                                let _ = self.repo.upsert_snapshot(&SnapshotEntry {
                                    item_key: name.to_string(),
                                    league: league.to_string(),
                                    source_name: "poe.ninja".to_string(),
                                    chaos_value: chaos_val,
                                    exalted_value: ex_val,
                                    divine_value: ex_val / self.rates.divine_in_exalted,
                                    confidence: 0.95,
                                    updated_at: now,
                                });
                                updated += 1;
                            }
                        }
                    }
                }
            }
        }

        Ok(if updated > 0 { updated } else { seeded })
    }

    /// Prices a single OCR-detected row with fuzzy matching, stack multiplication, and gem level awareness.
    pub fn price_ocr_row(
        &self,
        raw_text: &str,
        item_name: &str,
        stack_count: u32,
        gem_level: Option<u32>,
        tribute_cost: Option<u32>,
        league: &str,
        high_value_threshold_ex: f64,
    ) -> Result<OcrPricedItem, PricingError> {
        let lookup_name = if let Some(lvl) = gem_level {
            if item_name.to_ascii_lowercase().contains("uncut")
                && !item_name.to_ascii_lowercase().contains("level")
            {
                format!("{item_name} (Level {lvl})")
            } else {
                item_name.to_string()
            }
        } else {
            item_name.to_string()
        };

        let matched = self.matcher.match_item(&lookup_name);
        let matched_name = matched
            .as_ref()
            .map(|(entry, _)| entry.name.clone())
            .unwrap_or_else(|| lookup_name.clone());
        let localized_name_th = matched
            .as_ref()
            .and_then(|(entry, _)| entry.locales.get("th").cloned());

        let snap = self
            .repo
            .get_snapshot(&matched_name, league)?
            .or_else(|| self.repo.get_snapshot(item_name, league).ok().flatten());

        let (unit_exalted, source) = match snap {
            Some(s) => (s.exalted_value, s.source_name),
            None => (0.0, "unpriced".to_string()),
        };

        let total_exalted = unit_exalted * f64::from(stack_count.max(1));
        let total_divine = total_exalted / self.rates.divine_in_exalted;
        let is_high_value = total_exalted >= high_value_threshold_ex;

        Ok(OcrPricedItem {
            raw_text: raw_text.to_string(),
            matched_name,
            localized_name_th,
            stack_count: stack_count.max(1),
            gem_level,
            unit_exalted,
            total_exalted,
            total_divine,
            is_high_value,
            tribute_cost,
            source,
        })
    }

    /// Evaluates Tier 1 snapshot cache first for currencies/uniques/waystones, falling back to Tier 2 live trade API.
    pub async fn price_item(
        &self,
        item: &ParsedItem,
        league: &str,
        roll_tolerance_pct: f64,
    ) -> Result<PriceResult, PricingError> {
        let matched_stats: Vec<MatchedStat> = item
            .mods
            .iter()
            .filter_map(|m| self.matcher.match_mod(m))
            .collect();
        let attributions = attribute_mods(item, &matched_stats);
        let localized_name_th = self.matcher.translate_item_name(&item.name, "th")
            .or_else(|| self.matcher.translate_item_name(&item.base_type, "th"));

        let tier1_eligible = matches!(
            item.rarity,
            ItemRarity::Currency | ItemRarity::Unique | ItemRarity::Gem | ItemRarity::DivinationCard
        ) || item.waystone_tier.is_some();

        if tier1_eligible {
            let key = if item.rarity == ItemRarity::Unique {
                &item.name
            } else {
                &item.base_type
            };
            if let Some(snap) = self.repo.get_snapshot(key, league)? {
                return Ok(PriceResult {
                    item_name: item.name.clone(),
                    base_type: item.base_type.clone(),
                    localized_name_th,
                    source: PriceSource::SnapshotCache,
                    min_exalted: snap.exalted_value * 0.9,
                    median_exalted: snap.exalted_value,
                    max_exalted: snap.exalted_value * 1.15,
                    divine_equivalent: snap.divine_value,
                    chaos_equivalent: snap.chaos_value,
                    listing_count: 1,
                    outlier_filtered_count: 0,
                    trade_url: None,
                    attributions,
                    matched_stats,
                });
            }
        }

        let (filters, pseudo_groups) = build_filters_from_matched_stats(&matched_stats);
        let req = TradeSearchRequest {
            game: item.game,
            league: league.to_string(),
            name: if item.rarity == ItemRarity::Unique {
                Some(item.name.clone())
            } else {
                None
            },
            base_type: Some(item.base_type.clone()),
            stat_filters: filters,
            pseudo_weighted_groups: pseudo_groups,
            roll_tolerance_pct,
            online_only: true,
        };

        let resp = self.trade_client.search_and_fetch(&req).await?;
        let raw_count = resp.listings.len();
        let cleaned = filter_outliers(resp.listings, &self.blacklist, Utc::now(), 14);
        let filtered_out = raw_count.saturating_sub(cleaned.len());

        let mut values: Vec<f64> = cleaned
            .iter()
            .map(|l| self.rates.to_exalted(l.price_amount, &l.price_currency))
            .collect();
        values.sort_by(|a, b| a.total_cmp(b));

        let (min_ex, med_ex, max_ex) = if values.is_empty() {
            (0.0, 0.0, 0.0)
        } else {
            (
                values[0],
                values[values.len() / 2],
                values[values.len() - 1],
            )
        };

        Ok(PriceResult {
            item_name: item.name.clone(),
            base_type: item.base_type.clone(),
            localized_name_th,
            source: PriceSource::LiveTradeApi,
            min_exalted: min_ex,
            median_exalted: med_ex,
            max_exalted: max_ex,
            divine_equivalent: med_ex / self.rates.divine_in_exalted,
            chaos_equivalent: med_ex / self.rates.chaos_in_exalted,
            listing_count: resp.total,
            outlier_filtered_count: filtered_out,
            trade_url: Some(resp.trade_url),
            attributions,
            matched_stats,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use poekrub_parser::parse_clipboard_item;
    use poekrub_trade_client::{TradeListing, TradeSearchResponse};

    struct MockTradeClient {
        listings: Vec<TradeListing>,
    }

    #[async_trait]
    impl ITradeClient for MockTradeClient {
        async fn search_and_fetch(
            &self,
            _request: &TradeSearchRequest,
        ) -> Result<TradeSearchResponse, TradeError> {
            Ok(TradeSearchResponse {
                search_id: "mock123".into(),
                total: self.listings.len(),
                listings: self.listings.clone(),
                trade_url: "https://www.pathofexile.com/trade2/search/Standard/mock123".into(),
            })
        }
    }

    #[tokio::test]
    async fn uses_tier1_snapshot_for_unique_and_tier2_for_rare() {
        let repo = PriceRepository::open_in_memory().unwrap();
        repo.upsert_snapshot(&SnapshotEntry {
            item_key: "Ingenuity".into(),
            league: "Standard".into(),
            source_name: "poe2scout".into(),
            chaos_value: 960.0,
            exalted_value: 1440.0,
            divine_value: 12.0,
            confidence: 0.99,
            updated_at: Utc::now(),
        })
        .unwrap();

        let items = r#"{"id":"unique.ingenuity","game":"poe2","category":"unique","baseType":"Utility Belt","name":"Ingenuity","locales":{"en":"Ingenuity","th":"เข็มขัดอินเจนูอิตี (Ingenuity)"},"tags":["unique"],"tradeTag":"ingenuity","stackSize":1}"#;
        let stats = r##"{"id":"explicit.stat_2250533757","game":"shared","type":"explicit","text":"#% increased Movement Speed","regex":"^(\\d+(?:\\.\\d+)?)% increased Movement Speed$","locales":{"en":"#% increased Movement Speed","th":"ความเร็วในการเคลื่อนที่เพิ่มขึ้น #%"},"tags":["speed"],"pseudoGroup":null,"weight":1.0}"##;
        let matcher = MatcherIndex::from_ndjson(items, stats).unwrap();

        let mock = MockTradeClient {
            listings: vec![
                TradeListing {
                    id: "a".into(),
                    account_name: "Seller1".into(),
                    price_amount: 40.0,
                    price_currency: "exalted".into(),
                    indexed_at: Some(Utc::now()),
                    whisper: None,
                },
                TradeListing {
                    id: "b".into(),
                    account_name: "Seller2".into(),
                    price_amount: 1.0,
                    price_currency: "divine".into(),
                    indexed_at: Some(Utc::now()),
                    whisper: None,
                },
            ],
        };

        let engine = PricingEngine::new(repo, matcher, mock, CurrencyRates::default());

        let unique_item = parse_clipboard_item(
            "Item Class: Belts\nRarity: Unique\nIngenuity\nUtility Belt\n--------\nItem Level: 80",
        )
        .unwrap();
        let tier1 = engine.price_item(&unique_item, "Standard", 80.0).await.unwrap();
        assert_eq!(tier1.source, PriceSource::SnapshotCache);
        assert_eq!(tier1.divine_equivalent, 12.0);
        assert_eq!(
            tier1.localized_name_th.as_deref(),
            Some("เข็มขัดอินเจนูอิตี (Ingenuity)")
        );

        let rare_item = parse_clipboard_item(
            "Item Class: Boots\nRarity: Rare\nWind Stride\nSteeltoe Boots\n--------\n30% increased Movement Speed",
        )
        .unwrap();
        let tier2 = engine.price_item(&rare_item, "Standard", 80.0).await.unwrap();
        assert_eq!(tier2.source, PriceSource::LiveTradeApi);
        assert_eq!(tier2.max_exalted, 120.0);
        assert_eq!(tier2.attributions[0].impact, ModImpact::HighValue);
    }

    #[test]
    fn prices_ocr_rows_with_stack_multiplier_and_high_value_flag() {
        let repo = PriceRepository::open_in_memory().unwrap();
        let items = r#"{"id":"currency.chaos-orb","game":"shared","category":"currency","baseType":"Chaos Orb","name":"Chaos Orb","locales":{"en":"Chaos Orb","th":"ลูกแก้วเคออส (Chaos Orb)"},"tags":["currency"],"tradeTag":"chaos","stackSize":20}
{"id":"currency.divine-orb","game":"shared","category":"currency","baseType":"Divine Orb","name":"Divine Orb","locales":{"en":"Divine Orb","th":"ลูกแก้วดิไวน์ (Divine Orb)"},"tags":["currency"],"tradeTag":"divine","stackSize":20}"#;
        let matcher = MatcherIndex::from_ndjson(items, "").unwrap();
        let mock = MockTradeClient { listings: vec![] };
        let engine = PricingEngine::new(repo, matcher, mock, CurrencyRates::default());
        engine.seed_default_snapshots("Standard").unwrap();

        let stack_priced = engine
            .price_ocr_row("20x Chaos Orb", "Chaos Orb", 20, None, None, "Standard", 50.0)
            .unwrap();
        assert_eq!(stack_priced.matched_name, "Chaos Orb");
        assert_eq!(stack_priced.unit_exalted, 1.5);
        assert_eq!(stack_priced.total_exalted, 30.0);
        assert!(!stack_priced.is_high_value);

        let div_priced = engine
            .price_ocr_row("Divine Orb 3,450", "Divine Orb", 1, None, Some(3450), "Standard", 50.0)
            .unwrap();
        assert_eq!(div_priced.total_exalted, 120.0);
        assert_eq!(div_priced.tribute_cost, Some(3450));
        assert!(div_priced.is_high_value);
    }
}
