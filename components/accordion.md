# Accordion

> A vertically stacked set of interactive headings that each reveal a section of content. shadcn/ui's Accordion for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/accordion/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/accordion.rs · shadcn/ui: https://ui.shadcn.com/docs/components/accordion · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn accordion_page() -> View {
    view().child(accordion_demo())
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// An accordion, one item open at a time: `accordion().collapsible(true)`; `.multiple(true)` for several.
pub fn accordion() -> AccordionElement;
/// An item of an `Accordion`, identified by `value`.
pub fn accordion_item(value: impl Into<SharedString>) -> AccordionItemElement;
/// The heading of an `AccordionItem`, titled `label`.
pub fn accordion_trigger(label: impl Into<SharedString>) -> AccordionTriggerElement;
/// What an open `AccordionItem` shows.
pub fn accordion_content() -> AccordionContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text } from "nsh";
import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "nsh-shadcn";

export function AccordionExample() {
  return (
    <Accordion collapsible defaultValue={["shipping"]} class="w-full">
      <AccordionItem value="product">
        <AccordionTrigger label="Product Information" />
        <AccordionContent>
          <Text>Our flagship product combines technology with sleek design.</Text>
        </AccordionContent>
      </AccordionItem>
      <AccordionItem value="shipping">
        <AccordionTrigger label="Shipping Details" />
        <AccordionContent>
          <Text>Standard delivery takes 3-5 business days.</Text>
        </AccordionContent>
      </AccordionItem>
    </Accordion>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Accordion

shadcn's Accordion: stacked sections that open and close.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string[] \| null` | `Option<Vec<SharedString>>` |  | The open items' values, held by the app; without it the accordion keeps its own, from `defaultValue`. |
| `defaultValue` | `string[]` | `Vec<SharedString>` |  | The open items at first, while `value` is not set. |
| `multiple` | `boolean` | `bool` | `false` | Several items open at once (Radix's `type="multiple"`); without it, opening one closes the other (`type="single"`). |
| `collapsible` | `boolean` | `bool` | `false` | In a single accordion, the open item closes when its trigger is pressed again (Radix's `collapsible`); without it one item stays open. |
| `disabled` | `boolean` | `bool` | `false` | No item opens or closes. |
| `children` | `JSX.Element` | `.child(..)` |  | The `AccordionItem`s. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onValueChange` | `(e: { value: string[] }) => void` | `.on_value_change(\|value: &Vec<SharedString>\| ..)` | The open items changed: their values. |

### AccordionItem

shadcn's AccordionItem: a section, a line under it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string` | `SharedString` |  | What identifies the item in the accordion's value. |
| `disabled` | `boolean` | `bool` | `false` | Its trigger takes no presses. |
| `children` | `JSX.Element` | `.child(..)` |  | Its `AccordionTrigger` and `AccordionContent`. |

### AccordionTrigger

shadcn's AccordionTrigger: the section's heading, a chevron that turns as it opens.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The section's title. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the title, before the chevron. |

### AccordionContent

shadcn's AccordionContent: shown while its item is open.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `contentClass` | `string \| null` | `Option<SharedString>` |  | The classes of the content's `div` (shadcn's `className` of `AccordionContent`), after its `pt-0 pb-4`. |
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

## Where it differs from shadcn/ui in the browser

- `border-b` is `border-b border-border` (NSH has no global border color).
- `[&[data-state=open]>svg]:rotate-180` is the chevron's `group-aria-expanded:rotate-180`, the trigger a `group`.
- `data-[state=closed]:animate-accordion-up` / `data-[state=open]:animate-accordion-down` (keyframes NSH does not have) is the panel's `reveal`: its clipped height springs open and shut.
- Radix's `type="single" | "multiple"` is the `multiple` prop.
- shadcn passes `AccordionContent`'s `className` to the inner `div`; here that is the `content_class` prop (the element's own classes style the panel).
