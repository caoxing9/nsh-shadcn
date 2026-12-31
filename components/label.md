# Label

> Renders an accessible label associated with controls. shadcn/ui's Label for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/label/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/label.rs · shadcn/ui: https://ui.shadcn.com/docs/components/label · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn label() -> View {
    let accepted = signal(false);
    let toggle = move || accepted.update(|a| *a = !*a);
    view().child(
        view()
            .app_class(cls("flex items-center space-x-2"))
            .child(
                nsh_base::checkbox()
                    .checked(accepted)
                    .accessibility_label("Accept terms and conditions")
                    .indicator_class(cls(CHECKBOX))
                    .indicator(dynamic(move || {
                        accepted.get().then(|| {
                            ui::icon(IconName::Check)
                                .app_class(cls("size-3.5"))
                                .into_element()
                        })
                    }))
                    .on_change(move |checked: &bool| accepted.set(*checked)),
            )
            .child(ui::label("Accept terms and conditions").on_press(toggle)),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A label: `label("Email")`.
pub fn label(text: impl Into<SharedString>) -> LabelElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, View } from "nsh";
import { Checkbox, Label } from "nsh-shadcn";

export function LabelExample() {
  const accepted = signal(false);
  return (
    <View class="flex-row items-center gap-2">
      <Checkbox checked={accepted()} onCheckedChange={(e) => accepted.set(e.checked)} accessibilityLabel="Accept terms" />
      <Label text="Accept terms and conditions" onPress={() => accepted.update((on) => !on)} />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Label

shadcn's Label: the name of a control beside it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The label's text. |
| `disabled` | `boolean` | `bool` | `false` | The control it names is disabled: dimmed, and presses do nothing. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text (shadcn's label can hold its control). |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed: what HTML's `<label for>` does, the app does here (checks the checkbox, focuses the input). |

## Where it differs from shadcn/ui in the browser

- `peer-disabled:cursor-not-allowed peer-disabled:opacity-50` and `group-data-[disabled=true]:pointer-events-none group-data-[disabled=true]:opacity-50` dim the label of a disabled control; NSH has no `peer-` or `group-data-` selectors, so the `disabled` prop does (`cursor-not-allowed opacity-50`, and no presses).
- Radix's `htmlFor` (a click on the label is a click on its control) is the `onPress` event: the app presses the control.
