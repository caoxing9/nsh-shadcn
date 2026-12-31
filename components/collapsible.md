# Collapsible

> An interactive component which expands/collapses a panel. shadcn/ui's Collapsible for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/collapsible/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/collapsible.rs · shadcn/ui: https://ui.shadcn.com/docs/components/collapsible · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn collapsible_page() -> View {
    let open = signal(false);
    view().items_start().child(
        ui::collapsible()
            .open(move || Some(open.get()))
            .on_open_change(move |next: &bool| open.set(*next))
            .app_class(Some("flex w-[350px] flex-col gap-2".into()))
            .child(
                div("flex items-center justify-between gap-4 px-4")
                    .child(span("@peduarte starred 3 repositories", "text-sm font-semibold"))
                    .child(
                        ui::collapsible_trigger()
                            .variant(Some(ui::ButtonVariant::Ghost))
                            .size(ui::ButtonSize::Icon)
                            .icon(Some(ui::IconName::ChevronsUpDown))
                            .accessibility_label(Some("Toggle".into()))
                            .app_class(Some("size-8".into())),
                    ),
            )
            .child(repo("@radix-ui/primitives"))
            .child(
                ui::collapsible_content()
                    .content_class(Some("flex flex-col gap-2".into()))
                    .child(repo("@radix-ui/colors"))
                    .child(repo("@stitches/react")),
            ),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A collapsible, closed at first.
pub fn collapsible() -> CollapsibleElement;
/// What opens and closes a `Collapsible`; `.variant(Some(..))` gives it a button's look.
pub fn collapsible_trigger() -> CollapsibleTriggerElement;
/// What an open `Collapsible` shows.
pub fn collapsible_content() -> CollapsibleContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "nsh-shadcn";

export function CollapsibleExample() {
  const open = signal(true);
  return (
    <Collapsible open={open()} onOpenChange={(e) => open.set(e.open)} class="w-[350px] gap-2">
      <View class="flex-row items-center justify-between px-4">
        <Text class="text-sm font-semibold">Starred repositories</Text>
        <CollapsibleTrigger icon="chevrons-up-down" variant="ghost" size="icon" accessibilityLabel="Toggle" />
      </View>
      <CollapsibleContent>
        <Text class="rounded-md border border-border px-4 py-2 font-mono text-sm">@radix-ui/colors</Text>
      </CollapsibleContent>
    </Collapsible>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Collapsible

shadcn's Collapsible: content its trigger shows and hides.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open, held by the app; without it the collapsible keeps its own, from `defaultOpen`. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `disabled` | `boolean` | `bool` | `false` | The trigger takes no presses. |
| `children` | `JSX.Element` | `.child(..)` |  | The `CollapsibleTrigger`, the `CollapsibleContent` and what shows either way. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | The trigger was pressed: whether it is open now. |

### CollapsibleTrigger

shadcn's CollapsibleTrigger: a press opens or closes its collapsible.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link" \| null` | `Option<ButtonVariant>` |  | A button's look (`Button`'s `variant`); none: the app's classes. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | The button's size, with a `variant`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label. |
| `label` | `string \| null` | `Option<SharedString>` |  | Its text. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say, when there is no label (shadcn's `sr-only` text). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

### CollapsibleContent

shadcn's CollapsibleContent: in the tree while its collapsible is open.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `contentClass` | `string \| null` | `Option<SharedString>` |  | The classes of the view the content is laid out in (shadcn's `className` of `CollapsibleContent`). |
| `children` | `JSX.Element` | `.child(..)` |  | What shows while open. |

## Where it differs from shadcn/ui in the browser

- `CollapsibleTrigger asChild` around a `Button` is the trigger with a button's look: its `variant`, `size`, `icon` and `label` are `Button`'s (`button.tsx`'s classes); without a `variant` it has no look of its own. NSH gives a press to the innermost view that takes presses, so a trigger cannot wrap a button that presses itself.
- Radix hides the closed content (`hidden`); here it is out of the layout while closed, so a `gap` around it leaves no room.
- `nsh_base`'s `Collapsible` places the content in a view of its own: shadcn's `className` of `CollapsibleContent`, which lays the content out, is the `content_class` prop (the element's own classes style the region around it).
