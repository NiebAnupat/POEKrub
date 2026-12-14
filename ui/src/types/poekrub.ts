export type ModImpact = 'high_value' | 'helpful' | 'neutral' | 'brick_risk';

export interface ModAttribution {
  stat_id: string;
  text: string;
  localized_th?: string;
  value?: number;
  tier?: string;
  impact: ModImpact;
}

export interface MatchedStat {
  stat_id: string;
  mod_kind: string;
  normalized_text: string;
  localized_th?: string;
  value?: number;
  pseudo_group?: string;
  weight: number;
  confidence: number;
}

export interface PriceResult {
  item_name: string;
  base_type: string;
  localized_name_th?: string;
  source: 'snapshot_cache' | 'live_trade_api' | 'hybrid';
  min_exalted: number;
  median_exalted: number;
  max_exalted: number;
  divine_equivalent: number;
  chaos_equivalent: number;
  listing_count: number;
  outlier_filtered_count: number;
  trade_url?: string;
  attributions: ModAttribution[];
  matched_stats: MatchedStat[];
}

export interface TradeWhisper {
  timestamp?: string;
  direction: 'incoming' | 'outgoing';
  player: string;
  league: string;
  item_name: string;
  price_amount: number;
  price_currency: string;
  stash_tab?: string;
  grid_x?: number;
  grid_y?: number;
  raw_line: string;
}

export interface WaystoneFlag {
  mod_text: string;
  severity: 'lethal' | 'caution' | 'safe';
  reason: string;
}

export interface WaystoneReport {
  tier: number;
  drop_bonus_pct: number;
  overall_risk: 'lethal' | 'caution' | 'safe';
  yield_score: number;
  flags: WaystoneFlag[];
  recommended_tablets: string[];
}

export interface PobItemDiff {
  baseline_dps: number;
  projected_dps: number;
  dps_delta_pct: number;
  baseline_ehp: number;
  projected_ehp: number;
  ehp_delta_pct: number;
}

export interface NetWorthSummary {
  total_exalted: number;
  total_divine: number;
  total_chaos: number;
  profit_per_hour_exalted: number;
  trade_count: number;
}

export interface SavedSearchAlert {
  id: string;
  label: string;
  league: string;
  maxPriceExalted: number;
  lastHit?: string;
  enabled: boolean;
}

export interface CaptureRegion {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface OcrPricedItem {
  raw_text: string;
  matched_name: string;
  localized_name_th?: string;
  stack_count: number;
  gem_level?: number;
  unit_exalted: number;
  total_exalted: number;
  total_divine: number;
  is_high_value: boolean;
  tribute_cost?: number;
  source: string;
}
