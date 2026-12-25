# Direction

> A provider component that sets the text direction for your application. shadcn/ui's Direction for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/direction/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/direction.rs · shadcn/ui: https://ui.shadcn.com/docs/components/direction · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// shadcn's `DirectionProvider`: the same exchange left to right, and
/// right to left.
fn direction() -> View {
    columns(
        view().child(ui::direction_provider(ui::Direction::Ltr).child(exchange(
            "Can you summarize the release notes?",
            "Sure. Three fixes and one new feature.",
            "Switched to a new branch",
        ))),
        view().child(ui::direction_provider(ui::Direction::Rtl).child(exchange(
            "هل يمكنك تلخيص ملاحظات الإصدار؟",
            "بالتأكيد. ثلاثة إصلاحات وميزة جديدة.",
            "تم التبديل إلى فرع جديد",
        ))),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Lays its content out in `direction`: `direction_provider(Direction::Rtl)`.
pub fn direction_provider(direction: Direction) -> DirectionProviderElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Button, DirectionProvider } from "nsh-shadcn";

export function DirectionExample() {
  return (
    <DirectionProvider direction="rtl">
      <View class="flex-row gap-2">
        <Button label="حفظ" />
        <Button label="إلغاء" variant="outline" />
      </View>
    </DirectionProvider>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### DirectionProvider

Lays its content out in `direction` and tells the components inside (`use_direction`). The content is a column filling the provider.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `direction` | `"ltr" \| "rtl"` | `Direction` | `"ltr"` | `ltr` or `rtl` (shadcn's `direction`, or Radix's `dir`). |
| `children` | `JSX.Element` | `.child(..)` |  | The content laid out in that direction. |
