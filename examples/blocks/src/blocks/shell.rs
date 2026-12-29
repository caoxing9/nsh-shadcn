use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::{cls, div};

pub fn breadcrumb(ancestors: &[&'static str], page: &'static str) -> ui::BreadcrumbElement {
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

pub fn header() -> View {
    div("flex h-16 shrink-0 items-center gap-2 border-b border-border px-4")
}

pub fn header_with_trigger(breadcrumb: ui::BreadcrumbElement) -> View {
    header()
        .child(ui::sidebar_trigger().app_class(cls("-ml-1")))
        .child(ui::separator().vertical().app_class(cls("mr-2 h-4")))
        .child(breadcrumb)
}

pub fn placeholder_content() -> View {
    let tile = || div("aspect-video rounded-xl bg-muted/50");
    div("flex flex-1 flex-col gap-4 p-4")
        .child(div("grid auto-rows-min gap-4 md:grid-cols-3").child(tile()).child(tile()).child(tile()))
        .child(div("flex-1 rounded-xl bg-muted/50"))
}
