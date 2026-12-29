use nsh_core::prelude::*;
use nsh_shadcn as ui;
use ui::IconName as I;

use super::{cls, div, span};

const USER_NAME: &str = "shadcn";
const USER_EMAIL: &str = "m@example.com";

pub fn trigger_width(sidebar: &Option<ui::UseSidebar>) -> Option<SharedString> {
    cls(if sidebar.as_ref().is_none_or(|s| s.open()) {
        "w-[237px]"
    } else {
        "w-[222px]"
    })
}

pub fn open_look(open: bool) -> Option<SharedString> {
    cls(if open {
        "bg-sidebar-accent text-sidebar-accent-foreground"
    } else {
        ""
    })
}

fn user_row(row: &'static str) -> View {
    div(row)
        .child(
            ui::avatar("CN")
                .alt(Some(USER_NAME.into()))
                .app_class(cls("h-8 w-8 rounded-lg"))
                .fallback_class(cls("rounded-lg")),
        )
        .child(
            div("grid flex-1 text-left text-sm leading-tight")
                .child(span(USER_NAME, "truncate font-medium"))
                .child(span(USER_EMAIL, "truncate text-xs")),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavUserProps {
    #[prop(default)]
    pub align: Prop<Align>,
}

#[component]
pub fn NavUser(props: NavUserProps) -> impl IntoElement {
    let sidebar = ui::use_sidebar();
    let open = signal(false);
    let trigger = ui::sidebar_menu_button("")
        .label(None)
        .size(ui::SidebarMenuButtonSize::Lg)
        .in_trigger(true)
        .app_class(move || open_look(open.get()))
        .child(
            ui::avatar("CN")
                .alt(Some(USER_NAME.into()))
                .app_class(cls("h-8 w-8 rounded-lg"))
                .fallback_class(cls("rounded-lg")),
        )
        .child(
            div("grid flex-1 text-left text-sm leading-tight")
                .child(span(USER_NAME, "truncate font-medium"))
                .child(span(USER_EMAIL, "truncate text-xs")),
        )
        .child(ui::icon(I::ChevronsUpDown).app_class(cls("ml-auto size-4")));
    ui::sidebar_menu().child(
        ui::sidebar_menu_item().child(
            ui::dropdown_menu()
                .side(Placement::Right)
                .align(props.align)
                .side_offset(Points(4.0))
                .content_class(move || trigger_width(&sidebar))
                .on_open_change(move |now: &bool| open.set(*now))
                .trigger(trigger)
                .child(
                    ui::dropdown_menu_label("")
                        .app_class(cls("p-0 font-normal"))
                        .child(user_row("flex items-center gap-2 px-1 py-1.5 text-left text-sm")),
                )
                .child(ui::dropdown_menu_separator())
                .child(ui::dropdown_menu_item("Upgrade to Pro").icon(Some(I::Sparkles)))
                .child(ui::dropdown_menu_separator())
                .child(ui::dropdown_menu_item("Account").icon(Some(I::BadgeCheck)))
                .child(ui::dropdown_menu_item("Billing").icon(Some(I::CreditCard)))
                .child(ui::dropdown_menu_item("Notifications").icon(Some(I::Bell)))
                .child(ui::dropdown_menu_separator())
                .child(ui::dropdown_menu_item("Log out").icon(Some(I::LogOut))),
        ),
    )
}
