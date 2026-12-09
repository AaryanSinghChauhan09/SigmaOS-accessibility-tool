//! SigmaOS accessibility_tool component
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use thiserror::Error;

/// Error types for this component.
#[derive(Debug, Error)]
pub enum ComponentError {
    /// Not initialised.
    #[error("component not initialised")]
    NotInitialised,
    /// Unsupported operation.
    #[error("unsupported: {0}")]
    Unsupported(&'static str),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Component handle.
#[derive(Debug, Default, Clone)]
pub struct Component {
    initialised: bool,
}

impl Component {
    /// Create uninitialised component.
    pub fn new() -> Self {
        Self::default()
    }
    /// Initialise.
    pub fn init(&mut self) -> ComponentResult<()> {
        self.initialised = true;
        Ok(())
    }
    /// Is ready?
    pub fn is_ready(&self) -> bool {
        self.initialised
    }
    /// Run.
    pub fn run(&self) -> ComponentResult<()> {
        if !self.initialised {
            return Err(ComponentError::NotInitialised);
        }
        Ok(())
    }
    /// Reset.
    pub fn reset(&mut self) {
        self.initialised = false;
    }
}

// ---------- accessibility tool settings audit ----------

/// gsettings keys for assistive features (schema, key).
pub const A11Y_KEYS: &[(&str, &str, &str)] = &[
    (
        "org.cinnamon.desktop.a11y.applications",
        "screen-keyboard-enabled",
        "on-screen keyboard",
    ),
    (
        "org.cinnamon.desktop.a11y.applications",
        "screen-magnifier-enabled",
        "screen magnifier",
    ),
    (
        "org.cinnamon.desktop.a11y.applications",
        "screen-reader-enabled",
        "screen reader",
    ),
    (
        "org.cinnamon.desktop.a11y.keyboard",
        "bouncekeys-enable",
        "bounce keys",
    ),
    (
        "org.cinnamon.desktop.a11y.mouse",
        "dwell-click-enabled",
        "dwell click",
    ),
    (
        "org.gnome.desktop.a11y.interface",
        "high-contrast",
        "high contrast theme",
    ),
    (
        "org.gnome.desktop.a11y.interface",
        "show-status-shapes",
        "status shapes",
    ),
    (
        "org.gnome.desktop.interface",
        "gtk-enable-animations",
        "UI animations (a11y off-switch)",
    ),
];

/// Screen reader / magnifier binaries.
pub const TOOLS: &[(&str, &str)] = &[
    ("orca", "screen reader"),
    ("caribou", "on-screen keyboard (GNOME)"),
    ("onboard", "on-screen keyboard"),
    ("xmag", "screen magnifier (X)"),
    ("kmag", "KDE magnifier"),
    ("mousetweaks", "cursor aim assist"),
];

/// Check whether a tool binary exists on PATH dirs.
pub fn tool_installed(name: &str) -> bool {
    ["/usr/bin", "/usr/local/bin", "/bin"]
        .iter()
        .any(|d| std::path::Path::new(d).join(name).exists())
}

/// List installed assistive tools.
pub fn installed_tools() -> Vec<(&'static str, &'static str)> {
    TOOLS
        .iter()
        .filter(|(n, _)| tool_installed(n))
        .copied()
        .collect()
}

/// Parse gsettings get output to bool.
/// Parse `gsettings get` output into Option<bool>.
pub fn parse_gsettings_bool(out: &[u8]) -> Option<bool> {
    match String::from_utf8_lossy(out).trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Audit record for one gsettings key.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyAudit {
    /// gsettings schema id.
    pub schema: String,
    /// gsettings key name.
    pub key: String,
    /// Human-readable feature label.
    pub label: String,
    /// Current value (None if unreadable/absent).
    pub value: Option<bool>,
    /// What enabling means.
    pub enabled_meaning: &'static str,
}

/// Summarize audit: how many assistive features are on.
/// One-line summary of enabled assistive features.
pub fn summary(audits: &[KeyAudit]) -> String {
    let on = audits.iter().filter(|a| a.value == Some(true)).count();
    let known = audits.iter().filter(|a| a.value.is_some()).count();
    format!("{on}/{known} assistive features enabled")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new_not_ready() {
        assert!(!Component::new().is_ready());
    }
    #[test]
    fn test_init_ok() {
        let mut c = Component::new();
        c.init().unwrap();
        assert!(c.is_ready());
    }
    #[test]
    fn test_run_before_init_err() {
        assert!(Component::new().run().is_err());
    }
    #[test]
    fn test_run_after_init_ok() {
        let mut c = Component::new();
        c.init().unwrap();
        assert!(c.run().is_ok());
    }
    #[test]
    fn test_reset() {
        let mut c = Component::new();
        c.init().unwrap();
        c.reset();
        assert!(!c.is_ready());
    }
}
