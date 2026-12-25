# Hover Card

> For sighted users to preview content available behind a link. shadcn/ui's Hover Card for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/hover-card/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/hover_card.rs · shadcn/ui: https://ui.shadcn.com/docs/components/hover-card · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn hover_card() -> View {
    centered().child(
        ui::hover_card().trigger(ui::button("@nextjs").link()).child(
            ui::hover_card_content().app_class(cls("w-80")).child(
                view()
                    .app_class(cls("flex justify-between gap-4"))
                    // shadcn's Avatar with its fallback (the image is not
                    // loaded: it would come from the network).
                    .child(
                        view()
                            .app_class(cls(
                                "relative flex size-8 shrink-0 overflow-hidden rounded-full select-none",
                            ))
                            .child(
                                view()
                                    .app_class(cls(
                                        "flex size-full items-center justify-center rounded-full \
                                         bg-muted text-sm text-muted-foreground",
                                    ))
                                    .child(text("VC")),
                            ),
                    )
                    .child(
                        // `shrink`: NSH's views do not shrink by default (CSS's
                        // do), so the column would keep its text on one line
                        // past the card.
                        view()
                            .app_class(cls("space-y-1 shrink"))
                            .child(text("@nextjs").app_class(cls("text-sm font-semibold")))
                            .child(
                                text("The React Framework – created and maintained by @vercel.")
                                    .app_class(cls("text-sm")),
                            )
                            .child(
                                text("Joined December 2021")
                                    .app_class(cls("text-xs text-muted-foreground")),
                            ),
                    ),
            ),
        ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A hover card: `hover_card().trigger(button("@nextjs").link()).child(hover_card_content()…)`.
pub fn hover_card() -> HoverCardElement;
/// The card a `hover_card` shows.
pub fn hover_card_content() -> HoverCardContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text } from "nsh";
import { Button, HoverCard, HoverCardContent } from "nsh-shadcn";

export function HoverCardExample() {
  return (
    <HoverCard openDelay={300} trigger={<Button label="@nextjs" variant="link" />}>
      <HoverCardContent class="w-80">
        <Text class="text-sm font-semibold">@nextjs</Text>
        <Text class="text-sm">The React Framework, created and maintained by @vercel.</Text>
      </HoverCardContent>
    </HoverCard>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### HoverCard

shadcn's HoverCard: a preview of what its trigger points at, shown while the pointer rests on it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns the value and changes it in `on_open_change`. Without it the card keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `openDelay` | `number` | `f64` | `700` | Milliseconds the pointer rests on the trigger before the card opens (default 700). |
| `closeDelay` | `number` | `f64` | `300` | Milliseconds the pointer is away before it closes (default 300). |
| `side` | `Placement` | `Placement` |  | The side of the trigger it goes on (default `bottom`). |
| `align` | `Align` | `Align` |  | How it lines up with the trigger (default `center`). |
| `sideOffset` | `number` | `f32` | `4` | The gap between the trigger and the card, in points (default 4). |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What it previews (shadcn's `HoverCardTrigger asChild`). |
| `children` | `JSX.Element` | `.child(..)` |  | The `HoverCardContent`, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to open or close: set `open` to follow it. |

### HoverCardContent

shadcn's HoverCardContent: the card.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it shows. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** How an overlay lines up with its anchor along the side it is on (`align`), as `gpui-base`'s `Align`: `start` and `end` follow the layout direction above or below the anchor. */
export type Align = "start" | "center" | "end";

/** The side of the anchor an overlay goes on (`placement`), as `gpui-base`'s `Placement`. */
export type Placement = "top" | "bottom" | "left" | "right";
```

## Where it differs from shadcn/ui in the browser

- `border` is `border border-border`.
- The animation classes are tw-animate-css's: they are the popup's starting and ending looks, with a 150 ms transition (`super::motion`), scaled about the side facing the trigger.
- `align`, `side` and `side_offset`, which shadcn gives `HoverCardContent`, are the root's props: the root places the card.
- `text-base` is added to the content: a portal's content inherits the page body's text (the browser's 16 px, on Tailwind's base line height 1.5), which NSH's text, 14 points by default, does not have.
