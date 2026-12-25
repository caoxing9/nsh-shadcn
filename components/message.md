# Message

> Displays a message in a conversation, with optional avatar, header, footer, and alignment. shadcn/ui's Message for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/message/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/message.rs · shadcn/ui: https://ui.shadcn.com/docs/components/message · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// shadcn's `message-demo`, and `message-attachment` beside it.
fn message() -> View {
    let demo = column(24.0)
        .child(
            ui::message()
                .end()
                .child(ui::message_avatar().child(avatar("ME")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().child(ui::bubble_content("Deploying to prod real quick."))),
                ),
        )
        .child(
            ui::message()
                .child(ui::message_avatar().child(avatar("R")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().muted().child(ui::bubble_content("It's 4:55 PM. On a Friday."))),
                ),
        )
        .child(
            ui::message()
                .end()
                .child(ui::message_avatar().child(avatar("ME")))
                .child(
                    ui::message_content()
                        .child(ui::bubble().child(ui::bubble_content("It's a one-line change.")))
                        .child(ui::message_footer().text(Some("Delivered".into()))),
                ),
        )
        .child(
            ui::message()
                .child(ui::message_avatar().child(avatar("R")))
                .child(
                    ui::message_content().child(
                        ui::bubble_group()
                            .child(
                                ui::bubble()
                                    .muted()
                                    .child(ui::bubble_content("It's always a one-line change 😭.")),
                            )
                            .child(
                                ui::bubble()
                                    .muted()
                                    .child(ui::bubble_content("Alright, let me take a look."))
                                    .child(
                                        ui::bubble_reactions()
                                            .accessibility_label(Some("Reactions: thumbs up".into()))
                                            .child(text("👍")),
                                    ),
                            ),
                    ),
                ),
        )
        .child(
            ui::marker().child(
                ui::marker_content("").child(
                    text("")
                        .child(text("Oliver").font_weight(FontWeight::MEDIUM))
                        .child(text(" is typing...")),
                ),
            ),
        );
    let with_attachment = column(32.0)
        .child(
            ui::message().end().child(
                ui::message_content()
                    .child(
                        ui::attachment().vertical().child(
                            ui::attachment_media()
                                .variant(ui::AttachmentMediaVariant::Image)
                                .src(Some(PHOTO.into()))
                                .alt(Some("Workspace".into())),
                        ),
                    )
                    .child(ui::bubble().child(ui::bubble_content(
                        "Here's the image. Can you add it to the PDF? Use it for the cover page.",
                    ))),
            ),
        )
        .child(
            ui::message().child(
                ui::message_content()
                    .child(ui::bubble().muted().child(ui::bubble_content(
                        "Done. Here's the PDF with the image added as the cover page.",
                    )))
                    .child(
                        ui::attachment()
                            .child(ui::attachment_media().icon(Some(IconName::FileText)))
                            .child(
                                ui::attachment_content()
                                    .child(ui::attachment_title("sales-dashboard.pdf"))
                                    .child(ui::attachment_description("PDF · 2.4 MB")),
                            )
                            .child(
                                ui::attachment_actions().child(
                                    ui::attachment_action(IconName::Download, "Download")
                                        .size(ui::ButtonSize::IconSm)
                                        .variant(ui::ButtonVariant::Secondary),
                                ),
                            ),
                    ),
            ),
        )
        .child(
            ui::message()
                .end()
                .child(ui::message_content().child(ui::bubble().child(ui::bubble_content("Thanks. Looks good.")))),
        );
    columns(demo, with_attachment)
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// Consecutive messages of one sender: `message_group().child(message()…)`.
pub fn message_group() -> MessageGroupElement;
/// A message, on the start side; `.end()` for the user's own.
pub fn message() -> MessageElement;
// MessageElement: .end()
/// A message's avatar: `message_avatar().child(avatar)`.
pub fn message_avatar() -> MessageAvatarElement;
/// The column of a message's parts.
pub fn message_content() -> MessageContentElement;
/// The sender's name above a message: `message_header("Olivia")`.
pub fn message_header(text: impl Into<SharedString>) -> MessageHeaderElement;
/// A line under a message: `message_footer().text(Some("Delivered".into()))`, or actions as its children.
pub fn message_footer() -> MessageFooterElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import {
  Avatar,
  Bubble,
  BubbleContent,
  Message,
  MessageAvatar,
  MessageContent,
  MessageFooter,
  MessageGroup,
  MessageHeader,
} from "nsh-shadcn";

export function MessageExample() {
  return (
    <MessageGroup>
      <Message align="end">
        <MessageContent>
          <Bubble align="end">
            <BubbleContent text="Can you check the build?" />
          </Bubble>
          <MessageFooter text="Read" />
        </MessageContent>
      </Message>
      <Message>
        <MessageAvatar>
          <Avatar fallback="AI" />
        </MessageAvatar>
        <MessageContent>
          <MessageHeader text="Assistant" />
          <Bubble variant="secondary">
            <BubbleContent text="It passed." />
          </Bubble>
        </MessageContent>
      </Message>
    </MessageGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### MessageGroup

Consecutive messages of one sender, closer together than the turns of a conversation.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The `Message`s, one after the other. |

### Message

One message of a conversation: an avatar beside its content, on the start or the end side.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `align` | `"start" \| "end"` | `MessageAlign` | `"start"` | `start` (the other side's) or `end` (the user's own). |
| `children` | `JSX.Element` | `.child(..)` |  | A `MessageAvatar` and a `MessageContent`. |

### MessageAvatar

The sender's avatar, at the bottom of the message, beside its last bubble (above a footer).

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The avatar (shadcn puts an `Avatar` here); empty, it keeps the avatar's width so grouped messages line up. |

### MessageContent

The column of a message's parts, at the message's side.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The message's parts: a header, bubbles, attachments, a footer. |

### MessageHeader

A line above a message's bubbles: who sent it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The text: the sender's name. |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text. |

### MessageFooter

A line under a message's bubbles: its status or its actions. The message's avatar moves up to the bubbles above it.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` | `string \| null` | `Option<SharedString>` |  | The text: "Delivered", "Read". |
| `children` | `JSX.Element` | `.child(..)` |  | Content after the text: actions (ghost icon buttons), a status. |

## Where it differs from shadcn/ui in the browser

- `data-[align=end]:…` and `group-data-[align=end]/message:…` are `data-align-end:…` and `group-data-align-end/message:…`: NSH has the boolean `data-*` form only, so a message projects `align-end` while its `align` is `end`.
- `group-has-data-[slot=message-footer]/message:…` (the avatar moves up past a footer) and `group-has-data-[variant=ghost]/message:…` (header and footer lose their padding beside a ghost bubble) are `group-data-has-footer/message:…` and `group-data-has-ghost/message:…`: NSH has no `has-*` variants, so a [`MessageFooter`] and a ghost [`super::Bubble`] tell the message around them, which projects `has-footer` / `has-ghost`.
- `group-data-[align=end]/message:*:data-slot:self-end` (every part in the content goes to the end) is `group-data-align-end/message:items-end` on the content: NSH has no child selectors. The parts are the content's children, so they go to the end alike; a child that is not one of this library's parts goes to the end too.
- `wrap-break-word` is left out: NSH has no such class.
