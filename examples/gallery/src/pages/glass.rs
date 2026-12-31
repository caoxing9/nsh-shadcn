use nsh_core::prelude::*;
use nsh_shadcn::style::MenuColor;
use nsh_shadcn::{self as ui, IconName, SelectItem};

use super::Page;

pub fn pages() -> Vec<Page> {
    vec![Page {
        id: "glass",
        title: "Glass",
        body: glass,
    }]
}

#[derive(Clone, Copy, PartialEq)]
enum Fill {
    Solid,
    Frosted,
    Liquid,
}

impl Fill {
    fn from_name(name: &str) -> Self {
        match name {
            "frosted" => Fill::Frosted,
            "liquid" => Fill::Liquid,
            _ => Fill::Solid,
        }
    }

    fn menu_color(self) -> MenuColor {
        match self {
            Fill::Solid => MenuColor::Default,
            _ => MenuColor::Translucent,
        }
    }

    fn popup(self) -> &'static str {
        match self {
            Fill::Liquid => "bg-popover/40 glass rounded-2xl border-transparent",
            _ => "",
        }
    }

    fn panel(self) -> &'static str {
        match self {
            Fill::Solid => "",
            Fill::Frosted => "bg-popover/70 backdrop-blur-2xl",
            Fill::Liquid => "bg-popover/40 backdrop-blur-2xl glass rounded-2xl border-transparent",
        }
    }
}

fn cls(classes: &'static str) -> Option<SharedString> {
    Some(classes.into())
}

fn popup(fill: Signal<Fill>, own: &'static str) -> impl Fn() -> Option<SharedString> + Clone + 'static {
    move || Some(format!("{own} {}", fill.get().popup()).into())
}

fn panel(fill: Signal<Fill>, own: &'static str) -> impl Fn() -> Option<SharedString> + Clone + 'static {
    move || Some(format!("{own} {}", fill.get().panel()).into())
}

fn fill_tabs(fill: Signal<Fill>) -> impl IntoElement {
    ui::tabs("solid")
        .on_value_change(move |name: &SharedString| {
            let next = Fill::from_name(name);
            fill.set(next);
            next.menu_color().apply();
        })
        .child(
            ui::tabs_list()
                .child(ui::tabs_trigger("solid", "Solid"))
                .child(ui::tabs_trigger("frosted", "Frosted"))
                .child(ui::tabs_trigger("liquid", "Liquid Glass")),
        )
}

fn wallpaper() -> View {
    let shape = |classes: &'static str| view().app_class(cls(classes));
    view()
        .app_class(cls(
            "absolute inset-0 overflow-hidden rounded-xl bg-linear-to-br from-indigo-950 via-violet-700 to-orange-300",
        ))
        .child(shape(
            "absolute -left-24 top-28 size-96 rounded-full bg-linear-to-br from-cyan-300 to-blue-600",
        ))
        .child(shape(
            "absolute left-72 -top-24 size-72 rounded-full bg-linear-to-br from-pink-300 to-rose-600",
        ))
        .child(shape(
            "absolute -right-12 top-36 size-96 rounded-full bg-linear-to-br from-amber-200 to-orange-500",
        ))
        .child(
            text("Native glass")
                .app_class(cls("absolute left-8 top-40 text-7xl leading-normal font-bold text-white")),
        )
}

fn menu(fill: Signal<Fill>) -> impl IntoElement {
    ui::dropdown_menu()
        .align_start()
        .content_class(cls("w-56"))
        .popup_class(popup(fill, ""))
        .trigger(ui::dropdown_menu_trigger("Menu").outline())
        .child(ui::dropdown_menu_label("My Account"))
        .child(
            ui::dropdown_menu_item("Profile")
                .icon(Some(IconName::User))
                .child(ui::dropdown_menu_shortcut("⇧⌘P")),
        )
        .child(ui::dropdown_menu_item("Settings").icon(Some(IconName::Settings)))
        .child(ui::dropdown_menu_separator())
        .child(ui::dropdown_menu_checkbox_item("Toolbar").checked(true))
        .child(
            ui::dropdown_menu_sub("Invite users")
                .child(ui::dropdown_menu_item("Email"))
                .child(ui::dropdown_menu_item("Message")),
        )
        .child(ui::dropdown_menu_separator())
        .child(ui::dropdown_menu_item("Delete").icon(Some(IconName::Trash2)).destructive())
}

fn select(fill: Signal<Fill>) -> impl IntoElement {
    ui::select(vec![
        SelectItem::new("apple", "Apple"),
        SelectItem::new("banana", "Banana"),
        SelectItem::new("blueberry", "Blueberry"),
        SelectItem::new("grapes", "Grapes"),
    ])
    .placeholder("Select a fruit")
    .content_class(popup(fill, ""))
    .app_class(cls("w-44 rounded-md bg-background"))
}

fn popover(fill: Signal<Fill>) -> impl IntoElement {
    ui::popover()
        .trigger(ui::button("Popover").outline())
        .child(
            ui::popover_content().app_class(panel(fill, "")).child(
                ui::popover_header()
                    .child(ui::popover_title("Dimensions"))
                    .child(ui::popover_description("Set the dimensions for the layer.")),
            ),
        )
}

fn dialog(fill: Signal<Fill>) -> impl IntoElement {
    ui::dialog()
        .trigger(ui::button("Dialog").outline())
        .child(
            ui::dialog_content()
                .app_class(panel(fill, "sm:max-w-[425px]"))
                .child(
                    ui::dialog_header()
                        .child(ui::dialog_title("Edit profile"))
                        .child(ui::dialog_description("Make changes to your profile here.")),
                )
                .child(
                    ui::dialog_footer()
                        .child(ui::dialog_close(ui::button("Cancel").outline()))
                        .child(ui::button("Save changes")),
                ),
        )
}

fn card(fill: Signal<Fill>) -> impl IntoElement {
    ui::card()
        .app_class(panel(fill, "w-80"))
        .child(
            ui::card_header()
                .child(ui::card_title("Now playing"))
                .child(ui::card_description("Weightless, Marconi Union")),
        )
        .child(ui::card_content().child(ui::progress(64.0)))
}

fn glass() -> View {
    let fill = signal(Fill::Solid);
    cleanup(|| MenuColor::Default.apply());
    view()
        .gap_4()
        .child(fill_tabs(fill))
        .child(
            view()
                .app_class(cls("relative h-[430px] p-6 justify-between"))
                .child(wallpaper())
                .child(
                    view()
                        .app_class(cls("flex flex-row items-center gap-2"))
                        .child(menu(fill))
                        .child(select(fill))
                        .child(popover(fill))
                        .child(dialog(fill)),
                )
                .child(view().app_class(cls("flex flex-row justify-end")).child(card(fill))),
        )
}
