# Input

> A text input component for forms and user data entry with built-in styling and accessibility features. shadcn/ui's Input for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/input/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/input.rs · shadcn/ui: https://ui.shadcn.com/docs/components/input · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn input() -> View {
    columns(
        column()
            .child(section(
                "Default",
                div("flex w-full max-w-sm flex-col")
                    .child(ui::input().placeholder(some("Email")).email()),
            ))
            .child(section(
                "Disabled",
                div("flex w-full max-w-sm flex-col").child(
                    ui::input()
                        .placeholder(some("Email"))
                        .email()
                        .disabled(true),
                ),
            ))
            .child(section(
                "Invalid",
                div("flex w-full max-w-sm flex-col").child(
                    ui::input()
                        .placeholder(some("Email"))
                        .default_value(some("not an email"))
                        .email()
                        .invalid(true),
                ),
            )),
        column()
            .child(section(
                "With label",
                div("grid w-full max-w-sm items-center gap-3")
                    .child(label("Email"))
                    .child(ui::input().placeholder(some("Email")).email()),
            ))
            .child(section(
                "With button",
                div("flex w-full max-w-sm items-center gap-2")
                    .child(ui::input().placeholder(some("Email")).email())
                    .child(ui::button("Subscribe").outline()),
            ))
            .child(section(
                "With text",
                div("grid w-full max-w-sm items-center gap-3")
                    .child(label("Email"))
                    .child(ui::input().placeholder(some("Email")).email())
                    .child(p(
                        "Enter your email address.",
                        "text-sm text-muted-foreground",
                    )),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A text field: `input().placeholder(Some("Email".into())).email()`.
pub fn input() -> InputElement;
// InputElement: .email() .password()
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Input } from "nsh-shadcn";

export function InputExample() {
  const email = signal("");
  return (
    <Input
      type="email"
      placeholder="Email"
      value={email()}
      onChange={(e) => email.set(e.value)}
      accessibilityLabel="Email"
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Input

shadcn's Input: `<Input type="email" placeholder="Email" />`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `string \| null` | `Option<SharedString>` |  | The text (controlled): the app keeps it and sets the one `onChange` reports. Without it the field keeps its own, from `defaultValue`. |
| `defaultValue` | `string \| null` | `Option<SharedString>` |  | The text at first, while `value` is not set. |
| `placeholder` | `string \| null` | `Option<SharedString>` |  | Shown while the field is empty. |
| `type` | `"text" \| "email" \| "password" \| "number" \| "search" \| "tel" \| "url"` | `InputType` | `"text"` | `text`, `email`, `password`, `number`, `search`, `tel` or `url`. |
| `disabled` | `boolean` | `bool` | `false` | No focus, no editing, half opacity. |
| `readonly` | `boolean` | `bool` | `false` | The text can be selected and copied, not changed. |
| `invalid` | `boolean` | `bool` | `false` | The value fails the app's checks: a destructive border and ring (shadcn's `aria-invalid`). |
| `submitOnReturn` | `boolean` | `bool` | `false` | In a field of several lines, Return submits and Shift with Return breaks the line, as in a chat's composer. A phone's return key submits too. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: what the field is for, when no label names it. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onChange` | `(e: { value: string }) => void` | `.on_change(\|value: &SharedString\| ..)` | The user changed the text: the text now. |
| `onSubmit` | `(e: { value: string }) => void` | `.on_submit(\|value: &SharedString\| ..)` | Return was pressed in a single-line field, or in one of several lines with `submitOnReturn`: its text. |
| `onFocus` | `() => void` | `.on_focus(\|\| ..)` | It took the keyboard focus. |
| `onBlur` | `() => void` | `.on_blur(\|\| ..)` | It lost the keyboard focus. |

## Where it differs from shadcn/ui in the browser

- `shrink` is added: a flex item shrinks in CSS by default, not in NSH, and shadcn's `w-full min-w-0` field shrinks beside a button.
- `transition-[color,box-shadow]` (an arbitrary property list, unknown to NSH) is `transition`.
- `selection:text-primary-foreground`: NSH's `selection:` takes the highlight's color only; the selected text keeps its color.
- `file:…` (the file button of `type="file"`) is left out: NSH's field has no file type (pick files with `pick_files`).
- `aria-invalid:` follows the `invalid` prop, which the field reports to screen readers as invalid.
- Textarea's `field-sizing-content` (unknown to NSH): the field's height follows its text's (`onContentSizeChange`), over `min-h-16`.
