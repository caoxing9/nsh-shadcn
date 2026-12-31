# Popover

> Displays rich content in a portal, triggered by a button. shadcn/ui's Popover for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/popover/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/popover.rs · shadcn/ui: https://ui.shadcn.com/docs/components/popover · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn popover() -> View {
    centered().child(
        ui::popover().trigger(ui::button("Open popover").outline()).child(
            ui::popover_content().app_class(cls("w-80")).child(
                view()
                    .app_class(cls("grid gap-4"))
                    .child(
                        view()
                            .app_class(cls("space-y-2"))
                            .child(text("Dimensions").app_class(cls("leading-none font-medium")))
                            .child(
                                text("Set the dimensions for the layer.")
                                    .app_class(cls("text-sm text-muted-foreground")),
                            ),
                    )
                    .child(
                        view()
                            .app_class(cls("grid gap-2"))
                            .child(dimension("Width", "100%"))
                            .child(dimension("Max. width", "300px"))
                            .child(dimension("Height", "25px"))
                            .child(dimension("Max. height", "none")),
                    ),
            ),
        ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A popover: `popover().trigger(button("Open").outline()).child(popover_content()…)`.
pub fn popover() -> PopoverElement;
/// The card a `popover` shows.
pub fn popover_content() -> PopoverContentElement;
/// A title over a description, in a popover.
pub fn popover_header() -> PopoverHeaderElement;
/// A popover's title.
pub fn popover_title(text: impl Into<SharedString>) -> PopoverTitleElement;
/// A popover's description.
pub fn popover_description(text: impl Into<SharedString>) -> PopoverDescriptionElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Button, Input, Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle } from "nsh-shadcn";

export function PopoverExample() {
  return (
    <Popover align="start" trigger={<Button label="Open popover" variant="outline" />}>
      <PopoverContent class="w-80">
        <PopoverHeader>
          <PopoverTitle text="Dimensions" />
          <PopoverDescription text="Set the dimensions for the layer." />
        </PopoverHeader>
        <Input defaultValue="100%" accessibilityLabel="Width" />
      </PopoverContent>
    </Popover>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Popover

shadcn's Popover: rich content in a portal, next to its trigger.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns the value and changes it in `on_open_change`. Without it the popover keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `side` | `Placement` | `Placement` |  | The side of the trigger it goes on (default `bottom`). |
| `align` | `Align` | `Align` |  | How it lines up with the trigger (default `center`). |
| `sideOffset` | `number` | `f32` | `4` | The gap between the trigger and the popover, in points (default 4). |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What opens it (shadcn's `PopoverTrigger asChild`): pressing it toggles the popover, which is placed against it. |
| `children` | `JSX.Element` | `.child(..)` |  | The `PopoverContent`, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to open or close (the trigger, a press outside, Escape): set `open` to follow it. |

### PopoverContent

shadcn's PopoverContent: the card the popover shows.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### PopoverHeader

shadcn's PopoverHeader: a title over a description.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### PopoverTitle

shadcn's PopoverTitle.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### PopoverDescription

shadcn's PopoverDescription.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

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
- The animation classes (`data-[state=open]:animate-in fade-in-0 zoom-in-95 data-[side=…]:slide-in-from-…-2`, and out) are tw-animate-css's: they are the popup's starting and ending looks, with a 150 ms transition between them (`super::motion`); the `origin-(--radix-popover-content-transform-origin)` is the side facing the trigger (`origin-top` below it, …).
- `align`, `side` and `side_offset`, which shadcn gives `PopoverContent`, are the root's props: the root places the popup.
- `text-base` is added to the content: a portal's content inherits the page body's text (the browser's 16 px, on Tailwind's base line height 1.5), which NSH's text, 14 points by default, does not have.
