use async_trait::async_trait;
use std::io::Write;
use std::process::{Command, Stdio};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClipboardError {
    #[error("clipboard read failed: {0}")]
    ReadFailed(String),
    #[error("clipboard write failed: {0}")]
    WriteFailed(String),
}

#[async_trait]
pub trait IClipboardProvider: Send + Sync {
    fn provider_name(&self) -> &'static str;
    async fn read_text(&self) -> Result<String, ClipboardError>;
    async fn write_text(&self, text: &str) -> Result<(), ClipboardError>;
}

/// Wayland clipboard provider backed by `wl-paste` / `wl-copy`.
pub struct WlClipboardProvider;

#[async_trait]
impl IClipboardProvider for WlClipboardProvider {
    fn provider_name(&self) -> &'static str {
        "wl-clipboard"
    }

    async fn read_text(&self) -> Result<String, ClipboardError> {
        let out = Command::new("wl-paste")
            .args(["--no-newline"])
            .output()
            .map_err(|e| ClipboardError::ReadFailed(e.to_string()))?;
        if !out.status.success() {
            return Err(ClipboardError::ReadFailed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    async fn write_text(&self, text: &str) -> Result<(), ClipboardError> {
        let mut child = Command::new("wl-copy")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        }
        let status = child
            .wait()
            .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        if !status.success() {
            return Err(ClipboardError::WriteFailed(format!("wl-copy exited {status}")));
        }
        Ok(())
    }
}

/// X11 clipboard provider backed by `xclip`.
pub struct XclipProvider;

#[async_trait]
impl IClipboardProvider for XclipProvider {
    fn provider_name(&self) -> &'static str {
        "xclip"
    }

    async fn read_text(&self) -> Result<String, ClipboardError> {
        let out = Command::new("xclip")
            .args(["-o", "-selection", "clipboard"])
            .output()
            .map_err(|e| ClipboardError::ReadFailed(e.to_string()))?;
        if !out.status.success() {
            return Err(ClipboardError::ReadFailed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    async fn write_text(&self, text: &str) -> Result<(), ClipboardError> {
        let mut child = Command::new("xclip")
            .args(["-i", "-selection", "clipboard"])
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        }
        let status = child
            .wait()
            .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        if !status.success() {
            return Err(ClipboardError::WriteFailed(format!("xclip exited {status}")));
        }
        Ok(())
    }
}

/// Windows clipboard provider backed by PowerShell `Get-Clipboard` / `Set-Clipboard`.
pub struct Win32ClipboardProvider;

#[async_trait]
impl IClipboardProvider for Win32ClipboardProvider {
    fn provider_name(&self) -> &'static str {
        "win32-clipboard"
    }

    async fn read_text(&self) -> Result<String, ClipboardError> {
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
            .output()
            .map_err(|e| ClipboardError::ReadFailed(e.to_string()))?;
        if !out.status.success() {
            return Err(ClipboardError::ReadFailed(
                String::from_utf8_lossy(&out.stderr).into_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    async fn write_text(&self, text: &str) -> Result<(), ClipboardError> {
        let mut child = Command::new("clip")
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        }
        let status = child
            .wait()
            .map_err(|e| ClipboardError::WriteFailed(e.to_string()))?;
        if !status.success() {
            return Err(ClipboardError::WriteFailed(format!("clip exited {status}")));
        }
        Ok(())
    }
}

pub fn auto_select_clipboard() -> Box<dyn IClipboardProvider> {
    if cfg!(target_os = "windows") {
        return Box::new(Win32ClipboardProvider);
    }
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return Box::new(WlClipboardProvider);
    }
    Box::new(XclipProvider)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_clipboard_provider() {
        let clip = auto_select_clipboard();
        assert!(!clip.provider_name().is_empty());
    }
}
