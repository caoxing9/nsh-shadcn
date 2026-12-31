# Input Group

> Add addons, buttons, and helper content to inputs. shadcn/ui's Input Group for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/input-group/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/input_group.rs · shadcn/ui: https://ui.shadcn.com/docs/components/input-group · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn input_group() -> View {
    let copied = signal(0_u32);
    columns(
        column().child(section(
            "Demo",
            div("grid w-full max-w-sm gap-6")
                .child(
                    ui::input_group()
                        .child(ui::input_group_addon().icon(Some(IconName::Search)))
                        .child(ui::input_group_input().placeholder(some("Search...")))
                        .child(ui::input_group_addon().align(ui::InputGroupAddonAlign::InlineEnd).label(some("12 results"))),
                )
                .child(
                    ui::input_group()
                        .child(ui::input_group_addon().child(ui::input_group_text("https://")))
                        .child(ui::input_group_input().placeholder(some("example.com")).app_class(some("pl-1!")))
                        .child(
                            ui::input_group_addon().align(ui::InputGroupAddonAlign::InlineEnd).child(
                                ui::input_group_button()
                                    .size(ui::InputGroupButtonSize::IconXs)
                                    .icon(Some(IconName::Info))
                                    .accessibility_label(some("Info"))
                                    .app_class(some("rounded-full")),
                            ),
                        ),
                )
                .child(
                    ui::input_group()
                        .child(ui::input_group_textarea().placeholder(some("Ask, Search or Chat...")))
                        .child(
                            ui::input_group_addon()
                                .align(ui::InputGroupAddonAlign::BlockEnd)
                                .child(
                                    ui::input_group_button()
                                        .variant(ui::ButtonVariant::Outline)
                                        .size(ui::InputGroupButtonSize::IconXs)
                                        .icon(Some(IconName::Plus))
                                        .accessibility_label(some("Attach"))
                                        .app_class(some("rounded-full")),
                                )
                                .child(ui::input_group_button().label(some("Auto")))
                                .child(ui::input_group_text("52% used").app_class(some("ml-auto")))
                                .child(div("shrink-0 bg-border h-full w-px h-4!"))
                                .child(
                                    ui::input_group_button()
                                        .variant(ui::ButtonVariant::Default)
                                        .size(ui::InputGroupButtonSize::IconXs)
                                        .icon(Some(IconName::ArrowUp))
                                        .accessibility_label(some("Send"))
                                        .disabled(true)
                                        .app_class(some("rounded-full")),
                                ),
                        ),
                )
                .child(
                    ui::input_group()
                        .child(ui::input_group_input().placeholder(some("@shadcn")))
                        .child(
                            ui::input_group_addon().align(ui::InputGroupAddonAlign::InlineEnd).child(
                                div("flex size-4 items-center justify-center rounded-full bg-primary text-primary-foreground")
                                    .child(ui::icon(IconName::Check).app_class(some("size-3"))),
                            ),
                        ),
                ),
        ))
        .child(status(move || format!("Copied: {}", copied.get()))),
        column()
            .child(section(
                "Text",
                div("grid w-full max-w-sm gap-6")
                    .child(
                        ui::input_group()
                            .child(ui::input_group_addon().child(ui::input_group_text("$")))
                            .child(ui::input_group_input().placeholder(some("0.00")))
                            .child(
                                ui::input_group_addon()
                                    .align(ui::InputGroupAddonAlign::InlineEnd)
                                    .child(ui::input_group_text("USD")),
                            ),
                    )
                    .child(
                        ui::input_group()
                            .child(ui::input_group_input().placeholder(some("Enter your username")))
                            .child(
                                ui::input_group_addon()
                                    .align(ui::InputGroupAddonAlign::InlineEnd)
                                    .child(ui::input_group_text("@company.com")),
                            ),
                    )
                    .child(
                        ui::input_group()
                            .child(ui::input_group_textarea().placeholder(some("Enter your message")))
                            .child(
                                ui::input_group_addon()
                                    .align(ui::InputGroupAddonAlign::BlockEnd)
                                    .child(ui::input_group_text("120 characters left").app_class(some(
                                        "text-xs text-muted-foreground",
                                    ))),
                            ),
                    ),
            ))
            .child(section(
                "Button",
                div("grid w-full max-w-sm gap-6")
                    .child(
                        ui::input_group()
                            .child(
                                ui::input_group_input()
                                    .default_value(some("https://x.com/shadcn"))
                                    .readonly(true)
                                    .accessibility_label(some("Profile link")),
                            )
                            .child(
                                ui::input_group_addon().align(ui::InputGroupAddonAlign::InlineEnd).child(
                                    ui::input_group_button()
                                        .size(ui::InputGroupButtonSize::IconXs)
                                        .icon(Some(IconName::Copy))
                                        .accessibility_label(some("Copy"))
                                        .on_press(move || copied.update(|n| *n += 1)),
                                ),
                            ),
                    )
                    .child(
                        ui::input_group()
                            .child(ui::input_group_input().placeholder(some("Type to search...")))
                            .child(
                                ui::input_group_addon().align(ui::InputGroupAddonAlign::InlineEnd).child(
                                    ui::input_group_button()
                                        .variant(ui::ButtonVariant::Secondary)
                                        .label(some("Search")),
                                ),
                            ),
                    ),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A field with addons inside its border.
pub fn input_group() -> InputGroupElement;
/// An addon of an `input_group`: `.align(InputGroupAddonAlign::InlineEnd)`.
pub fn input_group_addon() -> InputGroupAddonElement;
/// A small button in an addon: `input_group_button().label(Some("Search".into()))`.
pub fn input_group_button() -> InputGroupButtonElement;
/// Muted text in an addon.
pub fn input_group_text(label: impl Into<SharedString>) -> InputGroupTextElement;
/// The single-line field of an `input_group`.
pub fn input_group_input() -> InputGroupInputElement;
/// The field of several lines of an `input_group`.
pub fn input_group_textarea() -> InputGroupTextareaElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal } from "nsh";
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "nsh-shadcn";

export function InputGroupExample() {
  const query = signal("");
  return (
    <InputGroup>
      <InputGroupAddon icon="search" />
      <InputGroupInput
        placeholder="Search..."
        value={query()}
        onChange={(e) => query.set(e.value)}
        accessibilityLabel="Search"
      />
      <InputGroupAddon align="inline-end">
        <InputGroupButton label="Clear" onPress={() => query.set("")} />
      </InputGroupAddon>
    </InputGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### InputGroup

shadcn's InputGroup: a field with addons (icons, text, buttons) inside its border.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `invalid` | `boolean` | `bool` | `false` | Its control fails the app's checks: a destructive border. |
| `disabled` | `boolean` | `bool` | `false` | Its addons dim (shadcn's `data-disabled`); disable the control too. |
| `children` | `JSX.Element` | `.child(..)` |  | The addons and the control, in the order they show. |

### InputGroupAddon

shadcn's InputGroupAddon: an icon, text or buttons in the group.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `align` | `"inline-start" \| "inline-end" \| "block-start" \| "block-end"` | `InputGroupAddonAlign` | `"inline-start"` | `inline-start`, `inline-end`, `block-start` or `block-end`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon first. |
| `label` | `string \| null` | `Option<SharedString>` |  | Text after the icon. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text: `InputGroupText`, `InputGroupButton`. |

### InputGroupButton

shadcn's InputGroupButton: a small Button in an addon.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text on the button. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"ghost"` | A Button `variant` (default `ghost`). |
| `size` | `"xs" \| "sm" \| "icon-xs" \| "icon-sm"` | `InputGroupButtonSize` | `"xs"` | `xs`, `sm`, `icon-xs` or `icon-sm`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon after the label (alone in the `icon-*` sizes). |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (an icon button's name). |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### InputGroupText

shadcn's InputGroupText: muted text in an addon (`https://`, `USD`).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the text. |
| `label` | `string \| null` | `Option<SharedString>` |  | The text. |

### InputGroupInput

shadcn's InputGroupInput: the group's single-line field.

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

### InputGroupTextarea

shadcn's InputGroupTextarea: the group's field of several lines.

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

- `order-first` / `order-last` (unknown to NSH, which has no `order`): the parts show in the order they are given; put a start addon before the control, an end addon after it.
- `has-[[data-slot=input-group-control]:focus-visible]:…` is `focus-within:…` (a text field always shows its focus).
- The error state, `has-[[data-slot][aria-invalid=true]]:…`, is the group's `invalid` prop's; `group-data-[disabled=true]/input-group:` its `disabled` prop's (shadcn's `data-disabled`).
- Addon's `has-[>button]:ml-[-0.45rem]` follows an [`InputGroupButton`] in it; `[&>kbd]:…` (shadcn's Kbd, another family's) and `[.border-b]:pb-3` / `[.border-t]:pt-3` (a class the app adds) are the app's to add with the border.
- `[&>svg…]:size-3.5` / `size-4` are the button's icon's classes.
- `transition-[color,box-shadow]` is `transition`; `resize-none` (a native field cannot be resized) is left out; `shrink` is added (CSS's default for a flex item).
- A press on an addon focuses the group's control, as shadcn's `onClick` does.
