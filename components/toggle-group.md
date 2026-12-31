# Toggle Group

> A set of two-state buttons that can be toggled on or off. shadcn/ui's Toggle Group for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/toggle-group/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/toggle_group.rs · shadcn/ui: https://ui.shadcn.com/docs/components/toggle-group · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn toggle_group() -> View {
    let on = signal(Vec::<SharedString>::new());
    columns(
        column()
            .child(section(
                "Outline",
                formatting(
                    ui::toggle_group()
                        .r#type(ui::ToggleGroupType::Multiple)
                        .variant(ui::ToggleVariant::Outline)
                        .on_value_change(move |v: &Vec<SharedString>| on.set(v.clone())),
                ),
            ))
            .child(section(
                "Single",
                formatting(ui::toggle_group().default_value(vec!["italic".into()])),
            ))
            .child(section(
                "Small",
                formatting(ui::toggle_group().size(ui::ToggleSize::Sm)),
            ))
            .child(status(move || {
                let on = on.get();
                format!(
                    "On: {}",
                    if on.is_empty() {
                        "none".to_string()
                    } else {
                        on.join(", ")
                    }
                )
            })),
        column()
            .child(section(
                "Large",
                formatting(
                    ui::toggle_group()
                        .r#type(ui::ToggleGroupType::Multiple)
                        .size(ui::ToggleSize::Lg),
                ),
            ))
            .child(section(
                "Disabled",
                formatting(
                    ui::toggle_group()
                        .r#type(ui::ToggleGroupType::Multiple)
                        .disabled(true),
                ),
            ))
            .child(section(
                "Spacing",
                div("flex flex-row").child(
                    ui::toggle_group()
                        .r#type(ui::ToggleGroupType::Multiple)
                        .variant(ui::ToggleVariant::Outline)
                        .spacing(2)
                        .size(ui::ToggleSize::Sm)
                        .child(
                            ui::toggle_group_item("star")
                                .icon(Some(IconName::Star))
                                .label(some("Star")),
                        )
                        .child(
                            ui::toggle_group_item("heart")
                                .icon(Some(IconName::Heart))
                                .label(some("Heart")),
                        )
                        .child(
                            ui::toggle_group_item("bookmark")
                                .icon(Some(IconName::Bookmark))
                                .label(some("Bookmark")),
                        ),
                ),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A group of toggles: `toggle_group().r#type(ToggleGroupType::Multiple)`.
pub fn toggle_group() -> ToggleGroupElement;
/// A toggle of a `toggle_group`, on while the group holds `value`.
pub fn toggle_group_item(value: impl Into<SharedString>) -> ToggleGroupItemElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { ToggleGroup, ToggleGroupItem } from "nsh-shadcn";

export function ToggleGroupExample() {
  const marks = signal(["bold"]);
  return (
    <ToggleGroup type="multiple" variant="outline" value={marks()} onValueChange={(e) => marks.set(e.value)}>
      <ToggleGroupItem value="bold" icon="bold" accessibilityLabel="Bold" />
      <ToggleGroupItem value="italic" icon="italic" accessibilityLabel="Italic" />
      <ToggleGroupItem value="underline" icon="underline" accessibilityLabel="Underline" />
    </ToggleGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### ToggleGroup

shadcn's ToggleGroup: `<ToggleGroup type="multiple" variant="outline">`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `type` | `"single" \| "multiple"` | `ToggleGroupType` | `"single"` | `single` or `multiple`. |
| `value` | `string[] \| null` | `Option<Vec<SharedString>>` |  | The values of the items that are on (controlled): the app keeps them and sets the ones `onValueChange` asks for. Without it the group keeps its own, from `defaultValue`. |
| `defaultValue` | `string[]` | `Vec<SharedString>` |  | The values on at first, while `value` is not set. |
| `variant` | `"default" \| "outline"` | `ToggleVariant` | `"default"` | The items' `variant`: `default` or `outline`. |
| `size` | `"default" \| "sm" \| "lg"` | `ToggleSize` | `"default"` | The items' `size`: `default`, `sm` or `lg`. |
| `spacing` | `number` | `u32` |  | The gap between the items, in Tailwind's spacing steps (4 points each); 0 joins them into one bar. |
| `disabled` | `boolean` | `bool` | `false` | Every item takes no presses, at half opacity. |
| `children` | `JSX.Element` | `.child(..)` |  | The items. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onValueChange` | `(e: { value: string[] }) => void` | `.on_value_change(\|value: &Vec<SharedString>\| ..)` | An item was pressed: the values on now (Radix's `onValueChange`). |

### ToggleGroupItem

shadcn's ToggleGroupItem: one toggle of a `ToggleGroup`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string` | `SharedString` |  | The value the group holds while this item is on. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label. |
| `label` | `string \| null` | `Option<SharedString>` |  | The text on the item. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: what the item turns on (an icon's name). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label. |

## Where it differs from shadcn/ui in the browser

- `gap-[--spacing(var(--gap))]` (a CSS variable NSH has no syntax for) is `gap-<spacing>`, the same length.
- `data-[spacing=0]:` and `data-[variant=outline]:` are the group's `spacing` and `variant` props'; `first:` and `last:` are NSH's.
- `data-[spacing=default]:data-[variant=outline]:shadow-xs` never applies in shadcn (`data-spacing` is a number) and is left out.
