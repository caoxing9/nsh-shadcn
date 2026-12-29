use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::super::{cls, div, span};

const SOURCE: &str = "https://github.com/shadcn-ui/ui/tree/main/apps/v4/app/(examples)/dashboard";

pub fn site_header() -> View {
    div("flex h-12 shrink-0 items-center gap-2 border-b border-border transition ease-linear").child(
        div("flex w-full items-center gap-1 px-4 lg:gap-2 lg:px-6")
            .child(ui::sidebar_trigger().app_class(cls("-ml-1")))
            .child(ui::separator().vertical().app_class(cls("mx-2 h-4")))
            .child(span("Documents", "text-base font-medium"))
            .child(
                div("ml-auto flex items-center gap-2").child(
                    ui::button("GitHub")
                        .ghost()
                        .sm()
                        .app_class(cls("hidden sm:flex dark:text-foreground"))
                        .on_press(|| {
                            drop(open_url(SOURCE));
                        }),
                ),
            ),
    )
}
