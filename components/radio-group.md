# Radio Group

> A set of checkable buttons—known as radio buttons—where no more than one of the buttons can be checked at a time. shadcn/ui's Radio Group for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/radio-group/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/radio_group.rs · shadcn/ui: https://ui.shadcn.com/docs/components/radio-group · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn radio_group() -> View {
    let density = signal(SharedString::from("comfortable"));
    columns(
        column()
            .child(section(
                "Demo",
                div("flex flex-col").child(
                    ui::radio_group()
                        .default_value(some("comfortable"))
                        .on_value_change(move |value: &SharedString| density.set(value.clone()))
                        .child(radio_option("default", "Default"))
                        .child(radio_option("comfortable", "Comfortable"))
                        .child(radio_option("compact", "Compact")),
                ),
            ))
            .child(status(move || format!("Density: {}", density.get()))),
        column().child(section(
            "Disabled",
            div("flex flex-col").child(
                ui::radio_group()
                    .default_value(some("one"))
                    .disabled(true)
                    .child(radio_option("one", "Option One"))
                    .child(radio_option("two", "Option Two")),
            ),
        )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A set of radio items, one checked: `radio_group().default_value(Some("a".into()))`.
pub fn radio_group() -> RadioGroupElement;
/// An option of a `radio_group`, checked while the group holds `value`.
pub fn radio_group_item(value: impl Into<SharedString>) -> RadioGroupItemElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, View } from "nsh";
import { Label, RadioGroup, RadioGroupItem } from "nsh-shadcn";

export function RadioGroupExample() {
  const density = signal("default");
  return (
    <RadioGroup value={density()} onValueChange={(e) => density.set(e.value)} accessibilityLabel="Density">
      <View class="flex-row items-center gap-3">
        <RadioGroupItem value="default" accessibilityLabel="Default" />
        <Label text="Default" />
      </View>
      <View class="flex-row items-center gap-3">
        <RadioGroupItem value="compact" accessibilityLabel="Compact" />
        <Label text="Compact" />
      </View>
    </RadioGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### RadioGroup

shadcn's RadioGroup: `<RadioGroup defaultValue="comfortable">`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string \| null` | `Option<SharedString>` |  | The value of the checked item (controlled): the app keeps it and sets the one `onValueChange` asks for. Without it the group keeps its own, from `defaultValue`. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | The value checked at first, while `value` is not set. |
| `disabled` | `boolean` | `bool` | `false` | Every item takes no presses, at half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the set. |
| `children` | `JSX.Element` | `.child(..)` |  | The items, and whatever lays them out (a row with a label each). |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onValueChange` | `(e: { value: string }) => void` | `.on_value_change(\|value: &SharedString\| ..)` | An item was chosen: its value (Radix's `onValueChange`). |

### RadioGroupItem

shadcn's RadioGroupItem: one option of a `RadioGroup`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string` | `SharedString` |  | The value the group holds while this item is checked. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `invalid` | `boolean` | `bool` | `false` | The choice fails the app's checks: a destructive border and ring. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: the option (shadcn's label is a separate `Label`). |

## Where it differs from shadcn/ui in the browser

- The indicator, `CircleIcon` with `absolute top-1/2 left-1/2 size-2 -translate-x-1/2 -translate-y-1/2 fill-primary`, is that circle with those classes, filled with the text color (`text-primary` on the item): Lucide's circle stroked and filled.
- `aria-invalid:` is the item's `invalid` prop: its classes apply while it is set (`nsh_base`'s radio reports no invalid state).
- `mt-px` beside a [`super::FieldContent`] in a horizontal field is Field's `[&>[role=radio]]:mt-px`.
