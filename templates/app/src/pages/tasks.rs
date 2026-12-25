//! Tasks: a list the user adds to, checks off and deletes from.

use nsh_core::prelude::*;
use nsh_shadcn::{self as ui, IconName};

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub id: u64,
    pub title: SharedString,
    pub done: bool,
}

/// What the app starts with.
pub fn sample() -> Vec<Task> {
    ["Read src/lib.rs", "Add a page", "Choose a theme in Settings"]
        .into_iter()
        .enumerate()
        .map(|(id, title)| Task { id: id as u64, title: title.into(), done: false })
        .collect()
}

pub fn page(tasks: Signal<Vec<Task>>) -> View {
    let draft = signal(SharedString::default());
    let add = move || {
        let title = draft.get_untracked().trim().to_owned();
        if title.is_empty() {
            return;
        }
        tasks.update(|tasks| {
            let id = tasks.iter().map(|t| t.id + 1).max().unwrap_or(0);
            tasks.push(Task { id, title: title.into(), done: false });
        });
        draft.set(SharedString::default());
    };
    view()
        .app_class("gap-4")
        .child(
            view()
                .app_class("flex-row gap-2")
                .child(
                    ui::input()
                        .app_class("flex-1")
                        .placeholder(Some("What is next?".into()))
                        .accessibility_label(Some("New task".into()))
                        .value(move || Some(draft.get()))
                        .on_change(move |value: &SharedString| draft.set(value.clone()))
                        .on_submit(move |_: &SharedString| add()),
                )
                .child(
                    ui::button("Add")
                        .icon(Some(IconName::Plus))
                        .disabled(move || draft.with(|d| d.trim().is_empty()))
                        .on_press(add),
                ),
        )
        .child(
            when(move || tasks.with(Vec::is_empty), || {
                ui::empty().child(
                    ui::empty_header()
                        .child(ui::empty_title("No tasks"))
                        .child(ui::empty_description("Add one above.")),
                )
            })
            .otherwise(move || {
                view()
                    .app_class("overflow-hidden rounded-lg border border-border")
                    .child(each(tasks, |task| task.id, move |task, index| row(tasks, task, index)))
            }),
        )
}

/// A task's row. `each` makes it once: what changes is read in closures.
fn row(tasks: Signal<Vec<Task>>, task: ReadSignal<Task>, index: ReadSignal<usize>) -> View {
    let id = task.get_untracked().id;
    view()
        .app_class(move || {
            Some(SharedString::from(if index.get() == 0 {
                "flex-row items-center gap-3 px-4 py-2"
            } else {
                "flex-row items-center gap-3 border-t border-border px-4 py-2"
            }))
        })
        .child(
            ui::checkbox()
                .accessibility_label(move || Some(task.get().title))
                .checked(move || Some(task.get().done))
                .on_checked_change(move |done: &bool| {
                    tasks.update(|tasks| {
                        if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                            task.done = *done;
                        }
                    })
                }),
        )
        .child(text(move || task.get().title).app_class(move || {
            Some(SharedString::from(if task.get().done {
                "min-w-0 flex-1 text-sm text-muted-foreground line-through"
            } else {
                "min-w-0 flex-1 text-sm"
            }))
        }))
        .child(
            ui::icon_button(IconName::Trash2, format!("Delete {}", task.get_untracked().title))
                .ghost()
                .on_press(move || {
                    tasks.update(|tasks| tasks.retain(|t| t.id != id));
                    ui::toast("Task deleted").show();
                }),
        )
}
