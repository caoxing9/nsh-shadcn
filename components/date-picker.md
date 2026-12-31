# Date Picker

> A date picker component with range and presets. shadcn/ui's Date Picker for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/date-picker/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/mod.rs · shadcn/ui: https://ui.shadcn.com/docs/components/date-picker · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

No component of its own, as in shadcn/ui: it is made of [popover](https://caoxing9.github.io/nsh-shadcn/components/popover.md) and [calendar](https://caoxing9.github.io/nsh-shadcn/components/calendar.md).

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn date_picker_page() -> View {
    view()
        .gap_8()
        .child(
            view()
                .flex_row()
                .items_start()
                .gap_8()
                .child(example("Date Picker", date_picker_demo()))
                .child(example("Date Range Picker", date_picker_with_range())),
        )
        .child(example("With Presets", date_picker_with_presets()))
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Button, Calendar, Popover, PopoverContent } from "nsh-shadcn";

export function DatePickerExample() {
  const open = signal(false);
  const date = signal<string | null>(null);
  return (
    <Popover
      open={open()}
      onOpenChange={(e) => open.set(e.open)}
      align="start"
      trigger={<Button label={date() ?? "Pick a date"} icon="calendar" variant="outline" class="w-[240px] justify-start" />}
    >
      <PopoverContent class="w-auto p-0">
        <Calendar
          selected={date()}
          onSelect={(e) => {
            date.set(typeof e.selected === "string" ? e.selected : null);
            open.set(false);
          }}
        />
      </PopoverContent>
    </Popover>
  );
}
```
