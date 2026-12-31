# Scroll Area

> Augments native scroll functionality for custom, cross-browser styling. shadcn/ui's Scroll Area for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/scroll-area/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/scroll_area.rs · shadcn/ui: https://ui.shadcn.com/docs/components/scroll-area · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn scroll_area_page() -> View {
    let mut tags = div("p-4").child(span("Tags", "mb-4 text-sm leading-none font-medium"));
    for i in (1..=50).rev() {
        tags = tags
            .child(span(format!("v1.2.0-beta.{i}"), "text-sm"))
            .child(div("shrink-0 bg-border h-px w-full my-2"));
    }
    let mut works = div("flex w-max flex-row gap-4 p-4");
    for artist in ["Ornella Binni", "Tom Byrom", "Vladimir Malyavko"] {
        works = works.child(
            div("shrink-0")
                .child(
                    div("overflow-hidden rounded-md")
                        .child(
                            div("flex h-[400px] w-[300px] items-center justify-center bg-muted")
                                .child(ui::icon(ui::IconName::Image).app_class(Some(
                                    "size-8 text-muted-foreground".into(),
                                ))),
                        ),
                )
                .child(
                    span("Photo by ", "pt-2 text-xs text-muted-foreground")
                        .child(span(artist, "font-semibold text-foreground")),
                ),
        );
    }
    view()
        .flex_row()
        .items_start()
        .gap_8()
        .child(
            ui::scroll_area()
                .app_class(Some("h-72 w-48 rounded-md border border-border".into()))
                .child(tags),
        )
        .child(
            ui::scroll_area()
                .horizontal()
                .app_class(Some("w-96 rounded-md border border-border whitespace-nowrap".into()))
                .child(works),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A scroll area: `scroll_area().app_class("h-72 w-48 rounded-md border")`.
pub fn scroll_area() -> ScrollAreaElement;
// ScrollAreaElement: .horizontal()
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text, View } from "nsh";
import { ScrollArea } from "nsh-shadcn";

const tags = Array.from({ length: 50 }, (_, i) => `v1.2.0-beta.${50 - i}`);

export function ScrollAreaExample() {
  return (
    <ScrollArea class="h-72 w-48 rounded-md border border-border">
      <View class="p-4">
        <Each of={tags}>{(tag) => <Text class="py-2 text-sm">{tag()}</Text>}</Each>
      </View>
    </ScrollArea>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### ScrollArea

shadcn's ScrollArea: content that scrolls, with a thin bar of shadcn's look.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"vertical" \| "horizontal"` | `ScrollAreaOrientation` | `"vertical"` | `vertical` (the default) or `horizontal`. |
| `scrollType` | `"auto" \| "always" \| "scroll" \| "hover"` | `ScrollAreaType` | `"hover"` | When the bar shows: `hover` (the default), `scroll`, `auto` or `always` (Radix's `type`). |
| `children` | `JSX.Element` | `.child(..)` |  | What scrolls. |

### ScrollBar

shadcn's ScrollBar: the bar of its `ScrollArea`, which draws it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"vertical" \| "horizontal"` | `ScrollAreaOrientation` | `"vertical"` | `vertical` (on the right) or `horizontal` (at the bottom). |

## Where it differs from shadcn/ui in the browser

- Radix places the bar with inline styles (`position: absolute; top: 0; right: 0; bottom: 0`, `overflow: hidden` on the root); those are classes here (`absolute inset-y-0 right-0`, `overflow-hidden`).
- The viewport's `rounded-[inherit]` is the root's clip.
- A scroll view scrolls along one axis: shadcn's `<ScrollBar orientation="horizontal" />` child is the area's `orientation="horizontal"`, which scrolls sideways and draws that bar. The area draws its bar itself; the app adds none.
- Radix's `type` is `scroll_type`; `hover` (the default) shows the bar while the pointer is over the area or it scrolls.
- `transition-[color,box-shadow]` (NSH has no arbitrary transition properties) is `transition`, which animates colors and shadows.
- `touch-none` is left out: the bar claims the touches on it itself.
- Radix's thumb is at least 18 points long (`min_thumb_length`).
