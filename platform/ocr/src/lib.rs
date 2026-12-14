use async_trait::async_trait;
use poekrub_platform_capture::CapturedFrame;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::process::{Command, Stdio};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum OcrError {
    #[error("OCR recognition failed: {0}")]
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrPreprocessConfig {
    pub grayscale: bool,
    pub contrast_boost: u8,
    pub threshold: Option<u8>,
}

impl Default for OcrPreprocessConfig {
    fn default() -> Self {
        Self {
            grayscale: true,
            contrast_boost: 2,
            threshold: Some(150),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcrLine {
    pub text: String,
    pub confidence: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcrResult {
    pub provider: String,
    pub lines: Vec<OcrLine>,
    pub raw_text: String,
}

#[async_trait]
pub trait IOcrProvider: Send + Sync {
    fn provider_name(&self) -> &'static str;
    async fn recognize(
        &self,
        frame: &CapturedFrame,
        config: &OcrPreprocessConfig,
    ) -> Result<OcrResult, OcrError>;
}

/// ONNX / RapidOCR / PaddleOCR CLI bridge for high-accuracy game font recognition.
pub struct RapidOnnxOcrProvider {
    pub model_dir: String,
}

#[async_trait]
impl IOcrProvider for RapidOnnxOcrProvider {
    fn provider_name(&self) -> &'static str {
        "rapidocr-onnx"
    }

    async fn recognize(
        &self,
        frame: &CapturedFrame,
        _config: &OcrPreprocessConfig,
    ) -> Result<OcrResult, OcrError> {
        let tmp = std::env::temp_dir().join("poekrub_ocr_onnx.png");
        std::fs::write(&tmp, &frame.png_bytes).map_err(|e| OcrError::Failed(e.to_string()))?;
        let out = Command::new("rapidocr_onnxruntime")
            .args(["--img_path", &tmp.to_string_lossy()])
            .output()
            .map_err(|e| OcrError::Failed(e.to_string()))?;
        let _ = std::fs::remove_file(&tmp);

        if !out.status.success() {
            return Err(OcrError::Failed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }

        let raw_text = String::from_utf8_lossy(&out.stdout).into_owned();
        let lines = raw_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| OcrLine {
                text: l.to_string(),
                confidence: 0.9,
            })
            .collect();

        Ok(OcrResult {
            provider: self.provider_name().into(),
            lines,
            raw_text,
        })
    }
}

/// Tesseract OCR fallback reading PNG bytes from stdin.
pub struct TesseractOcrProvider;

#[async_trait]
impl IOcrProvider for TesseractOcrProvider {
    fn provider_name(&self) -> &'static str {
        "tesseract"
    }

    async fn recognize(
        &self,
        frame: &CapturedFrame,
        _config: &OcrPreprocessConfig,
    ) -> Result<OcrResult, OcrError> {
        let mut child = Command::new("tesseract")
            .args(["stdin", "stdout", "--psm", "6"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| OcrError::Failed(e.to_string()))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(&frame.png_bytes)
                .map_err(|e| OcrError::Failed(e.to_string()))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| OcrError::Failed(e.to_string()))?;
        if !out.status.success() {
            return Err(OcrError::Failed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }

        let raw_text = String::from_utf8_lossy(&out.stdout).into_owned();
        let lines = raw_text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| OcrLine {
                text: l.to_string(),
                confidence: 0.85,
            })
            .collect();

        Ok(OcrResult {
            provider: self.provider_name().into(),
            lines,
            raw_text,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcrPriceRow {
    pub raw_text: String,
    pub item_name: String,
    pub stack_count: u32,
    pub gem_level: Option<u32>,
    pub tribute_cost: Option<u32>,
    pub row_index: usize,
}

fn parse_stack_token(token: &str) -> Option<u32> {
    let lower = token.trim().to_ascii_lowercase();
    if let Some(num) = lower.strip_suffix('x') {
        return num.replace(',', "").parse::<u32>().ok().filter(|&n| n > 0);
    }
    if let Some(num) = lower.strip_prefix('x') {
        return num.replace(',', "").parse::<u32>().ok().filter(|&n| n > 0);
    }
    None
}

fn extract_gem_level(text: &str) -> Option<u32> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    for pair in tokens.windows(2) {
        if pair[0].trim_start_matches('(').eq_ignore_ascii_case("level") {
            let digits: String = pair[1].chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(lvl) = digits.parse::<u32>() {
                if (1..=30).contains(&lvl) {
                    return Some(lvl);
                }
            }
        }
    }
    None
}

/// Parses OCR lines into stack-aware, gem-level-aware, and Ritual-tribute-aware rows.
pub fn parse_ocr_price_rows(ocr: &OcrResult) -> Vec<OcrPriceRow> {
    ocr.lines
        .iter()
        .enumerate()
        .filter_map(|(row_index, line)| {
            let raw = line.text.trim();
            if raw.len() < 3 {
                return None;
            }

            let gem_level = extract_gem_level(raw);
            let mut tokens: Vec<&str> = raw.split_whitespace().collect();
            if tokens.is_empty() {
                return None;
            }

            let mut stack_count = 1_u32;
            let mut tribute_cost = None;

            // Check leading stack token: "20x Divine Orb", "x20 Divine Orb", or "20 Divine Orb"
            if tokens.len() >= 2 {
                if let Some(n) = parse_stack_token(tokens[0]) {
                    stack_count = n;
                    tokens.remove(0);
                } else if let Ok(n) = tokens[0].replace(',', "").parse::<u32>() {
                    if n > 0 {
                        stack_count = n;
                        tokens.remove(0);
                    }
                }
            }

            // Check trailing stack token ("Divine Orb x20") or Ritual tribute cost ("Divine Orb 3,450")
            if tokens.len() >= 2 {
                if let Some(n) = parse_stack_token(tokens[tokens.len() - 1]) {
                    stack_count = n;
                    tokens.pop();
                } else {
                    let prev_is_level = tokens[tokens.len() - 2]
                        .trim_start_matches('(')
                        .eq_ignore_ascii_case("level");
                    if !prev_is_level {
                        if let Ok(cost) = tokens[tokens.len() - 1].replace(',', "").parse::<u32>() {
                            tribute_cost = Some(cost);
                            tokens.pop();
                        }
                    }
                }
            }

            let item_name = tokens.join(" ");
            if item_name.is_empty() {
                return None;
            }

            Some(OcrPriceRow {
                raw_text: raw.to_string(),
                item_name,
                stack_count,
                gem_level,
                tribute_cost,
                row_index,
            })
        })
        .collect()
}

/// Extracts candidate Ritual Tribute or Expedition vendor entries from OCR text lines.
pub fn extract_non_copyable_offers(ocr: &OcrResult) -> Vec<(String, Option<u32>)> {
    parse_ocr_price_rows(ocr)
        .into_iter()
        .map(|row| (row.raw_text, row.tribute_cost))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ritual_tribute_offers_from_ocr_lines() {
        let ocr = OcrResult {
            provider: "tesseract".into(),
            lines: vec![
                OcrLine {
                    text: "Divine Orb 3450".into(),
                    confidence: 0.94,
                },
                OcrLine {
                    text: "Audience with the King 5,100".into(),
                    confidence: 0.91,
                },
            ],
            raw_text: String::new(),
        };
        let offers = extract_non_copyable_offers(&ocr);
        assert_eq!(offers.len(), 2);
        assert_eq!(offers[0].1, Some(3450));
        assert_eq!(offers[1].1, Some(5100));
    }

    #[test]
    fn parses_stacks_uncut_gems_and_tribute_rows() {
        let ocr = OcrResult {
            provider: "tesseract".into(),
            lines: vec![
                OcrLine {
                    text: "20x Chaos Orb".into(),
                    confidence: 0.96,
                },
                OcrLine {
                    text: "Exalted Orb x15".into(),
                    confidence: 0.95,
                },
                OcrLine {
                    text: "Uncut Spirit Gem (Level 20)".into(),
                    confidence: 0.92,
                },
                OcrLine {
                    text: "Divine Orb 3,450".into(),
                    confidence: 0.94,
                },
            ],
            raw_text: String::new(),
        };

        let rows = parse_ocr_price_rows(&ocr);
        assert_eq!(rows.len(), 4);

        assert_eq!(rows[0].item_name, "Chaos Orb");
        assert_eq!(rows[0].stack_count, 20);
        assert_eq!(rows[0].tribute_cost, None);

        assert_eq!(rows[1].item_name, "Exalted Orb");
        assert_eq!(rows[1].stack_count, 15);

        assert_eq!(rows[2].item_name, "Uncut Spirit Gem (Level 20)");
        assert_eq!(rows[2].gem_level, Some(20));
        assert_eq!(rows[2].tribute_cost, None);

        assert_eq!(rows[3].item_name, "Divine Orb");
        assert_eq!(rows[3].stack_count, 1);
        assert_eq!(rows[3].tribute_cost, Some(3450));
    }
}
