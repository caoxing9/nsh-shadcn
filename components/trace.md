# Trace

> The building block for reasoning, tool calls, sources and more. shadcn/ui's Trace for native apps: nsh-shadcn 0.1.10, on NSH 0.12.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/trace/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/trace.rs · shadcn/ui: https://ui.shadcn.com/docs/components/trace · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
fn trace() -> View {
    let presses = signal(0_u32);
    let press = move || presses.update(|n| *n += 1);
    let run = column(0.0).child(
        ui::trace()
            .child(
                ui::trace_collapsible()
                    .default_open(true)
                    .child(
                        ui::trace_collapsible_trigger().child(step(IconName::CircleCheck, "Thought for 5s")),
                    )
                    .child(ui::trace_collapsible_content().text(Some(REASONING.into()))),
            )
            .child(
                ui::trace_collapsible()
                    .child(
                        ui::trace_collapsible_trigger()
                            .child(step(IconName::CircleCheck, "Ran pnpm --version")),
                    )
                    .child(
                        ui::trace_collapsible_content()
                            .child(ui::code_block().sm().child(ui::code_block_content("10.18.0").wrap(true))),
                    ),
            )
            .child(
                ui::trace_collapsible()
                    .default_open(true)
                    .child(ui::trace_collapsible_trigger().child(
                        step(IconName::CircleAlert, "Failed to run pnpm install --frozen-lockfile").error(),
                    ))
                    .child(ui::trace_collapsible_content().child(
                        ui::code_block().sm().destructive().child(
                            ui::code_block_content(LOCKFILE_ERROR)
                                .wrap(true)
                                .app_class(Some(SharedString::from("max-h-64"))),
                        ),
                    )),
            )
            .child(
                ui::trace_collapsible()
                    .default_open(true)
                    .child(ui::trace_collapsible_trigger().child(step(IconName::Globe, "Used 2 sources")))
                    .child(
                        ui::trace_collapsible_content().child(
                            ui::trace()
                                .child(
                                    step(IconName::Globe, "pnpm install | pnpm.io")
                                        .link(true)
                                        .on_press(press)
                                        .child(ui::trace_icon(IconName::ArrowUpRight).trailing(true)),
                                )
                                .child(
                                    step(IconName::Globe, "Continuous Integration | pnpm.io")
                                        .link(true)
                                        .on_press(press)
                                        .child(ui::trace_icon(IconName::ArrowUpRight).trailing(true)),
                                ),
                        ),
                    ),
            ),
    );
    let statuses = column(32.0)
        .child(
            ui::trace()
                .child(step(IconName::CircleCheck, "Ran pnpm install"))
                .child(step(IconName::CircleAlert, "Failed to run pnpm lint").error())
                .child(step(IconName::LoaderCircle, "Running pnpm build").running())
                .child(step(IconName::Circle, "Run pnpm test").pending()),
        )
        .child(
            ui::trace()
                .child(step(IconName::Search, "Searched the docs").child(ui::trace_description("4 results")))
                .child(step(IconName::Terminal, "Ran node --version").child(ui::trace_description("0.2s")))
                .child(step(
                    IconName::FileText,
                    "Read a file whose very long name does not fit on the line it is on.md",
                )),
        )
        .child(
            ui::trace().child(
                step(IconName::FolderCode, "Edited 3 files")
                    .pressable(true)
                    .on_press(press)
                    .child(ui::trace_icon(IconName::ChevronRight).trailing(true)),
            ),
        )
        .child(note("").child(text(move || format!("Pressed: {}", presses.get()))));
    columns(run, statuses)
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// The steps an agent took: `trace().child(trace_line()…)`.
pub fn trace() -> TraceElement;
/// A step; `.running()`, `.error()`, `.pending()` for one that is not done.
pub fn trace_line() -> TraceLineElement;
// TraceLineElement: .running() .error() .pending()
/// A step's icon: `trace_icon(IconName::Terminal)`; `.trailing(true)` after the title.
pub fn trace_icon(icon: impl Into<ImageSrc>) -> TraceIconElement;
/// What the agent did: `trace_title("Ran pnpm install")`.
pub fn trace_title(text: impl Into<SharedString>) -> TraceTitleElement;
/// A detail after a step's title: `trace_description("2.1s")`.
pub fn trace_description(text: impl Into<SharedString>) -> TraceDescriptionElement;
/// A step that expands: a `trace_collapsible_trigger` and a `trace_collapsible_content`.
pub fn trace_collapsible() -> TraceCollapsibleElement;
/// The line that opens it: `trace_collapsible_trigger().child(trace_line()…)`.
pub fn trace_collapsible_trigger() -> TraceCollapsibleTriggerElement;
/// What it expands to: `.text(Some("…".into()))`, or children.
pub fn trace_collapsible_content() -> TraceCollapsibleContentElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import {
  Trace,
  TraceCollapsible,
  TraceCollapsibleContent,
  TraceCollapsibleTrigger,
  TraceDescription,
  TraceIcon,
  TraceLine,
  TraceTitle,
} from "nsh-shadcn";

export function TraceExample() {
  return (
    <Trace>
      <TraceCollapsible>
        <TraceCollapsibleTrigger>
          <TraceLine>
            <TraceIcon icon="terminal" />
            <TraceTitle text="Ran node --version" />
            <TraceDescription text="0.2s" />
          </TraceLine>
        </TraceCollapsibleTrigger>
        <TraceCollapsibleContent text="v24.18.0" />
      </TraceCollapsible>
      <TraceLine status="running">
        <TraceIcon icon="loader-circle" />
        <TraceTitle text="Running pnpm build" />
      </TraceLine>
    </Trace>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Trace

The steps an agent took, a line each.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | `TraceLine`s and `TraceCollapsible`s. |

### TraceLine

A step: what the agent did, and how it went.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `status` | `"running" \| "error" \| "pending" \| null` | `Option<TraceStatus>` |  | `running`, `error` or `pending`; none: done. |
| `pressable` | `boolean` | `bool` | `false` | Takes presses, as shadcn's line in a `<button>`: opens a dialog, a sheet. Read when the line is made. |
| `link` | `boolean` | `bool` | `false` | Takes presses and is a link to screen readers, as shadcn's line in an `<a>`. Read when the line is made. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say for a pressable line, in place of its texts. |
| `children` | `JSX.Element` | `.child(..)` |  | A `TraceIcon`, a `TraceTitle`, a `TraceDescription`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | A pressable or link line was pressed. |

### TraceIcon

A line's icon, hidden from screen readers.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon, 16 points. |
| `trailing` | `boolean` | `bool` | `false` | It comes after the title (an arrow, a chevron): closer to it. |
| `children` | `JSX.Element` | `.child(..)` |  | Another 16-point glyph in place of `icon`: a spinner. |

### TraceTitle

A line's title, on one line, cut with an ellipsis; it pulses while the line runs.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | What the agent did: "Ran pnpm install". |

### TraceDescription

A detail after a line's title, fainter.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | A detail: "2.1s", "4 results". |

### TraceCollapsible

A step that expands: its trigger a `TraceLine`, its content the details (text, a code block, a `Trace` of its own steps).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `open` | `boolean \| null` | `Option<bool>` |  | Open, held by the app; without it the line keeps its own, from `defaultOpen`. |
| `defaultOpen` | `boolean` | `bool` | `false` | Open at first, while `open` is not set. |
| `children` | `JSX.Element` | `.child(..)` |  | A `TraceCollapsibleTrigger` and a `TraceCollapsibleContent`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onOpenChange` | `(e: { open: boolean }) => void` | `.on_open_change(\|open: &bool\| ..)` | The trigger was pressed: whether it is open now. |

### TraceCollapsibleTrigger

The line that opens and closes its `TraceCollapsible`, a chevron after it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say, in place of its texts. |
| `children` | `JSX.Element` | `.child(..)` |  | The `TraceLine`. |

### TraceCollapsibleContent

What a step expands to, along a rule under its icon.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The details, when they are a text. |
| `contentClass` | `string \| null` | `Option<SharedString>` |  | The classes of the view the content is laid out in (shadcn's `className`). |
| `children` | `JSX.Element` | `.child(..)` |  | The details, after `text`. |

## Where it differs from shadcn/ui in the browser

- A line in an `<a>` or a `<button>` is a [`TraceLine`] with the `link` or `pressable` prop: `in-[a,button]:cursor-pointer`, `in-[a:hover,button:hover]:text-foreground` and the classes [`Trace`] gives such a child (`*:has-[>[data-slot=trace-line]]:…`: the rounding and the focus ring) are the line's own.
- `data-[status=…]:` classes follow the `status` prop, and `has-[[data-status=error]]:text-destructive` of the collapsible's trigger a line telling its trigger about its status.
- `shimmer` on the title of a running line (an animated gradient clipped to the text) is `animate-pulse`: NSH has no keyframes of an app's own.
- `[[data-slot=trace-title]~&]:-ml-1` (an icon after the title) is the icon's `trailing` prop: NSH cannot look at its siblings.
- `animate-accordion-down` / `-up` is `nsh_base`'s reveal: a clipped height that springs open and shut.
- `ml-[calc(--spacing(2)-1px)]` is the `ml-[7px]` it computes to, `border-l` names its color, `wrap-break-word` is left out.
- shadcn passes `TraceCollapsibleContent`'s `className` to the inner `div`; here that is the `content_class` prop.
