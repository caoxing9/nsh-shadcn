# Alert Dialog

> A modal dialog that interrupts the user with important content and expects a response. shadcn/ui's Alert Dialog for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/alert-dialog/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/alert_dialog.rs · shadcn/ui: https://ui.shadcn.com/docs/components/alert-dialog · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn alert_dialog() -> View {
    centered().child(
        ui::alert_dialog().trigger(ui::button("Show Dialog").outline()).child(
            ui::alert_dialog_content()
                .child(
                    ui::alert_dialog_header()
                        .child(ui::alert_dialog_title("Are you absolutely sure?"))
                        .child(ui::alert_dialog_description(
                            "This action cannot be undone. This will permanently delete your \
                             account and remove your data from our servers.",
                        )),
                )
                .child(
                    ui::alert_dialog_footer()
                        .child(ui::alert_dialog_cancel("Cancel"))
                        .child(ui::alert_dialog_action("Continue")),
                ),
        ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// An alert dialog: `alert_dialog().trigger(button("Delete")).child(alert_dialog_content()…)`.
pub fn alert_dialog() -> AlertDialogElement;
/// The window of an `alert_dialog`: its header and footer as children.
pub fn alert_dialog_content() -> AlertDialogContentElement;
// AlertDialogContentElement: .sm()
/// The media, title and description of an alert dialog.
pub fn alert_dialog_header() -> AlertDialogHeaderElement;
/// The actions of an alert dialog.
pub fn alert_dialog_footer() -> AlertDialogFooterElement;
/// An alert dialog's title.
pub fn alert_dialog_title(text: impl Into<SharedString>) -> AlertDialogTitleElement;
/// An alert dialog's description.
pub fn alert_dialog_description(text: impl Into<SharedString>) -> AlertDialogDescriptionElement;
/// An icon in a muted square before an alert dialog's title.
pub fn alert_dialog_media(icon: impl Into<nsh_core::element::ImageSrc>) -> AlertDialogMediaElement;
/// The button that confirms: `alert_dialog_action("Continue").on_press(..)`.
pub fn alert_dialog_action(label: impl Into<SharedString>) -> AlertDialogActionElement;
/// The button that cancels.
pub fn alert_dialog_cancel(label: impl Into<SharedString>) -> AlertDialogCancelElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
} from "nsh-shadcn";

export function AlertDialogExample() {
  const deleted = signal(false);
  return (
    <AlertDialog trigger={<Button label="Delete account" variant="outline" />}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle text="Are you absolutely sure?" />
          <AlertDialogDescription text="This action cannot be undone." />
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel label="Cancel" />
          <AlertDialogAction label="Continue" onPress={() => deleted.set(true)} />
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### AlertDialog

shadcn's AlertDialog: a dialog that interrupts with a decision to make.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns the value and changes it in `on_open_change`. Without it the alert dialog keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What opens it (shadcn's `AlertDialogTrigger asChild`). |
| `children` | `JSX.Element` | `.child(..)` |  | The `AlertDialogContent`, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to open or close (the trigger, Escape, an action or the cancel button): set `open` to follow it. |

### AlertDialogContent

shadcn's AlertDialogContent: the card in the middle of the window.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `size` | `"default" \| "sm"` | `AlertDialogSize` | `"default"` | `default` or `sm`. |
| `children` | `JSX.Element` | `.child(..)` |  | The header and the footer. |

### AlertDialogHeader

shadcn's AlertDialogHeader: the media, the title and the description.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### AlertDialogFooter

shadcn's AlertDialogFooter: the actions.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### AlertDialogTitle

shadcn's AlertDialogTitle: it names the alert dialog for screen readers too.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### AlertDialogDescription

shadcn's AlertDialogDescription.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### AlertDialogMedia

shadcn's AlertDialogMedia: an icon or an image in a muted square, before the title.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon in it, `size-8`. |
| `children` | `JSX.Element` | `.child(..)` |  | Other content (an image). |

### AlertDialogAction

shadcn's AlertDialogAction: a `crate::Button` (`default`) that closes the alert dialog after its press.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | The button's text. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link" \| null` | `Option<ButtonVariant>` |  | The button's variant (`default` for an action, `outline` for the cancel button). |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | The button's size. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed; the alert dialog closes. |

### AlertDialogCancel

shadcn's AlertDialogCancel: an `outline` `crate::Button` that closes the alert dialog.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | The button's text. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link" \| null` | `Option<ButtonVariant>` |  | The button's variant (`default` for an action, `outline` for the cancel button). |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | The button's size. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed; the alert dialog closes. |

## Where it differs from shadcn/ui in the browser

- `border` is `border border-border`.
- The animation classes are tw-animate-css's: the modal layer fades in and out as a whole (`ModalAnimation::Fade`), without `zoom-in-95`.
- `max-w-[calc(100%-2rem)]` is left out (no `calc()` in NSH's sizes; `sm:max-w-lg` / `max-w-xs` take its place at the window sizes it acts at).
- `data-[size=…]:`, `group-data-[size=…]/alert-dialog-content:` and `has-data-[slot=alert-dialog-media]:` select on the content's `size` and on whether the header holds an [`AlertDialogMedia`]: the parts pick those classes from the `size` prop and the media through context (NSH has no group or `has-` selectors).
- `*:[svg:not([class*='size-'])]:size-8` sizes the media's icon: the `icon` prop's icon takes `size-8`.
- `text-base` is added to the content: a portal's content inherits the page body's text (the browser's 16 px, on Tailwind's base line height 1.5), which NSH's text, 14 points by default, does not have.
