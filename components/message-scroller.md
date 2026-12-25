# Message Scroller

> A chat scroll container that anchors turns, opens saved transcripts, follows streamed responses, loads history without jumping, and jumps to any message. shadcn/ui's Message Scroller for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/message-scroller/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/message_scroller.rs · shadcn/ui: https://ui.shadcn.com/docs/components/message-scroller · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// shadcn's `message-scroller-demo`: a chat card whose transcript opens at
/// its end; Send appends the next message of the script (the user's turns
/// anchor near the top).
fn message_scroller() -> View {
    let lines = signal(
        SCRIPT[..4]
            .iter()
            .enumerate()
            .map(|(i, &(user, text))| Line { id: format!("m{i}").into(), user, text: signal(text.to_owned()) })
            .collect::<Vec<_>>(),
    );
    let next = move || lines.with(|l| SCRIPT.get(l.len()).copied());
    // The user's message lands whole; a reply streams in, a word every
    // 25 ms.
    let send = move || {
        let Some((user, full)) = next() else { return };
        let id = lines.with(|l| format!("m{}", l.len())).into();
        let text = signal(if user { full.to_owned() } else { String::new() });
        lines.update(|l| l.push(Line { id, user, text }));
        if !user {
            spawn(async move {
                let words: Vec<&str> = full.split(' ').collect();
                for n in 1..=words.len() {
                    timer(std::time::Duration::from_millis(25)).await;
                    text.set(words[..n].join(" "));
                }
            });
        }
    };
    let rows = list(move || lines.with(Vec::len), move |at| {
        dynamic(move || {
            lines
                .with(|l| l.get(at.index()).cloned())
                .map(|line| transcript_row(line).into_element())
        })
    })
    .keys(move || lines.with(|l| l.iter().map(|l| l.id.clone()).collect::<Vec<_>>()));
    let card = view()
        .app_class(Some(SharedString::from(
            "flex h-[496px] w-full max-w-sm flex-col gap-0 overflow-hidden rounded-xl border border-border bg-card text-card-foreground shadow-sm",
        )))
        .child(
            view()
                .app_class(Some(SharedString::from("flex flex-row items-start gap-4 border-b border-border px-6 py-4")))
                .child(
                    view()
                        .flex_1()
                        .gap_1()
                        .child(text("New Chat").app_class(Some(SharedString::from("text-base leading-none font-semibold"))))
                        .child(
                            text("How can I help you today?")
                                .app_class(Some(SharedString::from("text-sm text-muted-foreground"))),
                        ),
                )
                .child(
                    ui::icon_button(IconName::RefreshCw, "Reset conversation")
                        .outline()
                        .on_press(move || lines.update(|l| l.truncate(4))),
                ),
        )
        .child(
            view().flex_1().min_h_0().child(
                ui::message_scroller_provider().auto_scroll(true).child(
                    ui::message_scroller()
                        .child(
                            ui::message_scroller_viewport().child(
                                ui::message_scroller_content(rows)
                                    .padding(24.0)
                                    .message_ids(move || {
                                        lines.with(|l| l.iter().map(|l| l.id.clone()).collect::<Vec<_>>())
                                    })
                                    .scroll_anchors(move || {
                                        lines.with(|l| {
                                            l.iter().filter(|l| l.user).map(|l| l.id.clone()).collect::<Vec<_>>()
                                        })
                                    }),
                            ),
                        )
                        .child(ui::message_scroller_button()),
                ),
            ),
        )
        .child(
            view()
                .app_class(Some(SharedString::from(
                    "flex flex-row items-end gap-2 border-t border-border px-6 py-4",
                )))
                .child(
                    text(move || next().map_or("No messages queued. Reset the conversation.", |(_, t)| t))
                        .number_of_lines(2)
                        .app_class(Some(SharedString::from("flex-1 text-sm text-muted-foreground"))),
                )
                .child(
                    ui::icon_button(IconName::ArrowUp, "Send")
                        .size(ui::ButtonSize::IconSm)
                        .disabled(move || next().is_none())
                        .on_press(send),
                ),
        );
    view().flex_row().gap_12().child(card).child(
        column(12.0)
            .child(note(
                "Opens at its end. Send appends the script's next message: a question anchors near the top, the reply fills the space below it.",
            ))
            .child(note("Scroll up and the button brings you back to the end. Replies stream in, and auto-scroll follows one that outgrows the view.")),
    )
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// The scroll state of a transcript, around its scroller and the controls that use it.
pub fn message_scroller_provider() -> MessageScrollerProviderElement;
/// A transcript's frame.
pub fn message_scroller() -> MessageScrollerElement;
/// A transcript's visible part.
pub fn message_scroller_viewport() -> MessageScrollerViewportElement;
/// A transcript's rows: `message_scroller_content(list(count, row).keys(..))`, with `.message_ids(..)` and `.scroll_anchors(..)`.
pub fn message_scroller_content(rows: List) -> MessageScrollerContentElement;
/// A row of a transcript.
pub fn message_scroller_item() -> MessageScrollerItemElement;
/// The scroll-to-end button (`.direction(MessageScrollerButtonDirection::Start)` for the start).
pub fn message_scroller_button() -> MessageScrollerButtonElement;
```

Also in Rust:

```rust
/// The scroller around the component being made (a `MessageScrollerProvider` or a `MessageScroller` above it): shadcn's `useMessageScroller`, `useMessageScrollerScrollable` and `useMessageScrollerVisibility`.
pub fn use_message_scroller() -> Option<MessageScrollerHandle>;
impl MessageScrollerHandle {
    /// Scrolls to the last message (following it again, with `auto_scroll`).
    pub fn scroll_to_end(&self, animated: bool);
    /// Scrolls to the first message.
    pub fn scroll_to_start(&self, animated: bool);
    /// Scrolls to the message `id` (one of the content's `message_ids`), placed as `align` says, `scroll_margin` from the edge. False when there is no such message.
    pub fn scroll_to_message(&self, id: &str, align: MessageScrollerScrollAlign, animated: bool) -> bool;
    /// The edges the viewport can scroll toward (shadcn's `useMessageScrollerScrollable`). While it follows the end, the end is not one.
    pub fn scrollable(&self) -> MessageScrollerScrollable;
    /// The messages in view and the turn the reader is in (shadcn's `useMessageScrollerVisibility`), from the rows' measured heights.
    pub fn visibility(&self) -> MessageScrollerVisibility;
}
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import { signal, View } from "nsh";
import {
  Bubble,
  BubbleContent,
  Button,
  Message,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  MessageScrollerProvider,
  MessageScrollerViewport,
} from "nsh-shadcn";

type Message = { id: string; mine: boolean; text: string };

export function MessageScrollerExample() {
  const messages = signal<Message[]>([
    { id: "m0", mine: true, text: "Hi!" },
    { id: "m1", mine: false, text: "How can I help you today?" },
  ]);
  const send = () => messages.update((all) => [...all, { id: `m${all.length}`, mine: true, text: "And another." }]);
  return (
    <View class="h-[360px] w-full max-w-sm gap-2">
      <MessageScrollerProvider autoScroll>
        <MessageScroller>
          <MessageScrollerViewport accessibilityLabel="Conversation">
            <MessageScrollerContent<Message>
              each={messages()}
              keyExtractor={(message) => message.id}
              messageIds={messages().map((message) => message.id)}
              scrollAnchors={messages().filter((message) => message.mine).map((message) => message.id)}
            >
              {(message) => (
                <MessageScrollerItem>
                  <Bubble variant={message().mine ? "default" : "secondary"} align={message().mine ? "end" : "start"}>
                    <BubbleContent text={message().text} />
                  </Bubble>
                </MessageScrollerItem>
              )}
            </MessageScrollerContent>
          </MessageScrollerViewport>
          <MessageScrollerButton />
        </MessageScroller>
      </MessageScrollerProvider>
      <Button label="Send" onPress={send} />
    </View>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### MessageScrollerProvider

Owns the scroll state of a transcript: its opening position, following the end, anchoring new turns. The `MessageScroller` inside draws it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `autoScroll` | `boolean` | `bool` | `false` | Follow new content at the end while the reader is at the end. |
| `defaultScrollPosition` | `"start" \| "end" \| "lastAnchor"` | `MessageScrollerScrollPosition` | `"end"` | Where the transcript opens, once its first rows are in. |
| `scrollEdgeThreshold` | `number` | `f32` | `8` | How close to an edge, in points, still counts as at it. |
| `scrollPreviousItemPeek` | `number` | `f32` | `64` | How much of the turn before a newly anchored one stays in view above it, in points. |
| `scrollMargin` | `number` | `f32` | `0` | The margin at the edge a message is scrolled to, in points. |
| `children` | `JSX.Element` | `.child(..)` |  | The `MessageScroller`, and the controls around it that use `use_message_scroller`. |

### MessageScroller

The frame of a transcript: it fills its parent (give the parent a height), and holds the viewport and the scroll button over it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | A `MessageScrollerViewport` and a `MessageScrollerButton`. |

### MessageScrollerViewport

The visible part of the transcript, its last 40 points fading while there is more below.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers call the transcript. |
| `children` | `JSX.Element` | `.child(..)` |  | A `MessageScrollerContent`. |

### MessageScrollerContent

The transcript: the rows, a polite live region for new messages.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `messageIds` | `string[]` | `Vec<SharedString>` |  | The rows' ids, in order (shadcn's `messageId` of each item): how the scroller tells appended rows from prepended ones, and what `MessageScrollerHandle::scroll_to_message` takes. |
| `scrollAnchors` | `string[]` | `Vec<SharedString>` |  | The ids of the rows that start a turn (shadcn's `scrollAnchor` items; usually the user's messages). One appended is scrolled near the top. |
| `gap` | `number` | `f32` | `32` | Space between rows, in points (shadcn's `gap-8`). |
| `padding` | `number` | `f32` | `0` | Space around the rows, in points. |

### MessageScrollerItem

One row of the transcript, as the app renders it in the content's `items`.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The row: a `super::Message`, a `super::Marker`. |

### MessageScrollerButton

A round button over the edge of the viewport that shows while there is content past that edge, and scrolls there.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `direction` | `"start" \| "end"` | `MessageScrollerButtonDirection` | `"end"` | `end` (the default: the newest message) or `start`. |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"secondary"` | A `crate::Button` variant; shadcn's default is `secondary`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"icon-sm"` | A `crate::Button` size; shadcn's default is `icon-sm`. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What screen readers say ("Scroll to end", "Scroll to start"). |
| `animated` | `boolean` | `bool` | `true` | Scroll smoothly (shadcn's default) or jump. |

## Where it differs from shadcn/ui in the browser

- It opens at the provider's `default_scroll_position`: the end (the default), the start, or the last anchored turn (the end when that turn fits).
- A row appended among the `scroll_anchors` (the user's message: a new turn) is scrolled to the top of the viewport, `scroll_previous_item_peek` (64) points of the turn before it left showing above it, and a tail spacer under the last row reserves the room for that: the reply then streams into the space below the turn, and nothing moves.
- With `auto_scroll`, while the reader is at the end (within `scroll_edge_threshold`, 8 points), it follows the end as the content grows (a reply streaming in, the viewport shrinking); a reply that fills the tail spacer hands the anchored turn over to following. Scrolling up leaves the reader where they are; back at the end, it follows again. Without `auto_scroll` nothing follows. The viewport resizing (a composer growing) holds the anchored turn in place.
- [`MessageScrollerButton`] shows while there is content past its edge, and scrolls there (following again, with `auto_scroll`).
- [`use_message_scroller`] scrolls to the end, the start or a message, and tells which edges can be scrolled toward and which messages show.
- The provider renders no element in shadcn; here it is a view (NSH has no `display: contents`): a column filling its parent (`flex size-full min-h-0 min-w-0 flex-col`).
- The viewport (`overflow-y-auto` in shadcn) is a view around the content, and the content (`flex h-max min-h-full flex-col gap-8`) the list that scrolls: its `gap` (32 points) and `padding` are props, a list's row gap and padding being its layout's, not classes. `scrollbar-thin`, `scrollbar-gutter-stable`, `overscroll-contain`, `contain-content`, `data-autoscrolling:scrollbar-none` and `data-pending-scroll:invisible` are left out (the list draws the platform's overlay scroll bar, and positions itself before its first frame). `scroll-fade-b` is a mask on the viewport fading the last `min(12%, 40px)` while there is content below, as shadcn's.
- An item's `[content-visibility:auto]` and `[contain-intrinsic-size:auto_10rem]` are left out: the list virtualizes. Its `messageId` and `scrollAnchor` are the content's `message_ids` and `scroll_anchors` (the list asks for rows as it needs them, so it knows them from the content).
- The button's `data-[active=…]:…` and `data-[direction=…]:…` are `data-active:…` and the direction's classes (NSH has the boolean `data-*` form only); they are on a view around the [`crate::Button`] (the button is the library's component); its `transition-[translate,scale,opacity]` is `transition`; `data-[direction=start]:[&_svg]:rotate-180` is the `arrow-up` icon; its `sr-only` label is the button's accessibility label.
- `role="log"` and `aria-relevant="additions"` are a polite live region on the content; `role="region"` with the label "Messages" is the label of the viewport (NSH has no region role).
