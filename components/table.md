# Table

> A responsive table component. shadcn/ui's Table for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/table/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/table.rs · shadcn/ui: https://ui.shadcn.com/docs/components/table · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn table() -> View {
    let col = |i: usize, extra: &'static str| -> Option<SharedString> {
        Some(SharedString::from(format!("{} {extra}", COLUMNS[i])))
    };
    view().child(
        ui::table()
            .child(
                ui::table_header().child(
                    ui::table_row()
                        .child(ui::table_head("Invoice").app_class(col(0, "")))
                        .child(ui::table_head("Status").app_class(col(1, "")))
                        .child(ui::table_head("Method").app_class(col(2, "")))
                        .child(ui::table_head("Amount").app_class(col(3, "text-right"))),
                ),
            )
            .child(ui::table_body().children(INVOICES.iter().map(
                |&(invoice, status, amount, method)| {
                    ui::table_row()
                        .child(ui::table_cell(invoice).app_class(col(0, "font-medium")))
                        .child(ui::table_cell(status).app_class(col(1, "")))
                        .child(ui::table_cell(method).app_class(col(2, "")))
                        .child(ui::table_cell(amount).app_class(col(3, "text-right")))
                },
            )))
            .child(
                ui::table_footer().child(
                    ui::table_row()
                        .child(ui::table_cell("Total").app_class(cls("w-[582px]")))
                        .child(ui::table_cell("$2,500.00").app_class(col(3, "text-right"))),
                ),
            )
            .child(ui::table_caption("A list of your recent invoices.")),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A table: `table().child(table_header()..).child(table_body()..)`.
pub fn table() -> TableElement;
/// A table's rows of column headers.
pub fn table_header() -> TableHeaderElement;
/// A table's rows of data.
pub fn table_body() -> TableBodyElement;
/// A table's footer rows: a total.
pub fn table_footer() -> TableFooterElement;
/// A row of a table.
pub fn table_row() -> TableRowElement;
/// A column's header cell: `table_head("Invoice")`.
pub fn table_head(text: impl Into<SharedString>) -> TableHeadElement;
/// A cell: `table_cell("INV001")`.
pub fn table_cell(text: impl Into<SharedString>) -> TableCellElement;
/// A line under a table (place it last: shadcn's `caption-bottom`).
pub fn table_caption(caption: impl Into<SharedString>) -> TableCaptionElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from "nsh-shadcn";

const invoices = [
  { id: "INV001", status: "Paid", amount: "$250.00" },
  { id: "INV002", status: "Pending", amount: "$150.00" },
];

export function TableExample() {
  return (
    <Table>
      {/* A row is a flex row: give a column's cells the same width (or flex-1) to line them up. */}
      <TableCaption caption="A list of your recent invoices." />
      <TableHeader>
        <TableRow>
          <TableHead text="Invoice" class="w-[100px]" />
          <TableHead text="Status" class="flex-1" />
          <TableHead text="Amount" class="w-[120px] text-right" />
        </TableRow>
      </TableHeader>
      <TableBody>
        <Each of={invoices}>
          {(row) => (
            <TableRow>
              <TableCell text={row().id} class="w-[100px] font-medium" />
              <TableCell text={row().status} class="flex-1" />
              <TableCell text={row().amount} class="w-[120px] text-right" />
            </TableRow>
          )}
        </Each>
      </TableBody>
    </Table>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Table

shadcn's Table: rows of cells under a header, small text, as wide as its container.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### TableHeader

shadcn's TableHeader: the rows of column headers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### TableBody

shadcn's TableBody: the rows of data, the last without a border.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### TableFooter

shadcn's TableFooter: a muted row group under the body (a total).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What the part holds. |

### TableRow

shadcn's TableRow: cells side by side over a border, muted while hovered.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `selected` | `boolean` | `bool` | `false` | The row is selected (shadcn's `data-state="selected"`): a muted fill. |
| `children` | `JSX.Element` | `.child(..)` |  | Its cells. |

### TableHead

shadcn's TableHead: a column's header, 40 points tall.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The cell's text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text (a badge, a checkbox). |

### TableCell

shadcn's TableCell: 8 points of padding around its content.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The cell's text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text (a badge, a checkbox). |

### TableCaption

shadcn's TableCaption: a muted, centered line under the table (place it last).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `caption` | `string \| null` | `Option<SharedString>` |  | The caption. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the caption. |

## Where it differs from shadcn/ui in the browser

- `border-b` / `border-t` are `border-b border-border` / `border-t border-border` (shadcn's global `* { @apply border-border }`).
- The table's container (`relative w-full overflow-x-auto`) and the table are one view, `relative w-full text-sm`: NSH has no `overflow-x-auto` (a wide table goes in the app's horizontal `scroll()`), nor `caption-bottom` (the app places the caption last).
- `TableHeader`'s `[&_tr]:border-b` is the rows' own `border-b`.
- `TableBody`'s `[&_tr:last-child]:border-0` and `TableFooter`'s `[&>tr]:last:border-b-0` drop the last row's border: NSH cannot select the last child, so the group clips it (`overflow-hidden` around its rows, pulled up a point with `-mb-px`), which draws the same pixels.
- `TableRow`'s `data-[state=selected]:bg-muted` is the `selected` prop's; `has-aria-expanded:bg-muted/50` (a row holding an expanded control) is left out: NSH has no `:has()`.
- `TableHead` and `TableCell` are views, not table cells: `align-middle` centers their content with `justify-center` (they lay it out in a column). `[&:has([role=checkbox])]:pr-0` and `[&>[role=checkbox]]:translate-y-[2px]` are the app's `pr-0` and the checkbox's `translate-y-[2px]`.
- `TableCaption` adds `text-center`, the browser's own style of a `<caption>`.
