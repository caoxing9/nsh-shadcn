# Calendar

> A calendar component that allows users to select a date or a range of dates. shadcn/ui's Calendar for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/calendar/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/calendar.rs · shadcn/ui: https://ui.shadcn.com/docs/components/calendar · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn calendar_page() -> View {
    // June 12, 2025, and June 9 to 26: a month far from today, so the
    // pictures do not change with the day they are taken.
    let single = ui::calendar()
        .default_selected(ui::Date::Single(june(12)))
        .caption_layout(ui::CalendarCaptionLayout::Dropdown)
        .app_class(Some("rounded-md border border-border shadow-sm".into()));
    let range = ui::calendar()
        .mode(ui::CalendarMode::Range)
        .default_selected(ui::Date::Range(june(9), june(26)))
        .app_class(Some("rounded-lg border border-border".into()));
    view()
        .flex_row()
        .items_start()
        .gap_8()
        .child(example("Single", single))
        .child(example("Range", range))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A calendar to pick a date: `calendar().default_selected(date)`; `.mode(CalendarMode::Range)` for a range.
pub fn calendar() -> CalendarElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Calendar, type CalendarValue } from "nsh-shadcn";

export function CalendarExample() {
  // ISO dates; with `mode="range"`, `[start, end]`.
  const date = signal<CalendarValue>("2026-10-28");
  return (
    <Calendar
      mode="single"
      selected={date()}
      onSelect={(e) => date.set(e.selected)}
      captionLayout="dropdown"
      class="rounded-md border border-border shadow-sm"
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Calendar

shadcn's Calendar: a month to pick a date or a range of dates from.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `mode` | `"single" \| "range"` | `CalendarMode` | `"single"` | `single` (a date) or `range` (a start and an end). |
| `selected` | `CalendarValue` | `CalendarValue` |  | The selected date or range (controlled, react-day-picker's `selected`): the app owns it and sets it in `on_select`. Left out, the calendar keeps its own, from `default_selected`. |
| `defaultSelected` | `string ("2026-10-28")` | `Date` |  | The selected date or range at first, while `selected` is not set (react-day-picker's `defaultSelected`). |
| `defaultMonth` | `string ("2026-10") \| null` | `Option<CalendarMonth>` |  | The month shown at first while nothing is selected, as a date in it (react-day-picker's `defaultMonth`, `CalendarMonth(date)`; default: today's month). A selection's month comes first. |
| `captionLayout` | `"label" \| "dropdown"` | `CalendarCaptionLayout` | `"label"` | `label` ("June 2025", the default) or `dropdown`. |
| `showOutsideDays` | `boolean` | `bool` | `true` | The days of the months around fill the first and last weeks (default true). |
| `numberOfMonths` | `number` | `u32` | `1` | How many months show side by side. |
| `weekStartsOn` | `number` | `u32` |  | The day the weeks start on, `0` Sunday. |
| `disabledMatcher` | `DateMatcher \| null` | `Option<Matcher>` |  | The dates that cannot be picked (react-day-picker's `disabled`). |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `(e: { selected: string ("2026-10-28") }) => void` | `.on_select(\|selected: &Date\| ..)` | A date, or a range's end, was picked (react-day-picker's `onSelect`). |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** A calendar's value: an ISO date (`"2026-10-28"`), `[start, end]` for a range (either `null` while unset), `null` for none. */
export type CalendarValue = string | [string | null, string | null] | null;

/** The dates a calendar does not let the user pick: days of the week (`[0, 6]`, Sunday 0), the days before `before` and after `after`, the days `from` `to` (inclusive), or a function of an ISO date (called once per shown date, in the next JS turn, and not again for that date: the same date, the same answer). */
export type DateMatcher = number[] | { before?: string | null; after?: string | null } | { from?: string | null; to?: string | null } | ((date: string) => boolean);
```

## Where it differs from shadcn/ui in the browser

- `--cell-size` (`--spacing(8)`) is written out: `size-8`, `h-8`, `min-w-8`.
- `nsh_base` gives every item one class (`itemClass`): a day cell's classes (react-day-picker's `day`, `today`, `outside`, `range_*`) are its `data-today:`, `data-outside:`, `data-range-*:` and `selected:` classes, and what is inside each item (the day's button, a weekday's label, the arrows, the caption) is drawn by kind, with `group-*:` classes for the cell's states (`group-hover:` for the ghost button's `hover:`, `group-selected:` for `data-[selected-single=true]:`).
- The header is `nsh_base`'s row of Previous, the caption and Next (react-day-picker's `nav` is placed over the caption): the arrows go to its ends with `first:mr-auto` / `last:ml-auto`, the caption between. With several months each month's caption ("January 2022", `nsh_base`'s month title, no toggles) takes an equal share of the row between the arrows (a typed width: the months' `size-8` days and `gap-4`, less the arrows), so it sits near the middle of its month rather than exactly over it.
- The caption's month and year are `nsh_base`'s toggles, which open its month and year views (react-day-picker's caption is a label); with `caption_layout="dropdown"` they are drawn as shadcn's dropdowns (`dropdown_root`, `caption_label`), and they open those views in place of a native `<select>`.
- `nsh_base` gives the weekdays' row the weeks' class (`mt-2 flex w-full`, its `flex` left out: `nsh_base` lays the rows out and hides the weeks a month does not use); the month's `-mt-2` takes the weekdays' margin back.
- The weekday's `text-[0.8rem]` inherits the page's `leading-normal` in a browser; here it says so.
- The month and year views (`nsh_base`'s, not react-day-picker's) are drawn as ghost buttons, the shown one `bg-primary`.
- `showOutsideDays={false}` hides them (`data-outside:invisible`).
