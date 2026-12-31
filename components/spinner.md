# Spinner

> An indicator that can be used to show a loading state. shadcn/ui's Spinner for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/spinner/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/spinner.rs · shadcn/ui: https://ui.shadcn.com/docs/components/spinner · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn spinner() -> View {
    view()
        .gap_8()
        .child(section(
            "Demo",
            view()
                .app_class(cls("flex w-full max-w-xs flex-col gap-4"))
                .child(
                    ui::item()
                        .muted()
                        .child(ui::item_media().child(ui::spinner()))
                        .child(ui::item_content().child(
                            ui::item_title("Processing payment...").app_class(cls("line-clamp-1")),
                        ))
                        .child(
                            ui::item_content()
                                .app_class(cls("flex-none justify-end"))
                                .child(text("$100.00").app_class(cls("text-sm tabular-nums"))),
                        ),
                ),
        ))
        .child(section(
            "Sizes",
            row()
                .gap_6()
                .child(ui::spinner().app_class(cls("size-3")))
                .child(ui::spinner().app_class(cls("size-4")))
                .child(ui::spinner().app_class(cls("size-6")))
                .child(ui::spinner().app_class(cls("size-8"))),
        ))
        .child(section(
            "Button",
            row()
                .gap_4()
                .child(spinner_button("Loading...", ui::ButtonVariant::Default))
                .child(spinner_button("Please wait", ui::ButtonVariant::Outline))
                .child(spinner_button("Processing", ui::ButtonVariant::Secondary)),
        ))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A spinner: a 16-point `loader-circle` turning.
pub fn spinner() -> SpinnerElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Spinner } from "nsh-shadcn";

export function SpinnerExample() {
  return (
    <View class="flex-row items-center gap-4">
      <Spinner />
      <Spinner class="size-8 text-blue-500" accessibilityLabel="Loading results" />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Spinner

shadcn's Spinner: a 16-point circle turning, in the text color around it. Size it as shadcn does, with `.app_class("size-8")`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (default "Loading"). |
