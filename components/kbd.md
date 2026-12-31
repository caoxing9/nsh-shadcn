# Kbd

> Used to display textual user input from keyboard. shadcn/ui's Kbd for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/kbd/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/basics/kbd.rs · shadcn/ui: https://ui.shadcn.com/docs/components/kbd · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn kbd() -> View {
    view()
        .gap_8()
        .child(section(
            "Demo",
            view()
                .app_class(cls("flex flex-col items-start gap-4"))
                .child(
                    ui::kbd_group()
                        .child(ui::kbd("⌘"))
                        .child(ui::kbd("⇧"))
                        .child(ui::kbd("⌥"))
                        .child(ui::kbd("⌃")),
                )
                .child(
                    ui::kbd_group()
                        .child(ui::kbd("Ctrl"))
                        .child(text("+"))
                        .child(ui::kbd("B")),
                ),
        ))
        .child(section(
            "Group",
            view().child(
                text("Use ")
                    .app_class(cls("text-sm text-muted-foreground"))
                    .child(
                        ui::kbd_group()
                            .child(ui::kbd("Ctrl + B"))
                            .child(ui::kbd("Ctrl + K")),
                    )
                    .child(" to open the command palette"),
            ),
        ))
        .child(section(
            "Button",
            row()
                .gap_4()
                .child(
                    ui::button("Accept")
                        .outline()
                        .sm()
                        .app_class(cls("pr-2"))
                        .child(ui::kbd("⏎")),
                )
                .child(
                    ui::button("Cancel")
                        .outline()
                        .sm()
                        .app_class(cls("pr-2"))
                        .child(ui::kbd("Esc")),
                ),
        ))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A key: `kbd("⌘")`, `kbd("Ctrl")`.
pub fn kbd(key: impl Into<SharedString>) -> KbdElement;
/// Keys side by side: `kbd_group().child(kbd("Ctrl")).child(kbd("B"))`.
pub fn kbd_group() -> KbdGroupElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Kbd, KbdGroup } from "nsh-shadcn";

export function KbdExample() {
  return (
    <View class="flex-row items-center gap-4">
      <KbdGroup>
        <Kbd key="Ctrl" />
        <Kbd key="B" />
      </KbdGroup>
      <Kbd icon="command" accessibilityLabel="Command" />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Kbd

shadcn's Kbd: a key, as a shortcut names it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `key` | `string \| null` | `Option<SharedString>` |  | The key: `⌘`, `Ctrl`, `B`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before the key's text, 12 points. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say, over the key's text (`"Command"` for `⌘`). |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the key's text. |

### KbdGroup

shadcn's KbdGroup: keys side by side, a shortcut.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The keys, and what goes between them (`+`). |

## Where it differs from shadcn/ui in the browser

- `[&_svg:not([class*='size-'])]:size-3` sizes an icon in the key; NSH has no descendant selectors, so the `icon` prop's icon takes `size-3`.
- `[[data-slot=tooltip-content]_&]:bg-background/20 [[data-slot=tooltip-content]_&]:text-background dark:[[data-slot=tooltip-content]_&]:bg-background/10` restyle a key inside a tooltip; NSH cannot select on an ancestor, so a key in a tooltip takes them as the app's classes.
- `KbdGroup` is a `<kbd>` in shadcn too; here it is a row the screen reader reads key by key.
