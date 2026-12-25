//! Home: numbers that follow the tasks.

use nsh_core::prelude::*;
use nsh_shadcn as ui;

use super::tasks::Task;
use crate::Page;

pub fn page(tasks: Signal<Vec<Task>>, page: Signal<Page>) -> View {
    let done = move || tasks.with(|t| t.iter().filter(|t| t.done).count());
    let open = move || tasks.with(|t| t.iter().filter(|t| !t.done).count());
    view()
        .app_class("gap-6")
        .child(
            view()
                .app_class("flex-row flex-wrap gap-4")
                .child(number("Open", "Tasks still to do", open))
                .child(number("Done", "Tasks finished", done)),
        )
        .child(
            view()
                .app_class("flex-row")
                .child(ui::button("Go to tasks").on_press(move || page.set(Page::Tasks))),
        )
}

/// A card with one number, which follows what `value` reads.
fn number(title: &'static str, description: &'static str, value: impl Fn() -> usize + 'static) -> ui::CardElement {
    ui::card()
        .app_class("min-w-[220px] flex-1")
        .child(
            ui::card_header()
                .child(ui::card_title(title))
                .child(ui::card_description(description)),
        )
        .child(
            ui::card_content()
                .child(text(move || value().to_string()).app_class("text-3xl font-semibold tabular-nums")),
        )
}
