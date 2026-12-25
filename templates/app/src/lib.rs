//! The app: a sidebar beside the page it chooses.
//!
//! A page is a function in `src/pages/`. To add one, write it there, then
//! add a variant to [`Page`] and its line in each `match` below.

mod pages;
mod settings;

use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

use settings::Settings;

#[native_module("my-app/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// The pages of the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Home,
    Tasks,
    Settings,
}

impl Page {
    const ALL: [Page; 3] = [Page::Home, Page::Tasks, Page::Settings];

    fn title(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::Tasks => "Tasks",
            Page::Settings => "Settings",
        }
    }

    fn icon(self) -> IconName {
        match self {
            Page::Home => IconName::House,
            Page::Tasks => IconName::Inbox,
            Page::Settings => IconName::Settings,
        }
    }
}

/// The root component (`nsh.json` `"root"`).
#[component]
pub fn App() -> impl IntoElement {
    let settings = Settings::load();
    settings.apply();
    let settings = signal(settings);
    // State that outlives a page lives here, above the pages.
    let tasks = signal(pages::tasks::sample());
    let page = signal(Page::Home);
    provide_context(page);

    let content = move || {
        view()
            .app_class("flex-1 bg-background text-base text-foreground")
            // Clear of a phone's status bar and home indicator.
            .p_safe_area()
            .child(
                ui::sidebar_provider()
                    .child(navigation())
                    .child(
                        ui::sidebar_inset()
                            .child(header(page))
                            .child(scroll().app_class("flex-1").child(
                                view().app_class("w-full gap-6 p-6").child(dynamic(move || {
                                    match page.get() {
                                        Page::Home => pages::home::page(tasks, page).into_element(),
                                        Page::Tasks => pages::tasks::page(tasks).into_element(),
                                        Page::Settings => pages::settings::page(settings).into_element(),
                                    }
                                })),
                            )),
                    ),
            )
            .child(ui::toaster())
    };
    app_window()
        .id("main")
        .title("My App")
        .default_size(size(px(1024.0), px(720.0)))
        .content(content)
}

/// The sidebar: a button per page. It collapses to icons (`mod+b`); on a
/// phone it is a sheet, which goes once a page is chosen.
#[component]
fn Navigation() -> impl IntoElement {
    let page = use_context::<Signal<Page>>().expect("App provides the page");
    let sidebar = ui::use_sidebar().expect("in a sidebar_provider");
    let mut menu = ui::sidebar_menu();
    for item in Page::ALL {
        let sidebar = sidebar.clone();
        menu = menu.child(
            ui::sidebar_menu_item().child(
                ui::sidebar_menu_button(item.title())
                    .icon(Some(item.icon()))
                    .tooltip(Some(item.title().into()))
                    .is_active(move || page.get() == item)
                    .on_press(move || {
                        page.set(item);
                        sidebar.set_open_mobile(false);
                    }),
            ),
        );
    }
    ui::sidebar()
        .collapsible(ui::SidebarCollapsible::Icon)
        .child(
            ui::sidebar_content()
                .child(ui::sidebar_group().child(ui::sidebar_group_label("My App")).child(menu)),
        )
        .child(ui::sidebar_rail())
}

/// The bar over the page: the sidebar's button and the page's title.
fn header(page: Signal<Page>) -> View {
    view()
        .app_class("h-14 shrink-0 flex-row items-center gap-2 border-b border-border px-4")
        .child(ui::sidebar_trigger())
        .child(ui::separator().vertical().app_class("mr-2 h-4"))
        .child(text(move || page.get().title()).app_class("text-sm font-medium"))
}
