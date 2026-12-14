use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InputError {
    #[error("input injection command failed: {0}")]
    CommandFailed(String),
    #[error("unsupported backend on current OS: {0}")]
    Unsupported(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputBackend {
    Ydotool,
    Wtype,
    RemoteDesktopPortal,
    Win32,
}

#[async_trait]
pub trait IInputInjector: Send + Sync {
    fn backend_kind(&self) -> InputBackend;
    async fn send_copy_shortcut(&self, advanced_tiers: bool) -> Result<(), InputError>;
    async fn send_chat_command(&self, command: &str) -> Result<(), InputError>;
    async fn send_search_regex(&self, pattern: &str) -> Result<(), InputError>;
}

/// Linux Wayland injector using `ydotool` (uinput-level, works over fullscreen/gamescope).
pub struct YdotoolInjector;

#[async_trait]
impl IInputInjector for YdotoolInjector {
    fn backend_kind(&self) -> InputBackend {
        InputBackend::Ydotool
    }

    async fn send_copy_shortcut(&self, advanced_tiers: bool) -> Result<(), InputError> {
        // Linux evdev keycodes: 29=LCtrl, 56=LAlt, 46=C
        let args: &[&str] = if advanced_tiers {
            &["key", "29:1", "56:1", "46:1", "46:0", "56:0", "29:0"]
        } else {
            &["key", "29:1", "46:1", "46:0", "29:0"]
        };
        let status = Command::new("ydotool")
            .args(args)
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!("ydotool exited {status}")));
        }
        Ok(())
    }

    async fn send_chat_command(&self, command: &str) -> Result<(), InputError> {
        // 28=Enter
        let _ = Command::new("ydotool").args(["key", "28:1", "28:0"]).status();
        let status = Command::new("ydotool")
            .args(["type", "--", command])
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!("ydotool type exited {status}")));
        }
        let _ = Command::new("ydotool").args(["key", "28:1", "28:0"]).status();
        Ok(())
    }

    async fn send_search_regex(&self, pattern: &str) -> Result<(), InputError> {
        // Ctrl+F -> type pattern
        let _ = Command::new("ydotool")
            .args(["key", "29:1", "33:1", "33:0", "29:0"])
            .status();
        let status = Command::new("ydotool")
            .args(["type", "--", pattern])
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!("ydotool type exited {status}")));
        }
        Ok(())
    }
}

/// Linux Wayland compositor-level injector using `wtype`.
pub struct WtypeInjector;

#[async_trait]
impl IInputInjector for WtypeInjector {
    fn backend_kind(&self) -> InputBackend {
        InputBackend::Wtype
    }

    async fn send_copy_shortcut(&self, advanced_tiers: bool) -> Result<(), InputError> {
        let mut cmd = Command::new("wtype");
        cmd.args(["-M", "ctrl"]);
        if advanced_tiers {
            cmd.args(["-M", "alt"]);
        }
        cmd.args(["-k", "c"]);
        if advanced_tiers {
            cmd.args(["-m", "alt"]);
        }
        cmd.args(["-m", "ctrl"]);
        let status = cmd
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!("wtype exited {status}")));
        }
        Ok(())
    }

    async fn send_chat_command(&self, command: &str) -> Result<(), InputError> {
        let status = Command::new("wtype")
            .args(["-k", "Return", "--", command])
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!("wtype exited {status}")));
        }
        let _ = Command::new("wtype").args(["-k", "Return"]).status();
        Ok(())
    }

    async fn send_search_regex(&self, pattern: &str) -> Result<(), InputError> {
        let status = Command::new("wtype")
            .args(["-M", "ctrl", "-k", "f", "-m", "ctrl", "--", pattern])
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!("wtype exited {status}")));
        }
        Ok(())
    }
}

/// XDG RemoteDesktop Portal adapter via `gdbus` session call (GNOME Wayland native fallback).
pub struct RemoteDesktopPortalInjector;

#[async_trait]
impl IInputInjector for RemoteDesktopPortalInjector {
    fn backend_kind(&self) -> InputBackend {
        InputBackend::RemoteDesktopPortal
    }

    async fn send_copy_shortcut(&self, advanced_tiers: bool) -> Result<(), InputError> {
        let keysym = if advanced_tiers { "Ctrl+Alt+C" } else { "Ctrl+C" };
        let status = Command::new("gdbus")
            .args([
                "call",
                "--session",
                "--dest",
                "org.freedesktop.portal.Desktop",
                "--object-path",
                "/org/freedesktop/portal/desktop",
                "--method",
                "org.freedesktop.portal.RemoteDesktop.NotifyKeyboardKeysym",
                keysym,
            ])
            .status()
            .map_err(|e| InputError::CommandFailed(e.to_string()))?;
        if !status.success() {
            return Err(InputError::CommandFailed(format!(
                "RemoteDesktop portal call failed: {status}"
            )));
        }
        Ok(())
    }

    async fn send_chat_command(&self, _command: &str) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "RemoteDesktop chat text requires ydotool or wtype",
        ))
    }

    async fn send_search_regex(&self, _pattern: &str) -> Result<(), InputError> {
        Err(InputError::Unsupported(
            "RemoteDesktop regex text requires ydotool or wtype",
        ))
    }
}

/// Windows SendInput injector (delegates to PowerShell / Win32 API when compiled on Windows).
pub struct Win32Injector;

#[async_trait]
impl IInputInjector for Win32Injector {
    fn backend_kind(&self) -> InputBackend {
        InputBackend::Win32
    }

    async fn send_copy_shortcut(&self, advanced_tiers: bool) -> Result<(), InputError> {
        #[cfg(target_os = "windows")]
        {
            let keys = if advanced_tiers { "^%c" } else { "^c" };
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{keys}')"
            );
            let status = Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .status()
                .map_err(|e| InputError::CommandFailed(e.to_string()))?;
            if !status.success() {
                return Err(InputError::CommandFailed(format!("SendKeys exited {status}")));
            }
            return Ok(());
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = advanced_tiers;
            Err(InputError::Unsupported("Win32Injector only runs on Windows"))
        }
    }

    async fn send_chat_command(&self, command: &str) -> Result<(), InputError> {
        #[cfg(target_os = "windows")]
        {
            let escaped = command.replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{{ENTER}}{escaped}{{ENTER}}')"
            );
            let status = Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .status()
                .map_err(|e| InputError::CommandFailed(e.to_string()))?;
            if !status.success() {
                return Err(InputError::CommandFailed(format!("SendKeys exited {status}")));
            }
            return Ok(());
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = command;
            Err(InputError::Unsupported("Win32Injector only runs on Windows"))
        }
    }

    async fn send_search_regex(&self, pattern: &str) -> Result<(), InputError> {
        #[cfg(target_os = "windows")]
        {
            let escaped = pattern.replace('\'', "''");
            let script = format!(
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^f{escaped}')"
            );
            let status = Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .status()
                .map_err(|e| InputError::CommandFailed(e.to_string()))?;
            if !status.success() {
                return Err(InputError::CommandFailed(format!("SendKeys exited {status}")));
            }
            return Ok(());
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = pattern;
            Err(InputError::Unsupported("Win32Injector only runs on Windows"))
        }
    }
}

pub fn auto_select_injector() -> Box<dyn IInputInjector> {
    if cfg!(target_os = "windows") {
        return Box::new(Win32Injector);
    }
    if Command::new("which")
        .arg("ydotool")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return Box::new(YdotoolInjector);
    }
    if Command::new("which")
        .arg("wtype")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        return Box::new(WtypeInjector);
    }
    Box::new(RemoteDesktopPortalInjector)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_input_backend_without_panicking() {
        let injector = auto_select_injector();
        let _ = injector.backend_kind();
    }
}
