use nsh_base::CalendarMonth;
use nsh_core::prelude::*;
use nsh_shadcn as ui;
use ui::IconName as I;

const CALENDARS: [(&str, &[&str]); 3] = [
    ("My Calendars", &["Personal", "Work", "Family"]),
    ("Favorites", &["Holidays", "Birthdays"]),
    ("Other", &["Travel", "Reminders", "Deadlines"]),
];

pub fn page() -> View {
    view().flex_1().child(
        ui::sidebar_provider()
            .app_class(cls("h-svh"))
            .child(app_sidebar())
            .child(
                ui::sidebar_inset()
                    .child(header_with_trigger(breadcrumb(&[], "October 2024")))
                    .child(scroll().app_class(cls("min-h-0 flex-1")).child(month_tiles())),
            ),
    )
}

fn month_tiles() -> View {
    div("flex flex-1 flex-col gap-4 p-4").child(
        div("grid auto-rows-min gap-4 md:grid-cols-5")
            .children((0..20).map(|_| div("aspect-square rounded-xl bg-muted/50"))),
    )
}

fn app_sidebar() -> ui::SidebarElement {
    let mut content = ui::sidebar_content().child(date_picker()).child(divider());
    for (index, (name, items)) in CALENDARS.iter().enumerate() {
        content = content.child(calendar_group(name, items, index == 0)).child(divider());
    }
    ui::sidebar()
        .child(
            ui::sidebar_header()
                .app_class(cls("h-16 border-b border-sidebar-border"))
                .child(nav_user()),
        )
        .child(content)
        .child(ui::sidebar_footer().child(
            ui::sidebar_menu().child(
                ui::sidebar_menu_item()
                    .child(ui::sidebar_menu_button("New Calendar").icon(Some(I::Plus))),
            ),
        ))
        .child(ui::sidebar_rail())
}

fn divider() -> ui::SidebarSeparatorElement {
    ui::sidebar_separator().app_class(cls("mx-0 w-full"))
}

fn date_picker() -> ui::SidebarGroupElement {
    let october = ui::NaiveDate::from_ymd_opt(2024, 10, 1).map(CalendarMonth);
    ui::sidebar_group().app_class(cls("px-0")).child(
        ui::sidebar_group_content().child(ui::calendar().default_month(october).app_class(cls("w-full"))),
    )
}

fn calendar_group(name: &'static str, items: &[&'static str], open: bool) -> ui::SidebarGroupElement {
    let open = signal(open);
    let chevron = ui::icon(I::ChevronRight).app_class(move || {
        cls(if open.get() {
            "ml-auto size-4 transition-transform rotate-90"
        } else {
            "ml-auto size-4 transition-transform"
        })
    });
    ui::sidebar_group().app_class(cls("py-0")).child(
        ui::collapsible()
            .open(move || Some(open.get()))
            .on_open_change(move |now: &bool| open.set(*now))
            .child(
                ui::collapsible_trigger().child(
                    ui::sidebar_group_label(name)
                        .app_class(cls(
                            "w-full text-sm text-sidebar-foreground hover:bg-sidebar-accent \
                             hover:text-sidebar-accent-foreground",
                        ))
                        .child(chevron),
                ),
            )
            .child(ui::collapsible_content().child(ui::sidebar_group_content().child(
                ui::sidebar_menu().children(items.iter().enumerate().map(|(index, item)| {
                    ui::sidebar_menu_item().child(calendar_toggle(item, index < 2))
                })),
            ))),
    )
}

fn calendar_toggle(name: &'static str, shown: bool) -> ui::SidebarMenuButtonElement {
    let shown = signal(shown);
    let mark = view()
        .app_class(move || {
            cls(if shown.get() {
                "flex aspect-square size-4 shrink-0 items-center justify-center rounded-sm border \
                 border-sidebar-primary bg-sidebar-primary text-sidebar-primary-foreground"
            } else {
                "flex aspect-square size-4 shrink-0 items-center justify-center rounded-sm border \
                 border-sidebar-border text-sidebar-primary-foreground"
            })
        })
        .child(when(
            move || shown.get(),
            || ui::icon(I::Check).app_class(cls("size-3")),
        ));
    ui::sidebar_menu_button("")
        .label(None)
        .on_press(move || shown.update(|shown| *shown = !*shown))
        .child(mark)
        .child(span(name, "truncate"))
}

fn breadcrumb(ancestors: &[&'static str], page: &'static str) -> ui::BreadcrumbElement {
    let mut list = ui::breadcrumb_list();
    for ancestor in ancestors {
        list = list
            .child(
                ui::breadcrumb_item()
                    .app_class(cls("hidden md:flex"))
                    .child(ui::breadcrumb_link(*ancestor).href("#")),
            )
            .child(ui::breadcrumb_separator().app_class(cls("hidden md:flex")));
    }
    ui::breadcrumb().child(list.child(ui::breadcrumb_item().child(ui::breadcrumb_page(page))))
}

fn header() -> View {
    div("flex h-16 shrink-0 items-center gap-2 border-b border-border px-4")
}

fn header_with_trigger(breadcrumb: ui::BreadcrumbElement) -> View {
    header()
        .child(ui::sidebar_trigger().app_class(cls("-ml-1")))
        .child(ui::separator().vertical().app_class(cls("mr-2 h-4")))
        .child(breadcrumb)
}

const USER_NAME: &str = "shadcn";

const USER_EMAIL: &str = "m@example.com";

fn trigger_width(sidebar: &Option<ui::UseSidebar>) -> Option<SharedString> {
    cls(if sidebar.as_ref().is_none_or(|s| s.open()) {
        "w-[237px]"
    } else {
        "w-[222px]"
    })
}

fn open_look(open: bool) -> Option<SharedString> {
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
fn NavUser(props: NavUserProps) -> impl IntoElement {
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

fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}

fn span(content: impl IntoReactive<SharedString>, class: &'static str) -> Text {
    text(content).app_class(cls(class))
}
