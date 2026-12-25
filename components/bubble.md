# Bubble

> Displays conversational content in a message bubble. Supports variants, alignment, grouping, reactions, and collapsible content. shadcn/ui's Bubble for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/bubble/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/bubble.rs · shadcn/ui: https://ui.shadcn.com/docs/components/bubble · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// shadcn's `bubble-demo`, and `bubble-variants` beside it.
fn bubble() -> View {
    let demo = column(32.0)
        .child(ui::bubble().end().child(ui::bubble_content("Hey there! what's up?")))
        .child(
            ui::bubble_group()
                .child(ui::bubble().muted().child(ui::bubble_content("Hey! Want to see chat bubbles?")))
                .child(
                    ui::bubble()
                        .muted()
                        .child(ui::bubble_content(
                            "I can group messages, switch sides, and keep the whole thread easy to scan.",
                        ))
                        .child(
                            ui::bubble_reactions()
                                .accessibility_label(Some("Reaction: thumbs up".into()))
                                .child(text("👍")),
                        ),
                ),
        )
        .child(ui::bubble().end().child(ui::bubble_content("Sure. Hit me with your best demo.")))
        .child(
            ui::bubble()
                .muted()
                .child(ui::bubble_content(
                    "Yes. You are reading a demo that is demoing itself. Very meta. Very on-brand.",
                ))
                .child(
                    ui::bubble_reactions()
                        .accessibility_label(Some("Reactions: thumbs up, fire, eyes, and 2 more".into()))
                        .child(text("👍"))
                        .child(text("🔥"))
                        .child(text("👀"))
                        .child(text("+2")),
                ),
        );
    let presses = signal(0_u32);
    let variants = column(20.0)
        .child(ui::bubble().child(ui::bubble_content("This is the default primary bubble.")))
        .child(ui::bubble().secondary().end().child(ui::bubble_content("This is the secondary variant.")))
        .child(ui::bubble().muted().child(ui::bubble_content("This one is muted.")))
        .child(
            ui::bubble()
                .tinted()
                .end()
                .child(ui::bubble_content("This one is tinted, from the primary color.")),
        )
        .child(ui::bubble().outline().child(ui::bubble_content("We can also use an outlined variant.")))
        .child(
            ui::bubble()
                .destructive()
                .end()
                .child(ui::bubble_content("Or a destructive variant with a reaction."))
                .child(
                    ui::bubble_reactions()
                        .accessibility_label(Some("Reaction: fire".into()))
                        .child(text("🔥")),
                ),
        )
        .child(ui::bubble().ghost().child(ui::bubble_content(
            "Ghost bubbles work for assistant text that should not be framed, and take the full width.",
        )))
        .child(
            ui::bubble().tinted().end().child(
                ui::bubble_content("I forgot my password")
                    .pressable(true)
                    .on_press(move || presses.update(|n| *n += 1)),
            ),
        )
        .child(note("").child(text(move || format!("Quick replies: {}", presses.get()))));
    columns(demo, variants)
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Bubbles sent one after the other.
pub fn bubble_group() -> BubbleGroupElement;
/// A chat bubble (the primary fill); `.muted()`, `.ghost()`, ... for the others, `.end()` on the end side.
pub fn bubble() -> BubbleElement;
// BubbleElement: .secondary() .muted() .tinted() .outline() .ghost() .destructive() .end()
/// What a bubble says: `bubble_content("It's a one-line change.")`.
pub fn bubble_content(text: impl Into<SharedString>) -> BubbleContentElement;
/// Reactions over a bubble's edge: `bubble_reactions().child(text("👍"))`.
pub fn bubble_reactions() -> BubbleReactionsElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { Text } from "nsh";
import { Bubble, BubbleContent, BubbleGroup, BubbleReactions } from "nsh-shadcn";

export function BubbleExample() {
  return (
    <BubbleGroup>
      <Bubble variant="secondary">
        <BubbleContent text="Hey, are you around?" />
        <BubbleReactions accessibilityLabel="1 reaction">
          <Text class="text-xs">👍</Text>
        </BubbleReactions>
      </Bubble>
      <Bubble align="end">
        <BubbleContent text="Yes, just a minute." />
      </Bubble>
    </BubbleGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### BubbleGroup

Bubbles sent one after the other, closer together.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The `Bubble`s, one under the other. |

### Bubble

A chat bubble: at most 80% of the width (a ghost bubble all of it), its look from its `variant`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "secondary" \| "muted" \| "tinted" \| "outline" \| "ghost" \| "destructive"` | `BubbleVariant` | `"default"` | `default`, `secondary`, `muted`, `tinted`, `outline`, `ghost` or `destructive`. |
| `align` | `"start" \| "end"` | `BubbleAlign` | `"start"` | `start` or `end`; in a `super::Message` aligned to the end, it goes to the end either way. |
| `children` | `JSX.Element` | `.child(..)` |  | A `BubbleContent`, and `BubbleReactions` over its edge. |

### BubbleContent

What a bubble shows: its text on the variant's fill, in a rounded box.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The message's text. |
| `pressable` | `boolean` | `bool` | `false` | Takes presses, as shadcn's `asChild` content that is a `<button>`: a quick reply, a suggestion. Hovered, its fill deepens. Read when the content is made. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say for a pressable content, in place of its text. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text: rich text, markdown, a code block. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | A pressable content was pressed. |

### BubbleReactions

Reactions in a pill over the edge of their bubble.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `side` | `"top" \| "bottom"` | `BubbleReactionsSide` | `"bottom"` | `top` or `bottom`: the edge of the bubble it sits over. |
| `align` | `"start" \| "end"` | `BubbleReactionsAlign` | `"end"` | `start` (left) or `end` (right): the corner. |
| `hasButton` | `boolean` | `bool` | `false` | It holds a button (shadcn's `has-[button]:p-0`): no padding. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say: "Reactions: thumbs up". |
| `children` | `JSX.Element` | `.child(..)` |  | The reactions: emoji, a count, a button. |

## Where it differs from shadcn/ui in the browser

- A bubble's `variant` styles its content with `*:data-[slot=bubble-content]:…` (and `[&>[data-slot=bubble-content]:is(button,a):hover]:…` for a content that is a button or a link); NSH has no child selectors, so [`BubbleContent`] reads its bubble's variant and draws those classes itself (`hover:…` while it is `pressable`).
- Colors CSS computes, which NSH's classes cannot say, are computed from the theme with the same formulas, as typed styles: the `tinted` fill (`oklch(from var(--primary) 0.93 calc(c*0.4) h)`, `0.3` dark, hovered `0.88`/`0.35` at `c*0.5`) and the hover fills of `secondary` and `muted` (`color-mix(in oklch, var(--secondary|--muted), var(--foreground) 5%)`).
- `data-[align=end]:…`, `data-[variant=ghost]:…` and `group-data-[align=end]/…:…` are `data-align-end:…`, `data-variant-ghost:…` and `group-data-align-end/…:…`: NSH has the boolean `data-*` form only.
- shadcn's `asChild` content (a `<button>` or `<a>`) is the content's `pressable` prop: it takes presses, and its `[button,a]:…` classes apply.
- `has-[button]:p-0` on the reactions is their `has_button` prop.
- `wrap-break-word` is left out: NSH has no such class.
