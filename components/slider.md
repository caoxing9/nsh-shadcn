# Slider

> An input where the user selects a value from within a given range. shadcn/ui's Slider for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/slider/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/forms/slider.rs · shadcn/ui: https://ui.shadcn.com/docs/components/slider · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn slider() -> View {
    let volume = signal(50.0_f64);
    columns(
        column()
            .child(section(
                "Demo",
                div("flex flex-col").child(
                    ui::slider()
                        .default_value(vec![50.0])
                        .max(100.0)
                        .step(1.0)
                        .accessibility_label(some("Volume"))
                        .on_value_change(move |v: &Vec<f64>| volume.set(v[0]))
                        .app_class(some("w-[60%]")),
                ),
            ))
            .child(section(
                "Range",
                div("flex flex-col").child(
                    ui::slider()
                        .default_value(vec![25.0, 75.0])
                        .accessibility_label(some("Price range"))
                        .app_class(some("w-[60%]")),
                ),
            ))
            .child(section(
                "Disabled",
                div("flex flex-col").child(
                    ui::slider()
                        .default_value(vec![33.0])
                        .accessibility_label(some("Brightness"))
                        .disabled(true)
                        .app_class(some("w-[60%]")),
                ),
            ))
            .child(status(move || format!("Volume: {}", volume.get()))),
        column().child(section(
            "Vertical",
            div("flex h-44 flex-row gap-8")
                .child(
                    ui::slider()
                        .default_value(vec![50.0])
                        .accessibility_label(some("Bass"))
                        .orientation(ui::SliderOrientation::Vertical),
                )
                .child(
                    ui::slider()
                        .default_value(vec![20.0, 80.0])
                        .accessibility_label(some("Equalizer range"))
                        .orientation(ui::SliderOrientation::Vertical),
                ),
        )),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A slider: `slider().default_value(vec![50.0])`.
pub fn slider() -> SliderElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import { Slider } from "nsh-shadcn";

export function SliderExample() {
  const volume = signal([50]);
  return (
    <View class="w-[60%] gap-4">
      <Slider value={volume()} max={100} step={1} onValueChange={(e) => volume.set(e.value)} accessibilityLabel="Volume" />
      <Text class="text-sm text-muted-foreground">{`${volume()[0]}%`}</Text>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Slider

shadcn's Slider: `<Slider defaultValue={[50]} max={100} step={1} />`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` | `number[] \| null` | `Option<Vec<f64>>` |  | The values (controlled), one per thumb: `[50]`, or `[25, 75]` for a range. The app keeps them and sets the ones `onValueChange` asks for. Without them the slider keeps its own, from `defaultValue`. |
| `defaultValue` | `number[]` | `Vec<f64>` |  | The values at first, while `value` is not set (default `[min]`). |
| `min` | `number` | `f64` |  | The smallest value (default `0`). |
| `max` | `number` | `f64` | `100` | The largest value (default `100`). |
| `step` | `number` | `f64` | `1` | The step values snap to (default `1`). |
| `orientation` | `"horizontal" \| "vertical"` | `SliderOrientation` | `"horizontal"` | `horizontal` or `vertical`; read when the slider is made. |
| `disabled` | `boolean` | `bool` | `false` | No changes, half opacity. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say for the thumbs. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onValueChange` | `(e: { value: number[] }) => void` | `.on_value_change(\|value: &Vec<f64>\| ..)` | The user moved a thumb: the values now (Radix's `onValueChange`). |
| `onValueCommit` | `(e: { value: number[] }) => void` | `.on_value_commit(\|value: &Vec<f64>\| ..)` | The user's change ended: the values it ended at (Radix's `onValueCommit`). |

## Where it differs from shadcn/ui in the browser

- `data-[orientation=…]:` are the `orientation` prop's, `data-[disabled]:` is `disabled:`.
- `touch-none` (unknown to NSH, which has no browser gestures to stop) is left out.
- The rail's `overflow-hidden` clips the range to the rail's rounded ends in a browser; here the thumbs are inside the rail, which must not clip them, so the range is `rounded-full` instead (its ends are the rail's or under a thumb).
- `transition-[color,box-shadow]` (unknown to NSH) is `transition`.
- The thumb's `disabled:pointer-events-none disabled:opacity-50` are left out: Radix's thumb is a `<span>`, which `:disabled` never matches, so only the root dims a disabled slider (NSH's thumb would dim twice).
- A thumb is centered on its value; Radix keeps a thumb inside the rail at its ends (half a thumb's width in at `min` and `max`, the same in the middle).
