use std::time::Duration;

use nsh_core::prelude::*;
use nsh_icon::Icon;
use nsh_icon_tabler::Tabler;
use nsh_shadcn as ui;

use super::super::{cls, div, span};
use super::row_order::RowOrder;
use super::section_drawer::section_link;
use super::sections::{self, Section};

const VIEWS: [(&str, &str, &str); 4] = [
    ("outline", "Outline", ""),
    ("past-performance", "Past Performance", "3"),
    ("key-personnel", "Key Personnel", "2"),
    ("focus-documents", "Focus Documents", ""),
];

const HIDEABLE: [&str; 5] = ["type", "status", "target", "limit", "reviewer"];
const PAGE_SIZES: [usize; 5] = [10, 20, 30, 40, 50];
const ASSIGNABLE: [&str; 2] = ["Eddie Lake", "Jamik Tashpulatov"];

const AMOUNT_INPUT: &str = "h-8 w-16 border-transparent bg-transparent text-right shadow-none \
    hover:bg-input/30 focus-visible:border focus-visible:bg-background dark:bg-transparent \
    dark:hover:bg-input/30 dark:focus-visible:bg-input/30";

#[derive(Clone, Copy)]
struct Table {
    rows: Signal<Vec<Section>>,
    state: Signal<ui::DataTableState>,
}

impl Table {
    fn read<R>(self, read: impl FnOnce(&ui::DataTableState, &[Section]) -> R) -> R {
        self.rows.with(|rows| self.state.with(|state| read(state, rows)))
    }

    fn change(self, change: impl FnOnce(&mut ui::DataTableState, &[Section])) {
        self.rows.with(|rows| self.state.update(|state| change(state, rows)));
    }
}

pub fn sections_table() -> ui::TabsElement {
    let table = Table {
        rows: signal(sections::all()),
        state: signal(ui::DataTableState::new()),
    };
    let shown = signal(SharedString::from(VIEWS[0].0));
    ui::tabs(VIEWS[0].0)
        .value(move || Some(shown.get()))
        .on_value_change(move |now: &SharedString| shown.set(now.clone()))
        .app_class(cls("w-full flex-col justify-start gap-6"))
        .child(
            div("flex items-center justify-between px-4 lg:px-6")
                .child(view_select(shown))
                .child(view_tabs())
                .child(
                    div("flex items-center gap-2")
                        .child(column_menu(table))
                        .child(add_section()),
                ),
        )
        .child(
            ui::tabs_content(VIEWS[0].0)
                .app_class(cls("relative flex-col gap-4 px-4 lg:px-6"))
                .child(
                    div("overflow-hidden rounded-lg border border-border").child(
                        scroll().horizontal().test_id("sections").child(
                            ui::table()
                                .app_class(cls("w-full min-w-[1000px]"))
                                .child(header(table))
                                .child(body(table)),
                        ),
                    ),
                )
                .child(footer(table)),
        )
        .children(VIEWS[1..].iter().map(|(value, _, _)| {
            ui::tabs_content(*value)
                .app_class(cls("flex-col px-4 lg:px-6"))
                .child(div("aspect-video w-full flex-1 rounded-lg border border-dashed border-border"))
        }))
}

fn view_select(shown: Signal<SharedString>) -> ui::SelectElement {
    ui::select(VIEWS.map(|(value, label, _)| ui::SelectItem::new(value, label)).to_vec())
        .size(ui::SelectSize::Sm)
        .placeholder(Some("Select a view".into()))
        .value(move || ui::SelectValue::Controlled(Some(shown.get())))
        .on_value_change(move |now: &Option<SharedString>| shown.set(now.clone().unwrap_or_default()))
        .accessibility_label(Some("View".into()))
        .app_class(cls("flex w-fit @4xl/main:hidden"))
}

fn view_tabs() -> ui::TabsListElement {
    ui::tabs_list()
        .app_class(cls("hidden @4xl/main:flex"))
        .children(VIEWS.map(|(value, label, count)| {
            let tab = ui::tabs_trigger(value, label);
            if count.is_empty() {
                return tab;
            }
            tab.child(
                ui::badge(count)
                    .secondary()
                    .app_class(cls("size-5 rounded-full bg-muted-foreground/30 px-1")),
            )
        }))
}

fn column_menu(table: Table) -> ui::DropdownMenuElement {
    ui::dropdown_menu()
        .align_end()
        .content_class(cls("w-56"))
        .trigger(
            ui::dropdown_menu_trigger("")
                .label(None)
                .outline()
                .size(ui::ButtonSize::Sm)
                .icon(Some(Tabler::LayoutColumns))
                .child(span("Customize Columns", "hidden lg:flex"))
                .child(span("Columns", "lg:hidden"))
                .child(ui::icon(Tabler::ChevronDown).app_class(cls("size-4"))),
        )
        .children(HIDEABLE.map(|column| {
            ui::dropdown_menu_checkbox_item(column)
                .app_class(cls("capitalize"))
                .checked(move || table.state.with(|state| state.is_visible(column)))
                .on_checked_change(move |on: &bool| {
                    table.state.update(|state| state.toggle_visibility(column, *on));
                })
        }))
}

fn add_section() -> ui::ButtonElement {
    ui::button("")
        .label(None)
        .accessibility_label(Some("Add Section".into()))
        .outline()
        .sm()
        .icon(Some(Tabler::Plus))
        .child(span("Add Section", "hidden lg:flex"))
}

fn column_width(column: &str) -> &'static str {
    match column {
        "drag" => "w-11 shrink-0",
        "select" => "w-6 shrink-0",
        "type" => "w-36 shrink-0",
        "status" => "w-[106px] shrink-0",
        "target" | "limit" => "w-20 shrink-0",
        "reviewer" => "w-42 shrink-0",
        "actions" => "w-12 shrink-0",
        _ => "min-w-[306px] flex-1",
    }
}

fn header_cell(column: &'static str, label: &'static str) -> ui::TableHeadElement {
    ui::table_head(label).app_class(cls(column_width(column)))
}

fn cell(column: &'static str, content: impl IntoElement) -> ui::TableCellElement {
    ui::table_cell("").text(None).app_class(cls(column_width(column))).child(content)
}

fn header(table: Table) -> ui::TableHeaderElement {
    let columns = computed(move || HIDEABLE.map(|column| table.state.with(|state| state.is_visible(column))));
    ui::table_header().app_class(cls("bg-muted")).child(dynamic(move || {
        let mut row = ui::table_row()
            .child(header_cell("drag", ""))
            .child(
                header_cell("select", "").app_class(cls("w-6 shrink-0 pr-0")).child(
                    div("flex items-center justify-center").child(
                        ui::checkbox()
                            .accessibility_label(Some("Select all".into()))
                            .checked(move || Some(table.read(|state, rows| state.all_page_rows_selected(rows))))
                            .on_checked_change(move |on: &bool| {
                                table.change(|state, rows| state.toggle_all_page_rows_selected(rows, *on));
                            }),
                    ),
                ),
            )
            .child(header_cell("header", "Header"));
        for (column, visible) in HIDEABLE.into_iter().zip(columns.get()) {
            if visible {
                row = row.child(match column {
                    "type" => header_cell(column, "Section Type"),
                    "status" => header_cell(column, "Status"),
                    "target" => header_cell(column, "Target").app_class(cls("w-20 shrink-0 text-right")),
                    "limit" => header_cell(column, "Limit").app_class(cls("w-20 shrink-0 text-right")),
                    _ => header_cell(column, "Reviewer"),
                });
            }
        }
        row.child(header_cell("actions", "")).into_element()
    }))
}

fn body(table: Table) -> ui::TableBodyElement {
    let order = RowOrder::new(table.rows);
    let shape = computed(move || {
        table.read(|state, rows| {
            let page: Vec<Section> = state.page_rows(rows).into_iter().copied().collect();
            (page, HIDEABLE.map(|column| state.is_visible(column)))
        })
    });
    ui::table_body().child(dynamic(move || {
        let (page, visible) = shape.get();
        let ids: Vec<&'static str> = page.iter().map(|section| section.id).collect();
        view()
            .children(page.iter().enumerate().map(|(at, section)| {
                let grip = order.grip(ids.clone(), at, drag_handle());
                order.row(at, ids.len(), section_row(table, *section, visible, grip))
            }))
            .into_element()
    }))
}

fn drag_handle() -> ui::ButtonElement {
    ui::button("")
        .label(None)
        .accessibility_label(Some("Drag to reorder".into()))
        .ghost()
        .size_icon()
        .app_class(cls("size-7 text-muted-foreground hover:bg-transparent"))
        .child(ui::icon(Tabler::GripVertical).app_class(cls("size-3 text-muted-foreground")))
}

fn section_row(
    table: Table,
    section: Section,
    visible: [bool; HIDEABLE.len()],
    grip: View,
) -> ui::TableRowElement {
    let selected = move || table.state.with(|state| state.is_selected(section.id));
    let mut row = ui::table_row()
        .selected(selected)
        .child(cell("drag", grip))
        .child(
            cell(
                "select",
                div("flex items-center justify-center").child(
                    ui::checkbox()
                        .accessibility_label(Some("Select row".into()))
                        .checked(move || Some(selected()))
                        .on_checked_change(move |on: &bool| {
                            table.state.update(|state| state.toggle_selected(section.id, *on));
                        }),
                ),
            )
            .app_class(cls("w-6 shrink-0 pr-0")),
        )
        .child(cell("header", section_link(section)));
    for (column, visible) in HIDEABLE.into_iter().zip(visible) {
        if visible {
            row = row.child(match column {
                "type" => cell(column, kind_badge(section)),
                "status" => cell(column, status_badge(section)),
                "target" => cell(column, amount(section, "Target", section.target)),
                "limit" => cell(column, amount(section, "Limit", section.limit)),
                _ => cell(column, reviewer(section)),
            });
        }
    }
    row.child(cell("actions", row_menu()))
}

fn kind_badge(section: Section) -> View {
    div("w-32").child(ui::badge(section.kind).outline().app_class(cls("px-1.5 text-muted-foreground")))
}

fn status_badge(section: Section) -> ui::BadgeElement {
    let icon = if section.status == "Done" {
        ui::icon(Tabler::CircleCheckFilled).app_class(cls("size-3 text-green-500 dark:text-green-400"))
    } else {
        ui::icon(Tabler::Loader).app_class(cls("size-3"))
    };
    ui::badge("")
        .label(None)
        .outline()
        .app_class(cls("px-1.5 text-muted-foreground"))
        .child(icon)
        .child(text(section.status))
}

fn amount(section: Section, name: &'static str, value: &'static str) -> ui::InputElement {
    ui::input()
        .default_value(Some(value.into()))
        .accessibility_label(Some(name.into()))
        .on_submit(move |_: &SharedString| save(section))
        .app_class(cls(AMOUNT_INPUT))
}

fn save(section: Section) {
    let saving = ui::toast(format!("Saving {}", section.header)).loading().show();
    set_timeout(Duration::from_secs(1), move || {
        ui::toast("Done").success().id(saving).show();
    });
}

fn reviewer(section: Section) -> AnyElement {
    match section.reviewer() {
        Some(name) => text(name).into_element(),
        None => ui::select(ASSIGNABLE.map(|name| ui::SelectItem::new(name, name)).to_vec())
            .size(ui::SelectSize::Sm)
            .placeholder(Some(sections::ASSIGN_REVIEWER.into()))
            .accessibility_label(Some("Reviewer".into()))
            .app_class(cls("w-38"))
            .into_element(),
    }
}

fn row_menu() -> ui::DropdownMenuElement {
    ui::dropdown_menu()
        .align_end()
        .content_class(cls("w-32"))
        .trigger(
            view()
                .label("Open menu")
                .cursor_pointer()
                .app_class(Some(SharedString::from(format!(
                    "{} flex size-8 text-muted-foreground",
                    ui::button_variants(ui::ButtonVariant::Ghost, ui::ButtonSize::Icon)
                ))))
                .child(ui::icon(Tabler::DotsVertical).app_class(cls("size-4"))),
        )
        .child(ui::dropdown_menu_item("Edit"))
        .child(ui::dropdown_menu_item("Make a copy"))
        .child(ui::dropdown_menu_item("Favorite"))
        .child(ui::dropdown_menu_separator())
        .child(ui::dropdown_menu_item("Delete").destructive())
}

fn footer(table: Table) -> View {
    let page_size = move || table.state.with(|state| state.page_size().to_string());
    div("flex items-center justify-between px-4")
        .child(span(
            move || {
                SharedString::from(table.read(|state, rows| {
                    format!(
                        "{} of {} row(s) selected.",
                        state.filtered_selected_count(rows),
                        state.filtered_rows(rows).len()
                    )
                }))
            },
            "hidden flex-1 text-sm text-muted-foreground lg:flex",
        ))
        .child(
            div("flex w-full items-center gap-8 lg:w-fit")
                .child(
                    div("hidden items-center gap-2 lg:flex")
                        .child(ui::label("Rows per page").app_class(cls("text-sm font-medium")))
                        .child(
                            ui::select(
                                PAGE_SIZES
                                    .map(|size| ui::SelectItem::new(size.to_string(), size.to_string()))
                                    .to_vec(),
                            )
                            .size(ui::SelectSize::Sm)
                            .value(move || ui::SelectValue::Controlled(Some(page_size().into())))
                            .on_value_change(move |now: &Option<SharedString>| {
                                if let Some(size) = now.as_ref().and_then(|size| size.parse().ok()) {
                                    table.state.set(table.state.get_untracked().with_page_size(size));
                                }
                            })
                            .accessibility_label(Some("Rows per page".into()))
                            .app_class(cls("w-20")),
                        ),
                )
                .child(span(
                    move || {
                        SharedString::from(table.read(|state, rows| {
                            format!("Page {} of {}", state.page_index() + 1, state.page_count(rows))
                        }))
                    },
                    "flex w-fit items-center justify-center text-sm font-medium",
                ))
                .child(page_buttons(table)),
        )
}

fn page_button(name: &'static str, icon: Icon) -> ui::ButtonElement {
    ui::button("")
        .label(None)
        .accessibility_label(Some(name.into()))
        .outline()
        .size_icon()
        .icon(Some(icon))
}

fn page_buttons(table: Table) -> View {
    let at_start = move || !table.state.with(ui::DataTableState::can_previous_page);
    let at_end = move || !table.read(|state, rows| state.can_next_page(rows));
    div("ml-auto flex items-center gap-2 lg:ml-0")
        .child(
            page_button("Go to first page", Tabler::ChevronsLeft)
                .app_class(cls("hidden size-8 lg:flex"))
                .disabled(at_start)
                .on_press(move || {
                    table.change(|state, _| {
                        while state.can_previous_page() {
                            state.previous_page();
                        }
                    });
                }),
        )
        .child(
            page_button("Go to previous page", Tabler::ChevronLeft)
                .app_class(cls("size-8"))
                .disabled(at_start)
                .on_press(move || table.change(|state, _| state.previous_page())),
        )
        .child(
            page_button("Go to next page", Tabler::ChevronRight)
                .app_class(cls("size-8"))
                .disabled(at_end)
                .on_press(move || table.change(|state, rows| state.next_page(rows))),
        )
        .child(
            page_button("Go to last page", Tabler::ChevronsRight)
                .app_class(cls("hidden size-8 lg:flex"))
                .disabled(at_end)
                .on_press(move || {
                    table.change(|state, rows| {
                        while state.can_next_page(rows) {
                            state.next_page(rows);
                        }
                    });
                }),
        )
}
