# Drawer

> A drawer component for React. shadcn/ui's Drawer for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/drawer/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/overlays/drawer.rs · shadcn/ui: https://ui.shadcn.com/docs/components/drawer · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn drawer() -> View {
    let goal = signal(350_i32);
    let adjust = move |by: i32| goal.update(|g| *g = (*g + by).clamp(200, 400));
    let round = |icon: IconName, name: &'static str| {
        ui::icon_button(icon, name)
            .outline()
            .app_class(cls("h-8 w-8 shrink-0 rounded-full"))
    };
    centered().child(
        ui::drawer().trigger(ui::button("Open Drawer").outline()).child(
            ui::drawer_content().child(
                view()
                    .app_class(cls("mx-auto w-full max-w-sm"))
                    .child(
                        ui::drawer_header()
                            .child(ui::drawer_title("Move Goal"))
                            .child(ui::drawer_description("Set your daily activity goal.")),
                    )
                    .child(
                        view()
                            .app_class(cls("p-4 pb-0"))
                            .child(
                                view()
                                    .app_class(cls("flex items-center justify-center space-x-2"))
                                    .child(
                                        round(IconName::Minus, "Decrease")
                                            .disabled(move || goal.get() <= 200)
                                            .on_press(move || adjust(-10)),
                                    )
                                    .child(
                                        view()
                                            .app_class(cls("flex-1 text-center"))
                                            .child(
                                                text(move || goal.get().to_string()).app_class(cls(
                                                    "text-7xl font-bold tracking-tighter",
                                                )),
                                            )
                                            .child(text("Calories/day").app_class(cls(
                                                "text-[0.70rem] text-muted-foreground uppercase",
                                            ))),
                                    )
                                    .child(
                                        round(IconName::Plus, "Increase")
                                            .disabled(move || goal.get() >= 400)
                                            .on_press(move || adjust(10)),
                                    ),
                            )
                            .child(bars()),
                    )
                    .child(
                        ui::drawer_footer()
                            .child(ui::button("Submit"))
                            .child(ui::drawer_close(ui::button("Cancel").outline())),
                    ),
            ),
        ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A drawer: `drawer().trigger(button("Open Drawer").outline()).child(drawer_content()…)`.
pub fn drawer() -> DrawerElement;
/// The panel of a `drawer` (at the bottom, with a handle).
pub fn drawer_content() -> DrawerContentElement;
// DrawerContentElement: .top() .left() .right()
/// The title and description of a drawer.
pub fn drawer_header() -> DrawerHeaderElement;
/// The actions of a drawer, at its end.
pub fn drawer_footer() -> DrawerFooterElement;
/// A drawer's title.
pub fn drawer_title(text: impl Into<SharedString>) -> DrawerTitleElement;
/// A drawer's description.
pub fn drawer_description(text: impl Into<SharedString>) -> DrawerDescriptionElement;
/// `button` closes the drawer it is in when pressed.
pub fn drawer_close(button: impl IntoElement) -> DrawerCloseElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import {
  Button,
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
} from "nsh-shadcn";

export function DrawerExample() {
  return (
    <Drawer trigger={<Button label="Open Drawer" variant="outline" />}>
      <DrawerContent direction="bottom">
        <DrawerHeader>
          <DrawerTitle text="Move Goal" />
          <DrawerDescription text="Set your daily activity goal." />
        </DrawerHeader>
        <DrawerFooter>
          <DrawerClose button={<Button label="Cancel" variant="outline" />} />
        </DrawerFooter>
      </DrawerContent>
    </Drawer>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Drawer

shadcn's Drawer: a panel with a handle that slides up from the bottom.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns the value and changes it in `on_open_change`. Without it the drawer keeps its own state. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What opens it (shadcn's `DrawerTrigger asChild`). |
| `children` | `JSX.Element` | `.child(..)` |  | The `DrawerContent`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It asks to open or close (the trigger, the overlay, a drag, Escape, a close button): set `open` to follow it. |

### DrawerContent

shadcn's DrawerContent: the panel, its handle at the top.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `direction` | `"top" \| "right" \| "bottom" \| "left"` | `DrawerDirection` | `"bottom"` | `bottom`, `top`, `left` or `right` (vaul's `direction`, which shadcn gives the root). |
| `class` | `string \| null` | `Option<SharedString>` |  | The app's classes for the panel, after shadcn's (its `className`). |
| `children` | `JSX.Element` | `.child(..)` |  | What it shows, made on each opening. |

### DrawerHeader

shadcn's DrawerHeader: the title over the description, centered at the top and bottom below the `md:` breakpoint.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### DrawerFooter

shadcn's DrawerFooter: the actions, stacked at the end of the panel.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | What it holds. |

### DrawerTitle

shadcn's DrawerTitle: it names the drawer for screen readers too.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### DrawerDescription

shadcn's DrawerDescription.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What it says. |

### DrawerClose

shadcn's DrawerClose: pressing its button closes the drawer.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `button` | `JSX.Element` | `Option<Slot>` |  | The app's element that closes the drawer when pressed (shadcn's `DrawerClose asChild`). |

## Where it differs from shadcn/ui in the browser

- `pt-`/`pb-[env(safe-area-inset-*)]` keep the content clear of a phone's status bar and home indicator; they are zero elsewhere.
- `border-t` / `-b` / `-l` / `-r` name their color (`border-border`).
- `data-[vaul-drawer-direction=…]:` and `group-data-[vaul-drawer-direction=…]/drawer-content:` select on the direction: the parts pick those classes from the content's `direction` (through context for the header and the handle). The handle's `hidden … group-data-[…=bottom]:block` is: drawn only at the bottom. The header's `md:text-left` is left out at the top and bottom, where Tailwind sorts `group-data-[…]:text-center` after it (it wins in shadcn at every width); NSH sorts breakpoints last.
- `max-h-[80vh]` is `max-h-[80%]`: NSH has no viewport units, and the panel is fixed to the window, whose height `%` measures.
- vaul's slide is `nsh_base::Sheet`'s motion (`SheetMotion`), its overlay's fade the sheet's backdrop fade.
- `DrawerContent`'s box is the sheet's panel, which the core places: the app's classes for it go in its `class` prop.
- `text-base` is added to the content: a portal's content inherits the page body's text (the browser's 16 px, on Tailwind's base line height 1.5), which NSH's text, 14 points by default, does not have.
