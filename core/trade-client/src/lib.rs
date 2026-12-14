use async_trait::async_trait;
use chrono::{DateTime, Utc};
use poekrub_matcher::MatchedStat;
use poekrub_parser::GameVersion;
use reqwest::header::HeaderMap;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::sync::Mutex;

#[derive(Debug, Error)]
pub enum TradeError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("rate limited by official trade API, retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },
    #[error("unexpected API response ({status}): {body}")]
    ApiError { status: u16, body: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RateRule {
    pub max_hits: u32,
    pub period_secs: u64,
    pub penalty_secs: u64,
    pub current_hits: u32,
}

/// Parses `X-Rate-Limit-Ip` ("12:4:60,16:12:300") and optional `X-Rate-Limit-Ip-State` ("1:4:0,2:12:0").
pub fn parse_rate_limit_rules(limit_header: &str, state_header: Option<&str>) -> Vec<RateRule> {
    let limit_parts: Vec<&str> = limit_header
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let state_parts: Vec<&str> = state_header
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .collect();

    let mut rules = Vec::new();
    for (idx, part) in limit_parts.iter().enumerate() {
        let nums: Vec<u64> = part
            .split(':')
            .filter_map(|v| v.trim().parse::<u64>().ok())
            .collect();
        if nums.len() < 3 {
            continue;
        }
        let current_hits = state_parts
            .get(idx)
            .and_then(|s| s.split(':').next())
            .and_then(|v| v.trim().parse::<u32>().ok())
            .unwrap_or(0);

        rules.push(RateRule {
            max_hits: nums[0] as u32,
            period_secs: nums[1],
            penalty_secs: nums[2],
            current_hits,
        });
    }
    rules
}

#[derive(Debug, Default)]
struct RateBucketState {
    rules: Vec<RateRule>,
    window_history: Vec<Instant>,
    blocked_until: Option<Instant>,
}

#[derive(Debug, Clone)]
pub struct RateLimiter {
    state: Arc<Mutex<RateBucketState>>,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(vec![
            RateRule {
                max_hits: 8,
                period_secs: 4,
                penalty_secs: 30,
                current_hits: 0,
            },
            RateRule {
                max_hits: 15,
                period_secs: 12,
                penalty_secs: 60,
                current_hits: 0,
            },
        ])
    }
}

impl RateLimiter {
    pub fn new(initial_rules: Vec<RateRule>) -> Self {
        Self {
            state: Arc::new(Mutex::new(RateBucketState {
                rules: initial_rules,
                window_history: Vec::new(),
                blocked_until: None,
            })),
        }
    }

    /// Computes how long the caller must wait before issuing the next request.
    pub async fn next_delay(&self, now: Instant) -> Duration {
        let mut guard = self.state.lock().await;
        if let Some(until) = guard.blocked_until {
            if until > now {
                return until.duration_since(now);
            }
            guard.blocked_until = None;
        }

        let max_period = guard
            .rules
            .iter()
            .map(|r| r.period_secs)
            .max()
            .unwrap_or(60);
        guard
            .window_history
            .retain(|ts| now.duration_since(*ts) < Duration::from_secs(max_period));

        let mut required_wait = Duration::ZERO;
        for rule in &guard.rules {
            let period = Duration::from_secs(rule.period_secs);
            let recent: Vec<Instant> = guard
                .window_history
                .iter()
                .copied()
                .filter(|ts| now.duration_since(*ts) < period)
                .collect();
            let effective_hits = recent.len().max(rule.current_hits as usize);
            if effective_hits >= rule.max_hits as usize {
                if let Some(oldest) = recent.first() {
                    let wait = (*oldest + period).saturating_duration_since(now);
                    required_wait = required_wait.max(wait);
                } else {
                    required_wait = required_wait.max(Duration::from_secs(rule.period_secs));
                }
            }
        }
        required_wait
    }

    pub async fn acquire(&self) {
        loop {
            let delay = self.next_delay(Instant::now()).await;
            if delay.is_zero() {
                let mut guard = self.state.lock().await;
                guard.window_history.push(Instant::now());
                return;
            }
            tokio::time::sleep(delay).await;
        }
    }

    pub async fn update_from_headers(&self, headers: &HeaderMap) {
        let mut parsed = Vec::new();
        if let Some(ip_lim) = headers.get("x-rate-limit-ip").and_then(|v| v.to_str().ok()) {
            let ip_state = headers
                .get("x-rate-limit-ip-state")
                .and_then(|v| v.to_str().ok());
            parsed.extend(parse_rate_limit_rules(ip_lim, ip_state));
        }
        if let Some(acc_lim) = headers
            .get("x-rate-limit-account")
            .and_then(|v| v.to_str().ok())
        {
            let acc_state = headers
                .get("x-rate-limit-account-state")
                .and_then(|v| v.to_str().ok());
            parsed.extend(parse_rate_limit_rules(acc_lim, acc_state));
        }

        let retry_after = headers
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());

        let mut guard = self.state.lock().await;
        if !parsed.is_empty() {
            guard.rules = parsed;
        }
        if let Some(secs) = retry_after {
            guard.blocked_until = Some(Instant::now() + Duration::from_secs(secs));
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatFilterSpec {
    pub stat_id: String,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub weight: Option<f64>,
    #[serde(default)]
    pub pseudo_group: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeSearchRequest {
    pub game: GameVersion,
    pub league: String,
    pub name: Option<String>,
    pub base_type: Option<String>,
    pub stat_filters: Vec<StatFilterSpec>,
    pub pseudo_weighted_groups: Vec<(String, f64)>,
    pub roll_tolerance_pct: f64,
    pub online_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeListing {
    pub id: String,
    pub account_name: String,
    pub price_amount: f64,
    pub price_currency: String,
    pub indexed_at: Option<DateTime<Utc>>,
    pub whisper: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeSearchResponse {
    pub search_id: String,
    pub total: usize,
    pub listings: Vec<TradeListing>,
    pub trade_url: String,
}

#[async_trait]
pub trait ITradeClient: Send + Sync {
    async fn search_and_fetch(
        &self,
        request: &TradeSearchRequest,
    ) -> Result<TradeSearchResponse, TradeError>;
}

/// Builds an official Path of Exile Trade / Trade2 JSON query payload with `and` + `weight` stat groups.
pub fn build_trade_query_json(req: &TradeSearchRequest) -> serde_json::Value {
    let tolerance = (req.roll_tolerance_pct.clamp(0.0, 100.0)) / 100.0;
    let mut and_filters = Vec::new();

    for filter in req.stat_filters.iter().filter(|f| f.enabled) {
        let min_val = filter.min.map(|m| (m * tolerance).floor());
        let mut value_obj = serde_json::Map::new();
        if let Some(min_v) = min_val {
            value_obj.insert("min".into(), serde_json::json!(min_v));
        }
        if let Some(max_v) = filter.max {
            value_obj.insert("max".into(), serde_json::json!(max_v));
        }
        and_filters.push(serde_json::json!({
            "id": filter.stat_id,
            "value": value_obj,
            "disabled": false
        }));
    }

    let mut stat_groups = vec![serde_json::json!({
        "type": "and",
        "filters": and_filters
    })];

    // Add pseudo / weighted-sum groups (e.g., total elemental resistance across implicit + explicit)
    if !req.pseudo_weighted_groups.is_empty() {
        for (pseudo_id, target_min) in &req.pseudo_weighted_groups {
            let matching_weighted: Vec<serde_json::Value> = req
                .stat_filters
                .iter()
                .filter(|f| {
                    f.weight.is_some()
                        && (f.pseudo_group.as_deref() == Some(pseudo_id.as_str())
                            || (f.pseudo_group.is_none() && f.enabled))
                })
                .map(|f| {
                    serde_json::json!({
                        "id": f.stat_id,
                        "value": { "weight": f.weight.unwrap_or(1.0) },
                        "disabled": false
                    })
                })
                .collect();

            if !matching_weighted.is_empty() {
                stat_groups.push(serde_json::json!({
                    "type": "weight",
                    "value": { "min": (*target_min * tolerance).floor() },
                    "filters": matching_weighted,
                    "disabled": false
                }));
            } else {
                stat_groups.push(serde_json::json!({
                    "type": "and",
                    "filters": [{
                        "id": pseudo_id,
                        "value": { "min": (*target_min * tolerance).floor() },
                        "disabled": false
                    }]
                }));
            }
        }
    }

    let mut query_obj = serde_json::Map::new();
    query_obj.insert(
        "status".into(),
        serde_json::json!({ "option": if req.online_only { "online" } else { "any" } }),
    );
    if let Some(name) = &req.name {
        if !name.is_empty() {
            query_obj.insert("name".into(), serde_json::json!(name));
        }
    }
    if let Some(base_type) = &req.base_type {
        if !base_type.is_empty() {
            query_obj.insert("type".into(), serde_json::json!(base_type));
        }
    }
    query_obj.insert("stats".into(), serde_json::Value::Array(stat_groups));

    serde_json::json!({
        "query": serde_json::Value::Object(query_obj),
        "sort": { "price": "asc" }
    })
}

/// Helper converting matched item stats into `StatFilterSpec` + pseudo weighted-sum aggregates.
pub fn build_filters_from_matched_stats(
    matched: &[MatchedStat],
) -> (Vec<StatFilterSpec>, Vec<(String, f64)>) {
    let mut filters = Vec::new();
    let mut pseudo_totals: HashMap<String, f64> = HashMap::new();

    for stat in matched {
        if let (Some(group), Some(val)) = (&stat.pseudo_group, stat.value) {
            *pseudo_totals.entry(group.clone()).or_insert(0.0) += val * stat.weight;
        }
        filters.push(StatFilterSpec {
            stat_id: stat.stat_id.clone(),
            min: stat.value,
            max: None,
            weight: Some(stat.weight),
            pseudo_group: stat.pseudo_group.clone(),
            enabled: stat.pseudo_group.is_none(),
        });
    }

    let pseudo_groups: Vec<(String, f64)> = pseudo_totals.into_iter().collect();
    (filters, pseudo_groups)
}

/// Removes blacklisted price-fixers, listings older than `max_age_days`, and extreme lowball outliers.
pub fn filter_outliers(
    listings: Vec<TradeListing>,
    blacklisted_accounts: &HashSet<String>,
    now: DateTime<Utc>,
    max_age_days: i64,
) -> Vec<TradeListing> {
    let fresh: Vec<TradeListing> = listings
        .into_iter()
        .filter(|l| !blacklisted_accounts.contains(&l.account_name))
        .filter(|l| {
            l.indexed_at
                .is_none_or(|ts| (now - ts).num_days() <= max_age_days)
        })
        .collect();

    if fresh.len() < 4 {
        return fresh;
    }

    let mut amounts: Vec<f64> = fresh.iter().map(|l| l.price_amount).collect();
    amounts.sort_by(|a, b| a.total_cmp(b));
    let median = amounts[amounts.len() / 2];
    let floor_threshold = median * 0.45;

    fresh
        .into_iter()
        .filter(|l| l.price_amount >= floor_threshold)
        .collect()
}

pub struct OfficialTradeClient {
    http: reqwest::Client,
    limiter: RateLimiter,
    user_agent: String,
}

impl Default for OfficialTradeClient {
    fn default() -> Self {
        Self::new("POEKrub/0.1.0 (https://github.com/anupat/POEKrub)")
    }
}

impl OfficialTradeClient {
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            limiter: RateLimiter::default(),
            user_agent: user_agent.into(),
        }
    }

    fn endpoint_prefix(game: GameVersion) -> &'static str {
        match game {
            GameVersion::Poe1 => "https://www.pathofexile.com/api/trade",
            GameVersion::Poe2 => "https://www.pathofexile.com/api/trade2",
        }
    }

    fn web_prefix(game: GameVersion) -> &'static str {
        match game {
            GameVersion::Poe1 => "https://www.pathofexile.com/trade/search",
            GameVersion::Poe2 => "https://www.pathofexile.com/trade2/search",
        }
    }
}

#[derive(Deserialize)]
struct RawSearchResult {
    id: String,
    result: Vec<String>,
    total: usize,
}

#[derive(Deserialize)]
struct RawFetchResult {
    result: Vec<RawFetchEntry>,
}

#[derive(Deserialize)]
struct RawFetchEntry {
    id: String,
    listing: RawListingInfo,
}

#[derive(Deserialize)]
struct RawListingInfo {
    indexed: Option<String>,
    whisper: Option<String>,
    account: RawAccount,
    price: Option<RawPrice>,
}

#[derive(Deserialize)]
struct RawAccount {
    name: String,
}

#[derive(Deserialize)]
struct RawPrice {
    amount: f64,
    currency: String,
}

#[async_trait]
impl ITradeClient for OfficialTradeClient {
    async fn search_and_fetch(
        &self,
        request: &TradeSearchRequest,
    ) -> Result<TradeSearchResponse, TradeError> {
        let prefix = Self::endpoint_prefix(request.game);
        let league_enc = urlencoding::encode(&request.league);
        let search_url = format!("{prefix}/search/{league_enc}");
        let body = build_trade_query_json(request);

        self.limiter.acquire().await;
        let search_resp = self
            .http
            .post(&search_url)
            .header("User-Agent", &self.user_agent)
            .json(&body)
            .send()
            .await?;

        self.limiter.update_from_headers(search_resp.headers()).await;
        if search_resp.status().as_u16() == 429 {
            let retry = search_resp
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(10);
            return Err(TradeError::RateLimited {
                retry_after_secs: retry,
            });
        }
        if !search_resp.status().is_success() {
            let status = search_resp.status().as_u16();
            let text = search_resp.text().await.unwrap_or_default();
            return Err(TradeError::ApiError { status, body: text });
        }

        let parsed_search: RawSearchResult = search_resp.json().await?;
        let trade_url = format!(
            "{}/{}/{}",
            Self::web_prefix(request.game),
            league_enc,
            parsed_search.id
        );

        let top_ids: Vec<String> = parsed_search.result.into_iter().take(10).collect();
        if top_ids.is_empty() {
            return Ok(TradeSearchResponse {
                search_id: parsed_search.id,
                total: parsed_search.total,
                listings: Vec::new(),
                trade_url,
            });
        }

        let fetch_url = format!(
            "{prefix}/fetch/{}?query={}",
            top_ids.join(","),
            parsed_search.id
        );
        self.limiter.acquire().await;
        let fetch_resp = self
            .http
            .get(&fetch_url)
            .header("User-Agent", &self.user_agent)
            .send()
            .await?;
        self.limiter.update_from_headers(fetch_resp.headers()).await;

        if !fetch_resp.status().is_success() {
            let status = fetch_resp.status().as_u16();
            let text = fetch_resp.text().await.unwrap_or_default();
            return Err(TradeError::ApiError { status, body: text });
        }

        let parsed_fetch: RawFetchResult = fetch_resp.json().await?;
        let listings = parsed_fetch
            .result
            .into_iter()
            .filter_map(|entry| {
                let price = entry.listing.price?;
                let indexed_at = entry
                    .listing
                    .indexed
                    .as_deref()
                    .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.with_timezone(&Utc));
                Some(TradeListing {
                    id: entry.id,
                    account_name: entry.listing.account.name,
                    price_amount: price.amount,
                    price_currency: price.currency,
                    indexed_at,
                    whisper: entry.listing.whisper,
                })
            })
            .collect();

        Ok(TradeSearchResponse {
            search_id: parsed_search.id,
            total: parsed_search.total,
            listings,
            trade_url,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration as ChronoDuration;
    use poekrub_parser::ModKind;

    #[test]
    fn parses_rate_limit_headers_accurately() {
        let rules = parse_rate_limit_rules("12:4:60,16:12:300", Some("11:4:0,5:12:0"));
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].max_hits, 12);
        assert_eq!(rules[0].period_secs, 4);
        assert_eq!(rules[0].penalty_secs, 60);
        assert_eq!(rules[0].current_hits, 11);
        assert_eq!(rules[1].current_hits, 5);
    }

    #[tokio::test]
    async fn rate_limiter_triggers_backoff_when_hits_reach_limit() {
        let rules = parse_rate_limit_rules("2:5:30", Some("2:5:0"));
        let limiter = RateLimiter::new(rules);
        let delay = limiter.next_delay(Instant::now()).await;
        assert!(delay >= Duration::from_secs(4));
    }

    #[test]
    fn builds_pseudo_weighted_sum_query() {
        let matched = vec![
            MatchedStat {
                stat_id: "explicit.stat_3372524247".into(),
                mod_kind: ModKind::Explicit,
                normalized_text: "+#% to Fire Resistance".into(),
                localized_th: None,
                value: Some(40.0),
                pseudo_group: Some("pseudo.pseudo_total_elemental_resistance".into()),
                weight: 1.0,
                confidence: 1.0,
            },
            MatchedStat {
                stat_id: "explicit.stat_2901986750".into(),
                mod_kind: ModKind::Explicit,
                normalized_text: "+#% to all Elemental Resistances".into(),
                localized_th: None,
                value: Some(15.0),
                pseudo_group: Some("pseudo.pseudo_total_elemental_resistance".into()),
                weight: 3.0,
                confidence: 1.0,
            },
        ];

        let (filters, pseudo_groups) = build_filters_from_matched_stats(&matched);
        assert_eq!(pseudo_groups[0].1, 85.0);

        let req = TradeSearchRequest {
            game: GameVersion::Poe2,
            league: "Standard".into(),
            name: None,
            base_type: Some("Steeltoe Boots".into()),
            stat_filters: filters,
            pseudo_weighted_groups: pseudo_groups,
            roll_tolerance_pct: 80.0,
            online_only: true,
        };
        let json = build_trade_query_json(&req);
        let stats_arr = json["query"]["stats"].as_array().unwrap();
        assert_eq!(stats_arr[1]["type"], "weight");
        assert_eq!(stats_arr[1]["value"]["min"], 68.0);
    }

    #[test]
    fn filters_stale_blacklisted_and_price_fixer_outliers() {
        let now = Utc::now();
        let mut blacklist = HashSet::new();
        blacklist.insert("PriceFixerBot".to_string());

        let listings = vec![
            TradeListing {
                id: "1".into(),
                account_name: "PriceFixerBot".into(),
                price_amount: 1.0,
                price_currency: "exalted".into(),
                indexed_at: Some(now),
                whisper: None,
            },
            TradeListing {
                id: "2".into(),
                account_name: "OldListing".into(),
                price_amount: 50.0,
                price_currency: "exalted".into(),
                indexed_at: Some(now - ChronoDuration::days(30)),
                whisper: None,
            },
            TradeListing {
                id: "3".into(),
                account_name: "LowballBait".into(),
                price_amount: 5.0,
                price_currency: "exalted".into(),
                indexed_at: Some(now),
                whisper: None,
            },
            TradeListing {
                id: "4".into(),
                account_name: "SellerA".into(),
                price_amount: 45.0,
                price_currency: "exalted".into(),
                indexed_at: Some(now),
                whisper: None,
            },
            TradeListing {
                id: "5".into(),
                account_name: "SellerB".into(),
                price_amount: 50.0,
                price_currency: "exalted".into(),
                indexed_at: Some(now),
                whisper: None,
            },
            TradeListing {
                id: "6".into(),
                account_name: "SellerC".into(),
                price_amount: 55.0,
                price_currency: "exalted".into(),
                indexed_at: Some(now),
                whisper: None,
            },
        ];

        let cleaned = filter_outliers(listings, &blacklist, now, 14);
        let ids: Vec<&str> = cleaned.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, vec!["4", "5", "6"]);
    }
}
