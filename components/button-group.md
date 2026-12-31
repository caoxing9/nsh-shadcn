# Button Group

> A container that groups related buttons together with consistent styling. shadcn/ui's Button Group for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/button-group/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/button_group.rs · shadcn/ui: https://ui.shadcn.com/docs/components/button-group · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn button_group() -> View {
    let archived = signal(0_u32);
    columns(
        column()
            .child(section(
                "Demo",
                div("flex flex-row").child(
                    ui::button_group()
                        .child(
                            ui::button_group()
                                .item(ui::icon_button(IconName::ArrowLeft, "Go Back").outline()),
                        )
                        .child(
                            ui::button_group()
                                .item(
                                    ui::button("Archive")
                                        .outline()
                                        .on_press(move || archived.update(|n| *n += 1)),
                                )
                                .item(ui::button("Report").outline()),
                        )
                        .child(
                            ui::button_group()
                                .item(ui::button("Snooze").outline())
                                .item(
                                    ui::icon_button(IconName::Ellipsis, "More Options").outline(),
                                ),
                        ),
                ),
            ))
            .child(section(
                "Size",
                div("flex flex-col items-start gap-8")
                    .child(
                        ui::button_group()
                            .item(ui::button("Small").outline().sm())
                            .item(ui::button("Button").outline().sm())
                            .item(ui::button("Group").outline().sm())
                            .item(
                                ui::icon_button(IconName::Plus, "Add")
                                    .outline()
                                    .size(ui::ButtonSize::IconSm),
                            ),
                    )
                    .child(
                        ui::button_group()
                            .item(ui::button("Default").outline())
                            .item(ui::button("Button").outline())
                            .item(ui::button("Group").outline())
                            .item(ui::icon_button(IconName::Plus, "Add").outline()),
                    )
                    .child(
                        ui::button_group()
                            .item(ui::button("Large").outline().lg())
                            .item(ui::button("Button").outline().lg())
                            .item(ui::button("Group").outline().lg())
                            .item(
                                ui::icon_button(IconName::Plus, "Add")
                                    .outline()
                                    .size(ui::ButtonSize::IconLg),
                            ),
                    ),
            ))
            .child(status(move || format!("Archived: {}", archived.get()))),
        column()
            .child(section(
                "Orientation",
                div("flex flex-row").child(
                    ui::button_group()
                        .vertical()
                        .accessibility_label(some("Media controls"))
                        .item(ui::icon_button(IconName::Plus, "Volume up").outline())
                        .item(ui::icon_button(IconName::Minus, "Volume down").outline()),
                ),
            ))
            .child(section(
                "Separator and split",
                div("flex flex-row items-center gap-8")
                    .child(
                        ui::button_group()
                            .item(ui::button("Copy").secondary().sm())
                            .item(ui::button_group_separator())
                            .item(ui::button("Paste").secondary().sm()),
                    )
                    .child(
                        ui::button_group()
                            .item(ui::button("Button").secondary())
                            .item(ui::button_group_separator())
                            .item(ui::icon_button(IconName::Plus, "Add").secondary()),
                    ),
            ))
            .child(section(
                "Input",
                div("flex flex-row").child(
                    ui::button_group()
                        .item(ui::input().placeholder(some("Search...")))
                        .item(
                            ui::icon_button(IconName::Search, "Search")
                                .outline()
                                .size(ui::ButtonSize::Default),
                        ),
                ),
            ))
            .child(section(
                "Nested",
                div("flex flex-row").child(
                    ui::button_group()
                        .child(
                            ui::button_group()
                                .item(ui::button("1").outline().sm())
                                .item(ui::button("2").outline().sm())
                                .item(ui::button("3").outline().sm())
                                .item(ui::button("4").outline().sm())
                                .item(ui::button("5").outline().sm()),
                        )
                        .child(
                            ui::button_group()
                                .item(
                                    ui::icon_button(IconName::ArrowLeft, "Previous")
                                        .outline()
                                        .size(ui::ButtonSize::IconSm),
                                )
                                .item(
                                    ui::icon_button(IconName::ArrowRight, "Next")
                                        .outline()
                                        .size(ui::ButtonSize::IconSm),
                                ),
                        ),
                ),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Buttons joined into one bar: `button_group().item(button("A").outline())`.
pub fn button_group() -> ButtonGroupElement;
// ButtonGroupElement: .vertical()
/// A text joined to a `button_group`'s buttons.
pub fn button_group_text(label: impl Into<SharedString>) -> ButtonGroupTextElement;
/// A line between two buttons of a `button_group`.
pub fn button_group_separator() -> ButtonGroupSeparatorElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Button, ButtonGroup } from "nsh-shadcn";

export function ButtonGroupExample() {
  return (
    <ButtonGroup accessibilityLabel="Message actions">
      <Button label="Archive" variant="outline" />
      <Button label="Report" variant="outline" />
      <Button icon="ellipsis" size="icon" variant="outline" accessibilityLabel="More" />
    </ButtonGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### ButtonGroup

shadcn's ButtonGroup: buttons joined into one bar.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"horizontal" \| "vertical"` | `ButtonGroupOrientation` | `"horizontal"` | `horizontal` or `vertical`. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the group. |
| `children` | `JSX.Element` | `.child(..)` |  | The buttons, inputs, texts and separators. |

### ButtonGroupText

shadcn's ButtonGroupText: a text (a label, a unit) joined to the group's buttons.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the text. |
| `label` | `string \| null` | `Option<SharedString>` |  | The text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text. |

### ButtonGroupSeparator

shadcn's ButtonGroupSeparator: a line between two buttons (that have no border of their own).
