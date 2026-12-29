//! The chat family of components: shadcn/ui's newest parts for AI chat
//! transcripts. Each component is one file in this directory; this module
//! declares them, re-exports their public API (types and constructors,
//! which the crate root re-exports in turn) and registers them for TSX.
//!
//! They compose as shadcn's do: a [`MessageScroller`] of rows, each a
//! [`Message`] (an avatar beside [`Bubble`]s and [`Attachment`]s, a header,
//! a footer) or a [`Marker`]. A [`Trace`] in a message is the steps the agent
//! took for it, a [`CodeBlock`] the code or the output in one, a
//! [`Questionnaire`] what it asks the user, [`Markdown`] what it writes.
//!
//! ```ignore
//! use nsh_shadcn as ui;
//!
//! ui::message().end().child(
//!     ui::message_content()
//!         .child(ui::bubble().child(ui::bubble_content("Deploying to prod real quick.")))
//!         .child(ui::message_footer().text(Some("Delivered".into()))),
//! )
//! ```

use nsh_core::element::IntoProp;
use nsh_core::prelude::*;

mod attachment;
mod bubble;
mod code_block;
mod direction;
mod markdown;
mod marker;
mod message;
mod message_scroller;
mod questionnaire;
mod trace;

pub use attachment::{
    Attachment, AttachmentAction, AttachmentActionElement, AttachmentActionEvent, AttachmentActions,
    AttachmentActionsElement, AttachmentContent, AttachmentContentElement, AttachmentDescription,
    AttachmentDescriptionElement, AttachmentElement, AttachmentGroup, AttachmentGroupElement, AttachmentMedia,
    AttachmentMediaElement, AttachmentMediaVariant, AttachmentOrientation, AttachmentSize, AttachmentState,
    AttachmentTitle, AttachmentTitleElement, AttachmentTrigger, AttachmentTriggerElement, AttachmentTriggerEvent,
};
pub use bubble::{
    Bubble, BubbleAlign, BubbleContent, BubbleContentElement, BubbleContentEvent, BubbleElement, BubbleGroup,
    BubbleGroupElement, BubbleReactions, BubbleReactionsAlign, BubbleReactionsElement, BubbleReactionsSide,
    BubbleVariant,
};
pub use code_block::{
    CodeBlock, CodeBlockActions, CodeBlockActionsElement, CodeBlockContent, CodeBlockContentElement,
    CodeBlockCopyButton, CodeBlockCopyButtonElement, CodeBlockCopyButtonEvent, CodeBlockElement, CodeBlockFooter,
    CodeBlockFooterElement, CodeBlockHeader, CodeBlockHeaderElement, CodeBlockLine, CodeBlockLineElement,
    CodeBlockLineVariant, CodeBlockSize, CodeBlockTitle, CodeBlockTitleElement, CodeBlockVariant,
};
pub use direction::{Direction, DirectionProvider, DirectionProviderElement, use_direction};
pub use markdown::{Markdown, MarkdownElement, MarkdownEvent, MarkdownSize};
pub use marker::{
    Marker, MarkerContent, MarkerContentElement, MarkerElement, MarkerEvent, MarkerIcon, MarkerIconElement,
    MarkerVariant,
};
pub use message::{
    Message, MessageAlign, MessageAvatar, MessageAvatarElement, MessageContent, MessageContentElement,
    MessageElement, MessageFooter, MessageFooterElement, MessageGroup, MessageGroupElement, MessageHeader,
    MessageHeaderElement,
};
pub use message_scroller::{
    MessageScroller, MessageScrollerButton, MessageScrollerButtonDirection, MessageScrollerButtonElement,
    MessageScrollerContent, MessageScrollerContentElement, MessageScrollerElement, MessageScrollerHandle,
    MessageScrollerItem, MessageScrollerItemElement, MessageScrollerProvider, MessageScrollerProviderElement,
    MessageScrollerScrollAlign, MessageScrollerScrollPosition, MessageScrollerScrollable,
    MessageScrollerViewport, MessageScrollerViewportElement, MessageScrollerVisibility, use_message_scroller,
};
pub use questionnaire::{
    Questionnaire, QuestionnaireActions, QuestionnaireActionsElement, QuestionnaireAnswer, QuestionnaireChoice,
    QuestionnaireChoiceElement, QuestionnaireChoices, QuestionnaireChoicesElement, QuestionnaireDescription,
    QuestionnaireDescriptionElement, QuestionnaireElement, QuestionnaireError, QuestionnaireErrorElement,
    QuestionnaireEvent, QuestionnaireHandle, QuestionnaireInput, QuestionnaireInputElement,
    QuestionnaireInputEvent, QuestionnaireItem, QuestionnaireItemElement, QuestionnaireItemEvent,
    QuestionnaireNext, QuestionnaireNextElement, QuestionnairePrevious, QuestionnairePreviousElement,
    QuestionnaireProgress, QuestionnaireProgressElement, QuestionnaireShortcuts, QuestionnaireSkip,
    QuestionnaireSkipElement, QuestionnaireStatus, QuestionnaireSubmit, QuestionnaireSubmitElement,
    QuestionnaireTitle, QuestionnaireTitleElement, use_questionnaire,
};
pub use trace::{
    Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleContentElement, TraceCollapsibleElement,
    TraceCollapsibleEvent, TraceCollapsibleTrigger, TraceCollapsibleTriggerElement, TraceDescription,
    TraceDescriptionElement, TraceElement, TraceIcon, TraceIconElement, TraceLine, TraceLineElement, TraceLineEvent,
    TraceStatus, TraceTitle, TraceTitleElement,
};

use nsh_core::element::ImageSrc;

/// Consecutive messages of one sender: `message_group().child(message()…)`.
pub fn message_group() -> MessageGroupElement {
    message::message_group()
}

/// A message, on the start side; `.end()` for the user's own.
pub fn message() -> MessageElement {
    message::message()
}

/// A message's avatar: `message_avatar().child(avatar)`.
pub fn message_avatar() -> MessageAvatarElement {
    message::message_avatar()
}

/// The column of a message's parts.
pub fn message_content() -> MessageContentElement {
    message::message_content()
}

/// The sender's name above a message: `message_header("Olivia")`.
pub fn message_header(text: impl Into<SharedString>) -> MessageHeaderElement {
    message::message_header().text(Some(text.into()))
}

/// A line under a message: `message_footer().text(Some("Delivered".into()))`,
/// or actions as its children.
pub fn message_footer() -> MessageFooterElement {
    message::message_footer()
}

impl MessageElement {
    /// `.align(MessageAlign::End)`: the user's own message.
    pub fn end(self) -> Self {
        self.align(MessageAlign::End)
    }
}

/// Bubbles sent one after the other.
pub fn bubble_group() -> BubbleGroupElement {
    bubble::bubble_group()
}

/// A chat bubble (the primary fill); `.muted()`, `.ghost()`, ... for the
/// others, `.end()` on the end side.
pub fn bubble() -> BubbleElement {
    bubble::bubble()
}

/// What a bubble says: `bubble_content("It's a one-line change.")`.
pub fn bubble_content(text: impl Into<SharedString>) -> BubbleContentElement {
    bubble::bubble_content().text(Some(text.into()))
}

/// Reactions over a bubble's edge: `bubble_reactions().child(text("👍"))`.
pub fn bubble_reactions() -> BubbleReactionsElement {
    bubble::bubble_reactions()
}

/// A line of the conversation that is not a message; `.separator()`,
/// `.border()` for the others.
pub fn marker() -> MarkerElement {
    marker::marker()
}

/// A marker's icon: `marker_icon(IconName::GitBranch)`.
pub fn marker_icon(icon: impl Into<ImageSrc>) -> MarkerIconElement {
    marker::marker_icon().icon(Some(icon))
}

/// What a marker says: `marker_content("Conversation compacted")`.
pub fn marker_content(text: impl Into<SharedString>) -> MarkerContentElement {
    marker::marker_content().text(Some(text.into()))
}

/// A file: `attachment().child(attachment_media(..)).child(attachment_content()…)`.
pub fn attachment() -> AttachmentElement {
    attachment::attachment()
}

/// An attachment's icon (`.icon(Some(IconName::File))`) or image
/// (`.variant(AttachmentMediaVariant::Image).src(Some(url))`).
pub fn attachment_media() -> AttachmentMediaElement {
    attachment::attachment_media()
}

/// An attachment's name and details.
pub fn attachment_content() -> AttachmentContentElement {
    attachment::attachment_content()
}

/// An attachment's name: `attachment_title("report.pdf")`.
pub fn attachment_title(text: impl Into<SharedString>) -> AttachmentTitleElement {
    attachment::attachment_title().text(text.into())
}

/// An attachment's details: `attachment_description("PDF · 2.4 MB")`.
pub fn attachment_description(text: impl Into<SharedString>) -> AttachmentDescriptionElement {
    attachment::attachment_description().text(text.into())
}

/// An attachment's buttons.
pub fn attachment_actions() -> AttachmentActionsElement {
    attachment::attachment_actions()
}

/// An attachment's icon button: `attachment_action(IconName::X, "Remove report.pdf")`.
pub fn attachment_action(icon: impl Into<ImageSrc>, label: impl Into<SharedString>) -> AttachmentActionElement {
    attachment::attachment_action()
        .icon(Some(icon))
        .accessibility_label(Some(label.into()))
}

/// The whole attachment as a button: `attachment_trigger("Open report.pdf")`.
pub fn attachment_trigger(label: impl Into<SharedString>) -> AttachmentTriggerElement {
    attachment::attachment_trigger().accessibility_label(Some(label.into()))
}

/// Attachments side by side, scrolling sideways.
pub fn attachment_group() -> AttachmentGroupElement {
    attachment::attachment_group()
}

impl AttachmentElement {
    /// `.size(AttachmentSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(AttachmentSize::Sm)
    }
    /// `.size(AttachmentSize::Xs)`.
    pub fn xs(self) -> Self {
        self.size(AttachmentSize::Xs)
    }
    /// `.orientation(AttachmentOrientation::Vertical)`: a tile.
    pub fn vertical(self) -> Self {
        self.orientation(AttachmentOrientation::Vertical)
    }
}

/// The scroll state of a transcript, around its scroller and the controls
/// that use it.
pub fn message_scroller_provider() -> MessageScrollerProviderElement {
    message_scroller::message_scroller_provider()
}

/// A transcript's frame.
pub fn message_scroller() -> MessageScrollerElement {
    message_scroller::message_scroller()
}

/// A transcript's visible part.
pub fn message_scroller_viewport() -> MessageScrollerViewportElement {
    message_scroller::message_scroller_viewport()
}

/// A transcript's rows: `message_scroller_content(list(count, row).keys(..))`,
/// with `.message_ids(..)` and `.scroll_anchors(..)`.
pub fn message_scroller_content(rows: List) -> MessageScrollerContentElement {
    message_scroller::message_scroller_content().items(rows)
}

/// A row of a transcript.
pub fn message_scroller_item() -> MessageScrollerItemElement {
    message_scroller::message_scroller_item()
}

/// The scroll-to-end button (`.direction(MessageScrollerButtonDirection::Start)`
/// for the start).
pub fn message_scroller_button() -> MessageScrollerButtonElement {
    message_scroller::message_scroller_button()
}

/// The steps an agent took: `trace().child(trace_line()…)`.
pub fn trace() -> TraceElement {
    trace::trace()
}

/// A step; `.running()`, `.error()`, `.pending()` for one that is not done.
pub fn trace_line() -> TraceLineElement {
    trace::trace_line()
}

/// A step's icon: `trace_icon(IconName::Terminal)`; `.trailing(true)` after
/// the title.
pub fn trace_icon(icon: impl Into<ImageSrc>) -> TraceIconElement {
    trace::trace_icon().icon(Some(icon))
}

/// What the agent did: `trace_title("Ran pnpm install")`.
pub fn trace_title(text: impl Into<SharedString>) -> TraceTitleElement {
    trace::trace_title().text(text.into())
}

/// A detail after a step's title: `trace_description("2.1s")`.
pub fn trace_description(text: impl Into<SharedString>) -> TraceDescriptionElement {
    trace::trace_description().text(text.into())
}

/// A step that expands: a [`trace_collapsible_trigger`] and a
/// [`trace_collapsible_content`].
pub fn trace_collapsible() -> TraceCollapsibleElement {
    trace::trace_collapsible()
}

/// The line that opens it: `trace_collapsible_trigger().child(trace_line()…)`.
pub fn trace_collapsible_trigger() -> TraceCollapsibleTriggerElement {
    trace::trace_collapsible_trigger()
}

/// What it expands to: `.text(Some("…".into()))`, or children.
pub fn trace_collapsible_content() -> TraceCollapsibleContentElement {
    trace::trace_collapsible_content()
}

/// Code, output or a diff:
/// `code_block().child(code_block_content("$ node --version\nv24.18.0"))`.
pub fn code_block() -> CodeBlockElement {
    code_block::code_block()
}

/// The row above the code.
pub fn code_block_header() -> CodeBlockHeaderElement {
    code_block::code_block_header()
}

/// What the code is: `code_block_title("src/main.rs")`.
pub fn code_block_title(text: impl Into<SharedString>) -> CodeBlockTitleElement {
    code_block::code_block_title().text(text.into())
}

/// The block's buttons, in its header or over its corner.
pub fn code_block_actions() -> CodeBlockActionsElement {
    code_block::code_block_actions()
}

/// Copies a text: `code_block_copy_button(CODE)`.
pub fn code_block_copy_button(value: impl Into<SharedString>) -> CodeBlockCopyButtonElement {
    code_block::code_block_copy_button().value(value.into())
}

/// The code, its lines split: `code_block_content(CODE).line_numbers(true)`.
pub fn code_block_content(code: impl Into<SharedString>) -> CodeBlockContentElement {
    code_block::code_block_content().code(Some(code.into()))
}

/// The code as [`code_block_line`]s of the app's own.
pub fn code_block_lines() -> CodeBlockContentElement {
    code_block::code_block_content()
}

/// A line; `.added()`, `.removed()`, `.highlighted()` for one that stands
/// out.
pub fn code_block_line(text: impl Into<SharedString>) -> CodeBlockLineElement {
    code_block::code_block_line().text(Some(text.into()))
}

/// The row under the code.
pub fn code_block_footer() -> CodeBlockFooterElement {
    code_block::code_block_footer()
}

/// A reply in Markdown, whole or streaming: `markdown(move || reply.get())`.
pub fn markdown<M>(text: impl IntoProp<SharedString, M>) -> MarkdownElement {
    markdown::markdown().text(text)
}

/// Questions, one at a time: `questionnaire().child(questionnaire_item(..)…)`.
pub fn questionnaire() -> QuestionnaireElement {
    questionnaire::questionnaire()
}

/// "Question 1 of 3".
pub fn questionnaire_progress() -> QuestionnaireProgressElement {
    questionnaire::questionnaire_progress()
}

/// A question, by its name among the answers: `questionnaire_item("scope")`.
pub fn questionnaire_item(name: impl Into<SharedString>) -> QuestionnaireItemElement {
    questionnaire::questionnaire_item().name(name.into())
}

/// The question's text.
pub fn questionnaire_title(text: impl Into<SharedString>) -> QuestionnaireTitleElement {
    questionnaire::questionnaire_title().text(text.into())
}

/// A line under the question.
pub fn questionnaire_description(text: impl Into<SharedString>) -> QuestionnaireDescriptionElement {
    questionnaire::questionnaire_description().text(text.into())
}

/// The answers of a question.
pub fn questionnaire_choices() -> QuestionnaireChoicesElement {
    questionnaire::questionnaire_choices()
}

/// A fixed answer: `questionnaire_choice("tests", "Run the tests")`.
pub fn questionnaire_choice(
    value: impl Into<SharedString>,
    label: impl Into<SharedString>,
) -> QuestionnaireChoiceElement {
    questionnaire::questionnaire_choice().value(value.into()).label(label.into())
}

/// An answer in the user's own words, named for screen readers.
pub fn questionnaire_input(label: impl Into<SharedString>) -> QuestionnaireInputElement {
    questionnaire::questionnaire_input().accessibility_label(Some(label.into()))
}

/// Why the questionnaire does not go on, while it does not.
pub fn questionnaire_error() -> QuestionnaireErrorElement {
    questionnaire::questionnaire_error()
}

/// The row of the questionnaire's buttons.
pub fn questionnaire_actions() -> QuestionnaireActionsElement {
    questionnaire::questionnaire_actions()
}

/// Goes back a question.
pub fn questionnaire_previous() -> QuestionnairePreviousElement {
    questionnaire::questionnaire_previous()
}

/// Leaves a question that is not required without an answer.
pub fn questionnaire_skip() -> QuestionnaireSkipElement {
    questionnaire::questionnaire_skip()
}

/// Goes on to the next question.
pub fn questionnaire_next() -> QuestionnaireNextElement {
    questionnaire::questionnaire_next()
}

/// Gives the answers, on the last question.
pub fn questionnaire_submit() -> QuestionnaireSubmitElement {
    questionnaire::questionnaire_submit()
}

/// Lays its content out in `direction`: `direction_provider(Direction::Rtl)`.
pub fn direction_provider(direction: Direction) -> DirectionProviderElement {
    direction::direction_provider().direction(direction)
}

pub(crate) fn register(registry: &mut Registry) {
    message::register(registry);
    bubble::register(registry);
    attachment::register(registry);
    marker::register(registry);
    message_scroller::register(registry);
    direction::register(registry);
    trace::register(registry);
    questionnaire::register(registry);
    markdown::register(registry);
    code_block::register(registry);
}
