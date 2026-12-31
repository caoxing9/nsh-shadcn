# Native Select

> A styled native HTML select element with consistent design system integration. shadcn/ui's Native Select for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/native-select/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/native_select.rs · shadcn/ui: https://ui.shadcn.com/docs/components/native-select · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn native_select() -> View {
    let chosen = signal(SharedString::default());
    columns(
        column()
            .child(section(
                "Demo",
                div("flex flex-row").child(
                    ui::native_select(status_options())
                        .accessibility_label(some("Status"))
                        .on_change(move |v: &SharedString| chosen.set(v.clone())),
                ),
            ))
            .child(section(
                "Groups",
                div("flex flex-row").child(ui::native_select([
                    ui::native_select_option("", "Select department"),
                    ui::native_select_option("frontend", "Frontend").group("Engineering"),
                    ui::native_select_option("backend", "Backend").group("Engineering"),
                    ui::native_select_option("devops", "DevOps").group("Engineering"),
                    ui::native_select_option("sales-rep", "Sales Rep").group("Sales"),
                    ui::native_select_option("account-manager", "Account Manager").group("Sales"),
                    ui::native_select_option("sales-director", "Sales Director").group("Sales"),
                    ui::native_select_option("support", "Customer Support").group("Operations"),
                    ui::native_select_option("product-manager", "Product Manager")
                        .group("Operations"),
                    ui::native_select_option("ops-manager", "Operations Manager")
                        .group("Operations"),
                ])),
            ))
            .child(status(move || format!("Status: {}", chosen.get()))),
        column()
            .child(section(
                "Disabled",
                div("flex flex-row").child(
                    ui::native_select([
                        ui::native_select_option("", "Select priority"),
                        ui::native_select_option("low", "Low"),
                        ui::native_select_option("medium", "Medium"),
                        ui::native_select_option("high", "High"),
                        ui::native_select_option("critical", "Critical"),
                    ])
                    .disabled(true),
                ),
            ))
            .child(section(
                "Invalid",
                div("flex flex-row").child(
                    ui::native_select([
                        ui::native_select_option("", "Select role"),
                        ui::native_select_option("admin", "Admin"),
                        ui::native_select_option("editor", "Editor"),
                        ui::native_select_option("viewer", "Viewer"),
                        ui::native_select_option("guest", "Guest"),
                    ])
                    .invalid(true),
                ),
            ))
            .child(section(
                "Small",
                div("flex flex-row")
                    .child(ui::native_select(status_options()).size(ui::NativeSelectSize::Sm)),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A select styled as a browser's: `native_select(vec![native_select_option("todo", "Todo")])`.
pub fn native_select(options: impl IntoIterator<Item = NativeSelectOption>) -> NativeSelectElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { NativeSelect } from "nsh-shadcn";

export function NativeSelectExample() {
  const status = signal("todo");
  return (
    <NativeSelect
      options={[
        { value: "todo", title: "Todo" },
        { value: "in-progress", title: "In Progress" },
        { value: "done", title: "Done" },
      ]}
      value={status()}
      onChange={(e) => status.set(e.value)}
      accessibilityLabel="Status"
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### NativeSelect

shadcn's NativeSelect: `<NativeSelect><NativeSelectOption …/></NativeSelect>`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `options` | `SelectItem[]` | `Vec<SelectItem>` |  | The options: a value and a title each (shadcn's `NativeSelectOption`), a group each optionally (its `NativeSelectOptGroup`). |
| `value` | `string \| null` | `Option<SharedString>` |  | The chosen option's value (controlled): the app keeps it and sets the one `onChange` reports. Without it the select keeps its own, from `defaultValue`, else the first option, as a `<select>` does. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | The value chosen at first, while `value` is not set. |
| `size` | `"default" \| "sm"` | `NativeSelectSize` | `"default"` | `default` or `sm`. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `invalid` | `boolean` | `bool` | `false` | A destructive border and ring (shadcn's `aria-invalid`). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the select. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onChange` | `(e: { value: string }) => void` | `.on_change(\|value: &SharedString\| ..)` | An option was chosen: its value. |

### Types

As TSX has them; in Rust the names are the same, in `nsh_shadcn`.

```ts
/** An item of a `Select`'s or a `Combobox`'s list. */
export interface SelectItem {
  /** What choosing it sets the value to (`value`, `onChange`): unique among the items. */
  value: string;
```

## Where it differs from shadcn/ui in the browser

- The wrapper's `has-[select:disabled]:opacity-50` is the `disabled` prop's `opacity-50`; `data-[size=sm]:` the `size` prop's.
- `aria-invalid:` is the `invalid` prop's: its classes apply while it is set.
- `appearance-none`, `selection:text-primary-foreground` and `placeholder:` (no placeholder or selection on a select) are left out; `transition-[color,box-shadow]` is `transition`.
- `focus-visible:` is `group-focus-within/native-select:`: `nsh_base` wraps the trigger in its own node, which takes the focus, so the trigger shows the focus of the wrapper's group (after a press too, not only after a key).
- A `<select>` is as wide as its longest option: the trigger lays every title out, hidden (`h-0 invisible`), under the chosen one.
- The chevron is inside the trigger rather than the wrapper: `right-3.5` from the wrapper's edge is `right-[13px]` inside the trigger's border.
- The list (the system's menu in a browser) draws as shadcn's Select content: `rounded-md border bg-popover p-1 shadow-md`, its options as SelectItem (`rounded-sm py-1.5 pl-2 pr-8 text-sm focus:bg-accent`), its groups' titles as SelectLabel (`px-2 py-1.5 text-xs text-muted-foreground`). NativeSelectOption's `bg-[Canvas] text-[CanvasText]` (CSS system colors, unknown to NSH) are the popover's colors.
