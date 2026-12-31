# Dropdown Menu

> Displays a menu to the user — such as a set of actions or functions — triggered by a button. shadcn/ui's Dropdown Menu for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/dropdown-menu/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/dropdown_menu.rs · shadcn/ui: https://ui.shadcn.com/docs/components/dropdown-menu · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn dropdown_menu() -> View {
    let last = signal(SharedString::from("none"));
    let item = move |label: &'static str| {
        ui::dropdown_menu_item(label).on_select(move || last.set(label.into()))
    };
    view()
        .gap_4()
        .items_start()
        .child(
            ui::dropdown_menu()
                .align_start()
                .content_class(Some("w-56".into()))
                .trigger(ui::dropdown_menu_trigger("Open").outline())
                .child(ui::dropdown_menu_label("My Account"))
                .child(item("Profile").child(ui::dropdown_menu_shortcut("⇧⌘P")))
                .child(item("Billing").child(ui::dropdown_menu_shortcut("⌘B")))
                .child(item("Settings").child(ui::dropdown_menu_shortcut("⌘S")))
                .child(item("Keyboard shortcuts").child(ui::dropdown_menu_shortcut("⌘K")))
                .child(ui::dropdown_menu_separator())
                .child(item("Team"))
                .child(
                    ui::dropdown_menu_sub("Invite users")
                        .child(item("Email"))
                        .child(item("Message"))
                        .child(ui::dropdown_menu_separator())
                        .child(item("More...")),
                )
                .child(item("New Team").child(ui::dropdown_menu_shortcut("⌘+T")))
                .child(ui::dropdown_menu_separator())
                .child(item("GitHub"))
                .child(item("Support"))
                .child(item("API").disabled(true))
                .child(ui::dropdown_menu_separator())
                .child(item("Log out").child(ui::dropdown_menu_shortcut("⇧⌘Q"))),
        )
        .child(chosen(last))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A dropdown menu: `dropdown_menu().trigger(dropdown_menu_trigger("Open").outline()).child(items)`.
pub fn dropdown_menu() -> DropdownMenuElement;
// DropdownMenuElement: .align_start() .align_end()
/// A dropdown menu's trigger with a button's look: `dropdown_menu_trigger("Open").outline()`.
pub fn dropdown_menu_trigger(label: impl Into<SharedString>) -> DropdownMenuTriggerElement;
// DropdownMenuTriggerElement: .outline() .ghost()
/// A dropdown menu's item: `dropdown_menu_item("Profile").child(dropdown_menu_shortcut("⇧⌘P"))`.
pub fn dropdown_menu_item(label: impl Into<SharedString>) -> DropdownMenuItemElement;
// DropdownMenuItemElement: .inset_label() .destructive()
/// A dropdown menu's checkbox item.
pub fn dropdown_menu_checkbox_item(label: impl Into<SharedString>) -> DropdownMenuCheckboxItemElement;
/// A dropdown menu's radio item.
pub fn dropdown_menu_radio_item(label: impl Into<SharedString>) -> DropdownMenuRadioItemElement;
/// A dropdown menu's label.
pub fn dropdown_menu_label(label: impl Into<SharedString>) -> DropdownMenuLabelElement;
/// A dropdown menu's separator.
pub fn dropdown_menu_separator() -> DropdownMenuSeparatorElement;
/// A dropdown menu item's shortcut.
pub fn dropdown_menu_shortcut(keys: impl Into<SharedString>) -> DropdownMenuShortcutElement;
/// A dropdown menu's submenu: `dropdown_menu_sub("Invite users").child(items)`.
pub fn dropdown_menu_sub(label: impl Into<SharedString>) -> DropdownMenuSubElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuTrigger,
} from "nsh-shadcn";

export function DropdownMenuExample() {
  const chosen = signal("");
  const statusBar = signal(true);
  return (
    <DropdownMenu align="start" trigger={<DropdownMenuTrigger label="Open" variant="outline" />}>
      <DropdownMenuLabel label="My Account" />
      <DropdownMenuItem label="Profile" icon="user" onSelect={() => chosen.set("Profile")}>
        <DropdownMenuShortcut keys="⇧⌘P" />
      </DropdownMenuItem>
      <DropdownMenuSub label="Invite users">
        <DropdownMenuItem label="Email" onSelect={() => chosen.set("Email")} />
      </DropdownMenuSub>
      <DropdownMenuCheckboxItem
        label="Status Bar"
        checked={statusBar()}
        onCheckedChange={(e) => statusBar.set(e.checked)}
      />
      <DropdownMenuSeparator />
      <DropdownMenuItem label="Delete" variant="destructive" onSelect={() => chosen.set("Delete")} />
    </DropdownMenu>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### DropdownMenu

shadcn's DropdownMenu: a menu its trigger opens.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns it and sets it in `onOpenChange`. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `side` | `Placement` | `Placement` |  | The side of the trigger the content goes on (`side`). |
| `align` | `Align` | `Align` | `center` | How the content lines up with the trigger (`align`, default center). |
| `sideOffset` | `number` | `Points` | `4` | The gap between the trigger and the content (`sideOffset`, 4). |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `DropdownMenuContent`'s `className`: classes after the content's own (a width, `w-56`). |
| `popupClass` | `string \| null` | `Option<SharedString>` |  | Classes after those of the popup itself, the panel with the border and the background (`bg-popover/60 backdrop-blur-xl glass`); its submenus take them too. A sheet, on a phone, does not. |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | What opens it: a `DropdownMenuTrigger`, or the app's view. |
| `children` | `JSX.Element` | `.child(..)` |  | The items, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It opened or closed: set `open` to follow it. |

### DropdownMenuTrigger

shadcn's `<DropdownMenuTrigger asChild><Button …/></DropdownMenuTrigger>`: a button's look for a menu's `trigger` (the menu takes its presses).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text on it. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"default"` | Button's `variant`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | Button's `size`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call it, when there is no label (shadcn's `sr-only` text). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

### DropdownMenuItem

shadcn's DropdownMenuItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label. |
| `inset` | `boolean` | `bool` | `false` | Lined up with the checkable items' labels. |
| `variant` | `"default" \| "destructive"` | `MenuItemVariant` | `"default"` | `default` or `destructive`. |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label: a shortcut. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `() => void` | `.on_select(\|\| ..)` | It was chosen (a press, Return); the menu closes. |

### DropdownMenuCheckboxItem

shadcn's DropdownMenuCheckboxItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `checked` | `boolean` | `bool` | `false` | Checked: a check before the label. The app owns it. |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onCheckedChange` | `(e: { checked: boolean }) => void` | `.on_checked_change(\|checked: &bool\| ..)` | It was chosen: the value it asks for. Set `checked` to follow it. |

### DropdownMenuRadioItem

shadcn's DropdownMenuRadioItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `checked` | `boolean` | `bool` | `false` | The group's chosen one: a dot before the label. The app owns it (shadcn's `RadioGroup` `value`). |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `() => void` | `.on_select(\|\| ..)` | It was chosen: make it the group's `checked` one. |

### DropdownMenuLabel

shadcn's DropdownMenuLabel: a heading over items.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string` | `SharedString` |  | The text. |
| `inset` | `boolean` | `bool` | `false` | Lined up with the checkable items' labels. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text (an avatar and a name, in shadcn's `<DropdownMenuLabel>` around them). |

### DropdownMenuSeparator

shadcn's DropdownMenuSeparator.

### DropdownMenuShortcut

shadcn's DropdownMenuShortcut: keys at an item's end.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `keys` (required) | `string` | `SharedString` |  | The keys (`⇧⌘P`). |

### DropdownMenuSub

shadcn's DropdownMenuSub with its SubTrigger and SubContent.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | `DropdownMenuSubTrigger`'s text. |
| `inset` | `boolean` | `bool` | `false` | The trigger lined up with the checkable items' labels. |
| `disabled` | `boolean` | `bool` | `false` | It does not open. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `DropdownMenuSubContent`'s `className`, on the view around its items. |
| `children` | `JSX.Element` | `.child(..)` |  | `DropdownMenuSubContent`'s items, made as it opens. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** How an overlay lines up with its anchor along the side it is on (`align`), as `gpui-base`'s `Align`: `start` and `end` follow the layout direction above or below the anchor. */
export type Align = "start" | "center" | "end";

/** The side of the anchor an overlay goes on (`placement`), as `gpui-base`'s `Placement`. */
export type Placement = "top" | "bottom" | "left" | "right";
```

## Where it differs from shadcn/ui in the browser

- `DropdownMenuContent` is the root's: its `className` is the `content_class` prop, on the view around the items inside the popup's border (nsh-base gives submenus their menu's popup classes, so a width on the popup would size every submenu too): `w-56` makes the content 2 points wider than shadcn's; its `side`, `align` and `sideOffset` the root's (`align` center and `sideOffset` 4 by default, as Radix's and shadcn's). `DropdownMenuPortal`, `DropdownMenuGroup` and `DropdownMenuRadioGroup` have no classes and no part here: items are the root's children in order, and a radio item says whether it is `checked`.
- `DropdownMenuSub` draws its `DropdownMenuSubTrigger` from its `label` and takes its `DropdownMenuSubContent`'s items as children. nsh-base gives a submenu's popup its menu's popup classes, so a submenu's popup has the content's `shadow-md` rather than `shadow-lg`, and its `content_class` (a width) goes on the view around its items, inside the popup's border.
- [`DropdownMenuTrigger`] is shadcn's `<DropdownMenuTrigger asChild>` around a `<Button>`: it draws Button's classes itself, as the trigger nsh-base's menu presses (a `Button` inside the trigger would take the presses itself).
- `DropdownMenuLabel` takes children after its text (shadcn's label around an avatar and a name): it is a view with the label's classes, its text inheriting them.
