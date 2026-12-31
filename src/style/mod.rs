//! shadcn/ui's styles: Vega, Nova, Maia, Lyra, Mira, Luma, Rhea and Sera, the
//! looks shadcn's `create` offers, beside New York, the one this crate's
//! components are ported from and the default. A theme ([`crate::theme`])
//! sets the colors and the radius; a style sets the rest: heights, paddings,
//! corners, borders and rings, text sizes.
//!
//! ```ignore
//! use nsh_shadcn::style::Style;
//!
//! Style::Nova.apply();
//! ```
//!
//! An app picks one as it starts or while it runs, and what is on screen
//! follows. In TSX, `setStyle("nova")`.
//!
//! **These components have the eight styles**: Button, Input, Textarea,
//! Card, Badge, Checkbox, Switch, Radio Group, Select, Tabs, Dialog,
//! Dropdown Menu, Popover, Tooltip and Alert, with what draws with Button's
//! classes (Pagination, Carousel's arrows, the triggers of Dropdown Menu and
//! Collapsible that look like a button) and the checkboxes and sort buttons
//! of Data Table. **The others
//! keep New York's look in every style**, so an app that uses many of them
//! with a style other than New York mixes two looks.
//!
//! The classes are shadcn's (`registry/styles/style-<name>.css` over
//! `registry/bases/radix/ui`), written into `data.rs` by `tools/styles.py`.

pub(crate) mod data;
mod menu_color;

use std::sync::atomic::{AtomicU8, Ordering};

use nsh_core::prelude::*;

pub use menu_color::MenuColor;

pub(crate) type Part = [&'static str; 8];

/// How the components look: one of shadcn's styles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PropEnum)]
#[non_exhaustive]
pub enum Style {
    /// `new-york`: what every component of this crate has.
    #[default]
    #[prop(rename = "new-york", alias = "newYork")]
    NewYork,
    /// `vega`: clean, neutral and familiar.
    Vega,
    /// `nova`: reduced padding and margins.
    Nova,
    /// `maia`: rounded, with generous spacing.
    Maia,
    /// `lyra`: boxy and sharp, for mono fonts.
    Lyra,
    /// `mira`: dense, for compact interfaces.
    Mira,
    /// `luma`: soft and round, with filled fields.
    Luma,
    /// `rhea`: a more compact Luma.
    Rhea,
    /// `sera`: square, with underlined fields and capitals.
    Sera,
}

static LAST_APPLIED: AtomicU8 = AtomicU8::new(0);

impl Style {
    /// Every style: New York, then shadcn's in the order it lists them.
    pub const ALL: [Style; 9] = [
        Style::NewYork,
        Style::Vega,
        Style::Nova,
        Style::Maia,
        Style::Lyra,
        Style::Mira,
        Style::Luma,
        Style::Rhea,
        Style::Sera,
    ];

    /// Its name, as shadcn writes it (`"nova"`).
    pub fn name(self) -> &'static str {
        self.js_name()
    }

    /// Its title, as shadcn's picker shows it (`"Nova"`).
    pub fn title(self) -> &'static str {
        match self {
            Style::NewYork => "New York",
            Style::Vega => "Vega",
            Style::Nova => "Nova",
            Style::Maia => "Maia",
            Style::Lyra => "Lyra",
            Style::Mira => "Mira",
            Style::Luma => "Luma",
            Style::Rhea => "Rhea",
            Style::Sera => "Sera",
        }
    }

    /// The style named `name` (`"nova"`).
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }

    /// The style the components are drawn in. A binding that reads it
    /// follows it.
    pub fn current() -> Self {
        match try_global::<Style>() {
            Some(style) => style.get(),
            None => Self::ALL[usize::from(LAST_APPLIED.load(Ordering::Relaxed))],
        }
    }

    /// Draws the components in this style from now on.
    pub fn apply(self) {
        LAST_APPLIED.store(self as u8, Ordering::Relaxed);
        if let Some(style) = try_global::<Style>()
            && style.get_untracked() != self
        {
            Owner::detached().run(|| style.set(self));
        }
    }

    pub(crate) fn of(self, new_york: &'static str, part: &Part) -> &'static str {
        match self {
            Style::NewYork => new_york,
            styled => part[styled as usize - 1],
        }
    }

    pub(crate) fn value_of(self, new_york: f32, values: &[f32; 8]) -> f32 {
        match self {
            Style::NewYork => new_york,
            styled => values[styled as usize - 1],
        }
    }

    pub(crate) fn is_new_york(self) -> bool {
        self == Style::NewYork
    }
}

pub(crate) fn styled(
    new_york: &'static str,
    part: &'static Part,
) -> impl Fn() -> Option<SharedString> + Clone + 'static {
    move || Some(Style::current().of(new_york, part).into())
}

/// The style functions, imported by name.
#[module]
pub struct Styles;

#[module(flat)]
impl Styles {
    /// Draws the components in one of shadcn's styles from now on:
    /// `setStyle("nova")`. The components without styles of their own keep
    /// `"new-york"`'s look.
    pub fn set_style(style: Style, cx: CallCx) {
        LAST_APPLIED.store(style as u8, Ordering::Relaxed);
        cx.start(async move { style.apply() });
    }

    /// Fills the menus from now on: `setMenuColor("translucent")` for
    /// frosted glass, `"default"` for the solid panel.
    pub fn set_menu_color(color: MenuColor, cx: CallCx) {
        color.remember();
        cx.start(async move { color.apply() });
    }
}

pub(crate) fn register(registry: &mut Registry) {
    registry.module::<Styles>();
}

#[cfg(test)]
mod tests;
