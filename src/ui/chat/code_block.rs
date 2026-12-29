//! [`CodeBlock`] and its parts, after shadcn/ui's `code-block.tsx`: code,
//! terminal output, logs and diffs, with a header, actions, line numbers and
//! lines that stand out.
//!
//! new-york-v4 does not have it (see [`super::Trace`]): this is
//! `bases/radix/ui/code-block.tsx` with the classes of `style-vega.css`,
//! word for word, except where NSH has no such class or the parts differ:
//!
//! - `has-[>[data-slot=code-block-content]:focus-visible]:…` (the block's
//!   focus ring), `group-has-data-[slot=code-block-header]/…` and `-footer`
//!   are the block's and the content's states: each part tells the block
//!   that it is there, or focused with the keyboard.
//! - `group-data-[size=sm]/code-block:` is `group-data-size-sm/code-block:`,
//!   `group-data-[variant=destructive]/…` likewise (NSH has the boolean
//!   `data-*` form only).
//! - `[[data-slot=code-block]>&]:…` (actions that float over a block
//!   without a header) are the classes of actions that are not in a
//!   [`CodeBlockHeader`] or a [`CodeBlockFooter`]; their buttons' fill and
//!   ring (`*:[button]:bg-background`, …) are the row's.
//! - `[&_svg…]:size-4` and `*:[svg]:me-1.5` size and space the title's
//!   `icon`.
//! - `<pre>`'s `overflow-auto` is a vertical scroll view, with a horizontal
//!   one in it, whose content is as wide as the block while `wrap` is on; `scroll-fade-*` (a mask fading the
//!   edges) and `scrollbar-thin` are left out.
//! - The number before a line and the `+` or `−` over its start are
//!   `::before` and `::after` with a CSS counter; here they are texts,
//!   outside the selection and hidden from screen readers. A number's column
//!   is as wide as the last number needs, as the grid's `auto` column is.
//! - The code is a prop (`code`), split into lines; lines of the app's own
//!   are [`CodeBlockLine`]s, their spans children of theirs.
//! - The copy button says "Copied" to screen readers with an announcement,
//!   shadcn's `aria-live` text.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use nsh_core::platform::InputModality;
use nsh_core::prelude::*;

use super::message::Counter;
use crate::cn::cn;
use crate::icon::{IconName, IconSource, icon};
use crate::ui::button::{ButtonSize, ButtonVariant, button};

const COPIED_FOR: Duration = Duration::from_secs(2);

/// How a code block looks: shadcn's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CodeBlockVariant {
    /// A bordered block.
    #[default]
    Default,
    /// An error: destructive colors.
    Destructive,
}

/// How big a code block's text is: shadcn's `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CodeBlockSize {
    /// Small text (14 points).
    #[default]
    Default,
    /// Extra small text, for the output of a tool in a [`super::Trace`].
    Sm,
}

/// How a line stands out: shadcn's `variant` of `CodeBlockLine`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CodeBlockLineVariant {
    /// It does not.
    #[default]
    Default,
    /// A diff's added line, a `+` before it.
    Added,
    /// A diff's removed line, a `−` before it.
    Removed,
    /// On the muted fill.
    Highlighted,
}

const BLOCK: &str = "group/code-block relative flex w-full min-w-0 flex-col overflow-hidden rounded-lg text-sm";

const BLOCK_SM: &str = "text-xs";

const BLOCK_FOCUSED: &str = "ring-3 ring-ring/50";

const HEADER: &str = "flex min-w-0 shrink-0 items-center gap-2 px-4 pt-4 text-muted-foreground \
    group-data-variant-destructive/code-block:text-destructive group-data-size-sm/code-block:px-3 \
    group-data-size-sm/code-block:pt-3";

const FOOTER: &str = "flex min-w-0 shrink-0 items-center gap-2 px-4 pb-4 text-muted-foreground \
    group-data-size-sm/code-block:px-3 group-data-size-sm/code-block:pb-3";

const TITLE: &str = "flex min-w-0 shrink items-center gap-1.5 font-sans text-sm font-medium text-foreground \
    group-data-variant-destructive/code-block:text-destructive group-data-size-sm/code-block:text-xs";

const TITLE_ICON: &str = "pointer-events-none size-4 shrink-0 group-data-size-sm/code-block:size-3.5";

const TITLE_TEXT: &str = "min-w-0 shrink truncate";

const ACTIONS: &str = "ms-auto flex shrink-0 items-center gap-1";

const ACTIONS_IN_ROW: &str = "-my-1 -me-1.5";

const ACTIONS_FLOATING: &str = "absolute top-3 end-3 z-10 rounded-md bg-background opacity-0 ring-1 \
    ring-foreground/10 transition-opacity group-focus-within/code-block:opacity-100 \
    group-hover/code-block:opacity-100 pointer-coarse:opacity-100 group-data-size-sm/code-block:top-2 \
    group-data-size-sm/code-block:end-2";

const CONTENT: &str = "min-h-0 min-w-0 shrink outline-none";

const CODE: &str = "flex flex-col py-4 font-mono leading-relaxed select-text \
    group-data-size-sm/code-block:py-3";

const CODE_WIDE: &str = "min-w-full";

const CODE_WRAPPED: &str = "w-full";

const CODE_UNDER_HEADER: &str = "pt-2 group-data-size-sm/code-block:pt-1.5";

const CODE_OVER_FOOTER: &str = "pb-2";

const LINE: &str = "relative flex w-full flex-row px-4 group-data-size-sm/code-block:px-3";

const LINE_NUMBERED: &str = "gap-x-3";

const NUMBER: &str = "min-w-6 shrink-0 text-end text-muted-foreground select-none";

const SIGN: &str = "absolute top-0 start-1 select-none";

const LINE_TEXT: &str = "whitespace-nowrap";

const LINE_TEXT_WRAPPED: &str = "min-w-0 flex-1";

impl CodeBlockVariant {
    fn classes(self) -> &'static str {
        match self {
            CodeBlockVariant::Default => "border border-input text-foreground dark:bg-input/30",
            CodeBlockVariant::Destructive => {
                "border border-destructive/30 text-destructive dark:border-destructive/40"
            }
        }
    }
}

impl CodeBlockLineVariant {
    fn classes(self) -> &'static str {
        match self {
            CodeBlockLineVariant::Default => "",
            CodeBlockLineVariant::Added | CodeBlockLineVariant::Highlighted => "bg-muted",
            CodeBlockLineVariant::Removed => "bg-destructive/10",
        }
    }

    fn sign(self) -> Option<(&'static str, &'static str)> {
        match self {
            CodeBlockLineVariant::Default | CodeBlockLineVariant::Highlighted => None,
            CodeBlockLineVariant::Added => Some(("+", "text-muted-foreground")),
            CodeBlockLineVariant::Removed => Some(("−", "text-destructive")),
        }
    }
}

fn block_classes(variant: CodeBlockVariant, size: CodeBlockSize, focused: bool) -> SharedString {
    cn([
        BLOCK,
        variant.classes(),
        match size {
            CodeBlockSize::Default => "",
            CodeBlockSize::Sm => BLOCK_SM,
        },
        if focused { BLOCK_FOCUSED } else { "" },
        if focused && variant == CodeBlockVariant::Default { "border-ring" } else { "" },
    ])
}

fn code_classes(wrap: bool, under_header: bool, over_footer: bool) -> SharedString {
    cn([
        CODE,
        if wrap { CODE_WRAPPED } else { CODE_WIDE },
        if under_header { CODE_UNDER_HEADER } else { "" },
        if over_footer { CODE_OVER_FOOTER } else { "" },
    ])
}

fn lines_of(code: &str) -> Vec<SharedString> {
    let code = code.strip_suffix('\n').unwrap_or(code);
    code.split('\n')
        .map(|line| SharedString::from(line.strip_suffix('\r').unwrap_or(line).to_owned()))
        .collect()
}

#[derive(Clone, Copy)]
struct BlockContext {
    header: Counter,
    footer: Counter,
    focused: Signal<bool>,
    size: Prop<CodeBlockSize>,
}

#[derive(Clone, Copy)]
struct ActionsRowContext;

/// The props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// `default` or `destructive`.
    #[prop(default)]
    pub variant: Prop<CodeBlockVariant>,
    /// `default` or `sm`.
    #[prop(default)]
    pub size: Prop<CodeBlockSize>,
    /// A [`CodeBlockHeader`], a [`CodeBlockContent`], a
    /// [`CodeBlockFooter`]; [`CodeBlockActions`] directly in it float over
    /// its corner.
    pub children: Prop<Children>,
}

/// A block of code, a terminal's output, a log or a diff.
#[component]
pub fn CodeBlock(props: CodeBlockProps) -> impl IntoElement {
    let focused = signal(false);
    provide_context(BlockContext {
        header: Counter::new(),
        footer: Counter::new(),
        focused,
        size: props.size,
    });
    view()
        .group_named("code-block")
        .app_class(move || Some(block_classes(props.variant.get(), props.size.get(), focused.get())))
        .project_data("size-sm", move || props.size.get() == CodeBlockSize::Sm)
        .project_data("variant-destructive", move || {
            props.variant.get() == CodeBlockVariant::Destructive
        })
        .child(props.children)
}

/// The props of [`CodeBlockHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockHeaderProps {
    /// A [`CodeBlockTitle`] and [`CodeBlockActions`].
    pub children: Prop<Children>,
}

/// The row above the code.
#[component]
pub fn CodeBlockHeader(props: CodeBlockHeaderProps) -> impl IntoElement {
    if let Some(block) = use_context::<BlockContext>() {
        block.header.count_while(|| true);
    }
    provide_context(ActionsRowContext);
    view().app_class(Some(SharedString::from(HEADER))).child(props.children)
}

/// The props of [`CodeBlockTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockTitleProps {
    /// A file's name, a command.
    pub text: Prop<SharedString>,
    /// An icon before it.
    #[prop(default)]
    pub icon: Prop<IconSource>,
}

/// What the code is, on one line, cut with an ellipsis.
#[component]
pub fn CodeBlockTitle(props: CodeBlockTitleProps) -> impl IntoElement {
    view()
        .app_class(Some(SharedString::from(TITLE)))
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|name| icon(name).app_class(Some(SharedString::from(TITLE_ICON))).into_element())
        }))
        .child(text(move || props.text.get()).app_class(Some(SharedString::from(TITLE_TEXT))))
}

/// The props of [`CodeBlockActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockActionsProps {
    /// A [`CodeBlockCopyButton`], ghost [`crate::Button`]s of size `icon-xs`.
    pub children: Prop<Children>,
}

/// The block's buttons: at the end of the header, or, directly in a block
/// without one, over its corner while the pointer or the focus is in it.
#[component]
pub fn CodeBlockActions(props: CodeBlockActionsProps) -> impl IntoElement {
    let in_row = use_context::<ActionsRowContext>().is_some();
    view()
        .app_class(Some(cn([ACTIONS, if in_row { ACTIONS_IN_ROW } else { ACTIONS_FLOATING }])))
        .child(props.children)
}

/// The props of [`CodeBlockCopyButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockCopyButtonProps {
    /// What it copies.
    pub value: Prop<SharedString>,
    /// A [`crate::Button`] variant; shadcn's default is `ghost`.
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// A [`crate::Button`] size; shadcn's default is `icon-xs`.
    #[prop(default = ButtonSize::IconXs)]
    pub size: Prop<ButtonSize>,
    /// What screen readers say for it.
    #[prop(default = "Copy".into())]
    pub accessibility_label: Prop<SharedString>,
    /// What they say once it has copied.
    #[prop(default = "Copied".into())]
    pub copied_label: Prop<SharedString>,
}

/// The events of a [`CodeBlockCopyButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockCopyButtonEvent {
    /// It was pressed; the value is on the clipboard.
    Copy,
}

/// Copies `value`, and shows a check for two seconds.
#[component]
pub fn CodeBlockCopyButton(
    props: CodeBlockCopyButtonProps,
    cx: Scope<CodeBlockCopyButtonEvent>,
) -> impl IntoElement {
    let copied = signal(false);
    let reset = stored(None::<Spawned<()>>);
    button()
        .variant(props.variant)
        .size(props.size)
        .icon(move || Some(if copied.get() { IconName::Check } else { IconName::Copy }))
        .accessibility_label(move || {
            Some(if copied.get() { props.copied_label.get() } else { props.accessibility_label.get() })
        })
        .on_press(move || {
            drop(set_clipboard_text(props.value.get_untracked().to_string()));
            copied.set(true);
            announce_for_accessibility(props.copied_label.get_untracked().to_string());
            if let Some(earlier) = reset.replace(Some(set_timeout(COPIED_FOR, move || copied.set(false)))) {
                earlier.cancel();
            }
            cx.emit(CodeBlockCopyButtonEvent::Copy);
        })
}

#[derive(Clone)]
struct ContentContext {
    wrap: Prop<bool>,
    numbered: Prop<bool>,
    start_line: Prop<u32>,
    size: Option<Prop<CodeBlockSize>>,
    made: Rc<Cell<u32>>,
    last: Signal<u32>,
}

impl ContentContext {
    fn count_a_line(&self) -> u32 {
        let index = self.made.get();
        self.made.set(index + 1);
        index
    }

    fn widen_numbers_for(&self, number: u32) {
        let last = self.last;
        effect(move || {
            untracked(|| {
                if last.get() < number {
                    last.set(number);
                }
            });
        });
    }

    fn number_width(&self) -> f32 {
        let small = self.size.is_some_and(|size| size.get() == CodeBlockSize::Sm);
        number_width(self.last.get(), small)
    }
}

fn number_width(last: u32, small: bool) -> f32 {
    let digit = if small { 7.25 } else { 8.45 };
    let digits = last.max(1).ilog10() + 1;
    (digits as f32 * digit).ceil().max(24.0)
}

/// The props of [`CodeBlockContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockContentProps {
    /// The code, a line of it per line shown.
    pub code: Prop<Option<SharedString>>,
    /// Long lines wrap; without it they scroll sideways.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// A number before every line.
    #[prop(default)]
    pub line_numbers: Prop<bool>,
    /// The first line's number.
    #[prop(default = 1)]
    pub start_line: Prop<u32>,
    /// [`CodeBlockLine`]s, in place of `code`.
    pub children: Prop<Children>,
}

/// The code, which scrolls in a height the app gives (`max-h-64`), and
/// selects.
#[component]
pub fn CodeBlockContent(props: CodeBlockContentProps) -> impl IntoElement {
    let block = use_context::<BlockContext>();
    let region = element_ref();
    if let Some(block) = block {
        region.on_focus_in(move || {
            block.focused.set(untracked(input_modality) == Some(InputModality::Keyboard));
        });
        region.on_focus_out(move || block.focused.set(false));
        cleanup(move || {
            let _ = block.focused.try_set(false);
        });
    }
    provide_context(ContentContext {
        wrap: props.wrap,
        numbered: props.line_numbers,
        start_line: props.start_line,
        size: block.map(|block| block.size),
        made: Rc::new(Cell::new(0)),
        last: signal(0),
    });
    let lines = computed(move || props.code.get().map(|code| lines_of(&code)).unwrap_or_default());
    let code = view()
        .app_class(move || {
            let has = |part: fn(BlockContext) -> Counter| block.is_some_and(|block| part(block).any());
            Some(code_classes(props.wrap.get(), has(|block| block.header), has(|block| block.footer)))
        })
        .child(each(
            move || (0..lines.with(Vec::len)).collect::<Vec<_>>(),
            |at| *at,
            move |at, _| {
                let at = at.get_untracked();
                code_block_line().text(move || lines.with(|lines| lines.get(at).cloned()))
            },
        ))
        .child(props.children);
    scroll()
        .element_ref(&region)
        .focusable(true)
        .app_class(Some(SharedString::from(CONTENT)))
        .child(scroll().horizontal().child(code))
}

/// The props of [`CodeBlockLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockLineProps {
    /// `default`, `added`, `removed` or `highlighted`.
    #[prop(default)]
    pub variant: Prop<CodeBlockLineVariant>,
    /// The line's text.
    pub text: Prop<Option<SharedString>>,
    /// Its number, in a content with `lineNumbers`; without it, the
    /// content's `startLine` and the line's place among the lines as they
    /// were made: an app that puts lines between others numbers them.
    pub number: Prop<Option<u32>>,
    /// Texts of the app's own colors, in one line, in place of `text`: the
    /// spans a syntax highlighter gives.
    pub children: Prop<Children>,
}

/// A line of a [`CodeBlockContent`].
#[component]
pub fn CodeBlockLine(props: CodeBlockLineProps) -> impl IntoElement {
    let content = use_context::<ContentContext>();
    let place = content.as_ref().map_or(0, ContentContext::count_a_line);
    let start = content.as_ref().map(|content| content.start_line);
    let number = move || {
        props
            .number
            .get()
            .unwrap_or_else(|| start.map_or(1, |start| start.get()) + place)
    };
    let numbered = content.as_ref().map(|content| content.numbered);
    let numbered = move || numbered.is_some_and(|numbered| numbered.get());
    let wrap = content.as_ref().map(|content| content.wrap);
    if let Some(content) = &content {
        content.widen_numbers_for(untracked(number));
    }
    view()
        .app_class(move || {
            Some(cn([LINE, if numbered() { LINE_NUMBERED } else { "" }, props.variant.get().classes()]))
        })
        .child(when(numbered, move || {
            let content = content.clone();
            text(move || SharedString::from(number().to_string()))
                .accessibility_elements_hidden(true)
                .app_class(Some(SharedString::from(NUMBER)))
                .w(move || px(content.as_ref().map_or(24.0, ContentContext::number_width)))
        }))
        .child(dynamic(move || {
            props.variant.get().sign().map(|(sign, color)| {
                text(sign)
                    .accessibility_elements_hidden(true)
                    .app_class(Some(cn([SIGN, color])))
                    .into_element()
            })
        }))
        .child(
            text(move || {
                let line = props.text.get().unwrap_or_default();
                if line.is_empty() { SharedString::from(" ") } else { line }
            })
            .app_class(move || {
                let wrap = wrap.is_some_and(|wrap| wrap.get());
                Some(SharedString::from(if wrap { LINE_TEXT_WRAPPED } else { LINE_TEXT }))
            })
            .child(props.children),
        )
}

/// The props of [`CodeBlockFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockFooterProps {
    /// A "Show more" button, a note.
    pub children: Prop<Children>,
}

/// The row under the code.
#[component]
pub fn CodeBlockFooter(props: CodeBlockFooterProps) -> impl IntoElement {
    if let Some(block) = use_context::<BlockContext>() {
        block.footer.count_while(|| true);
    }
    provide_context(ActionsRowContext);
    view().app_class(Some(SharedString::from(FOOTER))).child(props.children)
}

impl CodeBlockElement {
    /// `.variant(CodeBlockVariant::Destructive)`.
    pub fn destructive(self) -> Self {
        self.variant(CodeBlockVariant::Destructive)
    }
    /// `.size(CodeBlockSize::Sm)`.
    pub fn sm(self) -> Self {
        self.size(CodeBlockSize::Sm)
    }
}

impl CodeBlockLineElement {
    /// `.variant(CodeBlockLineVariant::Added)`.
    pub fn added(self) -> Self {
        self.variant(CodeBlockLineVariant::Added)
    }
    /// `.variant(CodeBlockLineVariant::Removed)`.
    pub fn removed(self) -> Self {
        self.variant(CodeBlockLineVariant::Removed)
    }
    /// `.variant(CodeBlockLineVariant::Highlighted)`.
    pub fn highlighted(self) -> Self {
        self.variant(CodeBlockLineVariant::Highlighted)
    }
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<CodeBlock>();
    registry.register::<CodeBlockHeader>();
    registry.register::<CodeBlockTitle>();
    registry.register::<CodeBlockActions>();
    registry.register::<CodeBlockCopyButton>();
    registry.register::<CodeBlockContent>();
    registry.register::<CodeBlockLine>();
    registry.register::<CodeBlockFooter>();
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE_VARIANTS: [CodeBlockLineVariant; 4] = [
        CodeBlockLineVariant::Default,
        CodeBlockLineVariant::Added,
        CodeBlockLineVariant::Removed,
        CodeBlockLineVariant::Highlighted,
    ];

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![
            cn([HEADER, FOOTER, TITLE, TITLE_ICON, TITLE_TEXT]),
            cn([ACTIONS, ACTIONS_IN_ROW, ACTIONS_FLOATING, CONTENT]),
            cn([LINE, LINE_NUMBERED, NUMBER, SIGN, LINE_TEXT, LINE_TEXT_WRAPPED]),
            code_classes(true, true, true),
            code_classes(false, false, false),
        ];
        for variant in [CodeBlockVariant::Default, CodeBlockVariant::Destructive] {
            for size in [CodeBlockSize::Default, CodeBlockSize::Sm] {
                all.push(block_classes(variant, size, true));
            }
        }
        for variant in LINE_VARIANTS {
            let sign = variant.sign().map_or("", |(_, color)| color);
            all.push(cn([variant.classes(), sign]));
        }
        for classes in all {
            let unknown = crate::cn::unknown_classes(&classes);
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }

    #[test]
    fn code_splits_into_the_lines_a_pre_shows() {
        assert_eq!(lines_of("a\n\nb\n"), ["a", "", "b"]);
        assert_eq!(lines_of("a\r\nb"), ["a", "b"]);
        assert_eq!(lines_of(""), [""]);
    }

    #[test]
    fn numbers_are_as_wide_as_the_last_one() {
        assert_eq!(number_width(0, false), 24.0);
        assert_eq!(number_width(99, false), 24.0);
        assert_eq!(number_width(12_345, false), 43.0);
        assert!(number_width(12_345, true) < number_width(12_345, false));
    }
}
