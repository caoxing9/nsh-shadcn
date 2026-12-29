use nsh_core::prelude::*;
use nsh_shadcn as ui;

const CONTENTS: [(&str, &[&str]); 5] = [
    ("Getting Started", &["Installation", "Project Structure"]),
    (
        "Build Your Application",
        &[
            "Routing",
            CURRENT,
            "Rendering",
            "Caching",
            "Styling",
            "Optimizing",
            "Configuring",
            "Testing",
            "Authentication",
            "Deploying",
            "Upgrading",
            "Examples",
        ],
    ),
    (
        "API Reference",
        &[
            "Components",
            "File Conventions",
            "Functions",
            "next.config.js Options",
            "CLI",
            "Edge Runtime",
        ],
    ),
    (
        "Architecture",
        &[
            "Accessibility",
            "Fast Refresh",
            "Next.js Compiler",
            "Supported Browsers",
            "Turbopack",
        ],
    ),
    ("Community", &["Contribution Guide"]),
];

const CURRENT: &str = "Data Fetching";

pub fn page() -> View {
    view().flex_1().child(
        ui::sidebar_provider()
            .app_class(cls("h-svh"))
            .child(
                ui::sidebar_inset()
                    .child(
                        header()
                            .child(breadcrumb(&["Build Your Application"], CURRENT))
                            .child(ui::sidebar_trigger().app_class(cls("-mr-1 ml-auto rotate-180"))),
                    )
                    .child(placeholder_content()),
            )
            .child(table_of_contents()),
    )
}

fn table_of_contents() -> ui::SidebarElement {
    ui::sidebar()
        .side(ui::SidebarSide::Right)
        .child(
            ui::sidebar_content().child(
                ui::sidebar_group()
                    .child(ui::sidebar_group_label("Table of Contents"))
                    .child(ui::sidebar_group_content().child(ui::sidebar_menu().children(CONTENTS.map(chapter)))),
            ),
        )
        .child(ui::sidebar_rail())
}

fn chapter((title, pages): (&'static str, &[&'static str])) -> ui::SidebarMenuItemElement {
    ui::sidebar_menu_item()
        .child(ui::sidebar_menu_button(title).app_class(cls("font-medium")))
        .child(ui::sidebar_menu_sub().children(pages.iter().map(|page| {
            ui::sidebar_menu_sub_item()
                .child(ui::sidebar_menu_sub_button(*page).is_active(*page == CURRENT))
        })))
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

fn placeholder_content() -> View {
    let tile = || div("aspect-video rounded-xl bg-muted/50");
    div("flex flex-1 flex-col gap-4 p-4")
        .child(div("grid auto-rows-min gap-4 md:grid-cols-3").child(tile()).child(tile()).child(tile()))
        .child(div("flex-1 rounded-xl bg-muted/50"))
}

fn cls(class: &'static str) -> Option<SharedString> {
    Some(SharedString::from(class))
}

fn div(class: &'static str) -> View {
    view().app_class(cls(class))
}
