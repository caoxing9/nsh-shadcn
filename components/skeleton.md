# Skeleton

> Use to show a placeholder while content is loading. shadcn/ui's Skeleton for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/skeleton/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/skeleton.rs · shadcn/ui: https://ui.shadcn.com/docs/components/skeleton · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn skeleton() -> View {
    view()
        .gap_8()
        .child(section(
            "Demo",
            view()
                .app_class(cls("flex flex-row items-center space-x-4"))
                .child(ui::skeleton().app_class(cls("h-12 w-12 rounded-full")))
                .child(
                    view()
                        .app_class(cls("space-y-2"))
                        .child(ui::skeleton().app_class(cls("h-4 w-[250px]")))
                        .child(ui::skeleton().app_class(cls("h-4 w-[200px]"))),
                ),
        ))
        .child(section(
            "Card",
            view()
                .app_class(cls("flex flex-col space-y-3"))
                .child(ui::skeleton().app_class(cls("h-[125px] w-[250px] rounded-xl")))
                .child(
                    view()
                        .app_class(cls("space-y-2"))
                        .child(ui::skeleton().app_class(cls("h-4 w-[250px]")))
                        .child(ui::skeleton().app_class(cls("h-4 w-[200px]"))),
                ),
        ))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A placeholder while content loads, sized by the app: `skeleton().app_class("h-4 w-[250px]")`.
pub fn skeleton() -> SkeletonElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Skeleton } from "nsh-shadcn";

export function SkeletonExample() {
  return (
    <View class="flex-row items-center gap-4">
      <Skeleton class="size-12 rounded-full" />
      <View class="gap-2">
        <Skeleton class="h-4 w-[250px]" />
        <Skeleton class="h-4 w-[200px]" />
      </View>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Skeleton

shadcn's Skeleton: a pulsing block standing for content that loads. The app sizes and shapes it (`h-4 w-[250px]`, `size-12 rounded-full`).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | Content inside the placeholder (rarely any). |
