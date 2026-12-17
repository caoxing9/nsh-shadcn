//! The theme picker beside "Toggle theme": shadcn's base color, accent
//! theme and radius (`nsh_shadcn::theme`), applied to the whole gallery
//! while it runs. The bare pages (`bare`), which `tools/reference/<page>.html`
//! draws shadcn's way, leave it out.
//!
//! The gallery starts on the theme picked, shadcn's default
//! (`ThemeConfig::default()`), applied as any other ([`apply_picked`]): NSH's
//! own default theme has no derived radii (`radius-md`), so without it
//! `rounded-md` would be Tailwind's 6 points instead of shadcn's
//! `calc(var(--radius) - 2px)`, 8 px.

use nsh_core::prelude::*;
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};
use nsh_shadcn::{self as ui, SelectItem, SelectSize};

/// The value of the accent picker that means no accent.
const NO_ACCENT: &str = "default";

/// The theme picked, which every page's header shows.
fn picked() -> Signal<ThemeConfig> {
    global::<ThemeConfig>()
}

/// Draws the gallery with the theme picked: at start, shadcn's default.
pub fn apply_picked() {
    picked().get_untracked().apply();
}

/// Picks `next` and draws the gallery with it.
fn pick(change: impl Fn(&mut ThemeConfig)) {
    let mut next = picked().get_untracked();
    change(&mut next);
    picked().set(next);
    next.apply();
}

/// A small select of `items`, `value` chosen, which screen readers (and the
/// UI tests) call `label`.
fn picker(
    label: &'static str,
    items: Vec<SelectItem>,
    value: &'static str,
    on_change: impl Fn(&str) + 'static,
) -> impl IntoElement {
    ui::select(items)
        .default_value(Some(SharedString::from(value)))
        .size(SelectSize::Sm)
        .accessibility_label(label)
        .on_value_change(move |next: &Option<SharedString>| {
            if let Some(next) = next {
                on_change(next);
            }
        })
}

/// The base color, accent and radius pickers in a row.
pub fn theme_picker() -> View {
    let now = picked().get_untracked();
    let base_colors = BaseColor::ALL
        .iter()
        .map(|c| SelectItem::new(c.name(), c.title()))
        .collect();
    let mut accents = vec![SelectItem::new(NO_ACCENT, "No accent")];
    accents.extend(
        ThemeColor::ALL
            .iter()
            .map(|c| SelectItem::new(c.name(), c.title())),
    );
    let radii = Radius::ALL
        .iter()
        .map(|r| SelectItem::new(r.name(), format!("{} ({}rem)", r.title(), r.rem())))
        .collect();
    let radius = Radius::ALL
        .into_iter()
        .find(|r| r.rem() == now.radius_rem)
        .unwrap_or_default();
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(picker(
            "Base color",
            base_colors,
            now.base_color.name(),
            |name| pick(|t| t.base_color = BaseColor::from_name(name).unwrap_or_default()),
        ))
        .child(picker(
            "Accent",
            accents,
            now.color.map_or(NO_ACCENT, ThemeColor::name),
            |name| pick(|t| t.color = ThemeColor::from_name(name)),
        ))
        .child(picker("Radius", radii, radius.name(), |name| {
            pick(|t| t.radius_rem = Radius::from_name(name).unwrap_or_default().rem())
        }))
}
