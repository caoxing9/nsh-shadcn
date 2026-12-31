# Button

> Displays a button or a component that looks like a button. shadcn/ui's Button for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/button/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/button.rs · shadcn/ui: https://ui.shadcn.com/docs/components/button · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn body() -> View {
    let presses = signal(0_u32);
    let press = move || presses.update(|n| *n += 1);
    view()
        .gap_8()
        .child(section(
            "Variants",
            row()
                .child(ui::button("Button").on_press(press))
                .child(ui::button("Secondary").secondary().on_press(press))
                .child(ui::button("Destructive").destructive().on_press(press))
                .child(ui::button("Outline").outline().on_press(press))
                .child(ui::button("Ghost").ghost().on_press(press))
                .child(ui::button("Link").link().on_press(press)),
        ))
        .child(section(
            "Sizes",
            row()
                .child(ui::button("Extra small").xs())
                .child(ui::button("Small").sm())
                .child(ui::button("Default"))
                .child(ui::button("Large").lg()),
        ))
        .child(section(
            "With icons",
            row()
                .child(ui::button("New branch").outline().sm().icon(Some(IconName::GitBranch)))
                .child(ui::button("Send").icon(Some(IconName::Send)))
                .child(ui::icon_button(IconName::Plus, "Add").outline())
                .child(ui::icon_button(IconName::ArrowUp, "Submit").secondary().size(ui::ButtonSize::IconSm))
                .child(ui::button("Please wait").disabled(true).icon(Some(IconName::LoaderCircle))),
        ))
        .child(section(
            "Disabled",
            row()
                .child(ui::button("Button").disabled(true))
                .child(ui::button("Secondary").secondary().disabled(true))
                .child(ui::button("Destructive").destructive().disabled(true))
                .child(ui::button("Outline").outline().disabled(true)),
        ))
        .child(
            text(move || format!("Pressed: {}", presses.get()))
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A button: `button("Save").on_press(save)`, `button("Delete").destructive()`. A label that changes is given to the element: `.label(move || Some(..))`.
pub fn button(label: impl Into<SharedString>) -> ButtonElement;
/// A button showing only `icon`, 36 points square; `label` is what screen readers say: `icon_button(IconName::Plus, "Add")`.
pub fn icon_button(icon: impl Into<ImageSrc>, label: impl Into<SharedString>) -> ButtonElement;
// ButtonElement: .destructive() .outline() .secondary() .ghost() .link() .xs() .sm() .lg() .size_icon()
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import { Button } from "nsh-shadcn";

export function ButtonExample() {
  const saves = signal(0);
  return (
    <View class="flex-row flex-wrap items-center gap-2">
      <Button label="Save" onPress={() => saves.update((n) => n + 1)} />
      <Button label="New branch" variant="outline" size="sm" icon="git-branch" />
      <Button label="Delete" variant="destructive" />
      <Button icon="plus" size="icon" variant="outline" accessibilityLabel="Add" />
      <Button label="Please wait" icon="loader-circle" disabled />
      <Text class="text-sm text-muted-foreground">{`Saved ${saves()} times`}</Text>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Button

shadcn's Button: `<Button label="Save" variant="outline" onPress={save} />`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `label` | `string \| null` | `Option<SharedString>` |  | The text on the button, which screen readers say. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"default"` | `default`, `destructive`, `outline`, `secondary`, `ghost` or `link`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"default"` | `default`, `xs`, `sm`, `lg`, `icon`, `icon-xs`, `icon-sm` or `icon-lg`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the label: a built-in Lucide one, an icon set's or any SVG (`IconSource`) (shadcn puts a `lucide-react` icon first among the children); alone in the `icon*` sizes. |
| `disabled` | `boolean` | `bool` | `false` | No presses, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say in place of the label (an icon button's name). |
| `leading` | `JSX.Element` | `Option<Slot>` |  | Content before the label in place of the `icon`: a picture, a spinner, a mark in its own colors, which the app sizes (16 points as the icon is, 12 in the extra small sizes). The button takes the padding it takes with an icon. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the label: an icon, a badge. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed: a click, a tap, Return or Space. |

## Where it differs from shadcn/ui in the browser

- The `[&_svg]:…` and `has-[>svg]:…` selectors size and pad an icon in the button; NSH has no descendant selectors, so the `icon` prop's icon takes the size, and the padding follows whether there is one.
- `aria-invalid:` is the `invalid` prop's (NSH has no such state).
- `border` is `border border-border`: shadcn's global `* { @apply border-border }` colors every border, and NSH has no global rules, so each component names the color.
