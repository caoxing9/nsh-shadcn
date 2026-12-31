# Markdown

> Renders Markdown in the look of shadcn/typeset, whole or as a model streams it. shadcn/ui's Markdown for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/markdown/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/markdown.rs · shadcn/ui: https://ui.shadcn.com/docs/components/markdown · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn markdown() -> View {
    let reply = signal(SharedString::from(REPORT));
    let streaming = signal(false);
    let pressed = signal(SharedString::from("No link pressed"));
    columns(
        column(16.0)
            .child(
                ui::markdown(ANSWER)
                    .size(ui::MarkdownSize::Sm)
                    .on_link_press(move |url: &SharedString| pressed.set(url.clone())),
            )
            .child(text(move || pressed.get()).text_sm().text_color(move || nsh_base::theme().muted_foreground)),
        column(16.0)
            .child(ui::markdown(move || reply.get()).size(ui::MarkdownSize::Sm).streaming(streaming))
            .child(
                view().flex_row().child(
                    ui::button("Stream again")
                        .outline()
                        .sm()
                        .disabled(streaming)
                        .on_press(move || stream(reply, streaming, 0)),
                ),
            ),
    )
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, Text, View } from "nsh";
import { Button, Markdown } from "nsh-shadcn";

const answer = `CI installs with a **frozen lockfile**. Run this and commit the result:

\`\`\`sh
pnpm install
\`\`\`

See [the docs](https://pnpm.io/cli/install).`;

export function MarkdownExample() {
  const shown = signal(answer.length);
  const pressed = signal("");
  const stream = (to: number) => {
    shown.set(Math.min(to, answer.length));
    if (to < answer.length) setTimeout(() => stream(to + 4), 20);
  };
  return (
    <View class="max-w-md gap-4">
      <Markdown
        text={answer.slice(0, shown())}
        streaming={shown() < answer.length}
        size="sm"
        onLinkPress={(e) => pressed.set(e.url)}
      />
      <Button label="Stream again" variant="outline" size="sm" onPress={() => stream(0)} />
      <Text class="text-sm text-muted-foreground">{pressed()}</Text>
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Markdown

Markdown in shadcn/typeset's look, for replies that may still be coming.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | The Markdown. A reply that streams in is this text, growing. |
| `streaming` | `boolean` | `bool` | `false` | More is coming: what the end leaves open (`**bold`, a table's header) shows as if it were closed, and a caret stands after it. |
| `size` | `"default" \| "sm"` | `MarkdownSize` | `"default"` | The size of its text: `default` (16 px) or `sm` (14 px, a message's). |
| `selectable` | `boolean` | `bool` | `true` | Its text can be selected and copied, across its blocks. |
| `openLinks` | `boolean` | `bool` | `false` | A pressed link opens in the browser. Off, it is only reported (`onLinkPress`): a model wrote the address, so ask before opening it. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onLinkPress` | `(e: { url: string }) => void` | `.on_link_press(\|url: &SharedString\| ..)` | A link was pressed: its address (`#name` for a heading of the text). |

## Where it differs from shadcn/ui in the browser

- typeset sizes everything in `em` of the text around it; [`MarkdownSize`] is that text's size, and the classes are the pixels it comes to.
- The space between blocks is a gap, one `--typeset-flow` wide, in place of margins above each; headings take the difference as their margins.
- A list's indent is as wide as its markers need, not `1.9em`.
- A table is as wide as the text and scrolls when its columns do not fit; its first column keeps its padding.
- A done task is struck through and muted, as `nsh_base` draws it.
- Code is highlighted when the app turns on `nsh-base`'s `highlight`.
