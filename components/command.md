# Command

> Command menu for search and quick actions. shadcn/ui's Command for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/command/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/command.rs · shadcn/ui: https://ui.shadcn.com/docs/components/command · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// `command-demo.tsx`.
fn command() -> View {
    use ui::{CommandItem, IconName};
    let last = signal(SharedString::from("none"));
    let items = vec![
        CommandItem::new("calendar", "Calendar").icon(IconName::Calendar).group("Suggestions"),
        CommandItem::new("emoji", "Search Emoji").icon(IconName::Smile).group("Suggestions"),
        CommandItem::new("calculator", "Calculator")
            .icon(IconName::Calculator)
            .group("Suggestions")
            .disabled(true),
        CommandItem::new("profile", "Profile").icon(IconName::User).shortcut("⌘P").group("Settings"),
        CommandItem::new("billing", "Billing")
            .icon(IconName::CreditCard)
            .shortcut("⌘B")
            .group("Settings"),
        CommandItem::new("settings", "Settings")
            .icon(IconName::Settings)
            .shortcut("⌘S")
            .group("Settings"),
    ];
    view()
        .gap_4()
        .items_start()
        .child(
            ui::command(items)
                .placeholder("Type a command or search...")
                .empty("No results found.")
                .accessibility_label("Commands")
                .app_class(Some(SharedString::from(
                    "rounded-lg border border-border shadow-md md:min-w-[450px]",
                )))
                .on_select(move |id: &SharedString| last.set(id.clone())),
        )
        .child(chosen(last))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A command palette: `command(items).placeholder("Type a command or search...")`.
pub fn command(items: Vec<CommandItem>) -> CommandElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Command } from "nsh-shadcn";

export function CommandExample() {
  const chosen = signal("");
  return (
    <Command
      class="max-w-md rounded-lg border border-border shadow-md"
      placeholder="Type a command or search..."
      empty="No results found."
      items={[
        { id: "calendar", label: "Calendar", icon: "calendar", group: "Suggestions" },
        { id: "emoji", label: "Search Emoji", icon: "smile", group: "Suggestions" },
        { id: "profile", label: "Profile", icon: "user", shortcut: "⌘P", group: "Settings" },
      ]}
      onSelect={(e) => chosen.set(e.id)}
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Command

shadcn's Command: a search field over a list of commands.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `items` | `CommandItem[]` | `Vec<CommandItem>` |  | The items, in order. |
| `placeholder` | `string \| null` | `Option<SharedString>` |  | `CommandInput`'s placeholder. |
| `empty` | `string \| null` | `Option<SharedString>` |  | `CommandEmpty`'s text, while no item matches. |
| `renderItem` | `(item: CommandEntry) => JSX.Element` | `Option<Renderer<CommandEntry>>` |  | What a row shows in place of its item's icon, label and shortcut, once per item (the children of shadcn's `CommandItem`). The query still matches the label and keywords, and screen readers say the label. |
| `autoFocus` | `boolean` | `bool` | `false` | The search field takes the keyboard focus once shown. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the list. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `(e: { id: string }) => void` | `.on_select(\|id: &SharedString\| ..)` | The user chose an item: its id. |
| `onQueryChange` | `(e: { query: string }) => void` | `.on_query_change(\|query: &SharedString\| ..)` | The user typed in the search field: the query. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** A command's row as `renderItem` draws it: what the item is, never its state, so the drawing is made once per item and keeps its views while the highlight moves. The highlight is the row's `focus:` (with `group` in `itemClass`, its content's `group-focus:`). */
export interface CommandEntry {
  /** The item's `id`. */
  id: string;

/** An item of a `Command`: shadcn's `CommandItem` as data. */
export interface CommandItem {
  /** What identifies it in `onSelect`: unique among the items. */
  id: string;
```

## Where it differs from shadcn/ui in the browser

- nsh-base's list has its rows flat (a heading, items, a separator), with no view per group: `CommandGroup`'s `p-1` is `mx-1` on each row, `mt-1` on a heading and a separator (the space above a group and below the one before) and `pb-1` on the list (below the last group); `[&_[cmdk-group-heading]]:…` are the heading's own classes. The separator's `-mx-1` is left out: the list's rows already span it.
- `data-[selected=true]:` (cmdk's highlighted item) is `focus:`, which nsh-base projects on the highlighted row while the field keeps the keyboard focus; `data-[disabled=true]:` is `disabled:`.
- `[&_svg]:…` size and color an item's icon; the search icon's classes are its own. A row adds `flex-col items-stretch` so the content nsh-base renders in it fills the row (its own view is the row's `flex items-center gap-2`), which a shortcut's `ml-auto` needs.
- The list's `scroll-py-1 overflow-x-hidden overflow-y-auto` are nsh-base's scroll view (NSH has no `scroll-py-*`); `max-h-[300px]` stays.
- The input adds `shrink`: a CSS flex item shrinks by default, an NSH one does not, and the input's `w-full` beside the search icon would run past the bar.
- The root's `h-full` is left out: NSH resolves a percentage height against a parent its content sizes (as Yoga does), so the command grew its list to its `max-h-[300px]` where a browser keeps it at its rows' height. An app sizes it with `h-*` where it should fill.
- `CommandDialog` is not part of this family (it is a `Dialog`, the overlays family's): put a `Command` in one.
