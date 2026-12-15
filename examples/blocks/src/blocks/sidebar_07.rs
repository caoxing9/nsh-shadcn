//! sidebar-07, "A sidebar that collapses to icons": shadcn's
//! `blocks/sidebar-07/page.tsx` and its `components/` (`AppSidebar`,
//! `TeamSwitcher`, `NavMain`, `NavProjects`, `NavUser`), with Sidebar,
//! Collapsible, Dropdown Menu, Avatar, Breadcrumb and Separator.
//!
//! The classes are the block's, except:
//!
//! - `<…Trigger asChild><SidebarMenuButton>` is a `SidebarMenuButton`
//!   with `in_trigger` in the trigger (the trigger takes the presses);
//!   its `data-[state=open]:bg-sidebar-accent
//!   data-[state=open]:text-sidebar-accent-foreground` apply while its
//!   menu is open, from the menu's `onOpenChange`, and so does the
//!   chevron's `group-data-[state=open]/collapsible:rotate-90` while its
//!   collapsible is.
//! - `<DropdownMenuTrigger asChild><SidebarMenuAction>` is the action
//!   around the menu, whose trigger is the icon; the action's
//!   `data-[state=open]:opacity-100` applies while the menu is open.
//! - `group-data-[collapsible=icon]:hidden` (NavProjects) and
//!   `group-has-data-[collapsible=icon]/sidebar-wrapper:h-12` (the header)
//!   read `use_sidebar()`.
//! - The menus' `w-(--radix-dropdown-menu-trigger-width) min-w-56` and
//!   `w-48` are the widths they come to, on the view around the items
//!   inside the popup's 1-point border: 237 points while the sidebar is
//!   open (the trigger's 239 less the border), 222 (`min-w-56` less the
//!   border) while collapsed, 190 (`w-48`). `rounded-lg` on the menus is
//!   left out: the popup's radius is the menu's own (`rounded-md`).
//! - `transition-[width,height]` is `transition` (NSH does not animate
//!   layout); `min-h-[100vh] … md:min-h-min` (a phone's full screen, the
//!   content's height from `md` up) are left out: NSH has no viewport
//!   units nor `min-h-min`, and at this width the box's height is its
//!   `flex-1`'s, as in the browser; `data-[orientation=vertical]:h-4` is
//!   `h-4` (the separator is vertical).
//! - The avatar shows its fallback ("CN"): the block's
//!   `/avatars/shadcn.jpg` is not part of it. Its `border` is
//!   `border-border` (NSH has no global border color), and
//!   `SidebarMenuButton`'s `tooltip` (shown while collapsed) is left out
//!   (nsh-shadcn's sidebar has none).

use nsh_core::prelude::*;
use nsh_shadcn as ui;
use ui::IconName as I;

use super::{cls, div, span};

struct Team {
    name: &'static str,
    logo: I,
    plan: &'static str,
}

const TEAMS: [Team; 3] = [
    Team { name: "Acme Inc", logo: I::GalleryVerticalEnd, plan: "Enterprise" },
    Team { name: "Acme Corp.", logo: I::AudioWaveform, plan: "Startup" },
    Team { name: "Evil Corp.", logo: I::Command, plan: "Free" },
];

struct NavItem {
    title: &'static str,
    icon: I,
    is_active: bool,
    items: &'static [&'static str],
}

const NAV_MAIN: [NavItem; 4] = [
    NavItem {
        title: "Playground",
        icon: I::SquareTerminal,
        is_active: true,
        items: &["History", "Starred", "Settings"],
    },
    NavItem { title: "Models", icon: I::Bot, is_active: false, items: &["Genesis", "Explorer", "Quantum"] },
    NavItem {
        title: "Documentation",
        icon: I::BookOpen,
        is_active: false,
        items: &["Introduction", "Get Started", "Tutorials", "Changelog"],
    },
    NavItem {
        title: "Settings",
        icon: I::Settings2,
        is_active: false,
        items: &["General", "Team", "Billing", "Limits"],
    },
];

const PROJECTS: [(&str, I); 3] = [
    ("Design Engineering", I::Frame),
    ("Sales & Marketing", I::ChartPie),
    ("Travel", I::Map),
];

const USER_NAME: &str = "shadcn";
const USER_EMAIL: &str = "m@example.com";

/// The page: the sidebar beside the inset with its header and content.
pub fn page() -> View {
    view().flex_1().child(
        ui::sidebar_provider()
            .child(app_sidebar())
            .child(
                ui::sidebar_inset().child(site_header()).child(
                    div("flex flex-1 flex-col gap-4 p-4 pt-0")
                        .child(
                            div("grid auto-rows-min gap-4 md:grid-cols-3")
                                .child(div("aspect-video rounded-xl bg-muted/50"))
                                .child(div("aspect-video rounded-xl bg-muted/50"))
                                .child(div("aspect-video rounded-xl bg-muted/50")),
                        )
                        .child(div("flex-1 rounded-xl bg-muted/50")),
                ),
            ),
    )
}

/// The page's `<header>`, lower while the sidebar is collapsed to icons.
#[component]
fn SiteHeader() -> impl IntoElement {
    let sidebar = ui::use_sidebar();
    view()
        .app_class(move || {
            let icons = sidebar
                .as_ref()
                .is_some_and(|s| s.collapsible() == Some(ui::SidebarCollapsible::Icon));
            cls(if icons {
                "flex h-16 shrink-0 items-center gap-2 transition ease-linear h-12"
            } else {
                "flex h-16 shrink-0 items-center gap-2 transition ease-linear"
            })
        })
        .child(
            div("flex items-center gap-2 px-4")
                .child(ui::sidebar_trigger().app_class(cls("-ml-1 size-7")))
                .child(ui::separator().vertical().app_class(cls("mr-2 h-4")))
                .child(
                    ui::breadcrumb().child(
                        ui::breadcrumb_list()
                            .child(
                                ui::breadcrumb_item()
                                    .app_class(cls("hidden md:block"))
                                    .child(ui::breadcrumb_link("Build Your Application").href("#")),
                            )
                            .child(ui::breadcrumb_separator().app_class(cls("hidden md:block")))
                            .child(ui::breadcrumb_item().child(ui::breadcrumb_page("Data Fetching"))),
                    ),
                ),
        )
}

/// shadcn's `AppSidebar`.
fn app_sidebar() -> ui::SidebarElement {
    ui::sidebar()
        .collapsible(ui::SidebarCollapsible::Icon)
        .child(ui::sidebar_header().child(team_switcher()))
        .child(ui::sidebar_content().child(nav_main()).child(nav_projects()))
        .child(ui::sidebar_footer().child(nav_user()))
        .child(ui::sidebar_rail())
}

/// A menu's `w-(--radix-dropdown-menu-trigger-width) min-w-56`, inside its
/// border: the trigger's width while the sidebar is open, `min-w-56`'s
/// while it is collapsed to icons.
fn trigger_width(sidebar: &Option<ui::UseSidebar>) -> Option<SharedString> {
    cls(if sidebar.as_ref().is_none_or(|s| s.open()) {
        "w-[237px]"
    } else {
        "w-[222px]"
    })
}

/// `data-[state=open]:bg-sidebar-accent data-[state=open]:text-sidebar-accent-foreground`.
fn open_look(open: bool) -> Option<SharedString> {
    cls(if open {
        "bg-sidebar-accent text-sidebar-accent-foreground"
    } else {
        ""
    })
}

/// shadcn's `TeamSwitcher`: the active team, and a menu to switch it.
#[component]
fn TeamSwitcher() -> impl IntoElement {
    let sidebar = ui::use_sidebar();
    let active = signal(0usize);
    let open = signal(false);
    let mut menu = ui::dropdown_menu()
        .side(Placement::Right)
        .align(Align::Start)
        .side_offset(Points(4.0))
        .content_class(move || trigger_width(&sidebar))
        .on_open_change(move |now: &bool| open.set(*now))
        .trigger(
            ui::sidebar_menu_button("")
                .label(None)
                .size(ui::SidebarMenuButtonSize::Lg)
                .in_trigger(true)
                .app_class(move || open_look(open.get()))
                .child(
                    div(
                        "flex aspect-square size-8 items-center justify-center rounded-lg \
                         bg-sidebar-primary text-sidebar-primary-foreground",
                    )
                    .child(dynamic(move || {
                        ui::icon(TEAMS[active.get()].logo).app_class(cls("size-4")).into_element()
                    })),
                )
                .child(
                    div("grid flex-1 text-left text-sm leading-tight")
                        .child(span(move || SharedString::from(TEAMS[active.get()].name), "truncate font-medium"))
                        .child(span(move || SharedString::from(TEAMS[active.get()].plan), "truncate text-xs")),
                )
                .child(ui::icon(I::ChevronsUpDown).app_class(cls("ml-auto"))),
        )
        .child(ui::dropdown_menu_label("Teams").app_class(cls("text-xs text-muted-foreground")));
    for (index, team) in TEAMS.iter().enumerate() {
        menu = menu.child(
            ui::dropdown_menu_item(team.name)
                .label(None)
                .app_class(cls("gap-2 p-2"))
                .on_select(move || active.set(index))
                .child(
                    div("flex size-6 items-center justify-center rounded-md border border-border")
                        .child(ui::icon(team.logo).app_class(cls("size-3.5 shrink-0 text-muted-foreground"))),
                )
                .child(text(team.name))
                .child(ui::dropdown_menu_shortcut(format!("\u{2318}{}", index + 1))),
        );
    }
    let menu = menu.child(ui::dropdown_menu_separator()).child(
        ui::dropdown_menu_item("Add team")
            .label(None)
            .app_class(cls("gap-2 p-2"))
            .child(
                div("flex size-6 items-center justify-center rounded-md border border-border bg-transparent")
                    .child(ui::icon(I::Plus).app_class(cls("size-4 text-muted-foreground"))),
            )
            .child(div("font-medium text-muted-foreground").child(text("Add team"))),
    );
    ui::sidebar_menu().child(ui::sidebar_menu_item().child(menu))
}

/// shadcn's `NavMain`: the platform's sections, each opening its pages.
fn nav_main() -> ui::SidebarGroupElement {
    let mut menu = ui::sidebar_menu();
    for item in &NAV_MAIN {
        let open = signal(item.is_active);
        let mut sub = ui::sidebar_menu_sub();
        for page in item.items {
            sub = sub.child(ui::sidebar_menu_sub_item().child(ui::sidebar_menu_sub_button(*page)));
        }
        menu = menu.child(
            ui::sidebar_menu_item().child(
                ui::collapsible()
                    .open(move || Some(open.get()))
                    .on_open_change(move |now: &bool| open.set(*now))
                    .child(
                        ui::collapsible_trigger().child(
                            ui::sidebar_menu_button(item.title)
                                .icon(Some(item.icon))
                                .in_trigger(true)
                                .child(ui::icon(I::ChevronRight).app_class(move || {
                                    cls(if open.get() {
                                        "ml-auto transition-transform duration-200 rotate-90"
                                    } else {
                                        "ml-auto transition-transform duration-200"
                                    })
                                })),
                        ),
                    )
                    .child(ui::collapsible_content().child(sub)),
            ),
        );
    }
    ui::sidebar_group().child(ui::sidebar_group_label("Platform")).child(menu)
}

/// shadcn's `NavProjects`: the projects, each with a menu of actions;
/// hidden while the sidebar is collapsed to icons.
#[component]
fn NavProjects() -> impl IntoElement {
    let sidebar = ui::use_sidebar();
    let mut menu = ui::sidebar_menu();
    for (name, icon) in PROJECTS {
        let open = signal(false);
        menu = menu.child(
            ui::sidebar_menu_item()
                .child(ui::sidebar_menu_button(name).icon(Some(icon)))
                .child(
                    ui::sidebar_menu_action()
                        .show_on_hover(true)
                        .accessibility_label(Some("More".into()))
                        .app_class(move || cls(if open.get() { "opacity-100" } else { "" }))
                        .child(
                            ui::dropdown_menu()
                                .side(Placement::Right)
                                .align(Align::Start)
                                .content_class(cls("w-[190px]"))
                                .on_open_change(move |now: &bool| open.set(*now))
                                .trigger(ui::icon(I::Ellipsis).app_class(cls("size-4 shrink-0")))
                                .child(ui::dropdown_menu_item("View Project").icon(Some(I::Folder)))
                                .child(ui::dropdown_menu_item("Share Project").icon(Some(I::Forward)))
                                .child(ui::dropdown_menu_separator())
                                .child(ui::dropdown_menu_item("Delete Project").icon(Some(I::Trash2))),
                        ),
                ),
        );
    }
    let menu = menu.child(
        ui::sidebar_menu_item().child(
            ui::sidebar_menu_button("More")
                .icon(Some(I::Ellipsis))
                .app_class(cls("text-sidebar-foreground/70")),
        ),
    );
    ui::sidebar_group()
        .app_class(move || {
            let icons = sidebar
                .as_ref()
                .is_some_and(|s| s.collapsible() == Some(ui::SidebarCollapsible::Icon));
            cls(if icons { "hidden" } else { "" })
        })
        .child(ui::sidebar_group_label("Projects"))
        .child(menu)
}

/// The user's avatar and name, in the footer's button and its menu's label.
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

/// shadcn's `NavUser`: the user, and a menu of their account.
#[component]
fn NavUser() -> impl IntoElement {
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
                .align(Align::End)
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
