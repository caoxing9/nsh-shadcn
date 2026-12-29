//! shadcn's class functions for TSX, as shadcn's component files export
//! them: `buttonVariants({ variant, size })`, `badgeVariants({ variant })`,
//! `toggleVariants({ variant, size })` and `navigationMenuTriggerStyle()`.
//! They give a view of the app's own a component's look:
//! `<View class={buttonVariants({ variant: "outline" })} role="button" onPress={open}>`.
//! Rust has [`crate::button_variants`], [`crate::badge_variants`],
//! [`crate::toggle_variants`] and [`crate::NAVIGATION_MENU_TRIGGER_STYLE`].

use nsh_core::prelude::*;

use super::basics::{BadgeVariant, badge_variants};
use super::button::{ButtonSize, ButtonVariant, button_variants};
use super::forms::{ToggleSize, ToggleVariant, toggle_variants};
use super::menus::NAVIGATION_MENU_TRIGGER_STYLE;

/// What `buttonVariants` takes.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ButtonVariantsOptions {
    /// The button's `variant`.
    #[prop(default)]
    pub variant: ButtonVariant,
    /// The button's `size`.
    #[prop(default)]
    pub size: ButtonSize,
}

/// What `badgeVariants` takes.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct BadgeVariantsOptions {
    /// The badge's `variant`.
    #[prop(default)]
    pub variant: BadgeVariant,
}

/// What `toggleVariants` takes.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ToggleVariantsOptions {
    /// The toggle's `variant`.
    #[prop(default)]
    pub variant: ToggleVariant,
    /// The toggle's `size`.
    #[prop(default)]
    pub size: ToggleSize,
}

/// The class functions, imported by name.
#[module]
pub struct Variants;

#[module(flat)]
impl Variants {
    /// The classes of a button.
    pub fn button_variants(options: Option<ButtonVariantsOptions>) -> String {
        let options = options.unwrap_or_default();
        button_variants(options.variant, options.size).to_string()
    }

    /// The classes of a badge.
    pub fn badge_variants(options: Option<BadgeVariantsOptions>) -> String {
        badge_variants(options.unwrap_or_default().variant).to_string()
    }

    /// The classes of a toggle.
    pub fn toggle_variants(options: Option<ToggleVariantsOptions>) -> String {
        let options = options.unwrap_or_default();
        toggle_variants(options.variant, options.size).to_string()
    }

    /// The classes of a navigation menu's trigger, for a link among them.
    pub fn navigation_menu_trigger_style() -> String {
        NAVIGATION_MENU_TRIGGER_STYLE.to_owned()
    }
}

pub(crate) fn register_modules(registry: &mut Registry) {
    registry.module::<Variants>();
}
