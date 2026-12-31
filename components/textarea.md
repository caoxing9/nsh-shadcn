# Textarea

> Displays a form textarea or a component that looks like a textarea. shadcn/ui's Textarea for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/textarea/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/mod.rs · shadcn/ui: https://ui.shadcn.com/docs/components/textarea · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn textarea() -> View {
    let message = signal(SharedString::default());
    columns(
        column()
            .child(section(
                "Default",
                div("flex w-full flex-col")
                    .child(ui::textarea().placeholder(some("Type your message here."))),
            ))
            .child(section(
                "Disabled",
                div("flex w-full flex-col").child(
                    ui::textarea()
                        .placeholder(some("Type your message here."))
                        .disabled(true),
                ),
            ))
            .child(status(move || format!("Message: {}", message.get()))),
        column()
            .child(section(
                "With label",
                div("grid w-full gap-3")
                    .child(label("Your message"))
                    .child(ui::textarea().placeholder(some("Type your message here."))),
            ))
            .child(section(
                "With button",
                div("grid w-full gap-2")
                    .child(
                        ui::textarea()
                            .placeholder(some("Write a message"))
                            .on_change(move |value: &SharedString| message.set(value.clone())),
                    )
                    .child(ui::button("Send message")),
            ))
            .child(section(
                "With text",
                div("grid w-full gap-3")
                    .child(label("Your Message"))
                    .child(ui::textarea().placeholder(some("Type your message here.")))
                    .child(p(
                        "Your message will be copied to the support team.",
                        "text-sm text-muted-foreground",
                    )),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A text field of several lines, as tall as its text.
pub fn textarea() -> TextareaElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { Textarea } from "nsh-shadcn";

export function TextareaExample() {
  const message = signal("");
  return (
    <Textarea
      placeholder="Type your message here."
      value={message()}
      onChange={(e) => message.set(e.value)}
      accessibilityLabel="Message"
    />
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Textarea

shadcn's Textarea: `<Textarea placeholder="Type your message here." />`.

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
