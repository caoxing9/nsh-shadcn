# Context Menu

> Displays a menu of actions triggered by a right click. shadcn/ui's Context Menu for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/context-menu/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/context_menu.rs · shadcn/ui: https://ui.shadcn.com/docs/components/context-menu · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn context_menu() -> View {
    let last = signal(SharedString::from("none"));
    let bookmarks = signal(true);
    let urls = signal(false);
    let person = signal("pedro");
    let item = move |label: &'static str| {
        ui::context_menu_item(label).on_select(move || last.set(label.into()))
    };
    let radio = move |label: &'static str, value: &'static str| {
        ui::context_menu_radio_item(label)
            .checked(move || person.get() == value)
            .on_select(move || person.set(value))
    };
    view()
        .gap_4()
        .items_start()
        .child(
            ui::context_menu()
                .content_class(Some("w-52".into()))
                .trigger(
                    view()
                        .app_class(Some(SharedString::from(
                            "flex h-[150px] w-[300px] items-center justify-center rounded-md border \
                             border-border border-dashed text-sm",
                        )))
                        .child(text("Right click here")),
                )
                .child(item("Back").inset(true).child(ui::context_menu_shortcut("⌘[")))
                .child(
                    item("Forward")
                        .inset(true)
                        .disabled(true)
                        .child(ui::context_menu_shortcut("⌘]")),
                )
                .child(item("Reload").inset(true).child(ui::context_menu_shortcut("⌘R")))
                .child(
                    ui::context_menu_sub("More Tools")
                        .inset(true)
                        .content_class(Some("w-44".into()))
                        .child(item("Save Page..."))
                        .child(item("Create Shortcut..."))
                        .child(item("Name Window..."))
                        .child(ui::context_menu_separator())
                        .child(item("Developer Tools"))
                        .child(ui::context_menu_separator())
                        .child(item("Delete").destructive()),
                )
                .child(ui::context_menu_separator())
                .child(
                    ui::context_menu_checkbox_item("Show Bookmarks")
                        .checked(bookmarks)
                        .on_checked_change(move |on: &bool| bookmarks.set(*on)),
                )
                .child(
                    ui::context_menu_checkbox_item("Show Full URLs")
                        .checked(urls)
                        .on_checked_change(move |on: &bool| urls.set(*on)),
                )
                .child(ui::context_menu_separator())
                .child(ui::context_menu_label("People").inset(true))
                .child(radio("Pedro Duarte", "pedro"))
                .child(radio("Colm Tuite", "colm")),
        )
        .child(
            text(move || {
                format!(
                    "Chosen: {}, bookmarks {}, URLs {}, {}",
                    last.get(),
                    if bookmarks.get() { "on" } else { "off" },
                    if urls.get() { "on" } else { "off" },
                    person.get()
                )
            })
            .text_sm()
            .text_color(move || theme().muted_foreground),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A context menu: `context_menu().trigger(area).child(items)`.
pub fn context_menu() -> ContextMenuElement;
/// A context menu's item: `context_menu_item("Profile").child(context_menu_shortcut("⇧⌘P"))`.
pub fn context_menu_item(label: impl Into<SharedString>) -> ContextMenuItemElement;
// ContextMenuItemElement: .inset_label() .destructive()
/// A context menu's checkbox item.
pub fn context_menu_checkbox_item(label: impl Into<SharedString>) -> ContextMenuCheckboxItemElement;
/// A context menu's radio item.
pub fn context_menu_radio_item(label: impl Into<SharedString>) -> ContextMenuRadioItemElement;
/// A context menu's label.
pub fn context_menu_label(label: impl Into<SharedString>) -> ContextMenuLabelElement;
/// A context menu's separator.
pub fn context_menu_separator() -> ContextMenuSeparatorElement;
/// A context menu item's shortcut.
pub fn context_menu_shortcut(keys: impl Into<SharedString>) -> ContextMenuShortcutElement;
/// A context menu's submenu: `context_menu_sub("Invite users").child(items)`.
pub fn context_menu_sub(label: impl Into<SharedString>) -> ContextMenuSubElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import {
  ContextMenu,
  ContextMenuItem,
  ContextMenuRadioItem,
  ContextMenuSeparator,
  ContextMenuShortcut,
} from "nsh-shadcn";

export function ContextMenuExample() {
  const chosen = signal("");
  const person = signal("pedro");
  return (
    <ContextMenu
      trigger={
        <View class="h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed border-border">
          <Text class="text-sm">Right click here</Text>
        </View>
      }
    >
      <ContextMenuItem label="Back" onSelect={() => chosen.set("Back")}>
        <ContextMenuShortcut keys="⌘[" />
      </ContextMenuItem>
      <ContextMenuItem label="Reload" onSelect={() => chosen.set("Reload")} />
      <ContextMenuSeparator />
      <ContextMenuRadioItem label="Pedro Duarte" checked={person() === "pedro"} onSelect={() => person.set("pedro")} />
      <ContextMenuRadioItem label="Colm Tuite" checked={person() === "colm"} onSelect={() => person.set("colm")} />
    </ContextMenu>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### ContextMenu

shadcn's ContextMenu: a menu the secondary button opens on its trigger.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns it and sets it in `onOpenChange`. |
| `disabled` | `boolean` | `bool` | `false` | `ContextMenuTrigger`'s `disabled`: the secondary button does nothing. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `ContextMenuContent`'s `className` (a width, `w-52`). |
| `popupClass` | `string \| null` | `Option<SharedString>` |  | Classes after those of the popup itself, the panel with the border and the background (`bg-popover/60 backdrop-blur-xl glass`); its submenus take them too. A sheet, on a phone, does not. |
| `trigger` | `JSX.Element` | `Option<Slot>` |  | The area a secondary click opens the menu on. |
| `children` | `JSX.Element` | `.child(..)` |  | The items, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It opened or closed: set `open` to follow it. |

### ContextMenuItem

shadcn's ContextMenuItem.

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

### ContextMenuCheckboxItem

shadcn's ContextMenuCheckboxItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `checked` | `boolean` | `bool` | `false` | Checked: a check before the label. The app owns it. |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onCheckedChange` | `(e: { checked: boolean }) => void` | `.on_checked_change(\|checked: &bool\| ..)` | It was chosen: the value it asks for. Set `checked` to follow it. |

### ContextMenuRadioItem

shadcn's ContextMenuRadioItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `checked` | `boolean` | `bool` | `false` | The group's chosen one: a dot before the label. The app owns it (shadcn's `RadioGroup` `value`). |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `() => void` | `.on_select(\|\| ..)` | It was chosen: make it the group's `checked` one. |

### ContextMenuLabel

shadcn's ContextMenuLabel: a heading over items.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | The text. |
| `inset` | `boolean` | `bool` | `false` | Lined up with the checkable items' labels. |

### ContextMenuSeparator

shadcn's ContextMenuSeparator.

### ContextMenuShortcut

shadcn's ContextMenuShortcut: keys at an item's end.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `keys` (required) | `string` | `SharedString` |  | The keys (`⇧⌘P`). |

### ContextMenuSub

shadcn's ContextMenuSub with its SubTrigger and SubContent.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | `ContextMenuSubTrigger`'s text. |
| `inset` | `boolean` | `bool` | `false` | The trigger lined up with the checkable items' labels. |
| `disabled` | `boolean` | `bool` | `false` | It does not open. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `ContextMenuSubContent`'s `className`, on the view around its items. |
| `children` | `JSX.Element` | `.child(..)` |  | `ContextMenuSubContent`'s items, made as it opens. |

## Where it differs from shadcn/ui in the browser

- `ContextMenuTrigger` is the `trigger` slot: the app's view (shadcn's trigger has no classes of its own); `ContextMenuContent` is the root's (`content_class` is its `className`, on the view around the items inside the popup's border, as `dropdown_menu.rs` says: `w-52` is 2 points wider than shadcn's). nsh-base opens it 2 points below the pointer, its start at the pointer (`offset` 2); Radix opens it 2 points right of the pointer, its top at the pointer (`side="right" sideOffset={2}`): 2 points apart on each axis.
- `ContextMenuPortal`, `ContextMenuGroup` and `ContextMenuRadioGroup` have no classes and no part; a radio item says whether it is `checked`.
- `ContextMenuSub` draws its `ContextMenuSubTrigger` from its `label` and takes its `ContextMenuSubContent`'s items as children; its popup has the content's classes (`shadow-md`, not `shadow-lg`: nsh-base gives a submenu its menu's popup classes), its `content_class` the view around its items.
