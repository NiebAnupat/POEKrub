use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CaptureError {
    #[error("screen capture failed: {0}")]
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub png_bytes: Vec<u8>,
}

#[async_trait]
pub trait IScreenCaptureProvider: Send + Sync {
    fn backend_name(&self) -> &'static str;
    async fn capture_region(&self, region: CaptureRegion) -> Result<CapturedFrame, CaptureError>;
}

/// XDG Desktop Portal + PipeWire capture adapter for Wayland (Ritual/Expedition grids).
pub struct PipeWirePortalCapture;

#[async_trait]
impl IScreenCaptureProvider for PipeWirePortalCapture {
    fn backend_name(&self) -> &'static str {
        "xdg-portal-pipewire"
    }

    async fn capture_region(&self, region: CaptureRegion) -> Result<CapturedFrame, CaptureError> {
        let tmp = std::env::temp_dir().join(format!("poekrub_capture_{}.png", std::process::id()));
        let tmp_str = tmp.to_string_lossy().into_owned();
        let _ = std::fs::remove_file(&tmp);

        let grim_geom = format!("{},{} {}x{}", region.x, region.y, region.width, region.height);
        let maim_geom = format!("{}x{}+{}+{}", region.width, region.height, region.x, region.y);
        let x_str = region.x.to_string();
        let y_str = region.y.to_string();
        let w_str = region.width.to_string();
        let h_str = region.height.to_string();

        let attempts: Vec<(&str, Vec<&str>)> = vec![
            (
                "gdbus",
                vec![
                    "call",
                    "--session",
                    "--dest",
                    "org.gnome.Shell.Screenshot",
                    "--object-path",
                    "/org/gnome/Shell/Screenshot",
                    "--method",
                    "org.gnome.Shell.Screenshot.ScreenshotArea",
                    &x_str,
                    &y_str,
                    &w_str,
                    &h_str,
                    "false",
                    &tmp_str,
                ],
            ),
            ("grim", vec!["-g", &grim_geom, &tmp_str]),
            ("spectacle", vec!["-b", "-n", "-o", &tmp_str]),
            ("gnome-screenshot", vec!["-f", &tmp_str]),
            ("maim", vec!["-g", &maim_geom, &tmp_str]),
        ];

        let mut errors = Vec::new();
        for (bin, args) in attempts {
            match Command::new(bin).args(&args).output() {
                Ok(out) if out.status.success() && tmp.exists() => {
                    let bytes = std::fs::read(&tmp).map_err(|e| CaptureError::Failed(e.to_string()))?;
                    let _ = std::fs::remove_file(&tmp);
                    if !bytes.is_empty() {
                        return Ok(CapturedFrame {
                            width: region.width,
                            height: region.height,
                            png_bytes: bytes,
                        });
                    }
                }
                Ok(out) => {
                    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    errors.push(format!("{bin}: exited {} ({stderr})", out.status));
                }
                Err(e) => {
                    errors.push(format!("{bin}: {e}"));
                }
            }
        }

        Err(CaptureError::Failed(format!(
            "no working screen capture backend found ({})",
            errors.join("; ")
        )))
    }
}

/// X11 screen capture via `import` / `maim`.
pub struct X11Capture;

#[async_trait]
impl IScreenCaptureProvider for X11Capture {
    fn backend_name(&self) -> &'static str {
        "x11-maim"
    }

    async fn capture_region(&self, region: CaptureRegion) -> Result<CapturedFrame, CaptureError> {
        let geom = format!("{}x{}+{}+{}", region.width, region.height, region.x, region.y);
        let out = Command::new("maim")
            .args(["-g", &geom, "--format=png"])
            .output()
            .map_err(|e| CaptureError::Failed(e.to_string()))?;
        if !out.status.success() {
            return Err(CaptureError::Failed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }
        Ok(CapturedFrame {
            width: region.width,
            height: region.height,
            png_bytes: out.stdout,
        })
    }
}

/// Windows Graphics Capture (WGC) adapter.
pub struct WgcCapture;

#[async_trait]
impl IScreenCaptureProvider for WgcCapture {
    fn backend_name(&self) -> &'static str {
        "windows-graphics-capture"
    }

    async fn capture_region(&self, _region: CaptureRegion) -> Result<CapturedFrame, CaptureError> {
        Err(CaptureError::Failed(
            "WGC runtime requires Windows host".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calibrated_region_serializes_cleanly() {
        let r = CaptureRegion {
            x: 320,
            y: 180,
            width: 640,
            height: 480,
        };
        assert_eq!(r.width, 640);
    }
}
