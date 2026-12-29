use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName, SelectItem};

use super::{Page, row};

pub fn pages() -> Vec<Page> {
    vec![Page {
        id: "styles",
        title: "Styles",
        body: styles,
    }]
}

fn cls(classes: &'static str) -> Option<SharedString> {
    Some(classes.into())
}

fn field(label: &'static str, control: impl IntoElement) -> View {
    view()
        .app_class(cls("grid gap-2"))
        .child(ui::label(label))
        .child(control)
}

fn choice(control: impl IntoElement, label: &'static str) -> View {
    view()
        .app_class(cls("flex items-center gap-2"))
        .child(control)
        .child(ui::label(label))
}

fn project() -> impl IntoElement {
    let frameworks = vec![
        SelectItem::new("next", "Next.js"),
        SelectItem::new("astro", "Astro"),
        SelectItem::new("nsh", "Native Shell"),
    ];
    ui::card()
        .app_class(cls("w-[304px]"))
        .child(
            ui::card_header()
                .child(ui::card_title("Create project"))
                .child(ui::card_description("Deploy your new project."))
                .action(ui::card_action().child(ui::badge("New").secondary())),
        )
        .child(
            ui::card_content().child(
                view()
                    .app_class(cls("grid gap-4"))
                    .child(field("Name", ui::input().placeholder("Name of your project")))
                    .child(field("Notes", ui::textarea().placeholder("What is it for?")))
                    .child(field(
                        "Framework",
                        ui::select(frameworks)
                            .placeholder("Select")
                            .app_class(cls("w-full")),
                    )),
            ),
        )
        .child(
            ui::card_footer()
                .app_class(cls("justify-between"))
                .child(ui::button("Cancel").outline())
                .child(ui::button("Deploy")),
        )
}

fn buttons() -> View {
    row()
        .child(ui::button("Default"))
        .child(ui::button("Secondary").secondary())
        .child(ui::button("Outline").outline())
        .child(ui::button("Ghost").ghost())
        .child(ui::button("Delete").destructive())
        .child(ui::button("Extra small").xs())
        .child(ui::button("Small").sm())
        .child(ui::button("Large").lg())
        .child(ui::button("Send").icon(Some(IconName::Send)))
        .child(ui::icon_button(IconName::Plus, "Add").outline())
}

fn badges() -> View {
    row()
        .child(ui::badge("Badge"))
        .child(ui::badge("Secondary").secondary())
        .child(ui::badge("Outline").outline())
        .child(ui::badge("Destructive").destructive())
        .child(ui::badge("Verified").icon(Some(IconName::Check)))
}

fn choices() -> View {
    view()
        .flex_row()
        .items_center()
        .gap_4()
        .child(choice(ui::checkbox().default_checked(true).accessibility_label(cls("Terms")), "Terms"))
        .child(choice(ui::switch().default_checked(true).accessibility_label(cls("Wi-Fi")), "Wi-Fi"))
        .child(choice(ui::switch().accessibility_label(cls("VPN")), "VPN"))
        .child(
            ui::radio_group()
                .default_value(cls("monthly"))
                .app_class(cls("flex w-fit flex-row gap-4"))
                .child(choice(ui::radio_group_item("monthly").accessibility_label(cls("Monthly")), "Monthly"))
                .child(choice(ui::radio_group_item("yearly").accessibility_label(cls("Yearly")), "Yearly")),
        )
}

fn tabs() -> impl IntoElement {
    ui::tabs("account")
        .child(
            ui::tabs_list()
                .child(ui::tabs_trigger("account", "Account"))
                .child(ui::tabs_trigger("password", "Password"))
                .child(ui::tabs_trigger("team", "Team")),
        )
        .child(ui::tabs_content("account").child(text("Make changes to your account here.")))
        .child(ui::tabs_content("password").child(text("Change your password here.")))
        .child(ui::tabs_content("team").child(text("Invite your team here.")))
}

fn alert() -> impl IntoElement {
    ui::alert()
        .icon(Some(IconName::CircleCheck))
        .child(ui::alert_title("Your changes have been saved"))
        .child(ui::alert_description("This is an alert with an icon."))
}

fn dialog() -> impl IntoElement {
    ui::dialog()
        .trigger(ui::button("Dialog").outline())
        .child(
            ui::dialog_content()
                .child(
                    ui::dialog_header()
                        .child(ui::dialog_title("Edit profile"))
                        .child(ui::dialog_description("Make changes to your profile here.")),
                )
                .child(field("Username", ui::input().accessibility_label(cls("Username")).default_value(cls("@shadcn"))))
                .child(
                    ui::dialog_footer()
                        .child(ui::dialog_close(ui::button("Cancel").outline()))
                        .child(ui::button("Save changes")),
                ),
        )
}

fn menu() -> impl IntoElement {
    let toolbar = signal(true);
    ui::dropdown_menu()
        .side(Placement::Top)
        .align_start()
        .content_class(cls("w-52"))
        .trigger(ui::dropdown_menu_trigger("Menu").outline())
        .child(ui::dropdown_menu_label("My Account"))
        .child(
            ui::dropdown_menu_item("Profile")
                .icon(Some(IconName::User))
                .child(ui::dropdown_menu_shortcut("⇧⌘P")),
        )
        .child(ui::dropdown_menu_item("Settings").icon(Some(IconName::Settings)))
        .child(ui::dropdown_menu_separator())
        .child(
            ui::dropdown_menu_checkbox_item("Toolbar")
                .checked(move || toolbar.get())
                .on_checked_change(move |on: &bool| toolbar.set(*on)),
        )
        .child(ui::dropdown_menu_radio_item("Bottom").checked(true))
        .child(ui::dropdown_menu_sub("Invite users").child(ui::dropdown_menu_item("Email")))
        .child(ui::dropdown_menu_separator())
        .child(ui::dropdown_menu_item("Delete").icon(Some(IconName::Trash2)).destructive())
}

fn popover() -> impl IntoElement {
    ui::popover()
        .side(Placement::Top)
        .trigger(ui::button("Popover").outline())
        .child(
            ui::popover_content().child(
                ui::popover_header()
                    .child(ui::popover_title("Dimensions"))
                    .child(ui::popover_description("Set the dimensions for the layer.")),
            ),
        )
}

fn tooltip() -> impl IntoElement {
    ui::tooltip()
        .trigger(ui::button("Tooltip").outline())
        .child(ui::tooltip_content("Add to library"))
}

fn styles() -> View {
    view()
        .flex_row()
        .items_start()
        .gap_8()
        .child(project())
        .child(
            view()
                .flex_1()
                .gap_4()
                .child(buttons())
                .child(badges())
                .child(choices())
                .child(tabs())
                .child(alert())
                .child(row().child(dialog()).child(menu()).child(popover()).child(tooltip())),
        )
}
