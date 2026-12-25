# Data Table

> Powerful table and datagrids built using TanStack Table. shadcn/ui's Data Table for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/data-table/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/data_table.rs · shadcn/ui: https://ui.shadcn.com/docs/components/data-table · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// `data-table-demo.tsx`: the payments, filtered by email, sorted by the
/// Email header, rows selected, columns hidden from "Columns", in pages.
/// Storage's `pageSize` sets the rows per page (the UI test pages 2 at a
/// time); TanStack's 10 by default.
fn data_table() -> View {
    let page_size = nsh_core::storage::Storage::get_item("pageSize")
        .and_then(|n| n.parse().ok())
        .unwrap_or(10);
    let state = signal(ui::DataTableState::new().with_page_size(page_size));
    // What the rows are drawn from: the page's rows and the columns shown.
    // A selection redraws only the checkboxes and rows it changes.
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
        .app_class(cls("w-full"))
        .child(toolbar)
        .child(
            view()
                .app_class(cls("overflow-hidden rounded-md border border-border"))
                .child(ui::table().child(header).child(body)),
        )
        .child(footer)
}
```

Also in Rust:

```rust
impl DataTableState {
    /// No sort, filter, hidden column or selection; the first page of 10 rows.
    pub fn new() -> Self;
    /// The same with pages of `size` rows (at least 1).
    pub fn with_page_size(mut self, size: usize) -> Self;
    /// The direction `column` is sorted in, if the table is sorted by it (`column.getIsSorted()`).
    pub fn sorted(&self, column: &str) -> Option<SortDirection>;
    /// Sorts by `column`, descending when `desc` (`column.toggleSorting(desc)`); shadcn's header passes whether it is sorted ascending, so presses go ascending, descending, ascending.
    pub fn toggle_sorting(&mut self, column: &str, desc: bool);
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
import { Button, Checkbox, Input, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh-shadcn";

const payments = [
  { id: "m5gr84i9", email: "ken99@example.com", amount: 316 },
  { id: "3u1reuv4", email: "abe45@example.com", amount: 242 },
  { id: "derv1ws0", email: "monserrat44@example.com", amount: 837 },
];

export function DataTableExample() {
  const filter = signal("");
  const descending = signal(false);
  const selected = signal<string[]>([]);
  const rows = () =>
    payments
      .filter((p) => p.email.includes(filter()))
      .sort((a, b) => a.email.localeCompare(b.email) * (descending() ? -1 : 1));
  const toggle = (id: string, on: boolean) =>
    selected.update((ids) => (on ? [...ids, id] : ids.filter((other) => other !== id)));
  return (
    <View class="gap-4">
      <Input class="max-w-sm" placeholder="Filter emails..." value={filter()} onChange={(e) => filter.set(e.value)} />
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead text="" class="w-10" />
            <TableHead class="flex-1">
              <Button
                label="Email"
                variant="ghost"
                icon="arrow-up-down"
                class="self-start"
                onPress={() => descending.update((on) => !on)}
              />
            </TableHead>
            <TableHead text="Amount" class="w-[120px] text-right" />
          </TableRow>
        </TableHeader>
        <TableBody>
          <Each of={rows()} key={(row) => row.id}>
            {(row) => (
              <TableRow selected={selected().includes(row().id)}>
                <TableCell class="w-10">
                  <Checkbox
                    checked={selected().includes(row().id)}
                    onCheckedChange={(e) => toggle(row().id, e.checked)}
                    accessibilityLabel={`Select ${row().email}`}
                  />
                </TableCell>
                <TableCell text={row().email} class="flex-1" />
                <TableCell text={`$${row().amount.toFixed(2)}`} class="w-[120px] text-right" />
              </TableRow>
            )}
          </Each>
        </TableBody>
      </Table>
      <Text class="text-sm text-muted-foreground">{`${selected().length} of ${rows().length} row(s) selected.`}</Text>
    </View>
  );
}
```

## Where it differs from shadcn/ui in the browser

- One sort column, no multi-sort; text sorts as TanStack's `alphanumeric` (case-insensitive, runs of digits by value), numbers by value, missing values last.
- A filter is TanStack's `includesString` (case-insensitive substring); an empty filter is no filter.
- Changing a filter or the sort goes back to the first page, as TanStack's `autoResetPageIndex`.
- Checkbox has no `indeterminate` look (shadcn draws it as an unchecked box with the same check mark), so a select-all checkbox shows [`DataTableState::all_page_rows_selected`] only.
