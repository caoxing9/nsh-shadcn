# Attachment

> Displays a file or image attachment with media, metadata, upload state, and actions. shadcn/ui's Attachment for native apps: nsh-shadcn 0.1.5, on NSH 0.11.0.

Live: https://caoxing9.github.io/nsh-shadcn/components/attachment/ · Source: https://github.com/caoxing9/nsh-shadcn/blob/main/src/ui/chat/attachment.rs · shadcn/ui: https://ui.shadcn.com/docs/components/attachment · All components: https://caoxing9.github.io/nsh-shadcn/llms.txt

## Rust

`cargo add nsh-shadcn`, then `use nsh_shadcn as ui;` and `use nsh_core::prelude::*;`. From the gallery, whose `section`, `row` and `cls` are layout helpers of its own:

```rust
/// shadcn's `attachment-states`, and `attachment-demo` beside it.
fn attachment() -> View {
    let state = |state: ui::AttachmentState, icon: IconName, title: &'static str, description: &'static str| {
        ui::attachment()
            .state(state)
            .app_class(Some(SharedString::from("w-full")))
            .child(ui::attachment_media().icon(Some(icon)))
            .child(
                ui::attachment_content()
                    .child(ui::attachment_title(title))
                    .child(ui::attachment_description(description)),
            )
    };
    let remove = |name: &'static str| ui::attachment_action(IconName::X, format!("Remove {name}"));
    let states = column(8.0)
        .child(
            state(ui::AttachmentState::Idle, IconName::Clock, "selected-file.pdf", "Ready to upload")
                .child(ui::attachment_actions().child(remove("selected-file.pdf"))),
        )
        .child(
            state(ui::AttachmentState::Uploading, IconName::LoaderCircle, "design-system.zip", "Uploading · 64%")
                .child(ui::attachment_actions().child(ui::attachment_action(IconName::X, "Cancel upload"))),
        )
        .child(
            state(ui::AttachmentState::Processing, IconName::FileText, "market-research.pdf", "Processing document")
                .child(ui::attachment_actions().child(remove("market-research.pdf"))),
        )
        .child(
            state(ui::AttachmentState::Error, IconName::FileWarning, "financial-model.xlsx", "Upload failed. Try again.")
                .child(
                    ui::attachment_actions()
                        .child(ui::attachment_action(IconName::RefreshCw, "Retry upload"))
                        .child(remove("financial-model.xlsx")),
                ),
        )
        .child(
            state(ui::AttachmentState::Done, IconName::Check, "uploaded-report.pdf", "Uploaded · 1.8 MB")
                .child(ui::attachment_actions().child(remove("uploaded-report.pdf"))),
        );
    let tile = |name: &'static str, meta: &'static str| {
        ui::attachment()
            .vertical()
            .child(
                ui::attachment_media()
                    .variant(ui::AttachmentMediaVariant::Image)
                    .src(Some(PHOTO.into()))
                    .alt(Some(name.into())),
            )
            .child(
                ui::attachment_content()
                    .child(ui::attachment_title(name))
                    .child(ui::attachment_description(meta)),
            )
    };
    let demo = column(12.0)
        .child(
            ui::attachment_group()
                .child(tile("workspace.png", "PNG · 820 KB"))
                .child(tile("desk-reference.jpg", "JPG · 1.1 MB"))
                .child(tile("office-reference.jpg", "JPG · 940 KB")),
        )
        .child(
            ui::attachment()
                .app_class(Some(SharedString::from("w-full")))
                .child(ui::attachment_media().icon(Some(IconName::FileCode)))
                .child(
                    ui::attachment_content()
                        .child(ui::attachment_title("message-renderer.tsx"))
                        .child(ui::attachment_description("TypeScript · 12 KB")),
                )
                .child(ui::attachment_actions().child(remove("message-renderer.tsx"))),
        )
        .child(
            ui::attachment()
                .sm()
                .app_class(Some(SharedString::from("w-full")))
                .child(ui::attachment_media().icon(Some(IconName::FileText)))
                .child(
                    ui::attachment_content()
                        .child(ui::attachment_title("Small attachment"))
                        .child(ui::attachment_description("PDF · 2.4 MB")),
                ),
        )
        .child(
            ui::attachment()
                .xs()
                .app_class(Some(SharedString::from("w-full")))
                .child(ui::attachment_media().icon(Some(IconName::FileText)))
                .child(ui::attachment_content().child(ui::attachment_title("Extra small attachment"))),
        );
    columns(states, demo)
}
```

Constructors (`ui::…`), with the shorthands of what they return:

```rust
/// A file: `attachment().child(attachment_media(..)).child(attachment_content()…)`.
pub fn attachment() -> AttachmentElement;
// AttachmentElement: .sm() .xs() .vertical()
/// An attachment's icon (`.icon(Some(IconName::File))`) or image (`.variant(AttachmentMediaVariant::Image).src(Some(url))`).
pub fn attachment_media() -> AttachmentMediaElement;
/// An attachment's name and details.
pub fn attachment_content() -> AttachmentContentElement;
/// An attachment's name: `attachment_title("report.pdf")`.
pub fn attachment_title(text: impl Into<SharedString>) -> AttachmentTitleElement;
/// An attachment's details: `attachment_description("PDF · 2.4 MB")`.
pub fn attachment_description(text: impl Into<SharedString>) -> AttachmentDescriptionElement;
/// An attachment's buttons.
pub fn attachment_actions() -> AttachmentActionsElement;
/// An attachment's icon button: `attachment_action(IconName::X, "Remove report.pdf")`.
pub fn attachment_action(icon: impl Into<ImageSrc>, label: impl Into<SharedString>) -> AttachmentActionElement;
/// The whole attachment as a button: `attachment_trigger("Open report.pdf")`.
pub fn attachment_trigger(label: impl Into<SharedString>) -> AttachmentTriggerElement;
/// Attachments side by side, scrolling sideways.
pub fn attachment_group() -> AttachmentGroupElement;
```

## TSX

`nsh add nsh-shadcn`.

```tsx
import {
  Attachment,
  AttachmentAction,
  AttachmentActions,
  AttachmentContent,
  AttachmentDescription,
  AttachmentGroup,
  AttachmentMedia,
  AttachmentTitle,
} from "nsh-shadcn";

export function AttachmentExample() {
  return (
    <AttachmentGroup>
      <Attachment state="uploading">
        <AttachmentMedia icon="file-text" />
        <AttachmentContent>
          <AttachmentTitle text="report.pdf" />
          <AttachmentDescription text="Uploading · 64%" />
        </AttachmentContent>
        <AttachmentActions>
          <AttachmentAction icon="x" accessibilityLabel="Cancel the upload" />
        </AttachmentActions>
      </Attachment>
    </AttachmentGroup>
  );
}
```

## Props and events

A prop is a setter in Rust, in snake_case: `defaultValue` is `.default_value(..)`. It takes a value, or a closure or signal that follows state (`move || open.get()`); an `Option` prop takes `Some(..)`. Every component also takes `class` in TSX and `.app_class("..")` in Rust: Tailwind classes, which win over its own.

### Attachment

A file in a message or a composer: its icon or image, its name and details, its actions.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `state` | `"idle" \| "uploading" \| "processing" \| "error" \| "done"` | `AttachmentState` | `"done"` | `idle`, `uploading`, `processing`, `error` or `done`. |
| `size` | `"default" \| "sm" \| "xs"` | `AttachmentSize` | `"default"` | `default`, `sm` or `xs`. |
| `orientation` | `"horizontal" \| "vertical"` | `AttachmentOrientation` | `"horizontal"` | `horizontal` or `vertical`. |
| `children` | `JSX.Element` | `.child(..)` |  | Its `AttachmentMedia`, `AttachmentContent`, `AttachmentActions` and `AttachmentTrigger`. |

### AttachmentMedia

The file's icon or a preview of its image, in a square.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `variant` | `"icon" \| "image"` | `AttachmentMediaVariant` | `"icon"` | `icon` or `image`. |
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | An icon (the file's kind). |
| `src` | `string \| null` | `Option<SharedString>` |  | The image of an `image` media: a URL, a `data:` URI. |
| `alt` | `string \| null` | `Option<SharedString>` |  | What screen readers say for the image. |
| `children` | `JSX.Element` | `.child(..)` |  | Another glyph in place of `icon` (a spinner). |

### AttachmentContent

The file's name and details.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | An `AttachmentTitle` and an `AttachmentDescription`. |

### AttachmentTitle

The file's name, on one line, cut with an ellipsis.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | The file's name. |

### AttachmentDescription

The file's details, muted, on one line.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `text` (required) | `string` | `SharedString` |  | Its kind and size, or how its upload goes. |

### AttachmentActions

The attachment's buttons, at its end (over the corner of a tile), above its trigger.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | `AttachmentAction`s. |

### AttachmentAction

An icon button of the attachment: remove, cancel, retry, download.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `icon` | `IconName \| string (an image URI)` | `IconSource` |  | Its icon. |
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What it does, which screen readers say: "Remove report.pdf". |
| `variant` | `"default" \| "destructive" \| "outline" \| "secondary" \| "ghost" \| "link"` | `ButtonVariant` | `"ghost"` | A `crate::Button` variant; shadcn's default is `ghost`. |
| `size` | `"default" \| "xs" \| "sm" \| "lg" \| "icon" \| "icon-xs" \| "icon-sm" \| "icon-lg"` | `ButtonSize` | `"icon-xs"` | A `crate::Button` size; shadcn's default is `icon-xs`. |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### AttachmentTrigger

The whole attachment as one button (open, preview), under its actions.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `accessibilityLabel` | `string \| null` | `Option<SharedString>` |  | What a press does, which screen readers say: "Open report.pdf". |

| Event | TSX | Rust | When |
|---|---|---|---|
| `onPress` | `() => void` | `.on_press(\|\| ..)` | It was pressed. |

### AttachmentGroup

Attachments side by side, scrolling sideways when they do not fit.

| Prop | TSX type | Rust type | Default | What it is |
|---|---|---|---|---|
| `children` | `JSX.Element` | `.child(..)` |  | The `Attachment`s, side by side. |

## Where it differs from shadcn/ui in the browser

- `data-[state=…]:…`, `group-data-[state|size|orientation=…]/attachment:…` are `data-state-…:…` and `group-data-state-…/attachment:…` (NSH has the boolean `data-*` form only): an attachment projects `state-<state>`, `size-<size>` and `orientation-<orientation>`.
- `has-data-[slot=attachment-content]:…`, `has-data-[slot=attachment-media]:…` and `has-[>a,>button]:…` are `data-has-content:…`, `data-has-media:…` and `data-has-trigger:…`: NSH has no `has-*` variants, so the [`AttachmentContent`], [`AttachmentMedia`] and [`AttachmentTrigger`] inside tell their attachment, which projects those.
- `border` is `border border-border` (NSH has no global border color).
- The content's `flex-1` is `flex-auto`: NSH sizes a `w-fit` row from its children's flex bases, so a `flex-1` content would add nothing to the attachment's width and its title would be cut, where a browser fits the attachment to the whole title. In a full-width attachment both fill the room left the same.
- A vertical attachment without content is `w-24` (96 points). In shadcn's CSS the base's `w-fit` comes after the orientation's `w-24` (Tailwind orders the utilities of one property by name) and wins, so in a browser such a tile takes its image's natural width (up to the container's); NSH cannot size a `w-fit` box from a `w-full` image inside it (it collapses), so the later class, `w-24`, stays.
- `[&_svg…]:size-*` sizes the media's `icon`; `*:[img]:…` its `src` image; `*:data-[slot=spinner]:size-6!` is left out (the spinner is the app's child).
- `shimmer` (the title while uploading and processing) has no NSH equivalent: NSH clips no background to text.
- The group is a horizontal scroll view without a scroll bar (`overflow-x-auto scrollbar-none`); `snap-x snap-mandatory scroll-px-1` and `*:data-[slot=attachment]:snap-start` (snapping to each attachment), `scroll-fade-x` (a mask fading the edges) and `overscroll-x-contain` are left out.
