use nsh_core::prelude::*;
use nsh_shadcn::style::Style;
use nsh_shadcn::theme::{BaseColor, Radius, ThemeColor, ThemeConfig};
use nsh_shadcn::{self as ui, SelectItem, SelectSize};

const NO_ACCENT: &str = "default";

fn picked() -> Signal<ThemeConfig> {
    global::<ThemeConfig>()
}

pub fn apply_picked() {
    picked().get_untracked().apply();
}

fn pick(change: impl Fn(&mut ThemeConfig)) {
    let mut next = picked().get_untracked();
    change(&mut next);
    picked().set(next);
    next.apply();
}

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
    let styles = Style::ALL
        .iter()
        .map(|s| SelectItem::new(s.name(), s.title()))
        .collect();
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(picker("Style", styles, Style::current().name(), |name| {
            Style::from_name(name).unwrap_or_default().apply()
        }))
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
