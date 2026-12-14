use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WindowingError {
    #[error("overlay positioning failed: {0}")]
    PositionFailed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PointerCoords {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationMode {
    PointerAnchoredPopup,
    SecondMonitorDocked,
}

#[async_trait]
pub trait IOverlayPresenter: Send + Sync {
    fn mode(&self) -> PresentationMode;
    async fn query_pointer(&self) -> Result<PointerCoords, WindowingError>;
    async fn position_overlay(
        &self,
        window_title: &str,
        coords: PointerCoords,
    ) -> Result<(), WindowingError>;
}

/// GNOME Shell Companion Extension bridge calling `org.poekrub.OverlayBridge` via `gdbus`.
pub struct GnomePointerOverlayPresenter;

impl GnomePointerOverlayPresenter {
    pub fn parse_gdbus_pointer(output: &str) -> Option<PointerCoords> {
        // gdbus returns e.g. "(1280, 720)"
        let cleaned = output.trim().trim_start_matches('(').trim_end_matches(')');
        let mut parts = cleaned.split(',').map(|s| s.trim().parse::<i32>().ok());
        let x = parts.next()??;
        let y = parts.next()??;
        Some(PointerCoords { x, y })
    }
}

#[async_trait]
impl IOverlayPresenter for GnomePointerOverlayPresenter {
    fn mode(&self) -> PresentationMode {
        PresentationMode::PointerAnchoredPopup
    }

    async fn query_pointer(&self) -> Result<PointerCoords, WindowingError> {
        let out = Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.gnome.Shell",
                "--object-path",
                "/org/poekrub/OverlayBridge",
                "--method",
                "org.poekrub.OverlayBridge.GetPointer",
            ])
            .output()
            .map_err(|e| WindowingError::PositionFailed(e.to_string()))?;

        if !out.status.success() {
            return Err(WindowingError::PositionFailed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }

        let stdout = String::from_utf8_lossy(&out.stdout);
        Self::parse_gdbus_pointer(&stdout)
            .ok_or_else(|| WindowingError::PositionFailed(format!("invalid pointer reply: {stdout}")))
    }

    async fn position_overlay(
        &self,
        window_title: &str,
        coords: PointerCoords,
    ) -> Result<(), WindowingError> {
        let status = Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.gnome.Shell",
                "--object-path",
                "/org/poekrub/OverlayBridge",
                "--method",
                "org.poekrub.OverlayBridge.PositionWindow",
                window_title,
                &coords.x.to_string(),
                &coords.y.to_string(),
            ])
            .status()
            .map_err(|e| WindowingError::PositionFailed(e.to_string()))?;

        if !status.success() {
            return Err(WindowingError::PositionFailed(format!(
                "PositionWindow exited {status}"
            )));
        }
        Ok(())
    }
}

/// Zero-extension fallback (`--no-overlay` / second-monitor docked companion mode).
pub struct SecondMonitorPresenter {
    pub default_coords: PointerCoords,
}

impl Default for SecondMonitorPresenter {
    fn default() -> Self {
        Self {
            default_coords: PointerCoords { x: 40, y: 40 },
        }
    }
}

#[async_trait]
impl IOverlayPresenter for SecondMonitorPresenter {
    fn mode(&self) -> PresentationMode {
        PresentationMode::SecondMonitorDocked
    }

    async fn query_pointer(&self) -> Result<PointerCoords, WindowingError> {
        Ok(self.default_coords)
    }

    async fn position_overlay(
        &self,
        _window_title: &str,
        _coords: PointerCoords,
    ) -> Result<(), WindowingError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gdbus_pointer_tuple() {
        let coords = GnomePointerOverlayPresenter::parse_gdbus_pointer("(1440, 820)\n").unwrap();
        assert_eq!(coords, PointerCoords { x: 1440, y: 820 });
    }
}
