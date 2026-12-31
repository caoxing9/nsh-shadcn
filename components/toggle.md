# Toggle

> A two-state button that can be either on or off. shadcn/ui's Toggle for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/toggle/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/toggle.rs · shadcn/ui: https://ui.shadcn.com/docs/components/toggle · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn toggle() -> View {
    let bookmarked = signal(false);
    columns(
        column()
            .child(section(
                "Demo",
                div("flex flex-row").child(
                    ui::toggle()
                        .outline()
                        .sm()
                        .pressed(move || Some(bookmarked.get()))
                        .on_pressed_change(move |on: &bool| bookmarked.set(*on))
                        .accessibility_label(some("Toggle bookmark"))
                        .app_class(some("aria-pressed:bg-transparent"))
                        .child(dynamic(move || {
                            if bookmarked.get() {
                                blue_bookmark()
                            } else {
                                ui::icon(IconName::Bookmark).into_element()
                            }
                        }))
                        .child(text("Bookmark")),
                ),
            ))
            .child(section(
                "Outline",
                div("flex flex-row").child(
                    ui::toggle()
                        .outline()
                        .icon(Some(IconName::Italic))
                        .accessibility_label(some("Toggle italic")),
                ),
            ))
            .child(section(
                "With text",
                div("flex flex-row").child(
                    ui::toggle()
                        .icon(Some(IconName::Italic))
                        .label(some("Italic"))
                        .accessibility_label(some("Toggle italic")),
                ),
            ))
            .child(status(move || {
                format!(
                    "Bookmarked: {}",
                    if bookmarked.get() { "yes" } else { "no" }
                )
            })),
        column()
            .child(section(
                "Sizes",
                div("flex flex-row items-center gap-2")
                    .child(
                        ui::toggle()
                            .sm()
                            .icon(Some(IconName::Italic))
                            .accessibility_label(some("Small")),
                    )
                    .child(
                        ui::toggle()
                            .icon(Some(IconName::Italic))
                            .accessibility_label(some("Default")),
                    )
                    .child(
                        ui::toggle()
                            .lg()
                            .icon(Some(IconName::Italic))
                            .accessibility_label(some("Large")),
                    ),
            ))
            .child(section(
                "On",
                div("flex flex-row items-center gap-2")
                    .child(
                        ui::toggle()
                            .default_pressed(true)
                            .icon(Some(IconName::Bold))
                            .accessibility_label(some("Bold on")),
                    )
                    .child(
                        ui::toggle()
                            .outline()
                            .default_pressed(true)
                            .icon(Some(IconName::Bold))
                            .accessibility_label(some("Bold on outline")),
                    ),
            ))
            .child(section(
                "Disabled",
                div("flex flex-row").child(
                    ui::toggle()
                        .disabled(true)
                        .icon(Some(IconName::Underline))
                        .accessibility_label(some("Toggle underline")),
                ),
            )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A toggle button: `toggle().icon(Some(IconName::Italic))`.
pub fn toggle() -> ToggleElement;
// ToggleElement: .outline() .sm() .lg()
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, View } from "nsh";
import { Toggle } from "nsh-shadcn";

export function ToggleExample() {
  const bold = signal(false);
  return (
    <View class="flex-row gap-2">
      <Toggle icon="bold" pressed={bold()} onPressedChange={(e) => bold.set(e.pressed)} accessibilityLabel="Bold" />
      <Toggle icon="bookmark" label="Bookmark" variant="outline" size="sm" />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Toggle

shadcn's Toggle: `<Toggle aria-label="Toggle italic"><Italic /></Toggle>`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `pressed` | `boolean \| null` | `Option<bool>` |  | On or off (controlled): the app keeps the value and sets the one `onPressedChange` asks for. Without it the toggle keeps its own, from `defaultPressed`. |
| `defaultPressed` | `boolean` | `bool` | `false` | On at first, while `pressed` is not set. |
| `variant` | `"default" \| "outline"` | `ToggleVariant` | `"default"` | `default` or `outline`. |
| `size` | `"default" \| "sm" \| "lg"` | `ToggleSize` | `"default"` | `default`, `sm` or `lg`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label. |
| `label` | `string \| null` | `Option<SharedString>` |  | The text on the toggle. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `invalid` | `boolean` | `bool` | `false` | A destructive border and ring (shadcn's `aria-invalid`). |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: what the toggle turns on (an icon toggle's name). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label (an icon of the app's own). |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPressedChange` | `(e: { pressed: boolean }) => void` | `.on_pressed_change(\|pressed: &bool\| ..)` | It was pressed: the value it asks for (Radix's `onPressedChange`). |

## Where it differs from shadcn/ui in the browser

- `data-[state=on]:` is `aria-pressed:`, NSH's variant of a toggle button that is on.
- `[&_svg]:…` (the icon's size) is the `icon` prop's `size-4`.
- `transition-[color,box-shadow]` (unknown to NSH) is `transition`.
- `aria-invalid:` is the `invalid` prop's: its classes apply while it is set (`nsh_base`'s toggle reports no invalid state).
- `border` is `border border-input` already in shadcn.
