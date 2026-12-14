use poekrub_parser::{parse_trade_whisper, TradeWhisper};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LogWatchError {
    #[error("failed to read Client.txt: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ClientLogEvent {
    TradeWhisper(TradeWhisper),
    ZoneEntered {
        timestamp: Option<String>,
        zone: String,
    },
    PlayerJoinedArea {
        player: String,
    },
    PlayerLeftArea {
        player: String,
    },
    LevelUp {
        character: String,
        level: u32,
    },
}

fn zone_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:(?P<ts>\d{4}/\d{2}/\d{2}\s+\d{2}:\d{2}:\d{2}).*?)?:\s+You have entered (?P<zone>.+)\.$")
            .expect("valid zone regex")
    })
}

fn party_join_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r":\s+(?P<player>[^\s:]+)\s+has joined the area\.$").expect("valid join regex")
    })
}

fn party_leave_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r":\s+(?P<player>[^\s:]+)\s+has left the area\.$").expect("valid leave regex")
    })
}

fn level_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r":\s+(?P<char>[^\s(]+)\s+\([^)]+\)\s+is now level\s+(?P<lvl>\d+)$")
            .expect("valid level regex")
    })
}

pub fn parse_client_log_line(line: &str) -> Option<ClientLogEvent> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(whisper) = parse_trade_whisper(trimmed) {
        return Some(ClientLogEvent::TradeWhisper(whisper));
    }
    if let Some(caps) = zone_regex().captures(trimmed) {
        return Some(ClientLogEvent::ZoneEntered {
            timestamp: caps.name("ts").map(|m| m.as_str().to_string()),
            zone: caps.name("zone")?.as_str().trim().to_string(),
        });
    }
    if let Some(caps) = party_join_regex().captures(trimmed) {
        return Some(ClientLogEvent::PlayerJoinedArea {
            player: caps.name("player")?.as_str().to_string(),
        });
    }
    if let Some(caps) = party_leave_regex().captures(trimmed) {
        return Some(ClientLogEvent::PlayerLeftArea {
            player: caps.name("player")?.as_str().to_string(),
        });
    }
    if let Some(caps) = level_regex().captures(trimmed) {
        return Some(ClientLogEvent::LevelUp {
            character: caps.name("char")?.as_str().to_string(),
            level: caps.name("lvl")?.as_str().parse::<u32>().ok()?,
        });
    }
    None
}

/// Incremental `Client.txt` tailer tracking file byte offset across polls.
pub struct ClientLogTailer {
    path: PathBuf,
    offset: u64,
}

impl ClientLogTailer {
    pub fn new(path: impl AsRef<Path>, start_at_end: bool) -> Result<Self, LogWatchError> {
        let path_buf = path.as_ref().to_path_buf();
        let offset = if start_at_end && path_buf.exists() {
            std::fs::metadata(&path_buf)?.len()
        } else {
            0
        };
        Ok(Self {
            path: path_buf,
            offset,
        })
    }

    pub fn poll_events(&mut self) -> Result<Vec<ClientLogEvent>, LogWatchError> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let len = std::fs::metadata(&self.path)?.len();
        if len < self.offset {
            // File rotated or truncated
            self.offset = 0;
        }
        if len == self.offset {
            return Ok(Vec::new());
        }

        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(self.offset))?;
        let mut reader = BufReader::new(file);
        let mut events = Vec::new();
        let mut line = String::new();

        loop {
            line.clear();
            let bytes = reader.read_line(&mut line)?;
            if bytes == 0 {
                break;
            }
            self.offset += bytes as u64;
            if let Some(ev) = parse_client_log_line(&line) {
                events.push(ev);
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn parses_zone_party_level_and_whisper_events() {
        let zone_line = "2026/12/10 13:05:11 111 [INFO Client 1] : You have entered The Ziggurat Encampment.";
        assert_eq!(
            parse_client_log_line(zone_line),
            Some(ClientLogEvent::ZoneEntered {
                timestamp: Some("2026/12/10 13:05:11".into()),
                zone: "The Ziggurat Encampment".into()
            })
        );

        let join_line = "2026/12/10 13:05:45 112 [INFO Client 1] : BuyerExile has joined the area.";
        assert_eq!(
            parse_client_log_line(join_line),
            Some(ClientLogEvent::PlayerJoinedArea {
                player: "BuyerExile".into()
            })
        );

        let lvl_line = "2026/12/10 13:06:00 113 [INFO Client 1] : ThaiRanger (Deadeye) is now level 94";
        assert_eq!(
            parse_client_log_line(lvl_line),
            Some(ClientLogEvent::LevelUp {
                character: "ThaiRanger".into(),
                level: 94
            })
        );
    }

    #[test]
    fn tails_appended_lines_incrementally() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("poekrub_client_test_{}.txt", std::process::id()));
        {
            let mut f = File::create(&path).unwrap();
            writeln!(f, "2026/12/10 13:00:00 1 [INFO Client 1] : You have entered Hideout.").unwrap();
        }

        let mut tailer = ClientLogTailer::new(&path, false).unwrap();
        let first = tailer.poll_events().unwrap();
        assert_eq!(first.len(), 1);

        {
            let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
            writeln!(
                f,
                r#"2026/12/10 13:01:00 2 [INFO Client 1] @From Buyer: Hi, I would like to buy your Divine Orb listed for 120 exalted in Standard (stash tab "Currency"; position: left 1, top 2)"#
            )
            .unwrap();
        }

        let second = tailer.poll_events().unwrap();
        assert_eq!(second.len(), 1);
        assert!(matches!(second[0], ClientLogEvent::TradeWhisper(_)));

        let _ = std::fs::remove_file(&path);
    }
}
