use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::{cls, div};

mod app_sidebar;
mod row_order;
mod section_cards;
mod section_drawer;
mod sections;
mod sections_table;
mod site_header;
mod visitors;
mod visitors_chart;

pub fn page() -> View {
    view()
        .flex_1()
        .child(
            ui::sidebar_provider()
                .sidebar_width(Points(288.0))
                .app_class(cls("h-svh"))
                .child(app_sidebar::app_sidebar())
                .child(
                    scroll()
                        .app_class(cls("h-full min-w-0 flex-1"))
                        .test_id("page")
                        .child(div("flex flex-row").child(inset().app_class(cls("min-w-0 shrink")))),
                ),
        )
        .child(ui::toaster())
}

fn inset() -> ui::SidebarInsetElement {
    ui::sidebar_inset().child(site_header::site_header()).child(
        div("flex flex-1 flex-col").child(
            div("@container/main flex flex-1 flex-col gap-2").child(
                div("flex flex-col gap-4 py-4 md:gap-6 md:py-6")
                    .child(section_cards::section_cards())
                    .child(div("px-4 lg:px-6").child(visitors_chart::visitors_chart()))
                    .child(sections_table::sections_table()),
            ),
        ),
    )
}
