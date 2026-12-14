use base64::engine::general_purpose::URL_SAFE;
use base64::Engine;
use chrono::{DateTime, Utc};
use flate2::read::ZlibDecoder;
use poekrub_parser::ParsedItem;
use quick_xml::events::Event;
use quick_xml::Reader;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::Path;
use std::sync::Mutex;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EvaluationError {
    #[error("invalid PoB2 build code: {0}")]
    InvalidPobCode(String),
    #[error("SQLite ledger error: {0}")]
    Db(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DangerSeverity {
    Lethal,
    Caution,
    Safe,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaystoneFlag {
    pub mod_text: String,
    pub severity: DangerSeverity,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaystoneReport {
    pub tier: u32,
    pub drop_bonus_pct: u32,
    pub overall_risk: DangerSeverity,
    pub yield_score: u32,
    pub flags: Vec<WaystoneFlag>,
    pub recommended_tablets: Vec<String>,
}

/// Evaluates PoE2 Waystones & Precursor Tablets for lethal/brick mods and yield potential.
pub fn evaluate_waystone(item: &ParsedItem) -> WaystoneReport {
    let tier = item.waystone_tier.unwrap_or(1);
    let drop_bonus_pct = item.waystone_drop_bonus.unwrap_or(0);
    let mut flags = Vec::new();
    let mut overall_risk = DangerSeverity::Safe;

    for m in &item.mods {
        let lower = m.text.to_ascii_lowercase();
        let (severity, reason) = if lower.contains("reflect") {
            (
                DangerSeverity::Lethal,
                "Damage reflection can instantly kill non-immune builds",
            )
        } else if lower.contains("penetrates") && lower.contains("resistances") {
            (
                DangerSeverity::Lethal,
                "Elemental penetration bypasses capped resistances on high-tier bosses",
            )
        } else if lower.contains("no regeneration") || lower.contains("cannot regenerate") {
            (
                DangerSeverity::Caution,
                "Disables life/mana regeneration; verify flask or leech sustain",
            )
        } else if lower.contains("ailment threshold") || lower.contains("maximum player resistances") {
            (
                DangerSeverity::Caution,
                "Increases freeze/shock risk or lowers effective elemental max res",
            )
        } else {
            continue;
        };

        if severity == DangerSeverity::Lethal {
            overall_risk = DangerSeverity::Lethal;
        } else if overall_risk == DangerSeverity::Safe {
            overall_risk = DangerSeverity::Caution;
        }

        flags.push(WaystoneFlag {
            mod_text: m.text.clone(),
            severity,
            reason: reason.to_string(),
        });
    }

    let yield_score = (tier * 4) + (drop_bonus_pct / 10) + (item.mods.len() as u32 * 5);
    let recommended_tablets = if tier >= 15 && drop_bonus_pct >= 150 {
        vec![
            "Breach Precursor Tablet (+Monster Density)".into(),
            "Delirium Precursor Tablet (Simulacrum Splinters)".into(),
            "Ritual Precursor Tablet (High-tier Base Tribute)".into(),
        ]
    } else if tier >= 11 {
        vec![
            "Expedition Precursor Tablet (Logbook/Artifact Yield)".into(),
            "Irradiated Precursor Tablet (+1 Area Level)".into(),
        ]
    } else {
        vec!["Boss Precursor Tablet (Atlas Point Progression)".into()]
    };

    WaystoneReport {
        tier,
        drop_bonus_pct,
        overall_risk,
        yield_score,
        flags,
        recommended_tablets,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegexPreset {
    pub id: String,
    pub label: String,
    pub category: String, // "waystone" | "vendor" | "stash"
    pub pattern: String,
    pub within_poe_limit: bool,
}

/// Builds a PoE-compatible search regex (250-char limit in stash/map device).
pub fn build_regex_preset(
    id: impl Into<String>,
    label: impl Into<String>,
    category: impl Into<String>,
    include_terms: &[&str],
    exclude_terms: &[&str],
) -> RegexPreset {
    let mut parts = Vec::new();
    if !exclude_terms.is_empty() {
        parts.push(format!("!\"{}\"", exclude_terms.join("|")));
    }
    if !include_terms.is_empty() {
        parts.push(format!("\"{}\"", include_terms.join("|")));
    }
    let pattern = parts.join(" ");
    let within_poe_limit = pattern.len() <= 250;
    RegexPreset {
        id: id.into(),
        label: label.into(),
        category: category.into(),
        pattern,
        within_poe_limit,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PobBuildSummary {
    pub class_name: String,
    pub ascendancy: String,
    pub level: u32,
    pub total_dps: f64,
    pub effective_hp: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PobItemDiff {
    pub baseline_dps: f64,
    pub projected_dps: f64,
    pub dps_delta_pct: f64,
    pub baseline_ehp: f64,
    pub projected_ehp: f64,
    pub ehp_delta_pct: f64,
}

/// Decodes a standard PoB / PoB2 Base64-URL + zlib compressed XML build code.
pub fn decode_pob_code(code: &str) -> Result<PobBuildSummary, EvaluationError> {
    let cleaned: String = code.trim().chars().filter(|c| !c.is_whitespace()).collect();
    let padded = match cleaned.len() % 4 {
        2 => format!("{cleaned}=="),
        3 => format!("{cleaned}="),
        _ => cleaned,
    };
    let compressed = URL_SAFE
        .decode(padded.as_bytes())
        .map_err(|e| EvaluationError::InvalidPobCode(e.to_string()))?;

    let mut decoder = ZlibDecoder::new(compressed.as_slice());
    let mut xml = String::new();
    decoder
        .read_to_string(&mut xml)
        .map_err(|e| EvaluationError::InvalidPobCode(e.to_string()))?;

    let mut reader = Reader::from_str(&xml);
    let mut class_name = "Unknown".to_string();
    let mut ascendancy = "None".to_string();
    let mut level = 1_u32;
    let mut total_dps = 0.0_f64;
    let mut effective_hp = 0.0_f64;

    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "Build" {
                    for attr in e.attributes().flatten() {
                        let key = String::from_utf8_lossy(attr.key.as_ref());
                        let val = String::from_utf8_lossy(&attr.value);
                        match key.as_ref() {
                            "className" => class_name = val.into_owned(),
                            "ascendClassName" => ascendancy = val.into_owned(),
                            "level" => level = val.parse::<u32>().unwrap_or(1),
                            _ => {}
                        }
                    }
                } else if name == "PlayerStat" {
                    let mut stat_name = String::new();
                    let mut stat_val = 0.0_f64;
                    for attr in e.attributes().flatten() {
                        let key = String::from_utf8_lossy(attr.key.as_ref());
                        let val = String::from_utf8_lossy(&attr.value);
                        if key == "stat" {
                            stat_name = val.into_owned();
                        } else if key == "value" {
                            stat_val = val.parse::<f64>().unwrap_or(0.0);
                        }
                    }
                    match stat_name.as_str() {
                        "CombinedDPS" | "TotalDPS" | "FullDPS" => {
                            if stat_val > total_dps {
                                total_dps = stat_val;
                            }
                        }
                        "TotalEHP" => effective_hp = stat_val,
                        _ => {}
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(EvaluationError::InvalidPobCode(e.to_string())),
            _ => {}
        }
    }

    Ok(PobBuildSummary {
        class_name,
        ascendancy,
        level,
        total_dps,
        effective_hp,
    })
}

/// Estimates DPS and EHP percentage diff from a hovered item's parsed mods against a PoB2 summary.
pub fn compute_pob_diff(build: &PobBuildSummary, item: &ParsedItem) -> PobItemDiff {
    let mut dps_mult = 1.0_f64;
    let mut ehp_mult = 1.0_f64;

    for m in &item.mods {
        let lower = m.text.to_ascii_lowercase();
        let val = m.values.first().copied().unwrap_or(0.0);
        if lower.contains("level of all skill gems") {
            dps_mult += 0.11 * val;
        } else if lower.contains("increased attack speed") || lower.contains("increased cast speed") {
            dps_mult += (val / 100.0) * 0.45;
        } else if lower.contains("critical hit chance") || lower.contains("critical damage bonus") {
            dps_mult += (val / 100.0) * 0.35;
        } else if lower.contains("to maximum life") {
            ehp_mult += val / 2400.0;
        } else if lower.contains("increased energy shield") {
            ehp_mult += (val / 100.0) * 0.14;
        } else if lower.contains("to all elemental resistances") {
            ehp_mult += (val * 3.0) / 300.0;
        } else if lower.contains("resistance") {
            ehp_mult += val / 300.0;
        }
    }

    let projected_dps = build.total_dps * dps_mult;
    let projected_ehp = build.effective_hp * ehp_mult;
    let dps_delta_pct = if build.total_dps > 0.0 {
        ((projected_dps - build.total_dps) / build.total_dps) * 100.0
    } else {
        0.0
    };
    let ehp_delta_pct = if build.effective_hp > 0.0 {
        ((projected_ehp - build.effective_hp) / build.effective_hp) * 100.0
    } else {
        0.0
    };

    PobItemDiff {
        baseline_dps: build.total_dps,
        projected_dps,
        dps_delta_pct,
        baseline_ehp: build.effective_hp,
        projected_ehp,
        ehp_delta_pct,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TradeLedgerEntry {
    pub id: i64,
    pub item_name: String,
    pub buyer_or_seller: String,
    pub direction: String, // "sell" | "buy"
    pub exalted_amount: f64,
    pub divine_amount: f64,
    pub chaos_amount: f64,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetWorthSummary {
    pub total_exalted: f64,
    pub total_divine: f64,
    pub total_chaos: f64,
    pub profit_per_hour_exalted: f64,
    pub trade_count: usize,
}

pub struct LedgerRepository {
    conn: Mutex<Connection>,
}

impl LedgerRepository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, EvaluationError> {
        let conn = Connection::open(path)?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init()?;
        Ok(repo)
    }

    pub fn open_in_memory() -> Result<Self, EvaluationError> {
        let conn = Connection::open_in_memory()?;
        let repo = Self {
            conn: Mutex::new(conn),
        };
        repo.init()?;
        Ok(repo)
    }

    fn init(&self) -> Result<(), EvaluationError> {
        let conn = self.conn.lock().expect("ledger lock");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS trade_ledger (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                item_name TEXT NOT NULL,
                counterparty TEXT NOT NULL,
                direction TEXT NOT NULL,
                exalted_amount REAL NOT NULL,
                divine_amount REAL NOT NULL,
                chaos_amount REAL NOT NULL,
                recorded_at TEXT NOT NULL
            );",
        )?;
        Ok(())
    }

    pub fn record_trade(
        &self,
        item_name: &str,
        counterparty: &str,
        direction: &str,
        exalted_amount: f64,
        divine_amount: f64,
        chaos_amount: f64,
    ) -> Result<i64, EvaluationError> {
        let conn = self.conn.lock().expect("ledger lock");
        conn.execute(
            "INSERT INTO trade_ledger (item_name, counterparty, direction, exalted_amount, divine_amount, chaos_amount, recorded_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                item_name,
                counterparty,
                direction,
                exalted_amount,
                divine_amount,
                chaos_amount,
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn summarize_session(&self, session_hours: f64) -> Result<NetWorthSummary, EvaluationError> {
        let conn = self.conn.lock().expect("ledger lock");
        let mut stmt = conn.prepare(
            "SELECT direction, exalted_amount, divine_amount, chaos_amount FROM trade_ledger",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, f64>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, f64>(3)?,
            ))
        })?;

        let mut total_ex = 0.0;
        let mut total_div = 0.0;
        let mut total_ch = 0.0;
        let mut count = 0;

        for row in rows {
            let (dir, ex, div, ch) = row?;
            let sign = if dir == "buy" { -1.0 } else { 1.0 };
            total_ex += sign * ex;
            total_div += sign * div;
            total_ch += sign * ch;
            count += 1;
        }

        let hours = session_hours.max(0.1);
        Ok(NetWorthSummary {
            total_exalted: total_ex,
            total_divine: total_div,
            total_chaos: total_ch,
            profit_per_hour_exalted: total_ex / hours,
            trade_count: count,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use poekrub_parser::parse_clipboard_item;
    use std::io::Write;

    #[test]
    fn evaluates_waystone_danger_and_recommends_tablets() {
        let ws = parse_clipboard_item(
            "Item Class: Waystones\nRarity: Rare\nDoom Path\nWaystone (Tier 16)\n--------\nWaystone Tier: 16\nWaystone Drop Chance: +180%\n--------\nMonsters reflect 18% of Elemental Damage\n65% increased Waystones found in Area",
        )
        .unwrap();
        let report = evaluate_waystone(&ws);
        assert_eq!(report.tier, 16);
        assert_eq!(report.overall_risk, DangerSeverity::Lethal);
        assert_eq!(report.flags.len(), 1);
        assert!(report.recommended_tablets[0].contains("Breach"));
    }

    #[test]
    fn builds_valid_poe_regex_preset() {
        let preset = build_regex_preset(
            "t16-safe",
            "Safe T16 Juiced",
            "waystone",
            &["waystones found", "rarity"],
            &["reflect", "penetrates"],
        );
        assert!(preset.within_poe_limit);
        assert_eq!(
            preset.pattern,
            r#"!"reflect|penetrates" "waystones found|rarity""#
        );
    }

    #[test]
    fn decodes_pob2_xml_and_computes_item_diff() {
        let xml = r#"<PathOfBuilding><Build level="92" className="Ranger" ascendClassName="Deadeye"><PlayerStat stat="CombinedDPS" value="250000"/><PlayerStat stat="TotalEHP" value="42000"/></Build></PathOfBuilding>"#;
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(xml.as_bytes()).unwrap();
        let compressed = encoder.finish().unwrap();
        let code = URL_SAFE.encode(compressed);

        let summary = decode_pob_code(&code).unwrap();
        assert_eq!(summary.class_name, "Ranger");
        assert_eq!(summary.ascendancy, "Deadeye");
        assert_eq!(summary.level, 92);
        assert_eq!(summary.total_dps, 250000.0);

        let amulet = parse_clipboard_item(
            "Item Class: Amulets\nRarity: Rare\nSpirit Eye\nStellar Amulet\n--------\n+2 to Level of all Skill Gems\n+96 to maximum Life",
        )
        .unwrap();
        let diff = compute_pob_diff(&summary, &amulet);
        assert!(diff.dps_delta_pct > 20.0);
        assert!(diff.ehp_delta_pct > 3.0);
    }

    #[test]
    fn tracks_net_worth_and_profit_per_hour_in_sqlite() {
        let repo = LedgerRepository::open_in_memory().unwrap();
        repo.record_trade("Ingenuity", "BuyerA", "sell", 1440.0, 12.0, 960.0)
            .unwrap();
        repo.record_trade("Iron Rune", "SellerB", "buy", 40.0, 0.33, 26.0)
            .unwrap();

        let summary = repo.summarize_session(2.0).unwrap();
        assert_eq!(summary.trade_count, 2);
        assert_eq!(summary.total_exalted, 1400.0);
        assert_eq!(summary.profit_per_hour_exalted, 700.0);
    }
}
