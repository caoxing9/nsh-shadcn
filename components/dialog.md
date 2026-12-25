# Dialog

> A window overlaid on either the primary window or another dialog window, rendering the content underneath inert. shadcn/ui's Dialog for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/dialog/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/dialog.rs · shadcn/ui: https://ui.shadcn.com/docs/components/dialog · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn dialog() -> View {
    centered().child(
        ui::dialog().trigger(ui::button("Open Dialog").outline()).child(
            ui::dialog_content()
                .app_class(cls("sm:max-w-[425px]"))
                .child(
                    ui::dialog_header()
                        .child(ui::dialog_title("Edit profile"))
                        .child(ui::dialog_description(
                            "Make changes to your profile here. Click save when you're done.",
                        )),
                )
                .child(
                    view()
                        .app_class(cls("grid gap-4"))
                        .child(field("Name", "Pedro Duarte"))
                        .child(field("Username", "@peduarte")),
                )
                .child(
                    ui::dialog_footer()
                        .child(ui::dialog_close(ui::button("Cancel").outline()))
                        .child(ui::button("Save changes")),
                ),
        ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A dialog: `dialog().trigger(button("Open").outline()).child(dialog_content()…)`.
pub fn dialog() -> DialogElement;
/// The window of a `dialog`: its header, body and footer as children.
pub fn dialog_content() -> DialogContentElement;
/// The title and description of a dialog, stacked.
pub fn dialog_header() -> DialogHeaderElement;
/// The actions of a dialog.
pub fn dialog_footer() -> DialogFooterElement;
/// A dialog's title: `dialog_title("Edit profile")`.
pub fn dialog_title(text: impl Into<SharedString>) -> DialogTitleElement;
/// A dialog's description, under its title.
pub fn dialog_description(text: impl Into<SharedString>) -> DialogDescriptionElement;
/// `button` closes the dialog it is in when pressed: `dialog_close(button("Cancel").outline())`.
pub fn dialog_close(button: impl IntoElement) -> DialogCloseElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import {
  Button,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Input,
} from "nsh-shadcn";

export function DialogExample() {
  // Leave `open` out when nothing but the trigger and the close buttons moves it.
  const open = signal(false);
  return (
    <Dialog
      open={open()}
      onOpenChange={(e) => open.set(e.open)}
      trigger={<Button label="Edit profile" variant="outline" />}
    >
      <DialogContent class="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle text="Edit profile" />
          <DialogDescription text="Click save when you're done." />
        </DialogHeader>
        <Input defaultValue="Pedro Duarte" accessibilityLabel="Name" />
        <DialogFooter>
          <DialogClose button={<Button label="Cancel" variant="outline" />} />
          <Button label="Save changes" onPress={() => open.set(false)} />
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Dialog

shadcn's Dialog: a window over the page, over a dimmed overlay.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns the value and changes it in `on_open_change`. Without it the dialog keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What opens it (shadcn's `DialogTrigger asChild`): pressing the app's element toggles the dialog. |
| `children` | `JSX.Element` | `.child(..)` |  | The `DialogContent`, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to open or close (the trigger, the overlay, Escape, a close button): set `open` to follow it. |

### DialogContent

shadcn's DialogContent: the card in the middle of the window.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `showCloseButton` | `boolean` | `bool` | `true` | The close button in the top right corner (default true). |
| `children` | `JSX.Element` | `.child(..)` |  | The header, the body and the footer. |

### DialogHeader

shadcn's DialogHeader: the title over the description.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The title and the description. |

### DialogFooter

shadcn's DialogFooter: the actions, at the end of a row from the `sm:` breakpoint, stacked (the first at the bottom) below it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `showCloseButton` | `boolean` | `bool` | `false` | An outline "Close" button after the children (default false). |
| `children` | `JSX.Element` | `.child(..)` |  | The actions. |

### DialogTitle

shadcn's DialogTitle: it names the dialog for screen readers too.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### DialogDescription

shadcn's DialogDescription: muted text under the title, the dialog's description for screen readers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### DialogClose

shadcn's DialogClose: pressing its button closes the dialog.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `button` | `JSX.Element` | `Option<Slot>` |  | The app's element that closes the dialog when pressed (shadcn's `DialogClose asChild`): a button. |

## Where it differs from shadcn/ui in the browser

- `border` is `border border-border` (NSH has no global border color).
- The `data-[state=open|closed]:animate-in / animate-out fade-* zoom-*` classes and `duration-200` are tw-animate-css keyframes, which NSH does not have: the modal layer fades in and out as a whole (`ModalAnimation::Fade`), overlay and content together, without the content's `zoom-in-95`.
- `max-w-[calc(100%-2rem)]`: NSH has no `calc()` in sizes; at the `sm:` breakpoint and above (640 points) `sm:max-w-lg` takes its place anyway.
- `fixed top-[50%] left-[50%] translate-x-[-50%] translate-y-[-50%]`: the content is centered by a `fixed inset-0 flex items-center justify-center p-4` box around it instead. NSH's translate moves what is drawn, not the laid-out box that presses reach, so the lower half of a dialog taller than half the window was drawn but not pressable.
- The close button's `[&_svg]:…` size its icon: the icon takes `size-4`. Its `data-[state=open]:…` classes never match in shadcn (Radix's `Close` has no `data-state`) and are left out.
- `DialogOverlay` is drawn by the root, under the content, rather than by `DialogContent`: the content is the modal's own part, so the app's classes on it (`.app_class("sm:max-w-[425px]")`) style the card.
- `fixed` boxes are fixed to the modal layer, which covers the window.
- `text-base` is added to the content: a portal's content inherits the page body's text (the browser's 16 px, on Tailwind's base line height 1.5), which NSH's text, 14 points by default, does not have.
