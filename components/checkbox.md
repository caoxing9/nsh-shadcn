# Checkbox

> A control that allows the user to toggle between checked and not checked. shadcn/ui's Checkbox for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/checkbox/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/checkbox.rs · shadcn/ui: https://ui.shadcn.com/docs/components/checkbox · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn checkbox() -> View {
    let terms = signal(false);
    let all = signal(None::<bool>);
    let card = signal(true);
    columns(
        column().child(section(
            "Demo",
            div("flex flex-col gap-6")
                .child(
                    div("flex items-center gap-3")
                        .child(
                            ui::checkbox()
                                .accessibility_label(some("Terms"))
                                .on_checked_change(move |checked: &bool| terms.set(*checked)),
                        )
                        .child(label("Accept terms and conditions")),
                )
                .child(
                    div("flex items-start gap-3")
                        .child(ui::checkbox().default_checked(true).accessibility_label(some("Accept terms and conditions")))
                        .child(
                            div("grid shrink gap-2")
                                .child(label("Accept terms and conditions"))
                                .child(p(
                                    "By clicking this checkbox, you agree to the terms and conditions.",
                                    "text-sm text-muted-foreground",
                                )),
                        ),
                )
                .child(
                    div("flex items-start gap-3")
                        .child(ui::checkbox().disabled(true).accessibility_label(some("Notifications")))
                        .child(div("flex items-center gap-2 text-sm leading-none font-medium select-none opacity-50").child(text("Enable notifications"))),
                )
                .child(
                    view()
                        .app_class(move || Some(SharedString::from(if card.get() {
                            "flex items-start gap-3 rounded-lg border border-border p-3 hover:bg-accent/50 border-blue-600 bg-blue-50 dark:border-blue-900 dark:bg-blue-950"
                        } else {
                            "flex items-start gap-3 rounded-lg border border-border p-3 hover:bg-accent/50"
                        })))
                        .child(ui::checkbox().default_checked(true).accessibility_label(some("Notifications card")).on_checked_change(move |c: &bool| card.set(*c)).app_class(some(
                            "checked:border-blue-600 checked:bg-blue-600 checked:text-white dark:checked:border-blue-700 dark:checked:bg-blue-700",
                        )))
                        .child(
                            div("grid shrink gap-1.5 font-normal")
                                .child(p("Enable notifications", "text-sm leading-none font-medium"))
                                .child(p(
                                    "You can enable or disable notifications at any time.",
                                    "text-sm text-muted-foreground",
                                )),
                        ),
                ),
        )),
        column()
            .child(section(
                "With text",
                div("flex gap-2")
                    .child(ui::checkbox().accessibility_label(some("Terms of Service")))
                    .child(
                        div("grid shrink gap-1.5 leading-none")
                            .child(p("Accept terms and conditions", "text-sm leading-none font-medium"))
                            .child(p(
                                "You agree to our Terms of Service and Privacy Policy.",
                                "text-sm text-muted-foreground",
                            )),
                    ),
            ))
            .child(section(
                "Invalid",
                div("flex items-center gap-2")
                    .child(ui::checkbox().invalid(true).accessibility_label(some("Invalid terms")))
                    .child(label("Accept terms and conditions")),
            ))
            .child(section(
                "Indeterminate",
                div("flex items-center gap-2")
                    .child(
                        ui::checkbox()
                            .checked(move || Some(all.get() == Some(true)))
                            .indeterminate(move || all.get().is_none())
                            .on_checked_change(move |on: &bool| all.set(Some(*on)))
                            .accessibility_label(some("Select all")),
                    )
                    .child(label("Select all")),
            ))
            .child(status(move || format!("Accepted: {}", if terms.get() { "yes" } else { "no" }))),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A checkbox: `checkbox().default_checked(true)`.
pub fn checkbox() -> CheckboxElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, View } from "nsh";
import { Checkbox, Label } from "nsh-shadcn";

export function CheckboxExample() {
  const email = signal(true);
  const push = signal(false);
  const all = () => email() && push();
  const setAll = (on: boolean) => {
    email.set(on);
    push.set(on);
  };
  return (
    <View class="gap-3">
      <View class="flex-row items-center gap-3">
        <Checkbox
          checked={all()}
          indeterminate={email() !== push()}
          onCheckedChange={(e) => setAll(e.checked)}
          accessibilityLabel="All notifications"
        />
        <Label text="All notifications" onPress={() => setAll(!all())} />
      </View>
      <View class="flex-row items-center gap-3 pl-7">
        <Checkbox checked={email()} onCheckedChange={(e) => email.set(e.checked)} accessibilityLabel="Email" />
        <Label text="Email" onPress={() => email.update((v) => !v)} />
      </View>
      <View class="flex-row items-center gap-3 pl-7">
        <Checkbox checked={push()} onCheckedChange={(e) => push.set(e.checked)} accessibilityLabel="Push" />
        <Label text="Push" onPress={() => push.update((v) => !v)} />
      </View>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Checkbox

shadcn's Checkbox: `<Checkbox defaultChecked onCheckedChange={..} />`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `checked` | `boolean \| null` | `Option<bool>` |  | Checked or not (controlled): the app keeps the value and sets the one `onCheckedChange` asks for. Without it the checkbox keeps its own, from `defaultChecked`. |
| `defaultChecked` | `boolean` | `bool` | `false` | Checked at first, while `checked` is not set. |
| `indeterminate` | `boolean` | `bool` | `false` | Neither checked nor unchecked, whatever `checked` is: a "select all" over a partial selection (Radix's `checked="indeterminate"`). The app keeps it; a press asks for checked. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `invalid` | `boolean` | `bool` | `false` | The value fails the app's checks: a destructive border and ring (shadcn's `aria-invalid`). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: what the checkbox is for (shadcn's label is a separate `Label`). |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onCheckedChange` | `(e: { checked: boolean }) => void` | `.on_checked_change(\|checked: &bool\| ..)` | It was pressed: the value it asks for (Radix's `onCheckedChange`). |

## Where it differs from shadcn/ui in the browser

- `data-[state=checked]:` is `checked:`: NSH's variant of the checked state the root reports.
- `focus-visible:checked:border-primary` is added: in CSS `data-[state=checked]:border-primary` comes after `focus-visible:border-ring`, so a focused checked box keeps its primary border; NSH ranks `checked:` below the interaction states.
- `peer` is left out (NSH has no `peer-*`): a label beside a disabled checkbox dims itself.
- `flex items-center justify-center` is added: the root is a `<button>` in shadcn, which centers its content.
- `border` is `border border-input` already in shadcn.
- On a touch screen it takes presses 8 points around the box.
- Radix's `checked="indeterminate"` is the `indeterminate` prop. It looks as shadcn draws it in every style, the unchecked box holding the same check mark, and screen readers say it is mixed.
