use nsh_core::prelude::*;
use nsh_icon::Icon;
use nsh_icon_tabler::Tabler;
use nsh_shadcn as ui;

use super::super::{cls, div, span};

const NAV_MAIN: [(&str, Icon); 5] = [
    ("Dashboard", Tabler::Dashboard),
    ("Lifecycle", Tabler::ListDetails),
    ("Analytics", Tabler::ChartBar),
    ("Projects", Tabler::Folder),
    ("Team", Tabler::Users),
];

const DOCUMENTS: [(&str, Icon); 3] = [
    ("Data Library", Tabler::Database),
    ("Reports", Tabler::Report),
    ("Word Assistant", Tabler::FileWord),
];

const NAV_SECONDARY: [(&str, Icon); 3] = [
    ("Settings", Tabler::Settings),
    ("Get Help", Tabler::Help),
    ("Search", Tabler::Search),
];

const USER_NAME: &str = "shadcn";
const USER_EMAIL: &str = "m@example.com";

pub fn app_sidebar() -> ui::SidebarElement {
    ui::sidebar()
        .variant(ui::SidebarVariant::Inset)
        .collapsible(ui::SidebarCollapsible::Offcanvas)
        .child(ui::sidebar_header().child(brand()))
        .child(
            ui::sidebar_content()
                .child(nav_main())
                .child(nav_documents())
                .child(nav_secondary()),
        )
        .child(ui::sidebar_footer().child(nav_user()))
}

fn brand() -> ui::SidebarMenuElement {
    ui::sidebar_menu().child(
        ui::sidebar_menu_item().child(
            ui::sidebar_menu_button("")
                .label(None)
                .app_class(cls("p-1.5"))
                .child(ui::icon(Tabler::InnerShadowTop).app_class(cls("size-5")))
                .child(span("Acme Inc.", "text-base font-semibold")),
        ),
    )
}

fn nav_buttons(items: &[(&'static str, Icon)]) -> impl Iterator<Item = ui::SidebarMenuItemElement> {
    items
        .iter()
        .map(|&(title, icon)| ui::sidebar_menu_item().child(ui::sidebar_menu_button(title).icon(Some(icon))))
}

fn nav_main() -> ui::SidebarGroupElement {
    ui::sidebar_group().child(
        ui::sidebar_group_content()
            .app_class(cls("flex flex-col gap-2"))
            .child(
                ui::sidebar_menu().child(
                    ui::sidebar_menu_item()
                        .app_class(cls("flex flex-row items-center gap-2"))
                        .child(
                            ui::sidebar_menu_button("Quick Create")
                                .icon(Some(Tabler::CirclePlusFilled))
                                .tooltip(Some("Quick Create".into()))
                                .app_class(cls(
                                    "min-w-8 shrink bg-primary text-primary-foreground duration-200 ease-linear \
                                     hover:bg-primary/90 hover:text-primary-foreground active:bg-primary/90 \
                                     active:text-primary-foreground",
                                )),
                        )
                        .child(
                            ui::button("")
                                .label(None)
                                .accessibility_label(Some("Inbox".into()))
                                .outline()
                                .size_icon()
                                .icon(Some(Tabler::Mail))
                                .app_class(cls("size-8")),
                        ),
                ),
            )
            .child(ui::sidebar_menu().children(nav_buttons(&NAV_MAIN))),
    )
}

fn nav_documents() -> ui::SidebarGroupElement {
    ui::sidebar_group().child(ui::sidebar_group_label("Documents")).child(
        ui::sidebar_menu()
            .children(DOCUMENTS.map(|(name, icon)| {
                ui::sidebar_menu_item()
                    .child(ui::sidebar_menu_button(name).icon(Some(icon)))
                    .child(document_actions())
            }))
            .child(
                ui::sidebar_menu_item().child(
                    ui::sidebar_menu_button("More")
                        .icon(Some(Tabler::Dots))
                        .app_class(cls("text-sidebar-foreground/70")),
                ),
            ),
    )
}

fn document_actions() -> ui::SidebarMenuActionElement {
    let open = signal(false);
    ui::sidebar_menu_action()
        .show_on_hover(true)
        .accessibility_label(Some("More".into()))
        .app_class(move || {
            cls(if open.get() {
                "rounded-sm bg-accent opacity-100"
            } else {
                "rounded-sm"
            })
        })
        .child(
            ui::dropdown_menu()
                .side(Placement::Right)
                .align(Align::Start)
                .content_class(cls("w-24 rounded-lg"))
                .on_open_change(move |now: &bool| open.set(*now))
                .trigger(ui::icon(Tabler::Dots).app_class(cls("size-4 shrink-0")))
                .child(ui::dropdown_menu_item("Open").icon(Some(Tabler::Folder)))
                .child(ui::dropdown_menu_item("Share").icon(Some(Tabler::Share3)))
                .child(ui::dropdown_menu_separator())
                .child(ui::dropdown_menu_item("Delete").destructive().icon(Some(Tabler::Trash))),
        )
}

fn nav_secondary() -> ui::SidebarGroupElement {
    ui::sidebar_group()
        .app_class(cls("mt-auto"))
        .child(ui::sidebar_group_content().child(ui::sidebar_menu().children(nav_buttons(&NAV_SECONDARY))))
}

fn avatar(class: &'static str) -> ui::AvatarElement {
    ui::avatar("CN")
        .alt(Some(USER_NAME.into()))
        .app_class(cls(class))
        .fallback_class(cls("rounded-lg"))
}

fn name_and_email() -> View {
    div("grid flex-1 text-left text-sm leading-tight")
        .child(span(USER_NAME, "truncate font-medium"))
        .child(span(USER_EMAIL, "truncate text-xs text-muted-foreground"))
}

fn nav_user() -> ui::SidebarMenuElement {
    let open = signal(false);
    let trigger = ui::sidebar_menu_button("")
        .label(None)
        .size(ui::SidebarMenuButtonSize::Lg)
        .in_trigger(true)
        .app_class(move || {
            cls(if open.get() {
                "bg-sidebar-accent text-sidebar-accent-foreground"
            } else {
                ""
            })
        })
        .child(avatar("h-8 w-8 rounded-lg grayscale"))
        .child(name_and_email())
        .child(ui::icon(Tabler::DotsVertical).app_class(cls("ml-auto size-4")));
    ui::sidebar_menu().child(
        ui::sidebar_menu_item().child(
            ui::dropdown_menu()
                .side(Placement::Right)
                .align(Align::End)
                .side_offset(Points(4.0))
                .content_class(cls("w-[272px] min-w-56 rounded-lg"))
                .on_open_change(move |now: &bool| open.set(*now))
                .trigger(trigger)
                .child(
                    ui::dropdown_menu_label("").app_class(cls("p-0 font-normal")).child(
                        div("flex items-center gap-2 px-1 py-1.5 text-left text-sm")
                            .child(avatar("h-8 w-8 rounded-lg"))
                            .child(name_and_email()),
                    ),
                )
                .child(ui::dropdown_menu_separator())
                .child(ui::dropdown_menu_item("Account").icon(Some(Tabler::UserCircle)))
                .child(ui::dropdown_menu_item("Billing").icon(Some(Tabler::CreditCard)))
                .child(ui::dropdown_menu_item("Notifications").icon(Some(Tabler::Notification)))
                .child(ui::dropdown_menu_separator())
                .child(ui::dropdown_menu_item("Log out").icon(Some(Tabler::Logout))),
        ),
    )
}
