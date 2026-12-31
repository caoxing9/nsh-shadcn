# Data Table

> Powerful table and datagrids built using TanStack Table. shadcn/ui's Data Table for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/data-table/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/data_table.rs · shadcn/ui: https://ui.shadcn.com/docs/components/data-table · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn data_table() -> View {
    let page_size = nsh_core::storage::Storage::get_item("pageSize")
        .and_then(|n| n.parse().ok())
        .unwrap_or(10);
    let state = signal(ui::DataTableState::new().with_page_size(page_size));
    let shape = computed(move || {
        state.with(|s| {
            let ids: Vec<&'static str> = s.page_rows(&PAYMENTS).iter().map(|p| p.id).collect();
            let columns: Vec<bool> = HIDEABLE.iter().map(|c| s.is_visible(c)).collect();
            (ids, columns)
        })
    });

    let toolbar = view()
        .app_class(cls("flex flex-row items-center py-4"))
        .child(
            ui::input()
                .placeholder(Some("Filter emails...".into()))
                .value(move || {
                    Some(SharedString::from(state.with(|s| s.filter_value("email").to_owned())))
                })
                .on_change(move |value: &SharedString| {
                    let value = value.clone();
                    state.update(|s| s.set_filter_value("email", value))
                })
                .app_class(cls("max-w-sm"))
                .test_id("filter"),
        )
        .child(
            ui::dropdown_menu()
                .align_end()
                .app_class(cls("ml-auto"))
                .trigger(
                    ui::dropdown_menu_trigger("Columns")
                        .outline()
                        .app_class(cls("px-3"))
                        .child(ui::icon(IconName::ChevronDown)),
                )
                .children(HIDEABLE.map(move |column| {
                    ui::dropdown_menu_checkbox_item(column)
                        .app_class(cls("capitalize"))
                        .checked(move || state.with(|s| s.is_visible(column)))
                        .on_checked_change(move |on: &bool| {
                            state.update(|s| s.toggle_visibility(column, *on))
                        })
                })),
        );

    let header = ui::table_header().child(dynamic(move || {
        let (_, columns) = shape.get();
        let mut row = ui::table_row().child(data_cell(
            true,
            "select",
            ui::checkbox()
                .accessibility_label(Some("Select all".into()))
                .checked(move || Some(state.with(|s| s.all_page_rows_selected(&PAYMENTS))))
                .indeterminate(move || state.with(|s| s.some_page_rows_selected(&PAYMENTS)))
                .on_checked_change(move |on: &bool| {
                    state.update(|s| s.toggle_all_page_rows_selected(&PAYMENTS, *on))
                }),
        ));
        if columns[0] {
            row = row.child(ui::table_head("Status").app_class(data_column("status")));
        }
        if columns[1] {
            row = row.child(data_cell(
                true,
                "email",
                ui::button("Email")
                    .ghost()
                    .app_class(cls("self-start px-3"))
                    .child(ui::icon(IconName::ArrowUpDown))
                    .on_press(move || {
                        state.update(|s| {
                            let asc = s.sorted("email") == Some(ui::SortDirection::Asc);
                            s.toggle_sorting("email", asc)
                        })
                    }),
            ));
        }
        if columns[2] {
            row = row.child(ui::table_head("Amount").app_class(data_column("amount")));
        }
        row.child(data_cell(true, "actions", view())).into_element()
    }));

    let body = ui::table_body().child(dynamic(move || {
        let (ids, columns) = shape.get();
        if ids.is_empty() {
            return ui::table_row()
                .child(ui::table_cell("No results.").app_class(cls("h-24 flex-1 text-center")))
                .into_element();
        }
        view()
            .children(ids.into_iter().map(|id| {
                let payment = PAYMENTS.iter().find(|p| p.id == id).expect("a payment");
                let selected = move || state.with(|s| s.is_selected(id));
                let mut row = ui::table_row().selected(selected).child(data_cell(
                    false,
                    "select",
                    ui::checkbox()
                        .accessibility_label(Some("Select row".into()))
                        .checked(move || Some(selected()))
                        .on_checked_change(move |on: &bool| {
                            state.update(|s| s.toggle_selected(id, *on))
                        }),
                ));
                if columns[0] {
                    row = row.child(
                        ui::table_cell(payment.status)
                            .app_class(cls("grow-[149.55] basis-0 capitalize")),
                    );
                }
                if columns[1] {
                    row = row.child(
                        ui::table_cell(payment.email).app_class(cls("grow-[359.3] basis-0 lowercase")),
                    );
                }
                if columns[2] {
                    row = row.child(
                        ui::table_cell(usd(payment.amount))
                            .app_class(cls("grow-[120.63] basis-0 text-right font-medium")),
                    );
                }
                row.child(data_cell(
                    false,
                    "actions",
                    ui::dropdown_menu()
                        .align_end()
                        .app_class(cls("self-start"))
                        .trigger(
                            ui::dropdown_menu_trigger("")
                                .label(None::<SharedString>)
                                .ghost()
                                .icon(Some(IconName::Ellipsis))
                                .accessibility_label(Some("Open menu".into()))
                                .app_class(cls("h-8 w-8 p-0"))
                                .test_id(&format!("actions-{id}")),
                        )
                        .child(ui::dropdown_menu_label("Actions"))
                        .child(ui::dropdown_menu_item("Copy payment ID").on_select(move || {
                            drop(set_clipboard_text(id));
                        }))
                        .child(ui::dropdown_menu_separator())
                        .child(ui::dropdown_menu_item("View customer"))
                        .child(ui::dropdown_menu_item("View payment details")),
                ))
            }))
            .into_element()
    }));

    let footer = view()
        .app_class(cls("flex flex-row items-center justify-end gap-2 py-4"))
        .child(
            text(move || {
                state.with(|s| {
                    format!(
                        "{} of {} row(s) selected.",
                        s.filtered_selected_count(&PAYMENTS),
                        s.filtered_rows(&PAYMENTS).len()
                    )
                })
            })
            .app_class(cls("flex-1 text-sm text-muted-foreground")),
        )
        .child(
            view()
                .app_class(cls("flex flex-row gap-2"))
                .child(
                    ui::button("Previous")
                        .outline()
                        .sm()
                        .disabled(move || !state.with(|s| s.can_previous_page()))
                        .on_press(move || state.update(|s| s.previous_page())),
                )
                .child(
                    ui::button("Next")
                        .outline()
                        .sm()
                        .disabled(move || !state.with(|s| s.can_next_page(&PAYMENTS)))
                        .on_press(move || state.update(|s| s.next_page(&PAYMENTS))),
                ),
        );

    view()
        .app_class(cls("min-h-[592px] w-full"))
        .child(toolbar)
        .child(
            view()
                .app_class(cls("overflow-hidden rounded-md border border-border"))
                .child(ui::table().child(header).child(body)),
        )
        .child(footer)
}

fn scrolling_data_table() -> View {
    let state = signal(ui::DataTableState::new().without_pages());
    let rows = signal(invoices(10_000));
    let columns = vec![
        ui::DataTableColumn::new("invoice", "Invoice").size(120.0).pinned(ui::ColumnPin::Left),
        ui::DataTableColumn::new("customer", "Customer").size(200.0).sortable(),
        ui::DataTableColumn::new("status", "Status")
            .size(130.0)
            .sortable()
            .render_cell(|cell: &ui::DataTableCell| {
                view().flex_row().child(ui::badge(cell.text.clone()).variant(match cell.text.as_ref() {
                    "Paid" => ui::BadgeVariant::Secondary,
                    "Unpaid" => ui::BadgeVariant::Destructive,
                    _ => ui::BadgeVariant::Outline,
                }))
            }),
        ui::DataTableColumn::new("method", "Method").size(180.0),
        ui::DataTableColumn::new("country", "Country").size(180.0).sortable(),
        ui::DataTableColumn::new("amount", "Amount")
            .size(130.0)
            .align_end()
            .sortable()
            .cell_class("font-medium")
            .pinned(ui::ColumnPin::Right),
    ];
    section(
        "10,000 rows, sorted, resized and pinned",
        view()
            .gap_4()
            .child(
                ui::data_table(state, rows, columns)
                    .selectable(true)
                    .accessibility_label(Some("Invoices".into()))
                    .app_class("h-[228px]"),
            )
            .child(
                text(move || {
                    let selected = rows.with(|rows| state.with(|s| s.filtered_selected_count(rows)));
                    format!("{selected} of 10000 row(s) selected.")
                })
                .app_class("text-sm text-muted-foreground"),
            ),
    )
}
```

Also in Rust:

```rust
impl DataTableState {
    /// No sort, filter, hidden column or selection; the first page of 10 rows.
    pub fn new() -> Self;
    /// The same with pages of `size` rows (at least 1).
    pub fn with_page_size(mut self, size: usize) -> Self;
    /// The same with every row on one page, for a table that scrolls through them (`data_table` makes only the rows in view).
    pub fn without_pages(self) -> Self;
    /// The direction `column` is sorted in, if the table is sorted by it (`column.getIsSorted()`).
    pub fn sorted(&self, column: &str) -> Option<SortDirection>;
    /// The place of `column` among the sorted ones, from 0 (`column.getSortIndex()`).
    pub fn sort_index(&self, column: &str) -> Option<usize>;
    /// The columns the rows are sorted by, the first first; rows equal in one are sorted by the next.
    pub fn sorting(&self) -> &[DataTableSorting];
    /// Sorts by these columns (`table.setSorting(sorting)`).
    pub fn set_sorting(&mut self, sorting: Vec<DataTableSorting>);
    /// Sorts by `column` alone, descending when `desc` (`column.toggleSorting(desc)`); shadcn's header passes whether it is sorted ascending, so presses go ascending, descending, ascending.
    pub fn toggle_sorting(&mut self, column: &str, desc: bool);
    /// Sorts by `column` too, after the columns the rows are sorted by already; one of those keeps its place and changes its direction (`column.toggleSorting(desc, true)`).
    pub fn toggle_multi_sorting(&mut self, column: &str, desc: bool);
    /// Sorts by `column` no more, by the others still (`column.clearSorting()`).
    pub fn remove_sorting(&mut self, column: &str);
    /// No sort: the rows in their order.
    pub fn clear_sorting(&mut self);
    /// `column`'s filter text, empty when it has none (`column.getFilterValue()`).
    pub fn filter_value(&self, column: &str) -> &str;
    /// Keeps the rows whose `column` holds `value`, ignoring case; an empty `value` removes the filter (`column.setFilterValue(value)`).
    pub fn set_filter_value(&mut self, column: &str, value: impl Into<SharedString>);
    /// Whether `column` shows (`column.getIsVisible()`): every column does until hidden.
    pub fn is_visible(&self, column: &str) -> bool;
    /// Shows or hides `column` (`column.toggleVisibility(visible)`).
    pub fn toggle_visibility(&mut self, column: &str, visible: bool);
    /// The width the user or the app gave `column`, in points (`columnSizing[column]`); none: its own.
    pub fn column_size(&self, column: &str) -> Option<f32>;
    /// Makes `column` `size` points wide (`table.setColumnSizing(..)`).
    pub fn set_column_size(&mut self, column: &str, size: f32);
    /// Gives `column` its own width back (`column.resetSize()`).
    pub fn reset_column_size(&mut self, column: &str);
    /// Where `column` was pinned with `pin_column` (`column.getIsPinned()`).
    pub fn pinned(&self, column: &str) -> Option<ColumnPin>;
    /// Pins `column` at a side, or lets it scroll with `None`, whatever its `DataTableColumn` says (`column.pin(side)`).
    pub fn pin_column(&mut self, column: &str, side: Option<ColumnPin>);
    /// Whether the row `id` is selected (`row.getIsSelected()`).
    pub fn is_selected(&self, id: &str) -> bool;
    /// Selects or deselects the row `id` (`row.toggleSelected(selected)`).
    pub fn toggle_selected(&mut self, id: &str, selected: bool);
    /// Selects or deselects every row of the page (`table.toggleAllPageRowsSelected(selected)`).
    pub fn toggle_all_page_rows_selected<T: DataTableRow>(&mut self, rows: &[T], selected: bool);
    /// Whether the page has rows and every one is selected (`table.getIsAllPageRowsSelected()`).
    pub fn all_page_rows_selected<T: DataTableRow>(&self, rows: &[T]) -> bool;
    /// Whether some but not all rows of the page are selected (`table.getIsSomePageRowsSelected()`).
    pub fn some_page_rows_selected<T: DataTableRow>(&self, rows: &[T]) -> bool;
    /// How many of the filtered rows are selected (`table.getFilteredSelectedRowModel().rows.length`).
    pub fn filtered_selected_count<T: DataTableRow>(&self, rows: &[T]) -> usize;
    /// The rows the filters keep, sorted (TanStack's sorted row model of the filtered rows; `getFilteredRowModel().rows.length` is its length).
    pub fn filtered_rows<'a, T: DataTableRow>(&self, rows: &'a [T]) -> Vec<&'a T>;
    /// The rows of the current page (`table.getRowModel().rows`).
    pub fn page_rows<'a, T: DataTableRow>(&self, rows: &'a [T]) -> Vec<&'a T>;
    /// The current page, from 0.
    pub fn page_index(&self) -> usize;
    /// Rows per page.
    pub fn page_size(&self) -> usize;
    /// How many pages the filtered rows make (`table.getPageCount()`), at least 1.
    pub fn page_count<T: DataTableRow>(&self, rows: &[T]) -> usize;
    /// Whether there is a page before (`table.getCanPreviousPage()`).
    pub fn can_previous_page(&self) -> bool;
    /// Whether there is a page after (`table.getCanNextPage()`).
    pub fn can_next_page<T: DataTableRow>(&self, rows: &[T]) -> bool;
    /// The page before, if any (`table.previousPage()`).
    pub fn previous_page(&mut self);
    /// The page after, if any (`table.nextPage()`).
    pub fn next_page<T: DataTableRow>(&mut self, rows: &[T]);
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import { DataTable, type DataTableColumn, type DataTableSorting, Input } from "nsh-shadcn";

const payments = [
  { id: "m5gr84i9", email: "ken99@example.com", status: "Success", amount: 316 },
  { id: "3u1reuv4", email: "abe45@example.com", status: "Success", amount: 242 },
  { id: "derv1ws0", email: "monserrat44@example.com", status: "Processing", amount: 837 },
];

type Payment = (typeof payments)[number];

const columns: DataTableColumn[] = [
  { key: "email", title: "Email", sortable: true },
  { key: "status", title: "Status", size: 130, sortable: true },
  { key: "amount", title: "Amount", size: 120, align: "end", sortable: true, pinned: "right" },
];

const compare = (a: Payment, b: Payment, key: keyof Payment) =>
  typeof a[key] === "number" ? Number(a[key]) - Number(b[key]) : String(a[key]).localeCompare(String(b[key]));

export function DataTableExample() {
  const filter = signal("");
  const sorting = signal<DataTableSorting[]>([]);
  const selected = signal<string[]>([]);
  const rows = () =>
    payments
      .filter((p) => p.email.includes(filter()))
      .sort((a, b) => {
        for (const { column, desc } of sorting()) {
          const order = compare(a, b, column as keyof Payment);
          if (order !== 0) return desc ? -order : order;
        }
        return 0;
      });
  const toggle = (id: string, on: boolean) =>
    selected.update((ids) => (on ? [...ids, id] : ids.filter((other) => other !== id)));
  return (
    <View class="gap-4">
      <Input class="max-w-sm" placeholder="Filter emails..." value={filter()} onChange={(e) => filter.set(e.value)} />
      <DataTable
        columns={columns}
        data={rows()}
        sorting={sorting()}
        onSortingChange={(e) => sorting.set(e.sorting)}
        selectable
        selectedRows={rows().flatMap((row, at) => (selected().includes(row.id) ? [at] : []))}
        onSelectRow={(e) => toggle(rows()[e.row]!.id, e.selected)}
        onSelectAll={(e) => selected.set(e.selected ? rows().map((row) => row.id) : [])}
        accessibilityLabel="Payments"
      />
      <Text class="text-sm text-muted-foreground">{`${selected().length} of ${rows().length} row(s) selected.`}</Text>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### DataTable

shadcn's Data Table guide as a component: sortable titles, resizable and pinned columns, a column of checkboxes, over any number of rows.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `columns` | `DataTableColumn[]` | `Vec<DataTableColumn>` |  | The columns, left to right; pinned ones at their side. |
| `data` | `DataTableRows` | `DataTableRows` |  | The rows to show, sorted and filtered already: objects whose fields the columns' `key`s name. |
| `rowIds` | `string[]` | `Vec<SharedString>` |  | Who the rows are, one id per row, for the `id` of the cells the app draws. |
| `sorting` | `DataTableSorting[]` | `Vec<DataTableSorting>` |  | What the rows are sorted by, shown on the titles; the app sorts. |
| `selectable` | `boolean` | `bool` | `false` | A column of checkboxes before the others, pinned there, with one for every row in its title. |
| `selectedRows` | `number[]` | `Vec<u32>` |  | The rows selected, by their place in `data`: a muted fill and a checked box. |
| `resizable` | `boolean` | `bool` | `true` | Whether a drag of a column's edge resizes it (a column's own `resizable` wins). |
| `rowHeight` | `number` | `f32` | `ROW_HEIGHT` | The height of every row, in points. |
| `empty` | `string` | `SharedString` | `SharedString::from("No results.")` | What shows when there are no rows. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the table. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSortingChange` | `(e: { sorting: DataTableSorting[] }) => void` | `.on_sorting_change(\|sorting: &Vec<DataTableSorting>\| ..)` | A sortable title was pressed: what to sort by now. Sort the rows and set `sorting`. |
| `onColumnResize` | `(e: { column: string, size: number }) => void` | `.on_column_resize(\|event: &DataTableEvent\| ..)` | The user resized a column (at every step of the drag): its key and width. |
| `onSelectRow` | `(e: { row: number, selected: boolean }) => void` | `.on_select_row(\|event: &DataTableEvent\| ..)` | A row's checkbox was pressed: the row's place in `data`, and whether to select it. |
| `onSelectAll` | `(e: { selected: boolean }) => void` | `.on_select_all(\|selected: &bool\| ..)` | The title's checkbox was pressed: whether to select every row. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** A column of a `DataTable`(crate::DataTable) (TanStack's `ColumnDef`). */
export interface DataTableColumn {
  /** Who it is, unique among the columns: the field of the rows its cells show, and what the state and the events name it by. */
  key: string;

/** A column the rows are sorted by (TanStack's `ColumnSort`). */
export interface DataTableSorting {
  /** The column's key. */
  column: string;
```

## Where it differs from shadcn/ui in the browser

- Text sorts as TanStack's `alphanumeric` (case-insensitive, runs of digits by value), numbers by value, missing values after the others.
- A filter is TanStack's `includesString` (case-insensitive substring); an empty filter is no filter.
- Changing a filter or the sort goes back to the first page, as TanStack's `autoResetPageIndex`.
- A press on a title sorts by it alone, ascending then descending, as the guide's; with Shift held it sorts by it too, ascending, descending, then not (TanStack's multi-sort), and each title shows its place.
- Every row of a `DataTable` has one height (37 points, a line of text; `row_height` for taller cells), which finds the rows in view without making the others. It is as tall as its rows: give it a height or a `max-h-[400px]` and it scrolls.
- A row's `transition-colors` is left out: a view shows another row as the table scrolls, and would fade to its colors.
- `[&_tr:last-child]:border-0` is the last row's own `border-b-0`.
- A resize handle is TanStack's (the guide has none): a line at a column's edge while the pointer is on it.
