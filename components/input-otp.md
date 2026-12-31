# Input OTP

> Accessible one-time password component with copy-paste functionality. shadcn/ui's Input OTP for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/input-otp/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/input_otp.rs · shadcn/ui: https://ui.shadcn.com/docs/components/input-otp · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn input_otp() -> View {
    let code = signal(SharedString::default());
    columns(
        column()
            .child(section(
                "Demo",
                div("flex flex-row").child(ui::input_otp(6).groups(2).accessibility_label(some("Demo code"))),
            ))
            .child(section(
                "Single group",
                div("flex flex-row").child(ui::input_otp(6).accessibility_label(some("Single group code"))),
            ))
            .child(section(
                "Separators",
                div("flex flex-row").child(ui::input_otp(6).groups(3).accessibility_label(some("Separated code"))),
            )),
        column()
            .child(section(
                "Controlled",
                div("flex flex-col gap-2")
                    .child(
                        div("flex flex-row").child(
                            ui::input_otp(6)
                                .accessibility_label(some("One-time password"))
                                .value(move || Some(code.get()))
                                .on_change(move |v: &SharedString| code.set(v.clone())),
                        ),
                    )
                    .child(
                        text(move || {
                            let code = code.get();
                            if code.is_empty() {
                                "Enter your one-time password.".to_string()
                            } else {
                                format!("You entered: {code}")
                            }
                        })
                        .app_class(some("text-sm")),
                    ),
            ))
            .child(section(
                "Disabled",
                div("flex flex-row").child(
                    ui::input_otp(6)
                        .groups(2)
                        .default_value(some("123"))
                        .accessibility_label(some("Disabled code"))
                        .disabled(true),
                ),
            ))
            .child(section(
                "Invalid",
                div("flex flex-row").child(
                    ui::input_otp(6)
                        .groups(2)
                        .default_value(some("12"))
                        .accessibility_label(some("Invalid code"))
                        .invalid(true),
                ),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A one-time code of `max_length` digits: `input_otp(6).groups(2)`.
pub fn input_otp(max_length: u32) -> InputOtpElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import { InputOtp } from "nsh-shadcn";

export function InputOtpExample() {
  const code = signal("");
  return (
    <View class="gap-2">
      <InputOtp maxLength={6} groups={2} value={code()} onChange={(e) => code.set(e.value)} accessibilityLabel="Code" />
      <Text class="text-sm text-muted-foreground">{code() === "" ? "Enter your one-time password." : `You entered: ${code()}`}</Text>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### InputOtp

shadcn's InputOTP: `<InputOTP maxLength={6}>` with its groups, slots and separators.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `maxLength` | `number` | `u32` | `6` | How many digits the code has: one cell each. |
| `groups` | `number` | `u32` | `1` | How many groups the cells are split into, a separator between two. |
| `value` | `string \| null` | `Option<SharedString>` |  | The code (controlled): the app keeps it and sets the one `onChange` reports. Without it the input keeps its own, from `defaultValue`. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | The code at first, while `value` is not set. |
| `disabled` | `boolean` | `bool` | `false` | No focus, half opacity. |
| `invalid` | `boolean` | `bool` | `false` | A destructive border on the cells (shadcn's `aria-invalid`). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say for the field. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onChange` | `(e: { value: string }) => void` | `.on_change(\|value: &SharedString\| ..)` | The user changed the code: the code now. |
| `onComplete` | `(e: { value: string }) => void` | `.on_complete(\|value: &SharedString\| ..)` | The user filled the last cell: the code. |

## Where it differs from shadcn/ui in the browser

- `data-[active=true]:` is `focus:`: NSH's variant of the cell that takes the next digit while the field has the focus.
- `has-disabled:opacity-50` is `disabled:opacity-50` (the input is the disabled element).
- `aria-invalid:` is the `invalid` prop's: its classes apply while it is set.
- The caret's `animate-caret-blink duration-1000` is NSH's own blink of the caret (500 ms shown, 500 hidden: the same second).
- `transition-all` stands; the cells' `first:` / `last:` are NSH's.
- The separators (`InputOTPSeparator`, a `MinusIcon` at Lucide's 24 points) are drawn over the container, which `nsh_base` lays out alone: the gap between two groups is the separator's width and the two gaps around it, and the separator sits in its middle. A cell's width other than shadcn's `w-9` moves them off.
- NSH's code is digits only: `input-otp`'s `pattern` (letters too) is not ported.
