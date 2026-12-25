# Combobox

> Autocomplete input with a list of suggestions. shadcn/ui's Combobox for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/combobox/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/menus/combobox.rs · shadcn/ui: https://ui.shadcn.com/docs/components/combobox · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// The docs' combobox demo (`combobox-demo.tsx` of the Base UI styles,
/// shadcn's `combobox.tsx`).
fn combobox() -> View {
    let value = signal(None::<SharedString>);
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view()
        .gap_4()
        .items_start()
        .child(
            ui::combobox(frameworks.iter().map(|f| ui::SelectItem::new(*f, *f)).collect())
                .placeholder("Select a framework")
                .empty("No items found.")
                .accessibility_label("Framework")
                .test_id("framework")
                .app_class(Some(SharedString::from("w-64")))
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
/// A combobox: `combobox(items).placeholder("Select a framework")`.
pub fn combobox(items: Vec<SelectItem>) -> ComboboxElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Combobox } from "nsh-shadcn";

export function ComboboxExample() {
  const framework = signal<string | null>(null);
  return (
    <Combobox
      class="w-[240px]"
      items={[
        { value: "next.js", title: "Next.js" },
        { value: "remix", title: "Remix" },
        { value: "astro", title: "Astro" },
      ]}
      value={framework()}
      onValueChange={(e) => framework.set(e.value)}
      placeholder="Select a framework"
      empty="No framework found."
      accessibilityLabel="Framework"
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Combobox

shadcn's Combobox: an input whose typing filters a list to choose from.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `items` | `SelectItem[]` | `Vec<SelectItem>` |  | The items: a value and a title each (an item's `group` puts it under a label). |
| `value` | `string \| null` | `Option<Option<SharedString>>` |  | The chosen item's value (controlled; `null` for none): the app sets it in `onValueChange`. Left out, the combobox keeps its own. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | The value at first, while `value` is not set. |
| `placeholder` | `string \| null` | `Option<SharedString>` |  | What the input shows while it is empty. |
| `empty` | `string \| null` | `Option<SharedString>` |  | What the list says while no item matches (`ComboboxEmpty`). |
| `disabled` | `boolean` | `bool` | `false` | It does not open; half opacity. |
| `renderItem` | `(item: SelectEntry) => JSX.Element` | `Option<Renderer<SelectEntry>>` |  | What a row shows in place of its item's title, once per item: an avatar and a name, a title over a description (the children of shadcn's `ComboboxItem`). The row keeps its check and its states; the title still names the item for the filter and screen readers. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | `ComboboxContent`'s `className`. |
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

- `has-[[data-slot=input-group-control]:focus-visible]:…` on the group is `focus-within:…` (a text input shows `focus-visible` whenever it has the focus); the other `has-[…]` rules are applied where they hold (`pr-2` on the input beside an `inline-end` addon, the addon's `mr-[-0.45rem]` around a button); `group-data-[disabled=true]/…` and the input's `aria-invalid:` / `file:` classes are left out (no `disabled`, `invalid` or file input here).
- NSH has no `order-*` (the addon comes after the input anyway), `scroll-py-*` (scroll padding for keyboard scrolling) or `selection:text-*` (only the highlight's color): left out.
- `transition-[color,box-shadow]` is `transition`; `pointer-coarse:` sizes are left out.
- The content is at least as wide as the input group, nsh-base's popup at its anchor: Base UI's `w-(--anchor-width) min-w-[calc(var(--anchor-width)+--spacing(7))]` makes it the input's width (the group's less its addon) plus 28 points, about the group's, from the input's start. `max-w-(--available-width)` and the list's `max-h-[min(…)]` are nsh-base's room; `max-h-96` stays.
- An item's `data-highlighted:` is `focus:`, its `ItemIndicator` shows on `group-selected:`; the row adds `flex-col items-stretch` so the content nsh-base renders fills it, and the indicator's `right-2` from the row's edge is `-right-6` from that content (inside the row's `pr-8`). `ComboboxEmpty`'s `hidden … group-data-empty/…:flex` is `flex`: nsh-base shows it only while no item does. The animations are nsh-base's popup transitions (`menu_common.rs`).
- `multiple` with `ComboboxChips` is not ported: one value.
