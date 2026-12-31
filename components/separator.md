# Separator

> Visually or semantically separates content. shadcn/ui's Separator for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/separator/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/separator.rs · shadcn/ui: https://ui.shadcn.com/docs/components/separator · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn separator() -> View {
    view()
        .child(
            view()
                .app_class(cls("space-y-1"))
                .child(text("Radix Primitives").app_class(cls("text-sm leading-none font-medium")))
                .child(
                    text("An open-source UI component library.")
                        .app_class(cls("text-sm text-muted-foreground")),
                ),
        )
        .child(ui::separator().app_class(cls("my-4")))
        .child(
            view()
                .app_class(cls("flex h-5 items-center space-x-4 text-sm"))
                .child(text("Blog"))
                .child(ui::separator().vertical())
                .child(text("Docs"))
                .child(ui::separator().vertical())
                .child(text("Source")),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A horizontal separator; `.vertical()` for a vertical one.
pub fn separator() -> SeparatorElement;
// SeparatorElement: .vertical()
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text, View } from "nsh";
import { Separator } from "nsh-shadcn";

export function SeparatorExample() {
  return (
    <View class="gap-4">
      <Text class="text-sm">Above</Text>
      <Separator />
      <View class="h-5 flex-row items-center gap-4">
        <Text class="text-sm">Blog</Text>
        <Separator orientation="vertical" />
        <Text class="text-sm">Docs</Text>
      </View>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Separator

shadcn's Separator: a one-point line in the border color.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"horizontal" \| "vertical"` | `SeparatorOrientation` | `"horizontal"` | `horizontal` or `vertical`. |
| `decorative` | `boolean` | `bool` | `true` | Purely visual (the default): hidden from screen readers. |
