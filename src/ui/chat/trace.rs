//! [`Trace`] and its parts, after shadcn/ui's `trace.tsx`: the steps an
//! agent takes (reasoning, tool calls, sources, plans), a line each, with an
//! icon, a title, and an optional description and status. A line can expand,
//! take a press or be a link.
//!
//! new-york-v4 does not have it: shadcn adds its new components to
//! `registry/bases` only, their look in a stylesheet per style. This is
//! `bases/radix/ui/trace.tsx` with the classes of `style-vega.css`, the
//! style that continues new-york. They are shadcn's, word for word, except
//! where NSH has no such class:
//!
//! - A line in an `<a>` or a `<button>` is a [`TraceLine`] with the `link`
//!   or `pressable` prop: `in-[a,button]:cursor-pointer`,
//!   `in-[a:hover,button:hover]:text-foreground` and the classes [`Trace`]
//!   gives such a child (`*:has-[>[data-slot=trace-line]]:…`: the rounding
//!   and the focus ring) are the line's own.
//! - `data-[status=…]:` classes follow the `status` prop, and
//!   `has-[[data-status=error]]:text-destructive` of the collapsible's
//!   trigger a line telling its trigger about its status.
//! - `shimmer` on the title of a running line (an animated gradient clipped
//!   to the text) is `animate-pulse`: NSH has no keyframes of an app's own.
//! - `[[data-slot=trace-title]~&]:-ml-1` (an icon after the title) is the
//!   icon's `trailing` prop: NSH cannot look at its siblings.
//! - `animate-accordion-down` / `-up` is `nsh_base`'s reveal: a clipped
//!   height that springs open and shut.
//! - `ml-[calc(--spacing(2)-1px)]` is the `ml-[7px]` it computes to,
//!   `border-l` names its color, `wrap-break-word` is left out.
//! - shadcn passes `TraceCollapsibleContent`'s `className` to the inner
//!   `div`; here that is the `content_class` prop.

use std::rc::Rc;

use nsh_core::AccessibilityState;
use nsh_core::prelude::*;

use super::message::Counter;
use crate::cn::cn;
use crate::icon::{IconName, IconSource, icon};

/// How a step goes: shadcn's `status`. A line without one is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TraceStatus {
    /// Under way: the title pulses.
    Running,
    /// Failed: destructive colors.
    Error,
    /// Not started: 60% opacity.
    Pending,
}

const TRACE: &str = "flex w-full min-w-0 flex-col gap-2";

const LINE: &str = "flex w-fit max-w-full min-w-0 items-center gap-2 text-sm text-muted-foreground \
    transition-colors";

const LINE_PRESSABLE: &str = "cursor-pointer rounded-md text-left outline-none hover:text-foreground \
    focus-visible:ring-3 focus-visible:ring-ring/50";

const LINE_IN_TRIGGER: &str = "group-hover/trace-collapsible-trigger:text-foreground";

const LINE_ERROR: &str = "text-destructive hover:text-destructive \
    group-hover/trace-collapsible-trigger:text-destructive";

const LINE_PENDING: &str = "opacity-60";

const ICON: &str = "flex size-4 shrink-0 items-center justify-center";

const ICON_TRAILING: &str = "-ml-1";

const GLYPH: &str = "pointer-events-none size-4";

const TITLE: &str = "min-w-0 shrink truncate";

const TITLE_RUNNING: &str = "animate-pulse motion-reduce:animate-none";

const DESCRIPTION: &str = "shrink-0 text-muted-foreground/70 tabular-nums";

const COLLAPSIBLE: &str = "flex w-full min-w-0 flex-col";

const TRIGGER: &str = "flex w-fit max-w-full min-w-0 cursor-pointer items-center gap-1 rounded-md text-left \
    text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-3 \
    focus-visible:ring-ring/50";

const TRIGGER_ERROR: &str = "text-destructive hover:text-destructive";

const CHEVRON: &str = "flex size-4 shrink-0 items-center justify-center transition-transform \
    group-aria-expanded/trace-collapsible-trigger:rotate-90";

const CONTENT: &str = "min-w-0";

const CONTENT_INNER: &str = "mt-2 mb-1 ml-[7px] min-w-0 border-l border-border pr-1 pl-4 text-sm \
    leading-relaxed text-muted-foreground";

fn line_classes(status: Option<TraceStatus>, pressable: bool) -> SharedString {
    cn([
        LINE,
        LINE_IN_TRIGGER,
        if pressable { LINE_PRESSABLE } else { "" },
        match status {
            Some(TraceStatus::Error) => LINE_ERROR,
            Some(TraceStatus::Pending) => LINE_PENDING,
            Some(TraceStatus::Running) | None => "",
        },
    ])
}

/// The props of [`Trace`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceProps {
    /// [`TraceLine`]s and [`TraceCollapsible`]s.
    pub children: Prop<Children>,
}

/// The steps an agent took, a line each.
#[component]
pub fn Trace(props: TraceProps) -> impl IntoElement {
    view().app_class(Some(SharedString::from(TRACE))).child(props.children)
}

#[derive(Clone, Copy)]
struct LineContext {
    status: Prop<Option<TraceStatus>>,
}

#[derive(Clone, Copy)]
struct TriggerContext {
    failed: Counter,
}

/// The props of [`TraceLine`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceLineProps {
    /// `running`, `error` or `pending`; none: done.
    pub status: Prop<Option<TraceStatus>>,
    /// Takes presses, as shadcn's line in a `<button>`: opens a dialog, a
    /// sheet. Read when the line is made.
    #[prop(default)]
    pub pressable: Prop<bool>,
    /// Takes presses and is a link to screen readers, as shadcn's line in
    /// an `<a>`. Read when the line is made.
    #[prop(default)]
    pub link: Prop<bool>,
    /// What screen readers say for a pressable line, in place of its texts.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// A [`TraceIcon`], a [`TraceTitle`], a [`TraceDescription`].
    pub children: Prop<Children>,
}

/// The events of a [`TraceLine`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceLineEvent {
    /// A pressable or link line was pressed.
    Press,
}

/// A step: what the agent did, and how it went.
#[component]
pub fn TraceLine(props: TraceLineProps, cx: Scope<TraceLineEvent>) -> impl IntoElement {
    let link = props.link.get_untracked();
    let pressable = link || props.pressable.get_untracked();
    if let Some(trigger) = use_context::<TriggerContext>() {
        trigger.failed.count_while(move || props.status.get() == Some(TraceStatus::Error));
    }
    provide_context(LineContext { status: props.status });
    let line = view()
        .app_class(move || Some(line_classes(props.status.get(), pressable)))
        .child(props.children);
    if !pressable {
        return line;
    }
    line.role(if link {
        AccessibilityRole::Link
    } else {
        AccessibilityRole::Button
    })
    .optional_label(move || props.accessibility_label.get())
    .on_press(move || cx.emit(TraceLineEvent::Press))
}

/// The props of [`TraceIcon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceIconProps {
    /// An icon, 16 points.
    #[prop(default)]
    pub icon: Prop<IconSource>,
    /// It comes after the title (an arrow, a chevron): closer to it.
    #[prop(default)]
    pub trailing: Prop<bool>,
    /// Another 16-point glyph in place of `icon`: a spinner.
    pub children: Prop<Children>,
}

/// A line's icon, hidden from screen readers.
#[component]
pub fn TraceIcon(props: TraceIconProps) -> impl IntoElement {
    view()
        .app_class(move || Some(cn([ICON, if props.trailing.get() { ICON_TRAILING } else { "" }])))
        .accessibility_elements_hidden(true)
        .child(dynamic(move || {
            props
                .icon
                .get()
                .map(|name| icon(name).app_class(Some(SharedString::from(GLYPH))).into_element())
        }))
        .child(props.children)
}

/// The props of [`TraceTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceTitleProps {
    /// What the agent did: "Ran pnpm install".
    pub text: Prop<SharedString>,
}

/// A line's title, on one line, cut with an ellipsis; it pulses while the
/// line runs.
#[component]
pub fn TraceTitle(props: TraceTitleProps) -> impl IntoElement {
    let line = use_context::<LineContext>();
    text(move || props.text.get()).app_class(move || {
        let running = line.is_some_and(|line| line.status.get() == Some(TraceStatus::Running));
        Some(cn([TITLE, if running { TITLE_RUNNING } else { "" }]))
    })
}

/// The props of [`TraceDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceDescriptionProps {
    /// A detail: "2.1s", "4 results".
    pub text: Prop<SharedString>,
}

/// A detail after a line's title, fainter.
#[component]
pub fn TraceDescription(props: TraceDescriptionProps) -> impl IntoElement {
    text(move || props.text.get()).app_class(Some(SharedString::from(DESCRIPTION)))
}

#[derive(Clone)]
struct CollapsibleContext {
    open: Memo<bool>,
    toggle: Rc<dyn Fn()>,
}

/// The props of [`TraceCollapsible`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceCollapsibleProps {
    /// Open, held by the app; without it the line keeps its own, from
    /// `defaultOpen`.
    pub open: Prop<Option<bool>>,
    /// Open at first, while `open` is not set.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// A [`TraceCollapsibleTrigger`] and a [`TraceCollapsibleContent`].
    pub children: Prop<Children>,
}

/// The events of [`TraceCollapsible`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TraceCollapsibleEvent {
    /// The trigger was pressed: whether it is open now.
    #[args(open)]
    OpenChange(bool),
}

/// A step that expands: its trigger a [`TraceLine`], its content the
/// details (text, a code block, a [`Trace`] of its own steps).
#[component]
pub fn TraceCollapsible(props: TraceCollapsibleProps, cx: Scope<TraceCollapsibleEvent>) -> impl IntoElement {
    let own = signal(props.default_open.get_untracked());
    let open = computed(move || props.open.get().unwrap_or_else(|| own.get()));
    provide_context(CollapsibleContext {
        open,
        toggle: Rc::new(move || {
            let next = !open.get_untracked();
            own.set(next);
            cx.emit(TraceCollapsibleEvent::OpenChange(next));
        }),
    });
    view().app_class(Some(SharedString::from(COLLAPSIBLE))).child(props.children)
}

/// The props of [`TraceCollapsibleTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceCollapsibleTriggerProps {
    /// What screen readers say, in place of its texts.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The [`TraceLine`].
    pub children: Prop<Children>,
}

/// The line that opens and closes its [`TraceCollapsible`], a chevron after
/// it.
#[component]
pub fn TraceCollapsibleTrigger(props: TraceCollapsibleTriggerProps) -> impl IntoElement {
    let collapsible = use_context::<CollapsibleContext>();
    let open = collapsible.as_ref().map(|c| c.open);
    let failed = Counter::new();
    provide_context(TriggerContext { failed });
    view()
        .group_named("trace-collapsible-trigger")
        .app_class(move || Some(cn([TRIGGER, if failed.any() { TRIGGER_ERROR } else { "" }])))
        .role(AccessibilityRole::Button)
        .focusable(true)
        .optional_label(move || props.accessibility_label.get())
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.is_some_and(|open| open.get())),
            ..AccessibilityState::default()
        })
        .on_press(move || {
            if let Some(collapsible) = &collapsible {
                (collapsible.toggle)();
            }
        })
        .child(props.children)
        .child(
            view()
                .app_class(Some(SharedString::from(CHEVRON)))
                .accessibility_elements_hidden(true)
                .child(icon(IconName::ChevronRight).app_class(Some(SharedString::from(GLYPH)))),
        )
}

/// The props of [`TraceCollapsibleContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TraceCollapsibleContentProps {
    /// The details, when they are a text.
    pub text: Prop<Option<SharedString>>,
    /// The classes of the view the content is laid out in (shadcn's
    /// `className`).
    pub content_class: Prop<Option<SharedString>>,
    /// The details, after `text`.
    pub children: Prop<Children>,
}

/// What a step expands to, along a rule under its icon.
#[component]
pub fn TraceCollapsibleContent(props: TraceCollapsibleContentProps) -> impl IntoElement {
    let open = use_context::<CollapsibleContext>().map(|c| c.open);
    nsh_base::collapsible()
        .open(move || open.is_some_and(|open| open.get()))
        .reveal(true)
        .app_class(Some(SharedString::from(CONTENT)))
        .content(
            view()
                .app_class(move || {
                    let own = props.content_class.get();
                    Some(cn([CONTENT_INNER, own.as_deref().unwrap_or_default()]))
                })
                .child(dynamic(move || props.text.get().map(|details| text(details).into_element())))
                .child(props.children),
        )
}

impl TraceLineElement {
    /// `.status(Some(TraceStatus::Running))`.
    pub fn running(self) -> Self {
        self.status(Some(TraceStatus::Running))
    }
    /// `.status(Some(TraceStatus::Error))`.
    pub fn error(self) -> Self {
        self.status(Some(TraceStatus::Error))
    }
    /// `.status(Some(TraceStatus::Pending))`.
    pub fn pending(self) -> Self {
        self.status(Some(TraceStatus::Pending))
    }
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Trace>();
    registry.register::<TraceLine>();
    registry.register::<TraceIcon>();
    registry.register::<TraceTitle>();
    registry.register::<TraceDescription>();
    registry.register::<TraceCollapsible>();
    registry.register::<TraceCollapsibleTrigger>();
    registry.register::<TraceCollapsibleContent>();
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUSES: [Option<TraceStatus>; 4] =
        [None, Some(TraceStatus::Running), Some(TraceStatus::Error), Some(TraceStatus::Pending)];

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = vec![
            cn([TRACE, ICON, ICON_TRAILING, GLYPH, TITLE, TITLE_RUNNING, DESCRIPTION]),
            cn([COLLAPSIBLE, TRIGGER, TRIGGER_ERROR, CHEVRON, CONTENT, CONTENT_INNER]),
        ];
        for status in STATUSES {
            for pressable in [false, true] {
                all.push(line_classes(status, pressable));
            }
        }
        for classes in all {
            let unknown = crate::cn::unknown_classes(&classes);
            assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
        }
    }

    #[test]
    fn statuses_are_shadcns_values() {
        let names: Vec<_> = STATUSES.iter().flatten().map(PropEnum::js_name).collect();
        assert_eq!(names, ["running", "error", "pending"]);
    }
}
