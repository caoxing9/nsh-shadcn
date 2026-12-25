//! Settings: light and dark, and the theme's color.

use nsh_core::prelude::*;
use nsh_shadcn::theme::ThemeColor;
use nsh_shadcn::{self as ui, SelectItem, SelectValue};

use crate::settings::Settings;

pub fn page(settings: Signal<Settings>) -> View {
    let change = move |f: &dyn Fn(&mut Settings)| {
        settings.update(|s| f(s));
        settings.with_untracked(Settings::save);
    };
    let colors = std::iter::once(SelectItem::new("", "Neutral"))
        .chain(ThemeColor::ALL.map(|color| SelectItem::new(color.name(), color.title())))
        .collect();
    view().child(
        ui::card()
            .app_class("w-full max-w-lg")
            .child(
                ui::card_header()
                    .child(ui::card_title("Appearance"))
                    .child(ui::card_description("Every component follows at once.")),
            )
            .child(
                ui::card_content().child(
                    ui::field_group()
                        .child(
                            ui::field().child(ui::field_label("Mode")).child(
                                ui::select(vec![
                                    SelectItem::new("system", "System"),
                                    SelectItem::new("light", "Light"),
                                    SelectItem::new("dark", "Dark"),
                                ])
                                .app_class("w-full")
                                .accessibility_label(Some("Mode".into()))
                                .value(move || {
                                    SelectValue::Controlled(Some(settings.get().appearance))
                                })
                                .on_value_change(move |value: &Option<SharedString>| {
                                    if let Some(value) = value {
                                        change(&|s| s.appearance = value.clone());
                                    }
                                }),
                            ),
                        )
                        .child(
                            ui::field().child(ui::field_label("Color")).child(
                                ui::select(colors)
                                    .app_class("w-full")
                                    .accessibility_label(Some("Color".into()))
                                    .value(move || {
                                        let color = settings.get().color;
                                        SelectValue::Controlled(Some(color.map_or("", ThemeColor::name).into()))
                                    })
                                    .on_value_change(move |value: &Option<SharedString>| {
                                        let color = value.as_deref().and_then(ThemeColor::from_name);
                                        change(&|s| s.color = color);
                                    }),
                            ),
                        ),
                ),
            ),
    )
}
