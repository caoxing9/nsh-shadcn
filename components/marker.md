# Marker

> Displays an inline status, system note, bordered row, or labeled separator in a conversation. shadcn/ui's Marker for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/marker/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/marker.rs · shadcn/ui: https://ui.shadcn.com/docs/components/marker · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// shadcn's `marker-demo` and `marker-variants`, and `marker-border`,
/// `marker-link-button` and `marker-separator` beside them.
fn marker() -> View {
    let presses = signal(0_u32);
    let demo = column(32.0)
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content("Switched to a new branch")),
        )
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::LoaderCircle))
                .child(ui::marker_content("Thinking...")),
        )
        .child(ui::marker().separator().child(ui::marker_content("Conversation compacted")))
        .child(
            ui::marker()
                .child(ui::marker_icon(IconName::Search))
                .child(ui::marker_content("Explored 4 files")),
        )
        .child(ui::marker().child(ui::marker_content("A default marker for inline notes.")))
        .child(ui::marker().border().child(ui::marker_content("A border marker for row boundaries.")));
    let right = column(12.0)
        .child(
            ui::marker()
                .border()
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content("Switched to release-candidate")),
        )
        .child(
            ui::marker()
                .border()
                .child(ui::marker_icon(IconName::Search))
                .child(ui::marker_content("Reviewed 8 related files")),
        )
        .child(
            ui::marker()
                .border()
                .child(ui::marker_icon(IconName::FileText))
                .child(ui::marker_content("Opened implementation notes")),
        )
        .child(view().h(px(20.0)))
        .child(
            ui::marker()
                .link(true)
                .on_press(move || presses.update(|n| *n += 1))
                .child(ui::marker_icon(IconName::GitBranch))
                .child(ui::marker_content("View the pull request")),
        )
        .child(view().h(px(20.0)))
        .child(
            ui::marker()
                .pressable(true)
                .app_class(Some(SharedString::from("transition-colors hover:text-foreground")))
                .on_press(move || presses.update(|n| *n += 1))
                .child(ui::marker_icon(IconName::RotateCcw))
                .child(ui::marker_content("Revert this change")),
        )
        .child(view().h(px(20.0)))
        .child(ui::marker().separator().child(ui::marker_content("Today")))
        .child(view().h(px(20.0)))
        .child(note("").child(text(move || format!("Pressed: {}", presses.get()))));
    columns(demo, right)
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A line of the conversation that is not a message; `.separator()`, `.border()` for the others.
pub fn marker() -> MarkerElement;
// MarkerElement: .separator() .border()
/// A marker's icon: `marker_icon(IconName::GitBranch)`.
pub fn marker_icon(icon: impl Into<ImageSrc>) -> MarkerIconElement;
/// What a marker says: `marker_content("Conversation compacted")`.
pub fn marker_content(text: impl Into<SharedString>) -> MarkerContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { View } from "nsh";
import { Marker, MarkerContent, MarkerIcon } from "nsh-shadcn";

export function MarkerExample() {
  return (
    <View class="gap-4">
      <Marker>
        <MarkerIcon icon="search" />
        <MarkerContent text="Explored 4 files" />
      </Marker>
      <Marker variant="separator">
        <MarkerContent text="Today" />
      </Marker>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Marker

A line of the conversation that is not a message: an event, a status, a divider.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "separator" \| "border"` | `MarkerVariant` | `"default"` | `default`, `separator` or `border`. |
| `pressable` | `boolean` | `bool` | `false` | Takes presses, as shadcn's `asChild` marker that is a `<button>`. Read when the marker is made. |
| `link` | `boolean` | `bool` | `false` | Takes presses and looks like a link, as shadcn's `asChild` marker that is an `<a>`. Read when the marker is made. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say for a pressable marker, in place of its texts. |
| `children` | `JSX.Element` | `.child(..)` |  | A `MarkerIcon` and a `MarkerContent`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | A pressable or link marker was pressed. |

### MarkerIcon

The marker's icon, hidden from screen readers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon, 16 points. |
| `children` | `JSX.Element` | `.child(..)` |  | Another 16-point glyph in place of `icon`: a spinner. |

### MarkerContent

What the marker says; centered between the rules of a separator.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text: a text with spans ("**Oliver** is typing..."). |

## Where it differs from shadcn/ui in the browser

- The `separator` variant draws its two rules with `before:` and `after:`; NSH has no pseudo-elements, so they are two views of the marker, before and after its content, with the same classes (`mr-1 h-px min-w-0 flex-1 bg-border`, `ml-1 …`).
- `[&_svg:not([class*='size-'])]:size-4` is the size of the [`MarkerIcon`]'s `icon`.
- shadcn's `asChild` marker (a `<button>` or an `<a>`) is the marker's `pressable` and `link` props; `[a]:…` classes apply to a `link`. `*:[a]:…` (links inside the content) are left to the app's spans.
- `group-data-[variant=separator]/marker:…` is `group-data-variant-separator/marker:…` (NSH has the boolean `data-*` form only); `wrap-break-word` is left out (NSH has no such class).
- The `shimmer` utility shadcn's examples put on the content (an animated gradient clipped to the text) has no NSH equivalent: NSH clips no background to text.
