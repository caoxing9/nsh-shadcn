//! [`Markdown`]: a reply written in Markdown, whole or as it streams in, in
//! the look of shadcn/typeset (`typeset.css`).
//!
//! shadcn has no Markdown component: its docs put a renderer's output in a
//! `.typeset` element. Here `nsh_base::text_view` reads the text (CommonMark
//! and GitHub's tables, task lists, footnotes and alerts), makes again only
//! the blocks that changed, and copies code; this gives it typeset's look.
//! What differs:
//!
//! - typeset sizes everything in `em` of the text around it; [`MarkdownSize`]
//!   is that text's size, and the classes are the pixels it comes to.
//! - The space between blocks is a gap, one `--typeset-flow` wide, in place
//!   of margins above each; headings take the difference as their margins.
//! - A list's indent is as wide as its markers need, not `1.9em`.
//! - A table is as wide as the text and scrolls when its columns do not fit;
//!   its first column keeps its padding.
//! - A done task is struck through and muted, as `nsh_base` draws it.
//! - Code is highlighted when the app turns on `nsh-base`'s `highlight`.

use nsh_base::{MarkdownOptions, TextViewClasses, TextViewCodeAction, TextViewLinkPressEvent, TextViewLinks};
use nsh_core::prelude::*;

/// The size of a [`Markdown`]'s text, which every other size follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum MarkdownSize {
    /// 16 px, a page's text.
    #[default]
    Default,
    /// 14 px, the text of a [`super::Message`].
    Sm,
}

impl MarkdownSize {
    fn px(self) -> f32 {
        match self {
            MarkdownSize::Default => 16.0,
            MarkdownSize::Sm => 14.0,
        }
    }
}

const LEADING: f32 = 1.75;
const FLOW: f32 = 1.25;
const UNDER_HEADING: f32 = 1.0;
const BETWEEN_ITEMS: f32 = 0.5;

const CARET: &str = "ms-1 inline-block h-3.5 w-2 animate-pulse rounded-xs bg-foreground motion-reduce:animate-none";

fn heading(em: f32, size: f32, leading: f32, above: f32, look: &str) -> Option<SharedString> {
    let text = em * size;
    let below = (UNDER_HEADING - FLOW) * em;
    let above = (above - 1.0) * FLOW * em;
    Some(SharedString::from(format!(
        "mt-[{above}px] first:mt-0 mb-[{below}px] text-[{text}px] leading-[{}px] {look}",
        text * leading,
    )))
}

fn typeset(size: MarkdownSize) -> TextViewClasses {
    const TITLE: &str = "font-semibold text-foreground";
    const MUTED_TITLE: &str = "font-medium text-muted-foreground";
    let em = size.px();
    let class = |classes: String| Some(SharedString::from(classes));
    TextViewClasses {
        root: class(format!(
            "min-w-0 gap-[{}px] text-[{em}px] leading-[{}px] text-foreground",
            FLOW * em,
            LEADING * em
        )),
        heading1: heading(em, 1.75, 1.3, 1.0, TITLE),
        heading2: heading(em, 1.25, 1.4, 1.4, TITLE),
        heading3: heading(em, 1.125, 1.45, 1.0, TITLE),
        heading4: heading(em, 1.0, 1.5, 1.0, TITLE),
        heading5: heading(em, 0.875, 1.5, 1.0, MUTED_TITLE),
        heading6: heading(em, 0.8125, 1.5, 1.0, &format!("{MUTED_TITLE} uppercase tracking-[0.08em]")),
        blockquote: class(format!("border-s-2 border-border ps-[{em}px] text-foreground")),
        list: class(format!("gap-[{}px]", BETWEEN_ITEMS * em)),
        list_marker: class("text-muted-foreground".to_owned()),
        code_block: class("overflow-hidden rounded-lg border-0 bg-muted".to_owned()),
        code_block_code: class(format!(
            "px-[{em}px] py-[{}px] font-mono text-[{}px] leading-[{}px]",
            0.75 * em,
            0.875 * em,
            0.875 * 1.5 * em
        )),
        code: class(format!(
            "rounded-md bg-muted px-[{}px] py-[{}px] font-mono text-[{}px]",
            0.3 * 0.85 * em,
            0.125 * 0.85 * em,
            0.85 * em
        )),
        keyboard: class(format!(
            "rounded-md border border-border px-[{}px] text-[{}px] font-medium",
            0.35 * 0.85 * em,
            0.85 * em
        )),
        strong: class("font-semibold".to_owned()),
        strikethrough: class("text-muted-foreground line-through".to_owned()),
        link: class("font-medium text-foreground underline decoration-foreground/30 hover:decoration-foreground".to_owned()),
        image: class("rounded-lg".to_owned()),
        table_grid: class("border-0".to_owned()),
        table_head: class("bg-transparent".to_owned()),
        table_cell: class(format!(
            "border-0 border-b border-border px-[{em}px] py-[{}px] text-[{em}px] leading-[{}px] tabular-nums",
            0.75 * em,
            1.5 * em
        )),
        table_header_cell: class(format!("bg-transparent py-[{}px] font-medium text-foreground", 0.65 * em)),
        rule: class(format!("my-0 mt-[{}px] border-border", 1.4 * FLOW * em)),
        footnotes: class(format!(
            "mt-[{0}px] border-t border-border pt-[{0}px] text-[{1}px] text-muted-foreground",
            FLOW * em,
            0.875 * em
        )),
        ..TextViewClasses::default()
    }
}

/// The props of [`Markdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MarkdownProps {
    /// The Markdown. A reply that streams in is this text, growing.
    pub text: Prop<SharedString>,
    /// More is coming: what the end leaves open (`**bold`, a table's header)
    /// shows as if it were closed, and a caret stands after it.
    #[prop(default)]
    pub streaming: Prop<bool>,
    /// The size of its text: `default` (16 px) or `sm` (14 px, a message's).
    #[prop(default)]
    pub size: Prop<MarkdownSize>,
    /// Its text can be selected and copied, across its blocks.
    #[prop(default = true)]
    pub selectable: Prop<bool>,
    /// A pressed link opens in the browser. Off, it is only reported
    /// (`onLinkPress`): a model wrote the address, so ask before opening it.
    #[prop(default)]
    pub open_links: Prop<bool>,
}

/// The events of a [`Markdown`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MarkdownEvent {
    /// A link was pressed: its address (`#name` for a heading of the text).
    #[args(url)]
    LinkPress(SharedString),
}

/// Markdown in shadcn/typeset's look, for replies that may still be coming.
#[component]
pub fn Markdown(props: MarkdownProps, cx: Scope<MarkdownEvent>) -> impl IntoElement {
    let caret = computed(move || props.streaming.get());
    nsh_base::text_view()
        .markdown(move || Some(props.text.get()))
        .options(move || MarkdownOptions { streaming: props.streaming.get(), ..MarkdownOptions::default() })
        .classes(move || typeset(props.size.get()))
        .selectable(props.selectable)
        .links(move || if props.open_links.get() { TextViewLinks::Open } else { TextViewLinks::Report })
        .code_block_actions(vec![TextViewCodeAction::new("copy").with_label("Copy code")])
        .streaming_caret(when(caret, || view().app_class(Some(SharedString::from(CARET)))))
        .on_link_press(move |event: &TextViewLinkPressEvent| cx.emit(MarkdownEvent::LinkPress(event.url.clone())))
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Markdown>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        for size in [MarkdownSize::Default, MarkdownSize::Sm] {
            let t = typeset(size);
            let all = [
                t.root, t.heading1, t.heading2, t.heading3, t.heading4, t.heading5, t.heading6, t.blockquote, t.list,
                t.list_marker, t.code_block, t.code_block_code, t.code, t.keyboard, t.strong, t.strikethrough, t.link,
                t.image, t.table_grid, t.table_head, t.table_cell, t.table_header_cell, t.rule, t.footnotes, Some(CARET.into()),
            ];
            for classes in all.into_iter().flatten() {
                let unknown = crate::cn::unknown_classes(&classes);
                assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
            }
        }
    }

    #[test]
    fn every_size_follows_the_text() {
        let root = |size| typeset(size).root.unwrap();
        assert!(root(MarkdownSize::Default).contains("gap-[20px] text-[16px] leading-[28px]"));
        assert!(root(MarkdownSize::Sm).contains("gap-[17.5px] text-[14px] leading-[24.5px]"));
    }
}
