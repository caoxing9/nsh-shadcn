//! What the user chose, kept across launches in NSH's storage.

use nsh_core::platform::Appearance;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

/// The app's look: light, dark or the system's, and the accent color.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// `system`, `light` or `dark`.
    pub appearance: SharedString,
    /// An accent of shadcn's theme picker; none is the neutral theme.
    pub color: Option<ThemeColor>,
}

impl Settings {
    /// The saved settings, or the defaults.
    pub fn load() -> Self {
        Self {
            appearance: Storage::get_item("appearance").unwrap_or_else(|| "system".into()).into(),
            color: Storage::get_item("color").and_then(|name| ThemeColor::from_name(&name)),
        }
    }

    /// Shows the app in these settings.
    pub fn apply(&self) {
        set_color_scheme(match self.appearance.as_str() {
            "light" => Appearance::Light,
            "dark" => Appearance::Dark,
            _ => Appearance::System,
        });
        let mut theme = ThemeConfig::new(BaseColor::Neutral).radius(Radius::Medium);
        if let Some(color) = self.color {
            theme = theme.color(color);
        }
        theme.apply();
    }

    /// Applies and saves them.
    pub fn save(&self) {
        self.apply();
        // Storage can be full; the settings then last until the app quits.
        let _ = Storage::set_item("appearance", self.appearance.as_str());
        let _ = Storage::set_item("color", self.color.map_or("", ThemeColor::name));
    }
}
