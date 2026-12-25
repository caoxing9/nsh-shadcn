# Select

> Displays a list of options for the user to pick from—triggered by a button. shadcn/ui's Select for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/select/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/select.rs · shadcn/ui: https://ui.shadcn.com/docs/components/select · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// `select-demo.tsx`.
fn select() -> View {
    let value = signal(None::<SharedString>);
    let fruits = [
        ("apple", "Apple"),
        ("banana", "Banana"),
        ("blueberry", "Blueberry"),
        ("grapes", "Grapes"),
        ("pineapple", "Pineapple"),
    ];
    view()
        .gap_4()
        .items_start()
        .child(
            ui::select(
                fruits
                    .iter()
                    .map(|(value, title)| ui::SelectItem::new(*value, *title).group("Fruits"))
                    .collect(),
            )
            .placeholder("Select a fruit")
            .accessibility_label("Fruit")
            .app_class(Some(SharedString::from("w-[180px]")))
            .on_value_change(move |next: &Option<SharedString>| value.set(next.clone())),
        )
        .child(
            text(move || format!("Value: {}", value.get().as_deref().unwrap_or("none")))
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A select: `select(items).placeholder("Select a fruit")`.
pub fn select(items: Vec<SelectItem>) -> SelectElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Select } from "nsh-shadcn";

export function SelectExample() {
  const food = signal<string | null>(null);
  return (
    <Select
      class="w-[180px]"
      items={[
        { value: "apple", title: "Apple", group: "Fruits" },
        { value: "banana", title: "Banana", group: "Fruits" },
        { value: "carrot", title: "Carrot", group: "Vegetables" },
      ]}
      value={food()}
      onValueChange={(e) => food.set(e.value)}
      placeholder="Select a food"
      accessibilityLabel="Food"
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Select

shadcn's Select: one value from a list its trigger opens.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `items` | `SelectItem[]` | `Vec<SelectItem>` |  | The items (`SelectItem`s): a value and a title each; adjacent items of one `group` show under its label (`SelectGroup`, `SelectLabel`). |
| `value` | `string \| null` | `SelectValue` |  | The chosen item's value (controlled; `null` for none): the app sets it in `onValueChange`. Left out, the select keeps its own. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | The value at first, while `value` is not set. |
| `placeholder` | `string \| null` | `Option<SharedString>` |  | What the trigger says while nothing is chosen. |
| `size` | `"default" \| "sm"` | `SelectSize` | `"default"` | The trigger's height: `default` or `sm`. |
| `disabled` | `boolean` | `bool` | `false` | It does not open; half opacity. |
| `invalid` | `boolean` | `bool` | `false` | The value is rejected (`aria-invalid`): a destructive border. |
| `renderItem` | `(item: SelectEntry) => JSX.Element` | `Option<Renderer<SelectEntry>>` |  | What a row shows in place of its item's title, once per item: an avatar and a name, a title over a description (the children of shadcn's `SelectItem`). The row keeps its check and its states; the title still names the item for typeahead and screen readers. The trigger shows the chosen item so too, as Radix's `SelectValue`. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `SelectContent`'s `className`. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call it. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onValueChange` | `(e: { value: string \| null }) => void` | `.on_value_change(\|value: &Option<SharedString>\| ..)` | The user chose an item: its value. Set `value` to follow it. |
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | The list opened or closed. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** An item's row as `renderItem` draws it: what the item is, never its state, so the drawing is made once per item and keeps its views while the highlight moves and the value changes. The states are the row's (`focus:` while highlighted, `selected:` while chosen, `disabled:`; with `group` in `itemClass`, its content's `group-focus:`, `group-selected:`, `group-disabled:`). */
export interface SelectEntry {
  /** The item's `value`. */
  value: string;

/** An item of a `Select`'s or a `Combobox`'s list. */
export interface SelectItem {
  /** What choosing it sets the value to (`value`, `onChange`): unique among the items. */
  value: string;
```

## Where it differs from shadcn/ui in the browser

- `transition-[color,box-shadow]` (an arbitrary property list NSH does not parse) is `transition`, which animates colors and shadows too.
- `w-fit` is the root's; `data-[size=…]:h-*` is the `size` prop's, `data-[placeholder]:text-muted-foreground` applies while nothing is chosen, `aria-invalid:` is the `invalid` prop's.
- `[&_svg]:…` size and color the chevron and the check themselves; `*:data-[slot=select-value]:line-clamp-1 …` is on the value's text.
- `focus-visible:` on the trigger is not drawn: nsh-base gives the trigger's keyboard focus to a node around the view a Rust component fills the trigger with.
- An item's `data-[highlighted]` is `focus:` (nsh-base projects it on the highlighted row), its `ItemIndicator` shows on `group-selected:`. The row's content is a view of its own (nsh-base's `renderItem`, in a holder nsh-base places in the row), which holds the indicator: the row adds `flex-col items-stretch` so the holder fills the row inside its `pr-8`, the content's own view is the row `flex items-center gap-2`, and the indicator's `right-2` from the row's edge is `-right-6` from the content's (an absolute view is placed in its parent).
- The content's `p-1` viewport is the list's (`list_class`); `SelectScrollUpButton` / `SelectScrollDownButton` are not drawn: the list scrolls natively. The animations are nsh-base's popup transitions (`menu_common.rs`), without a slide: item-aligned, Radix gives the content no side to slide from.
- `SelectSeparator` is not a part: nsh-base's select lists items and their sections' headers only.
