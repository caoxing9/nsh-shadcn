# Switch

> A control that allows the user to toggle between checked and not checked. shadcn/ui's Switch for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/switch/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/switch.rs · shadcn/ui: https://ui.shadcn.com/docs/components/switch · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn switch() -> View {
    let airplane = signal(false);
    columns(
        column()
            .child(section(
                "Demo",
                div("flex items-center gap-2")
                    .child(
                        ui::switch()
                            .accessibility_label(some("Airplane Mode"))
                            .on_checked_change(move |checked: &bool| airplane.set(*checked)),
                    )
                    .child(label("Airplane Mode")),
            ))
            .child(status(move || {
                format!(
                    "Airplane mode: {}",
                    if airplane.get() { "on" } else { "off" }
                )
            })),
        column()
            .child(section(
                "Sizes",
                div("flex items-center gap-4")
                    .child(ui::switch().size(ui::SwitchSize::Sm).accessibility_label(some("Small off")))
                    .child(ui::switch().size(ui::SwitchSize::Sm).default_checked(true).accessibility_label(some("Small on")))
                    .child(ui::switch().accessibility_label(some("Default off")))
                    .child(ui::switch().default_checked(true).accessibility_label(some("Default on"))),
            ))
            .child(section(
                "Disabled",
                div("flex items-center gap-4")
                    .child(ui::switch().disabled(true).accessibility_label(some("Disabled off")))
                    .child(ui::switch().disabled(true).default_checked(true).accessibility_label(some("Disabled on"))),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A switch: `switch().on_checked_change(..)`.
pub fn switch() -> SwitchElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, View } from "nsh";
import { Label, Switch } from "nsh-shadcn";

export function SwitchExample() {
  const airplane = signal(false);
  return (
    <View class="flex-row items-center gap-2">
      <Switch checked={airplane()} onCheckedChange={(e) => airplane.set(e.checked)} accessibilityLabel="Airplane mode" />
      <Label text="Airplane Mode" />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Switch

shadcn's Switch: `<Switch onCheckedChange={..} />`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `checked` | `boolean \| null` | `Option<bool>` |  | On or off (controlled): the app keeps the value and sets the one `onCheckedChange` asks for. Without it the switch keeps its own, from `defaultChecked`. |
| `defaultChecked` | `boolean` | `bool` | `false` | On at first, while `checked` is not set. |
| `size` | `"default" \| "sm"` | `SwitchSize` | `"default"` | `default` or `sm`. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: what the switch turns on. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onCheckedChange` | `(e: { checked: boolean }) => void` | `.on_checked_change(\|checked: &bool\| ..)` | It was pressed: the value it asks for (Radix's `onCheckedChange`). |

## Where it differs from shadcn/ui in the browser

- `data-[state=checked]:` is `checked:`, and `data-[state=unchecked]:` the plain class; in dark, `dark:checked:bg-primary` (root) keeps the checked fill over `dark:bg-input/80`, which CSS's exclusive states do.
- `data-[size=…]:` / `group-data-[size=…]/switch:` are the `size` prop's.
- `translate-x-[calc(100%-2px)]` (unknown to NSH) is the length it comes to: 14 points (`translate-x-3.5`) at the default size, 10 (`translate-x-2.5`) at `sm`.
- `peer` is left out (NSH has no `peer-*`).
