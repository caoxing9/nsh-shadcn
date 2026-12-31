# Carousel

> A carousel with motion and swipe built using Embla. shadcn/ui's Carousel for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/carousel/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/carousel.rs · shadcn/ui: https://ui.shadcn.com/docs/components/carousel · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn carousel_page() -> View {
    let mut items = ui::carousel_content();
    for i in 0..5 {
        items = items.child(ui::carousel_item().child(slide(
            i,
            "flex aspect-square items-center justify-center p-6",
            "text-4xl font-semibold",
        )));
    }
    let demo = ui::carousel()
        .accessibility_label(Some("Demo".into()))
        .app_class(Some("w-full max-w-xs".into()))
        .child(items)
        .child(ui::carousel_previous())
        .child(ui::carousel_next());
    let mut items = ui::carousel_content().content_class(Some("-mt-1 h-[200px]".into()));
    for i in 0..5 {
        items = items.child(
            ui::carousel_item()
                .app_class(Some("pt-1 md:basis-1/2".into()))
                .child(slide(i, "flex items-center justify-center p-6", "text-3xl font-semibold")),
        );
    }
    let vertical = ui::carousel()
        .vertical()
        .accessibility_label(Some("Orientation".into()))
        .app_class(Some("w-full max-w-xs".into()))
        .child(items)
        .child(ui::carousel_previous())
        .child(ui::carousel_next());
    view()
        .flex_row()
        .items_start()
        .child(div("flex w-[416px] flex-col items-center px-12").child(demo))
        .child(div("flex w-[400px] flex-col items-center py-12").child(vertical))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A carousel: `carousel().child(carousel_content()..).child(carousel_previous())..`.
pub fn carousel() -> CarouselElement;
// CarouselElement: .vertical()
/// The viewport of a `Carousel`'s slides.
pub fn carousel_content() -> CarouselContentElement;
/// A slide of a `Carousel`.
pub fn carousel_item() -> CarouselItemElement;
/// The button to a `Carousel`'s previous slide.
pub fn carousel_previous() -> CarouselPreviousElement;
/// The button to a `Carousel`'s next slide.
pub fn carousel_next() -> CarouselNextElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text } from "nsh";
import { Card, CardContent, Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "nsh-shadcn";

export function CarouselExample() {
  const slide = signal(0);
  return (
    <Carousel class="w-full max-w-xs" onSelect={(e) => slide.set(e.index)}>
      <CarouselContent>
        <Each of={[1, 2, 3, 4, 5]}>
          {(n) => (
            <CarouselItem accessibilityLabel={`${n()} of 5`}>
              <Card>
                <CardContent class="aspect-square items-center justify-center p-6">
                  <Text class="text-4xl font-semibold">{`${n()}`}</Text>
                </CardContent>
              </Card>
            </CarouselItem>
          )}
        </Each>
      </CarouselContent>
      <CarouselPrevious />
      <CarouselNext />
    </Carousel>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Carousel

shadcn's Carousel: slides shown one place at a time.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"horizontal" \| "vertical"` | `CarouselOrientation` | `"horizontal"` | `horizontal` (the default) or `vertical`. |
| `looping` | `boolean` | `bool` | `false` | The slides go around (Embla's `loop`). |
| `defaultIndex` | `number` | `u32` |  | The slide shown at first. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call it. |
| `children` | `JSX.Element` | `.child(..)` |  | The `CarouselContent` and the controls. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onSelect` | `(e: { index: number }) => void` | `.on_select(\|index: &u32\| ..)` | Another slide was selected (Embla's `select`): its index. |

### CarouselContent

shadcn's CarouselContent: the viewport the slides scroll in.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `contentClass` | `string \| null` | `Option<SharedString>` |  | The classes of the track the slides are laid out in (shadcn's `className` of `CarouselContent`), after its own. |
| `children` | `JSX.Element` | `.child(..)` |  | The `CarouselItem`s. |

### CarouselItem

shadcn's CarouselItem: one slide.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the slide. |
| `children` | `JSX.Element` | `.child(..)` |  | The slide's content. |

### CarouselPrevious

shadcn's CarouselPrevious: a round outline button before the slides; disabled on the first slide.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (shadcn's `sr-only` text). |

### CarouselNext

shadcn's CarouselNext: a round outline button after the slides; disabled on the last slide.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say (shadcn's `sr-only` text). |

## Where it differs from shadcn/ui in the browser

- Embla's options: `opts.loop` is `looping`; Embla's `align` is always `start` (each slide snaps to the start of the viewport); `setApi`'s `select` event is `onSelect`, with the slide's index.
- shadcn passes `CarouselContent`'s `className` to its inner track; here that is the `content_class` prop (the element's own classes style the `overflow-hidden` viewport around it).
- A vertical slide is `min-h-auto`: a browser's flex items are at least as tall as their content (`min-height: auto`), NSH's views are not; shadcn's vertical example's cards are taller than their `basis-1/2`.
- The previous and next buttons are `Button`'s `outline` / `icon` classes (`button.tsx`) and shadcn's; the arrow is the `icon`'s `size-4`; `sr-only` text is the buttons' accessibility label.
