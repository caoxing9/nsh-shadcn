# Resizable

> Accessible resizable panel groups and layouts with keyboard support. shadcn/ui's Resizable for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/resizable/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/layout/resizable.rs · shadcn/ui: https://ui.shadcn.com/docs/components/resizable · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn resizable_page() -> View {
    let demo = ui::resizable_panel_group()
        .app_class(Some("max-w-md rounded-lg border border-border md:min-w-[450px]".into()))
        .child(ui::resizable_panel(50.0).child(pane("One", "flex h-[200px] items-center justify-center p-6")))
        .child(
            ui::resizable_panel(50.0).child(
                ui::resizable_panel_group()
                    .vertical()
                    .child(
                        ui::resizable_panel(25.0)
                            .child(pane("Two", "flex h-full items-center justify-center p-6")),
                    )
                    .child(
                        ui::resizable_panel(75.0)
                            .child(pane("Three", "flex h-full items-center justify-center p-6")),
                    ),
            ),
        );
    let handle = ui::resizable_panel_group()
        .with_handle(true)
        .app_class(Some("min-h-[200px] max-w-md rounded-lg border border-border md:min-w-[450px]".into()))
        .child(ui::resizable_panel(25.0).child(pane("Sidebar", "flex h-full items-center justify-center p-6")))
        .child(ui::resizable_panel(75.0).child(pane("Content", "flex h-full items-center justify-center p-6")));
    view()
        .gap_8()
        .child(example("Default", demo))
        .child(example("With handle", handle))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Panels side by side (`.vertical()`: stacked) the user resizes.
pub fn resizable_panel_group() -> ResizablePanelGroupElement;
// ResizablePanelGroupElement: .vertical()
/// A panel of a `ResizablePanelGroup`, `default_size` percent of it.
pub fn resizable_panel(default_size: f32) -> ResizablePanelElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh-shadcn";

export function ResizableExample() {
  return (
    <ResizablePanelGroup orientation="horizontal" withHandle class="h-[200px] w-full rounded-lg border border-border">
      <ResizablePanel defaultSize={25} minSize={15}>
        <Text class="p-6 font-semibold">Sidebar</Text>
      </ResizablePanel>
      <ResizablePanel defaultSize={75}>
        <Text class="p-6 font-semibold">Content</Text>
      </ResizablePanel>
    </ResizablePanelGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### ResizablePanelGroup

shadcn's ResizablePanelGroup: panels the user resizes by dragging the handles between them.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `orientation` | `"horizontal" \| "vertical"` | `ResizableOrientation` | `"horizontal"` | `horizontal` (side by side) or `vertical` (stacked). |
| `withHandle` | `boolean` | `bool` | `false` | A grip on each handle (shadcn's `withHandle`). |
| `handleAccessibilityLabel` | `string` | `SharedString` | `SharedString::from("Resize")` | What screen readers call each handle. |
| `disabled` | `boolean` | `bool` | `false` | No drags. |
| `children` | `JSX.Element` | `.child(..)` |  | The `ResizablePanel`s, its direct children. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onLayout` | `(e: { sizes: number[] }) => void` | `.on_layout(\|sizes: &Vec<Points>\| ..)` | A drag ended: every panel's size along the group, in points. |

### ResizablePanel

shadcn's ResizablePanel: a panel of a `ResizablePanelGroup`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `defaultSize` | `number \| null` | `Option<f32>` |  | Its share of the group at first, in percent (`50.0`); the panels without one share what the others leave. |
| `minSize` | `number` | `Points` |  | The smallest it gets, in points (default 0). |
| `maxSize` | `number \| null` | `Option<Points>` |  | The largest it gets, in points. |
| `children` | `JSX.Element` | `.child(..)` |  | The content. |

## Where it differs from shadcn/ui in the browser

- The handles are the group's: `nsh_base` places one over each boundary between two panels, a band that takes the drag, and draws shadcn's `ResizableHandle` classes as its line; `withHandle` (the grip) is the group's `with_handle`. A handle takes no room of its own (shadcn's is a 1-point flex item).
- `aria-[orientation=vertical]:` / `aria-[orientation=horizontal]:` are the group's `orientation`, which the component knows.
- `after:` (the handle's wider hit area) is the band's own.
- `[&[aria-orientation=horizontal]>div]:rotate-90` turns the grip in a vertical group.
- `border` is `border border-border`.
- react-resizable-panels sizes panels in percents of the group: `default_size` is a percent, as theirs; `min_size` and `max_size` are points (`nsh_base`'s), `0` and none by default.
