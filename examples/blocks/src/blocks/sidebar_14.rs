use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::{cls, shell};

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
                        shell::header()
                            .child(shell::breadcrumb(&["Build Your Application"], CURRENT))
                            .child(ui::sidebar_trigger().app_class(cls("-mr-1 ml-auto rotate-180"))),
                    )
                    .child(shell::placeholder_content()),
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
