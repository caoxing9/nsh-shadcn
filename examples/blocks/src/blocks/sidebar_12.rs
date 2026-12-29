use nsh_base::CalendarMonth;
use nsh_core::prelude::*;
use nsh_shadcn as ui;
use ui::IconName as I;

use super::nav_user::nav_user;
use super::{cls, div, shell, span};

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
                    .child(shell::header_with_trigger(shell::breadcrumb(&[], "October 2024")))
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
