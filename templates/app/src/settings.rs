use nsh_core::platform::Appearance;
use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub appearance: SharedString,
    pub color: Option<ThemeColor>,
}

impl Settings {
    pub fn load() -> Self {
        Self {
            appearance: Storage::get_item("appearance").unwrap_or_else(|| "system".into()).into(),
            color: Storage::get_item("color").and_then(|name| ThemeColor::from_name(&name)),
        }
    }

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

    pub fn save(&self) {
        self.apply();
        let _ = Storage::set_item("appearance", self.appearance.as_str());
        let _ = Storage::set_item("color", self.color.map_or("", ThemeColor::name));
    }
}
