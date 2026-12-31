# Tooltip

> A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it. shadcn/ui's Tooltip for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/tooltip/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/tooltip.rs · shadcn/ui: https://ui.shadcn.com/docs/components/tooltip · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn tooltip() -> View {
    centered().child(
        ui::tooltip()
            .trigger(ui::button("Hover").outline())
            .child(ui::tooltip_content("Add to library")),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A tooltip: `tooltip().trigger(button("Hover").outline()).child(tooltip_content("Add to library"))`.
pub fn tooltip() -> TooltipElement;
/// What a `tooltip` says, in its bubble.
pub fn tooltip_content(text: impl Into<SharedString>) -> TooltipContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Button, Tooltip, TooltipContent } from "nsh-shadcn";

export function TooltipExample() {
  return (
    <Tooltip trigger={<Button label="Hover" variant="outline" />}>
      <TooltipContent text="Add to library" />
    </Tooltip>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Tooltip

shadcn's Tooltip: a label shown by its trigger while the pointer rests on it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Shown (controlled): the app owns the value and changes it in `on_open_change`. Without it the tooltip keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Shown at first, while `open` is not set. |
| `delayDuration` | `number` | `f64` |  | Milliseconds the pointer rests on the trigger before it shows (default 0, shadcn's `TooltipProvider`'s). |
| `side` | `Placement` | `Placement` | `top` | The side of the trigger it goes on (default `top`). |
| `align` | `Align` | `Align` |  | How it lines up with the trigger (default `center`). |
| `sideOffset` | `number` | `f32` |  | The gap between the trigger and the tooltip's arrow, in points (default 0). |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What it describes (shadcn's `TooltipTrigger asChild`). |
| `children` | `JSX.Element` | `.child(..)` |  | The `TooltipContent`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to show or hide: set `open` to follow it. |

### TooltipContent

shadcn's TooltipContent: the bubble and its arrow.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | What it says. |
| `children` | `JSX.Element` | `.child(..)` |  | Other content, after the text. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** How an overlay lines up with its anchor along the side it is on (`align`), as `gpui-base`'s `Align`: `start` and `end` follow the layout direction above or below the anchor. */
export type Align = "start" | "center" | "end";

/** The side of the anchor an overlay goes on (`placement`), as `gpui-base`'s `Placement`. */
export type Placement = "top" | "bottom" | "left" | "right";
```

## Where it differs from shadcn/ui in the browser

- `animate-in fade-in-0 zoom-in-95 data-[side=…]:slide-in-from-…-2` and the `animate-out` classes are tw-animate-css's: they are the tooltip's starting and ending looks, with a 150 ms transition between them (`super::motion`), scaled about the side facing the trigger.
- The arrow (Radix's `TooltipPrimitive.Arrow`, an SVG Radix places in a span at the content's edge) is a view of the content: its classes `size-2.5 rotate-45 rounded-[2px] bg-foreground`, and where Radix's span and `translate-y-[calc(-50%_-_2px)]` put it written out as `absolute` offsets (NSH has no `calc()` in translations); `fill-*` paints the SVG, which it is not.
- `side`, `align` and `side_offset`, which shadcn gives `TooltipContent`, are the root's props; Radix adds the arrow's height (5) to the offset, and so does this.
