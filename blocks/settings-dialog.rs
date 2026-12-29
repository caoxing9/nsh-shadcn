use nsh_core::prelude::*;
use nsh_icon::Icon;
use nsh_icon_lucide::Lucide;
use nsh_shadcn as ui;

const SECTIONS: [(&str, Icon); 12] = [
    ("Notifications", Lucide::Bell),
    ("Navigation", Lucide::Menu),
    ("Home", Lucide::House),
    ("Appearance", Lucide::Paintbrush),
    ("Messages & media", Lucide::MessageCircle),
    ("Language & region", Lucide::Globe),
    ("Accessibility", Lucide::Keyboard),
    ("Mark as read", Lucide::Check),
    ("Audio & video", Lucide::Video),
    ("Connected accounts", Lucide::Link),
    ("Privacy & visibility", Lucide::Lock),
    ("Advanced", Lucide::Settings),
];

const OPEN_SECTION: &str = "Messages & media";

pub fn page() -> View {
    div("flex h-svh w-full items-center justify-center").child(
        ui::dialog()
            .default_open(true)
            .trigger(ui::button("Open Dialog").sm())
            .child(
                ui::dialog_content()
                    .app_class(cls("overflow-hidden p-0 md:max-h-[500px] md:max-w-[700px] lg:max-w-[800px]"))
                    .child(settings()),
            ),
    )
}

fn settings() -> ui::SidebarProviderElement {
    ui::sidebar_provider()
        .app_class(cls("items-start"))
        .child(
            ui::sidebar()
                .collapsible(ui::SidebarCollapsible::None)
                .app_class(cls("hidden md:flex"))
                .child(ui::sidebar_content().child(sections())),
        )
        .child(
            div("flex h-[480px] min-w-0 flex-1 flex-col overflow-hidden")
                .child(
                    div("flex h-16 shrink-0 items-center gap-2").child(
                        div("flex items-center gap-2 px-4").child(breadcrumb(&["Settings"], OPEN_SECTION)),
                    ),
                )
                .child(
                    scroll().app_class(cls("min-h-0 flex-1")).child(
                        div("flex flex-col gap-4 p-4 pt-0")
                            .children((0..10).map(|_| div("aspect-video max-w-3xl rounded-xl bg-muted/50"))),
                    ),
                ),
        )
}

fn sections() -> ui::SidebarGroupElement {
    ui::sidebar_group().child(ui::sidebar_group_content().child(ui::sidebar_menu().children(SECTIONS.map(
        |(name, icon)| {
            ui::sidebar_menu_item().child(
                ui::sidebar_menu_button(name)
                    .icon(Some(icon))
                    .is_active(name == OPEN_SECTION),
            )
        },
    ))))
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

fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}
