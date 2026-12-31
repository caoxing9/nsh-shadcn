# Aspect Ratio

> Displays content within a desired ratio. shadcn/ui's Aspect Ratio for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/aspect-ratio/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/aspect_ratio.rs · shadcn/ui: https://ui.shadcn.com/docs/components/aspect-ratio · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn aspect_ratio() -> View {
    view().child(
        ui::aspect_ratio(16.0 / 9.0)
            .app_class(cls("rounded-lg bg-muted"))
            .child(
                image(ImageSrc::from(PHOTO))
                    .accessible(true)
                    .role(AccessibilityRole::Image)
                    .label("Photo by Drew Beamer")
                    .app_class(cls(
                        "absolute inset-0 h-full w-full rounded-lg object-cover dark:brightness-[0.2] dark:grayscale",
                    )),
            ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Content at a width-to-height `ratio`: `aspect_ratio(16.0 / 9.0).child(..)`.
pub fn aspect_ratio(ratio: f32) -> AspectRatioElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text, View } from "nsh";
import { AspectRatio } from "nsh-shadcn";

export function AspectRatioExample() {
  return (
    <View class="w-[320px]">
      <AspectRatio ratio={16 / 9} class="rounded-lg bg-muted">
        <Text class="p-4 text-sm text-muted-foreground">16 : 9</Text>
      </AspectRatio>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### AspectRatio

shadcn's AspectRatio: content at a width-to-height ratio.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `ratio` | `number` | `f32` | `1` | Width over height: `16.0 / 9.0` (default 1, a square). |
| `children` | `JSX.Element` | `.child(..)` |  | The content, laid out over the box (`absolute inset-0` or `size-full`). |
