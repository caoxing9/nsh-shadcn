# Sheet

> Extends the Dialog component to display content that complements the main content of the screen. shadcn/ui's Sheet for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/sheet/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/sheet.rs · shadcn/ui: https://ui.shadcn.com/docs/components/sheet · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn sheet() -> View {
    centered()
        .child(
            ui::sheet()
                .trigger(ui::button("Open").outline())
                .child(sheet_content(ui::SheetSide::Right)),
        )
        .child(
            view()
                .app_class(cls("grid grid-cols-2 gap-2"))
                .child(sheet_side(ui::SheetSide::Top, "top"))
                .child(sheet_side(ui::SheetSide::Right, "right"))
                .child(sheet_side(ui::SheetSide::Bottom, "bottom"))
                .child(sheet_side(ui::SheetSide::Left, "left")),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A sheet: `sheet().trigger(button("Open").outline()).child(sheet_content()…)`.
pub fn sheet() -> SheetElement;
/// The panel of a `sheet` (on the right; `.side(..)`).
pub fn sheet_content() -> SheetContentElement;
// SheetContentElement: .top() .bottom() .left()
/// The title and description of a sheet.
pub fn sheet_header() -> SheetHeaderElement;
/// The actions of a sheet, at its end.
pub fn sheet_footer() -> SheetFooterElement;
/// A sheet's title.
pub fn sheet_title(text: impl Into<SharedString>) -> SheetTitleElement;
/// A sheet's description.
pub fn sheet_description(text: impl Into<SharedString>) -> SheetDescriptionElement;
/// `button` closes the sheet it is in when pressed.
pub fn sheet_close(button: impl IntoElement) -> SheetCloseElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import {
  Button,
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
} from "nsh-shadcn";

export function SheetExample() {
  return (
    <Sheet trigger={<Button label="Open" variant="outline" />}>
      <SheetContent side="right">
        <SheetHeader>
          <SheetTitle text="Edit profile" />
          <SheetDescription text="Make changes to your profile here." />
        </SheetHeader>
        <SheetFooter>
          <SheetClose button={<Button label="Close" variant="outline" />} />
        </SheetFooter>
      </SheetContent>
    </Sheet>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Sheet

shadcn's Sheet: a panel that slides in from an edge of the window.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns the value and changes it in `on_open_change`. Without it the sheet keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What opens it (shadcn's `SheetTrigger asChild`). |
| `children` | `JSX.Element` | `.child(..)` |  | The `SheetContent`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to open or close (the trigger, the overlay, Escape, a close button): set `open` to follow it. |

### SheetContent

shadcn's SheetContent: the panel.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `side` | `"top" \| "right" \| "bottom" \| "left"` | `SheetSide` | `"right"` | `top`, `right`, `bottom` or `left`. |
| `showCloseButton` | `boolean` | `bool` | `true` | The close button in the top right corner (default true). |
| `class` | `string \| null` | `Option<SharedString>` |  | The app's classes for the panel, after shadcn's (its `className`). |
| `children` | `JSX.Element` | `.child(..)` |  | The header, the body and the footer, made on each opening. |

### SheetHeader

shadcn's SheetHeader: the title over the description.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### SheetFooter

shadcn's SheetFooter: the actions, stacked at the bottom of the panel.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### SheetTitle

shadcn's SheetTitle: it names the sheet for screen readers too.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### SheetDescription

shadcn's SheetDescription.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### SheetClose

shadcn's SheetClose: pressing its button closes the sheet.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `button` | `JSX.Element` | `Option<Slot>` |  | The app's element that closes the sheet when pressed (shadcn's `SheetClose asChild`). |

## Where it differs from shadcn/ui in the browser

- `pt-`/`pb-[env(safe-area-inset-*)]` keep the content clear of a phone's status bar and home indicator; they are zero elsewhere.
- `border-l` / `-r` / `-t` / `-b` name their color (`border-border`).
- The `data-[state=…]:animate-* slide-* duration-*` classes are tw-animate-css's: the panel's slide and the overlay's fade are `nsh_base::Sheet`'s motion (`SheetMotion`), on its own timing rather than 500 ms in and 300 ms out.
- `SheetContent`'s box is the sheet's panel, which the core places: the app's classes for it (shadcn's `className`, `w-[400px]`) go in its `class` prop.
- The close button's `data-[state=open]:bg-secondary` never matches in shadcn (Radix's `Close` has no `data-state`) and is left out.
- `text-base` is added to the content: a portal's content inherits the page body's text (the browser's 16 px, on Tailwind's base line height 1.5), which NSH's text, 14 points by default, does not have.
