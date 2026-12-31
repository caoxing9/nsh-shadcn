# Menubar

> A visually persistent menu common in desktop applications that provides quick access to a consistent set of commands. shadcn/ui's Menubar for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/menubar/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/menubar.rs · shadcn/ui: https://ui.shadcn.com/docs/components/menubar · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn menubar() -> View {
    let last = signal(SharedString::from("none"));
    let bookmarks = signal(false);
    let urls = signal(true);
    let profile = signal("benoit");
    let item = move |label: &'static str| {
        ui::menubar_item(label).on_select(move || last.set(label.into()))
    };
    let radio = move |label: &'static str, value: &'static str| {
        ui::menubar_radio_item(label)
            .checked(move || profile.get() == value)
            .on_select(move || profile.set(value))
    };
    let check = move |label: &'static str, on: Signal<bool>| {
        ui::menubar_checkbox_item(label)
            .checked(on)
            .on_checked_change(move |now: &bool| on.set(*now))
    };
    view()
        .gap_4()
        .items_start()
        .child(
            ui::menubar()
                .child(
                    ui::menubar_menu("File")
                        .child(item("New Tab").child(ui::menubar_shortcut("⌘T")))
                        .child(item("New Window").child(ui::menubar_shortcut("⌘N")))
                        .child(item("New Incognito Window").disabled(true))
                        .child(ui::menubar_separator())
                        .child(
                            ui::menubar_sub("Share")
                                .child(item("Email link"))
                                .child(item("Messages"))
                                .child(item("Notes")),
                        )
                        .child(ui::menubar_separator())
                        .child(item("Print...").child(ui::menubar_shortcut("⌘P"))),
                )
                .child(
                    ui::menubar_menu("Edit")
                        .child(item("Undo").child(ui::menubar_shortcut("⌘Z")))
                        .child(item("Redo").child(ui::menubar_shortcut("⇧⌘Z")))
                        .child(ui::menubar_separator())
                        .child(
                            ui::menubar_sub("Find")
                                .child(item("Search the web"))
                                .child(ui::menubar_separator())
                                .child(item("Find..."))
                                .child(item("Find Next"))
                                .child(item("Find Previous")),
                        )
                        .child(ui::menubar_separator())
                        .child(item("Cut"))
                        .child(item("Copy"))
                        .child(item("Paste")),
                )
                .child(
                    ui::menubar_menu("View")
                        .child(check("Always Show Bookmarks Bar", bookmarks))
                        .child(check("Always Show Full URLs", urls))
                        .child(ui::menubar_separator())
                        .child(item("Reload").inset(true).child(ui::menubar_shortcut("⌘R")))
                        .child(
                            item("Force Reload")
                                .inset(true)
                                .disabled(true)
                                .child(ui::menubar_shortcut("⇧⌘R")),
                        )
                        .child(ui::menubar_separator())
                        .child(item("Toggle Fullscreen").inset(true))
                        .child(ui::menubar_separator())
                        .child(item("Hide Sidebar").inset(true)),
                )
                .child(
                    ui::menubar_menu("Profiles")
                        .child(radio("Andy", "andy"))
                        .child(radio("Benoit", "benoit"))
                        .child(radio("Luis", "luis"))
                        .child(ui::menubar_separator())
                        .child(item("Edit...").inset(true))
                        .child(ui::menubar_separator())
                        .child(item("Add Profile...").inset(true)),
                ),
        )
        .child(chosen(last))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A menubar: `menubar().child(menubar_menu("File").child(items))`.
pub fn menubar() -> MenubarElement;
/// A menu of a menubar, its trigger reading `label`.
pub fn menubar_menu(label: impl Into<SharedString>) -> MenubarMenuElement;
/// A menubar's item: `menubar_item("Profile").child(menubar_shortcut("⇧⌘P"))`.
pub fn menubar_item(label: impl Into<SharedString>) -> MenubarItemElement;
// MenubarItemElement: .inset_label() .destructive()
/// A menubar's checkbox item.
pub fn menubar_checkbox_item(label: impl Into<SharedString>) -> MenubarCheckboxItemElement;
/// A menubar's radio item.
pub fn menubar_radio_item(label: impl Into<SharedString>) -> MenubarRadioItemElement;
/// A menubar's label.
pub fn menubar_label(label: impl Into<SharedString>) -> MenubarLabelElement;
/// A menubar's separator.
pub fn menubar_separator() -> MenubarSeparatorElement;
/// A menubar item's shortcut.
pub fn menubar_shortcut(keys: impl Into<SharedString>) -> MenubarShortcutElement;
/// A menubar's submenu: `menubar_sub("Invite users").child(items)`.
pub fn menubar_sub(label: impl Into<SharedString>) -> MenubarSubElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Menubar, MenubarCheckboxItem, MenubarItem, MenubarMenu, MenubarSeparator, MenubarShortcut } from "nsh-shadcn";

export function MenubarExample() {
  const chosen = signal("");
  const urls = signal(true);
  return (
    <Menubar>
      <MenubarMenu label="File">
        <MenubarItem label="New Tab" onSelect={() => chosen.set("New Tab")}>
          <MenubarShortcut keys="⌘T" />
        </MenubarItem>
        <MenubarSeparator />
        <MenubarItem label="Print..." onSelect={() => chosen.set("Print")} />
      </MenubarMenu>
      <MenubarMenu label="View">
        <MenubarCheckboxItem label="Always Show Full URLs" checked={urls()} onCheckedChange={(e) => urls.set(e.checked)} />
      </MenubarMenu>
    </Menubar>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Menubar

shadcn's Menubar: a bar of menus.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | Its menus (`MenubarMenu`). |

### MenubarMenu

shadcn's MenubarMenu with its MenubarTrigger and MenubarContent.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | `MenubarTrigger`'s text. |
| `open` | `boolean \| null` | `Option<bool>` |  | Open (controlled): the app owns it and sets it in `onOpenChange`. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `MenubarContent`'s `className`. |
| `popupClass` | `string \| null` | `Option<SharedString>` |  | Classes after those of the popup itself, the panel with the border and the background (`bg-popover/60 backdrop-blur-xl glass`); its submenus take them too. A sheet, on a phone, does not. |
| `children` | `JSX.Element` | `.child(..)` |  | `MenubarContent`'s items, made on each opening. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | It opened or closed: set `open` to follow it. |

### MenubarItem

shadcn's MenubarItem.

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

### MenubarCheckboxItem

shadcn's MenubarCheckboxItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `checked` | `boolean` | `bool` | `false` | Checked: a check before the label. The app owns it. |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onCheckedChange` | `(e: { checked: boolean }) => void` | `.on_checked_change(\|checked: &bool\| ..)` | It was chosen: the value it asks for. Set `checked` to follow it. |

### MenubarRadioItem

shadcn's MenubarRadioItem.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text of the item. |
| `checked` | `boolean` | `bool` | `false` | The group's chosen one: a dot before the label. The app owns it (shadcn's `RadioGroup` `value`). |
| `disabled` | `boolean` | `bool` | `false` | Not chosen; half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `() => void` | `.on_select(\|\| ..)` | It was chosen: make it the group's `checked` one. |

### MenubarLabel

shadcn's MenubarLabel: a heading over items.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | The text. |
| `inset` | `boolean` | `bool` | `false` | Lined up with the checkable items' labels. |

### MenubarSeparator

shadcn's MenubarSeparator.

### MenubarShortcut

shadcn's MenubarShortcut: keys at an item's end.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `keys` (required) | `string` | `SharedString` |  | The keys (`⇧⌘P`). |

### MenubarSub

shadcn's MenubarSub with its SubTrigger and SubContent.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` (required) | `string` | `SharedString` |  | `MenubarSubTrigger`'s text. |
| `inset` | `boolean` | `bool` | `false` | The trigger lined up with the checkable items' labels. |
| `disabled` | `boolean` | `bool` | `false` | It does not open. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `MenubarSubContent`'s `className`, on the view around its items. |
| `children` | `JSX.Element` | `.child(..)` |  | `MenubarSubContent`'s items, made as it opens. |

## Where it differs from shadcn/ui in the browser

- `MenubarMenu` draws its `MenubarTrigger` from its `label` and takes its `MenubarContent`'s items as children (`content_class` is the content's `className`, on the view around the items, as `dropdown_menu.rs` says). The trigger's `data-[state=open]:` classes follow the menu's open state; its `focus:` classes are not drawn: nsh-base gives the trigger's keyboard focus to a node around the view a Rust component fills the trigger with.
- The content's `alignOffset` of -4 is `-translate-x-1` on the popup (nsh-base's `align` has no offset); its `sideOffset` is 8.
- `MenubarPortal`, `MenubarGroup` and `MenubarRadioGroup` have no classes and no part; a radio item says whether it is `checked`.
- `MenubarSub`'s popup has the content's classes (`min-w-[12rem] shadow-md`, not `min-w-[8rem] shadow-lg`: nsh-base gives a submenu its menu's popup classes).
