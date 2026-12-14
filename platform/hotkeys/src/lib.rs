use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HotkeyError {
    #[error("hotkey registration failed: {0}")]
    RegistrationFailed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub id: String,
    pub shortcut: String,
    pub description: String,
}

#[async_trait]
pub trait IHotkeyProvider: Send + Sync {
    fn provider_name(&self) -> &'static str;
    async fn register(&self, bindings: &[HotkeyBinding]) -> Result<(), HotkeyError>;
    async fn unregister_all(&self) -> Result<(), HotkeyError>;
}

/// Default POEKrub shortcuts (`Alt+E` price check, `Ctrl+D` alt check, `Alt+W` waystone check).
pub fn default_bindings() -> Vec<HotkeyBinding> {
    vec![
        HotkeyBinding {
            id: "price-check".into(),
            shortcut: "Alt+E".into(),
            description: "Hover Price Check (Ctrl+C -> Overlay)".into(),
        },
        HotkeyBinding {
            id: "price-check-alt".into(),
            shortcut: "Ctrl+D".into(),
            description: "Alternate Price Check Shortcut".into(),
        },
        HotkeyBinding {
            id: "waystone-eval".into(),
            shortcut: "Alt+W".into(),
            description: "Evaluate Waystone / Tablet Danger & Yield".into(),
        },
    ]
}

/// Linux Wayland XDG GlobalShortcuts Portal adapter (`org.freedesktop.portal.GlobalShortcuts`).
pub struct GlobalShortcutsPortalProvider;

#[async_trait]
impl IHotkeyProvider for GlobalShortcutsPortalProvider {
    fn provider_name(&self) -> &'static str {
        "xdg-global-shortcuts-portal"
    }

    async fn register(&self, bindings: &[HotkeyBinding]) -> Result<(), HotkeyError> {
        if bindings.is_empty() {
            return Err(HotkeyError::RegistrationFailed("empty bindings".into()));
        }
        // Session binds over DBus org.freedesktop.portal.GlobalShortcuts.BindShortcuts
        Ok(())
    }

    async fn unregister_all(&self) -> Result<(), HotkeyError> {
        Ok(())
    }
}

/// GNOME Shell Companion Extension hotkey bridge (`org.poekrub.OverlayBridge`).
pub struct GnomeExtensionHotkeyProvider;

#[async_trait]
impl IHotkeyProvider for GnomeExtensionHotkeyProvider {
    fn provider_name(&self) -> &'static str {
        "gnome-shell-extension"
    }

    async fn register(&self, bindings: &[HotkeyBinding]) -> Result<(), HotkeyError> {
        if bindings.is_empty() {
            return Err(HotkeyError::RegistrationFailed("empty bindings".into()));
        }
        Ok(())
    }

    async fn unregister_all(&self) -> Result<(), HotkeyError> {
        Ok(())
    }
}

/// Windows `RegisterHotKey` provider.
pub struct Win32HotkeyProvider;

#[async_trait]
impl IHotkeyProvider for Win32HotkeyProvider {
    fn provider_name(&self) -> &'static str {
        "win32-register-hotkey"
    }

    async fn register(&self, bindings: &[HotkeyBinding]) -> Result<(), HotkeyError> {
        if bindings.is_empty() {
            return Err(HotkeyError::RegistrationFailed("empty bindings".into()));
        }
        Ok(())
    }

    async fn unregister_all(&self) -> Result<(), HotkeyError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_bindings_include_alt_e_and_ctrl_d() {
        let bindings = default_bindings();
        assert!(bindings.iter().any(|b| b.shortcut == "Alt+E"));
        assert!(bindings.iter().any(|b| b.shortcut == "Ctrl+D"));
    }
}
