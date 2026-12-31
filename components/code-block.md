# Code Block

> Displays code, terminal output and diffs with an optional header, line numbers and a copy button. shadcn/ui's Code Block for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/code-block/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/code_block.rs · shadcn/ui: https://ui.shadcn.com/docs/components/code-block · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn code_block() -> View {
    let wrap = signal(false);
    let route = ui::code_block()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("app/api/chat/route.ts").icon(Some(IconName::FileCode)))
                .child(
                    ui::code_block_actions()
                        .child(
                            ui::icon_button(IconName::WrapText, "Wrap lines")
                                .ghost()
                                .size(ui::ButtonSize::IconXs)
                                .on_press(move || wrap.update(|on| *on = !*on)),
                        )
                        .child(ui::code_block_copy_button(ROUTE)),
                ),
        )
        .child(
            ui::code_block_lines()
                .line_numbers(true)
                .wrap(move || wrap.get())
                .children(ROUTE.lines().enumerate().map(|(at, line)| {
                    let line = ui::code_block_line(line);
                    if (5..=8).contains(&at) { line.highlighted() } else { line }
                })),
        );
    let diff = ui::code_block()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("components/greeting.tsx"))
                .child(ui::code_block_actions().child(ui::code_block_copy_button(PATCH))),
        )
        .child(ui::code_block_lines().children(PATCH.lines().map(|line| {
            let text = ui::code_block_line(&line[1..]);
            match line.as_bytes()[0] {
                b'+' => text.added(),
                b'-' => text.removed(),
                _ => text,
            }
        })));
    let terminal = ui::code_block()
        .sm()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("Terminal").icon(Some(IconName::Terminal)))
                .child(ui::code_block_actions().child(ui::code_block_copy_button(TERMINAL))),
        )
        .child(ui::code_block_content(TERMINAL).wrap(true));
    let error = ui::code_block()
        .destructive()
        .child(
            ui::code_block_header()
                .child(ui::code_block_title("Error"))
                .child(ui::code_block_actions().child(ui::code_block_copy_button(TYPE_ERROR))),
        )
        .child(ui::code_block_content(TYPE_ERROR).wrap(true));
    let bare = ui::code_block()
        .child(ui::code_block_actions().child(
            ui::code_block_copy_button(SERVERS).accessibility_label("Copy the command"),
        ))
        .child(ui::code_block_content(SERVERS));
    columns(column(16.0).child(route).child(bare), column(16.0).child(diff).child(terminal).child(error))
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Code, output or a diff: `code_block().child(code_block_content("$ node --version\nv24.18.0"))`.
pub fn code_block() -> CodeBlockElement;
// CodeBlockElement: .destructive() .sm()
/// The row above the code.
pub fn code_block_header() -> CodeBlockHeaderElement;
/// What the code is: `code_block_title("src/main.rs")`.
pub fn code_block_title(text: impl Into<SharedString>) -> CodeBlockTitleElement;
/// The block's buttons, in its header or over its corner.
pub fn code_block_actions() -> CodeBlockActionsElement;
/// Copies a text: `code_block_copy_button(CODE)`.
pub fn code_block_copy_button(value: impl Into<SharedString>) -> CodeBlockCopyButtonElement;
/// The code, its lines split: `code_block_content(CODE).line_numbers(true)`.
pub fn code_block_content(code: impl Into<SharedString>) -> CodeBlockContentElement;
/// The code as `code_block_line`s of the app's own.
pub fn code_block_lines() -> CodeBlockContentElement;
/// A line; `.added()`, `.removed()`, `.highlighted()` for one that stands out.
pub fn code_block_line(text: impl Into<SharedString>) -> CodeBlockLineElement;
// CodeBlockLineElement: .added() .removed() .highlighted()
/// The row under the code.
pub fn code_block_footer() -> CodeBlockFooterElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockTitle,
} from "nsh-shadcn";

const code = `{
  "name": "chat",
  "private": true
}`;

export function CodeBlockExample() {
  return (
    <CodeBlock>
      <CodeBlockHeader>
        <CodeBlockTitle text="package.json" icon="file-code" />
        <CodeBlockActions>
          <CodeBlockCopyButton value={code} />
        </CodeBlockActions>
      </CodeBlockHeader>
      <CodeBlockContent code={code} lineNumbers />
    </CodeBlock>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### CodeBlock

A block of code, a terminal's output, a log or a diff.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "destructive"` | `CodeBlockVariant` | `"default"` | `default` or `destructive`. |
| `size` | `"default" \| "sm"` | `CodeBlockSize` | `"default"` | `default` or `sm`. |
| `children` | `JSX.Element` | `.child(..)` |  | A `CodeBlockHeader`, a `CodeBlockContent`, a `CodeBlockFooter`; `CodeBlockActions` directly in it float over its corner. |

### CodeBlockHeader

The row above the code.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | A `CodeBlockTitle` and `CodeBlockActions`. |

### CodeBlockTitle

What the code is, on one line, cut with an ellipsis.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | A file's name, a command. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon before it. |

### CodeBlockActions

The block's buttons: at the end of the header, or, directly in a block without one, over its corner while the pointer or the focus is in it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | A `CodeBlockCopyButton`, ghost `crate::Button`s of size `icon-xs`. |

### CodeBlockCopyButton

Copies `value`, and shows a check for two seconds.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `value` (required) | `string` | `SharedString` |  | What it copies. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"ghost"` | A `crate::Button` variant; shadcn's default is `ghost`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"icon-xs"` | A `crate::Button` size; shadcn's default is `icon-xs`. |
| `accessibilityLabel` | `string` | `SharedString` | `"Copy".into()` | What screen readers say for it. |
| `copiedLabel` | `string` | `SharedString` | `"Copied".into()` | What they say once it has copied. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onCopy` | `() => void` | `.on_copy(\|\| ..)` | It was pressed; the value is on the clipboard. |

### CodeBlockContent

The code, which scrolls in a height the app gives (`max-h-64`), and selects.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `code` | `string \| null` | `Option<SharedString>` |  | The code, a line of it per line shown. |
| `wrap` | `boolean` | `bool` | `false` | Long lines wrap; without it they scroll sideways. |
| `lineNumbers` | `boolean` | `bool` | `false` | A number before every line. |
| `startLine` | `number` | `u32` | `1` | The first line's number. |
| `children` | `JSX.Element` | `.child(..)` |  | `CodeBlockLine`s, in place of `code`. |

### CodeBlockLine

A line of a `CodeBlockContent`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"default" \| "added" \| "removed" \| "highlighted"` | `CodeBlockLineVariant` | `"default"` | `default`, `added`, `removed` or `highlighted`. |
| `text` | `string \| null` | `Option<SharedString>` |  | The line's text. |
| `number` | `number \| null` | `Option<u32>` |  | Its number, in a content with `lineNumbers`; without it, the content's `startLine` and the line's place among the lines as they were made: an app that puts lines between others numbers them. |
| `children` | `JSX.Element` | `.child(..)` |  | Texts of the app's own colors, in one line, in place of `text`: the spans a syntax highlighter gives. |

### CodeBlockFooter

The row under the code.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | A "Show more" button, a note. |

## Where it differs from shadcn/ui in the browser

- `has-[>[data-slot=code-block-content]:focus-visible]:…` (the block's focus ring), `group-has-data-[slot=code-block-header]/…` and `-footer` are the block's and the content's states: each part tells the block that it is there, or focused with the keyboard.
- `group-data-[size=sm]/code-block:` is `group-data-size-sm/code-block:`, `group-data-[variant=destructive]/…` likewise (NSH has the boolean `data-*` form only).
- `[[data-slot=code-block]>&]:…` (actions that float over a block without a header) are the classes of actions that are not in a [`CodeBlockHeader`] or a [`CodeBlockFooter`]; their buttons' fill and ring (`*:[button]:bg-background`, …) are the row's.
- `[&_svg…]:size-4` and `*:[svg]:me-1.5` size and space the title's `icon`.
- `<pre>`'s `overflow-auto` is a vertical scroll view, with a horizontal one in it, whose content is as wide as the block while `wrap` is on; `scroll-fade-*` (a mask fading the edges) and `scrollbar-thin` are left out.
- The number before a line and the `+` or `−` over its start are `::before` and `::after` with a CSS counter; here they are texts, outside the selection and hidden from screen readers. A number's column is as wide as the last number needs, as the grid's `auto` column is.
- The code is a prop (`code`), split into lines; lines of the app's own are [`CodeBlockLine`]s, their spans children of theirs.
- The copy button says "Copied" to screen readers with an announcement, shadcn's `aria-live` text.
