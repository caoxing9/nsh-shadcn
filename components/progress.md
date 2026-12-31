# Progress

> Displays an indicator showing the completion progress of a task, typically displayed as a progress bar. shadcn/ui's Progress for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/progress/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/progress.rs · shadcn/ui: https://ui.shadcn.com/docs/components/progress · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn progress() -> View {
    let value = signal(13.0_f32);
    set_timeout(std::time::Duration::from_millis(500), move || {
        value.set(66.0)
    });
    view().child(ui::progress(13.0).value(value).app_class(cls("w-[60%]")))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A progress bar at `value` percent.
pub fn progress(value: f32) -> ProgressElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Progress } from "nsh-shadcn";

export function ProgressExample() {
  return (
    <Progress value={66} class="w-[60%]" accessibilityLabel="Upload" />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Progress

shadcn's Progress: an 8-point bar filling with the value.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `number` | `f32` |  | How far the work is, from 0 to 100. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: what is in progress. |
